# Записи 864001–865000

[По модулям](README.md) · [Предыдущий том](symbols-0864.md) · [Следующий том](symbols-0866.md)

<a id="sym-864001"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 27 · function

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 27–55

```
29 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
31 Вызывает InDetailLayout.HideCategory("DMX Controller")
33 Объявляет — IDetailCategoryBuilder& ElementControllerCategory = InDetailLayout.EditCategory("DMX Element Controller", FText::GetEmpty());
34 Вызывает ElementControllerCategory.AddProperty(UDMXControlConsoleElementController::GetUserNamePropertyName())
37 Объявляет — const TSharedRef<IPropertyHandle> ValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleElementController::GetValuePropertyName(), UDMXControlConsoleElementController::StaticClass());
38 Вызывает ValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersValueChanged))
39 Вызывает ElementControllerCategory.AddProperty(ValueHandle)
42 Объявляет — const TSharedRef<IPropertyHandle> MinValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleElementController::GetMinValuePropertyName(), UDMXControlConsoleElementController::StaticClass());
43 Вызывает MinValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMinValueChanged))
44 Вызывает ElementControllerCategory.AddProperty(MinValueHandle)
47 Объявляет — const TSharedRef<IPropertyHandle> MaxValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleElementController::GetMaxValuePropertyName(), UDMXControlConsoleElementController::StaticClass());
48 Вызывает MaxValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMaxValueChanged))
49 Вызывает ElementControllerCategory.AddProperty(MaxValueHandle)
52 Объявляет — const TSharedRef<IPropertyHandle> LockStateHandle = InDetailLayout.GetProperty(UDMXControlConsoleControllerBase::GetIsLockedPropertyName(), UDMXControlConsoleControllerBase::StaticClass());
53 Вызывает ElementControllerCategory.AddProperty(LockStateHandle)
54 Вызывает LockStateHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersLockStateChanged))
```

<a id="sym-864002"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 57 · function

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersValueChanged() const
```

AST · строки 57–69

```
59 Перебор — for (UDMXControlConsoleElementController* ElementController : GetValidElementControllersBeingEdited())
61   Если (!ElementController)
63     Переходит к следующей итерации — continue;
66   Объявляет — const float CurrentValue = ElementController->GetValue();
67   Вызывает ElementController->SetValue(CurrentValue)
```

<a id="sym-864003"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMinValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 71 · function

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMinValueChanged() const
```

AST · строки 71–83

```
73 Перебор — for (UDMXControlConsoleElementController* ElementController : GetValidElementControllersBeingEdited())
75   Если (!ElementController)
77     Переходит к следующей итерации — continue;
80   Объявляет — const float CurrentMinValue = ElementController->GetMinValue();
81   Вызывает ElementController->SetMinValue(CurrentMinValue)
```

<a id="sym-864004"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMaxValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 85 · function

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMaxValueChanged() const
```

AST · строки 85–97

```
87 Перебор — for (UDMXControlConsoleElementController* ElementController : GetValidElementControllersBeingEdited())
89   Если (!ElementController)
91     Переходит к следующей итерации — continue;
94   Объявляет — const float CurrentMaxValue = ElementController->GetMaxValue();
95   Вызывает ElementController->SetMaxValue(CurrentMaxValue)
```

<a id="sym-864005"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersLockStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 99 · function

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersLockStateChanged() const
```

AST · строки 99–111

```
101 Перебор — for (UDMXControlConsoleElementController* ElementController : GetValidElementControllersBeingEdited())
103   Если (!ElementController)
105     Переходит к следующей итерации — continue;
108   Объявляет — const bool bIsLocked = ElementController->IsLocked();
109   Вызывает ElementController->SetLocked(bIsLocked)
```

<a id="sym-864006"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 113 · function

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited() const
```

AST · строки 113–128

```
115 Объявляет — const TArray<TWeakObjectPtr<UObject>>& EditedObjects = PropertyUtilities->GetSelectedObjects();
116 Объявляет — TArray<UDMXControlConsoleElementController*> Result;
117 Вызывает Algo::TransformIf(EditedObjects, Result, [](TWeakObjectPtr<UObject> Object) { return IsValid(Cast<UDMXControlConsoleElementController>(Object.Get())); }, [](TWeakObjectPtr<UObject> Object) { return Cast<UDMXControlConsoleElementController>(Object.Get()); })
127 Возвращает Result
```

<a id="sym-864007"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited::__anon029d3f710102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 119 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited::__anon029d3f710102(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает IsValid(Cast<UDMXControlConsoleElementController>(Object.Get()))
```

<a id="sym-864008"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited::__anon029d3f710202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.cpp, строка 123 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited::__anon029d3f710202(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — []
124 Возвращает Cast<UDMXControlConsoleElementController>(Object.Get())
```

<a id="sym-864009"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::FDMXControlConsoleElementControllerDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 21 · prototype

```
UE::DMX::Private::FDMXControlConsoleElementControllerDetails::FDMXControlConsoleElementControllerDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0864.md#sym-863999)

Комментарий исходника

```
Constructor
```

<a id="sym-864010"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleElementControllerDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0864.md#sym-864000)

Комментарий исходника

```
Makes an instance of this Details Customization
```

<a id="sym-864011"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 27 · prototype

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864001)

Комментарий исходника

```
~ Begin of IDetailCustomization interface
```

<a id="sym-864012"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 32 · prototype

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864002)

Комментарий исходника

```
Called when the Value property of the selected element controllers is changed
```

<a id="sym-864013"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMinValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 35 · prototype

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMinValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864003)

Комментарий исходника

```
Called when the Min Value property of the selected element controllers is changed
```

<a id="sym-864014"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMaxValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 38 · prototype

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersMaxValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864004)

Комментарий исходника

```
Called when the Max Value property of the selected element controllers is changed
```

<a id="sym-864015"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersLockStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 41 · prototype

```
void UE::DMX::Private::FDMXControlConsoleElementControllerDetails::OnSelectedElementControllersLockStateChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864005)

Комментарий исходника

```
Called when the Lock state of the selected element controllers is changed
```

<a id="sym-864016"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleElementControllerDetails.h, строка 44 · prototype

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleElementControllerDetails::GetValidElementControllersBeingEdited() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864006)

Комментарий исходника

```
Returns the element controllers being edited in these details. Only returns currently valid objects.
```

<a id="sym-864017"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::FDMXControlConsoleFaderDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 24 · function

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::FDMXControlConsoleFaderDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 24–26

```
25 Инициализирует — : WeakEditorModel(InWeakEditorModel)
26 Пустое тело функции.
```

<a id="sym-864018"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 28 · function

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 28–31

```
30 Возвращает MakeShared<FDMXControlConsoleFaderDetails>(InWeakEditorModel)
```

<a id="sym-864019"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 33 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 33–86

```
35 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
38 Объявляет — const TSharedRef<IPropertyHandle> ValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetValuePropertyName());
39 Вызывает ValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersValueChanged))
42 Объявляет — const TSharedRef<IPropertyHandle> MinValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetMinValuePropertyName(), UDMXControlConsoleFaderBase::StaticClass());
43 Вызывает MinValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersMinValueChanged))
46 Объявляет — const TSharedRef<IPropertyHandle> MaxValueHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetMaxValuePropertyName(), UDMXControlConsoleFaderBase::StaticClass());
47 Вызывает MaxValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersMaxValueChanged))
50 Объявляет — const TSharedRef<IPropertyHandle> UniverseIDHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetUniverseIDPropertyName(), UDMXControlConsoleFaderBase::StaticClass());
51 Вызывает UniverseIDHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersUniverseIDChanged))
54 Объявляет — const TSharedRef<IPropertyHandle> StartingAddressHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetStartingAddressPropertyName(), UDMXControlConsoleFaderBase::StaticClass());
55 Вызывает StartingAddressHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged))
58 Объявляет — const TSharedRef<IPropertyHandle> DataTypeHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderBase::GetDataTypePropertyName(), UDMXControlConsoleFaderBase::StaticClass());
59 Вызывает DataTypeHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged))
60 Если (!HasOnlyRawFadersSelected())
62   Вызывает InDetailLayout.HideProperty(DataTypeHandle)
65 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailLayout.EditCategory("DMX Fader");
66 Объявляет — TArray<TSharedRef<IPropertyHandle>> Properties;
67 Вызывает CategoryBuilder.GetDefaultProperties(Properties)
68 Перебор — for (const TSharedRef<IPropertyHandle>& Handle : Properties)
70   Если (Handle->GetProperty()->GetFName() == UDMXControlConsoleFaderBase::GetMaxValuePropertyName())
73     Вызывает MaxValueHandle->MarkResetToDefaultCustomized()
75     Объявляет — const TAttribute<bool> MaxValueResetToDefaultVisibilityAttribute(this, &FDMXControlConsoleFaderDetails::GetMaxValueResetToDefaultVisibility);
76     Объявляет — const FSimpleDelegate OnMaxValueResetToDefaultClickedDelegate = FSimpleDelegate::CreateSP(this, &FDMXControlConsoleFaderDetails::OnMaxValueResetToDefaultClicked);
78     Вызывает CategoryBuilder.AddProperty(MaxValueHandle) .OverrideResetToDefault(FResetToDefaultOverride::Create(MaxValueResetToDefaultVisibilityAttribute, OnMaxValueResetToDefaultClickedDelegate))
81   Иначе
83     Вызывает CategoryBuilder.AddProperty(Handle)
```

<a id="sym-864020"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 88 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected() const
```

AST · строки 88–104

```
90 Объявляет — TArray<UDMXControlConsoleFaderBase*> ValidSelectedFaders = GetValidFadersBeingEdited();
92 Вызывает ValidSelectedFaders.RemoveAll([](const UDMXControlConsoleFaderBase* SelectedFader) { return SelectedFader && !SelectedFader->IsMatchingFilter(); })
97 Объявляет — const bool bAreAllRawFaders = Algo::AllOf(ValidSelectedFaders, [](const UDMXControlConsoleFaderBase* SelectedFader) { return IsValid(Cast<UDMXControlConsoleRawFader>(SelectedFader)); });
103 Возвращает bAreAllRawFaders
```

<a id="sym-864021"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected::__anon79d73a450102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 93 · function

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected::__anon79d73a450102(const UDMXControlConsoleFaderBase* SelectedFader)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает SelectedFader && !SelectedFader->IsMatchingFilter()
```

<a id="sym-864022"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected::__anon79d73a450202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 99 · function

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected::__anon79d73a450202(const UDMXControlConsoleFaderBase* SelectedFader)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — []
100 Возвращает IsValid(Cast<UDMXControlConsoleRawFader>(SelectedFader))
```

<a id="sym-864023"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 106 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersValueChanged() const
```

AST · строки 106–132

```
108 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
110   Если (!Fader)
112     Переходит к следующей итерации — continue;
115   Объявляет — const uint32 CurrentValue = Fader->GetValue();
116   Вызывает Fader->SetValue(CurrentValue)
118   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
119   Если (!ElementController)
121     Переходит к следующей итерации — continue;
124   Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
125   Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
126   Объявляет — const float NormalizedValue = CurrentValue / ValueRange;
128   Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetValuePropertyName()))
129   Вызывает ElementController->SetValue(NormalizedValue)
130   Вызывает ElementController->PostEditChange()
```

<a id="sym-864024"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMinValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 134 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMinValueChanged() const
```

AST · строки 134–160

```
136 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
138   Если (!Fader)
140     Переходит к следующей итерации — continue;
143   Объявляет — const uint32 CurrentMinValue = Fader->GetMinValue();
144   Вызывает Fader->SetMinValue(CurrentMinValue)
146   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
147   Если (!ElementController)
149     Переходит к следующей итерации — continue;
152   Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
153   Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
154   Объявляет — const float NormalizedMinValue = CurrentMinValue / ValueRange;
156   Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetMinValuePropertyName()))
157   Вызывает ElementController->SetMinValue(NormalizedMinValue)
158   Вызывает ElementController->PostEditChange()
```

<a id="sym-864025"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMaxValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 162 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMaxValueChanged() const
```

AST · строки 162–188

```
164 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
166   Если (!Fader)
168     Переходит к следующей итерации — continue;
171   Объявляет — const uint32 CurrentMaxValue = Fader->GetMaxValue();
172   Вызывает Fader->SetMaxValue(CurrentMaxValue)
174   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
175   Если (!ElementController)
177     Переходит к следующей итерации — continue;
180   Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
181   Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
182   Объявляет — const float NormalizedMaxValue = CurrentMaxValue / ValueRange;
184   Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetMaxValuePropertyName()))
185   Вызывает ElementController->SetMaxValue(NormalizedMaxValue)
186   Вызывает ElementController->PostEditChange()
```

<a id="sym-864026"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueResetToDefaultVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 190 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueResetToDefaultVisibility() const
```

AST · строки 190–204

```
192 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
194   Если (!Fader)
196     Переходит к следующей итерации — continue;
199   Объявляет — const uint32 MaxValue = GetMaxValueForSignalFormat(Fader->GetDataType());
200   Возвращает Fader->GetMaxValue() != MaxValue
203 Возвращает false
```

<a id="sym-864027"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnMaxValueResetToDefaultClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 206 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnMaxValueResetToDefaultClicked()
```

AST · строки 206–235

```
208 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
210   Если (!Fader)
212     Переходит к следующей итерации — continue;
215   Вызывает Fader->PreEditChange(UDMXControlConsoleFaderBase::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderBase::GetMaxValuePropertyName()))
217   Объявляет — const uint32 MaxValue = GetMaxValueForSignalFormat(Fader->GetDataType());
218   Вызывает Fader->SetMaxValue(MaxValue)
220   Вызывает Fader->PostEditChange()
222   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
223   Если (!ElementController)
225     Переходит к следующей итерации — continue;
228   Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetMaxValuePropertyName()))
230   Объявляет — constexpr float NormalizedMaxValue = 1.f;
231   Вызывает ElementController->SetMaxValue(NormalizedMaxValue)
233   Вызывает ElementController->PostEditChange()
```

<a id="sym-864028"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersUniverseIDChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 237 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersUniverseIDChanged() const
```

AST · строки 237–250

```
239 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
241   Объявляет — UDMXControlConsoleRawFader* RawFader = Cast<UDMXControlConsoleRawFader>(Fader);
242   Если (!RawFader)
244     Переходит к следующей итерации — continue;
247   Объявляет — const int32 CurrentUniverseID = RawFader->GetUniverseID();
248   Вызывает RawFader->SetUniverseID(CurrentUniverseID)
```

<a id="sym-864029"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 252 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged() const
```

AST · строки 252–289

```
254 Перебор — for (UDMXControlConsoleFaderBase* Fader : GetValidFadersBeingEdited())
256   Объявляет — UDMXControlConsoleRawFader* RawFader = Cast<UDMXControlConsoleRawFader>(Fader);
257   Если (!RawFader)
259     Переходит к следующей итерации — continue;
262   Вызывает RawFader->PreEditChange(nullptr)
263   Объявляет — const EDMXFixtureSignalFormat CurrentDataType = RawFader->GetDataType();
264   Вызывает RawFader->SetDataType(CurrentDataType)
265   Объявляет — const uint32 CurrentMaxValue = RawFader->GetMaxValue();
266   Вызывает RawFader->SetMaxValue(CurrentMaxValue)
267   Объявляет — const uint32 CurrentValue = RawFader->GetValue();
268   Вызывает RawFader->SetValue(CurrentValue)
269   Вызывает RawFader->PostEditChange()
271   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(RawFader->GetElementController());
272   Если (!ElementController)
274     Переходит к следующей итерации — continue;
277   Объявляет — const uint8 NumChannels = static_cast<uint8>(CurrentDataType) + 1;
278   Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
279   Объявляет — const float NormalizedMaxValue = CurrentMaxValue / ValueRange;
280   Объявляет — const float NormalizedValue = CurrentValue / ValueRange;
282   Вызывает ElementController->PreEditChange(nullptr)
283   Вызывает ElementController->SetMaxValue(NormalizedMaxValue)
284   Вызывает ElementController->SetValue(NormalizedValue)
285   Вызывает ElementController->PostEditChange()
288 Вызывает PropertyUtilities->RequestRefresh()
```

<a id="sym-864030"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueForSignalFormat

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 291 · function

```
uint32 UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueForSignalFormat(EDMXFixtureSignalFormat SignalFormat) const
```

AST · строки 291–308

```
293 Выбор ветви — switch (SignalFormat)
295   Ветка EDMXFixtureSignalFormat::E8Bit
296     Возвращает 0xFF
297   Ветка EDMXFixtureSignalFormat::E16Bit
298     Возвращает 0xFFFF
299   Ветка EDMXFixtureSignalFormat::E24Bit
300     Возвращает 0xFFFFFF
301   Ветка EDMXFixtureSignalFormat::E32Bit
302     Возвращает 0xFFFFFFFF
303   Ветка default
304     Вызывает checkf(0, TEXT("Unhandled signal format in %s"), ANSI_TO_TCHAR(__FUNCTION__))
307 Возвращает 0
```

<a id="sym-864031"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 310 · function

```
TArray<UDMXControlConsoleFaderBase * > UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited() const
```

AST · строки 310–326

```
312 Объявляет — const TArray<TWeakObjectPtr<UObject>> EditedObjects = PropertyUtilities->GetSelectedObjects();
313 Объявляет — TArray<UDMXControlConsoleFaderBase*> Result;
314 Вызывает Algo::TransformIf(EditedObjects, Result, [](TWeakObjectPtr<UObject> Object) { return IsValid(Cast<UDMXControlConsoleFaderBase>(Object.Get())); }, [](TWeakObjectPtr<UObject> Object) { return Cast<UDMXControlConsoleFaderBase>(Object.Get()); } )
325 Возвращает Result
```

<a id="sym-864032"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited::__anon79d73a450302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 316 · function

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited::__anon79d73a450302(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Возвращает IsValid(Cast<UDMXControlConsoleFaderBase>(Object.Get()))
```

<a id="sym-864033"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited::__anon79d73a450402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.cpp, строка 320 · function

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited::__anon79d73a450402(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — []
321 Возвращает Cast<UDMXControlConsoleFaderBase>(Object.Get())
```

<a id="sym-864034"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::FDMXControlConsoleFaderDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 22 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderDetails::FDMXControlConsoleFaderDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864017)

Комментарий исходника

```
Constructor
```

<a id="sym-864035"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864018)

Комментарий исходника

```
Makes an instance of this Details Customization
```

<a id="sym-864036"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 28 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864019)

Комментарий исходника

```
~ Begin of IDetailCustomization interface
```

<a id="sym-864037"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 33 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderDetails::HasOnlyRawFadersSelected() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864020)

Комментарий исходника

```
True if all selected Faders are Raw Faders
```

<a id="sym-864038"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 36 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864023)

Комментарий исходника

```
Called when selected faders Value property value is changed
```

<a id="sym-864039"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMinValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 39 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMinValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864024)

Комментарий исходника

```
Called when selected faders Min Value property value is changed
```

<a id="sym-864040"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMaxValueChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 42 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersMaxValueChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864025)

Комментарий исходника

```
Called when selected faders Max Value property value is changed
```

<a id="sym-864041"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueResetToDefaultVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 45 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueResetToDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864026)

Комментарий исходника

```
Returns the visibility of the MaxValue property's reset to default button
```

<a id="sym-864042"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnMaxValueResetToDefaultClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 48 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnMaxValueResetToDefaultClicked()
```

[Разбор связанной реализации](symbols-0865.md#sym-864027)

Комментарий исходника

```
Called when the MaxValue property's reset to default button was clicked
```

<a id="sym-864043"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersUniverseIDChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 51 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersUniverseIDChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864028)

Комментарий исходника

```
Called when selected faders UniverseID property value is changed
```

<a id="sym-864044"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 54 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderDetails::OnSelectedFadersDataTypeChanged() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864029)

Комментарий исходника

```
Called when selected faders DataType property value is changed
```

<a id="sym-864045"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueForSignalFormat

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 57 · prototype

```
uint32 UE::DMX::Private::FDMXControlConsoleFaderDetails::GetMaxValueForSignalFormat(EDMXFixtureSignalFormat SignalFormat) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864030)

Комментарий исходника

```
Returns the max value for specified signal format
```

<a id="sym-864046"></a>

## UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderDetails.h, строка 60 · prototype

```
TArray<UDMXControlConsoleFaderBase * > UE::DMX::Private::FDMXControlConsoleFaderDetails::GetValidFadersBeingEdited() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864031)

Комментарий исходника

```
Returns the faders being edited in these details. Only returns currently valid objects.
```

<a id="sym-864047"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::FDMXControlConsoleFaderGroupControllerDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 32 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::FDMXControlConsoleFaderGroupControllerDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 32–34

```
33 Инициализирует — : WeakEditorModel(InWeakEditorModel)
34 Пустое тело функции.
```

<a id="sym-864048"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 36 · function

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 36–39

```
38 Возвращает MakeShared<FDMXControlConsoleFaderGroupControllerDetails>(InWeakEditorModel)
```

<a id="sym-864049"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 41 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 41–90

```
43 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
45 Вызывает InDetailLayout.HideCategory("DMX Controller")
47 Объявляет — const TSharedRef<IPropertyHandle> UserNameHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderGroupController::GetUserNamePropertyName());
48 Вызывает InDetailLayout.HideProperty(UserNameHandle)
49 Объявляет — const TSharedRef<IPropertyHandle> EditorColorHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderGroupController::GetEditorColorPropertyName());
50 Вызывает InDetailLayout.HideProperty(EditorColorHandle)
52 Объявляет — IDetailCategoryBuilder& FaderGroupControllerCategory = InDetailLayout.EditCategory("DMX Fader Group Controller", FText::GetEmpty());
53 Вызывает FaderGroupControllerCategory.AddProperty(UserNameHandle)
54 Вызывает FaderGroupControllerCategory.AddProperty(EditorColorHandle) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXControlConsoleFaderGroupControllerDetails::GetEditorColorVisibility))
58 Операция — FaderGroupControllerCategory.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FaderGroupLoxkCheckBox", "Is Locked")) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked) .OnCheckStateChanged(this, &FDMXControlConsoleFaderGroupControllerDetails::OnLockToggleChanged) ]
73 Операция — FaderGroupControllerCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FDMXControlConsoleFaderGroupControllerDetails::GetClearButtonVisibility)) .WholeRowContent() [ SNew(SBox) .Padding(5.f) [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked(this, &FDMXControlConsoleFaderGroupControllerDetails::OnClearButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ClearButtonTitle", "Clear")) ] ] ]
```

<a id="sym-864050"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 92 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched() const
```

AST · строки 92–102

```
94 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> SelectedFaderGroupControllers = GetValidFaderGroupControllersBeingEdited();
95 Объявляет — const bool bAreAllFaderGroupControllersUnpatched = Algo::AllOf(SelectedFaderGroupControllers, [](const UDMXControlConsoleFaderGroupController* FaderGroupController) { return FaderGroupController && !FaderGroupController->HasFixturePatch(); });
101 Возвращает bAreAllFaderGroupControllersUnpatched
```

<a id="sym-864051"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched::__anon5fbf6f760102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 97 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched::__anon5fbf6f760102(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — []
98 Возвращает FaderGroupController && !FaderGroupController->HasFixturePatch()
```

<a id="sym-864052"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 104 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable() const
```

AST · строки 104–117

```
106 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> SelectedFaderGroupControllers = GetValidFaderGroupControllersBeingEdited();
107 Объявляет — const bool bAreControllersUnpatchedOrMultiple = Algo::AllOf(SelectedFaderGroupControllers, [](const UDMXControlConsoleFaderGroupController* FaderGroupController) { return FaderGroupController && (!FaderGroupController->HasFixturePatch() || FaderGroupController->GetFaderGroups().Num() > 1); });
116 Возвращает bAreControllersUnpatchedOrMultiple
```

<a id="sym-864053"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable::__anon5fbf6f760202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 109 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable::__anon5fbf6f760202(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — []
110 Возвращает FaderGroupController && (!FaderGroupController->HasFixturePatch() || FaderGroupController->GetFaderGroups().Num() > 1)
```

<a id="sym-864054"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 119 · function

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked() const
```

AST · строки 119–140

```
121 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> SelectedFaderGroupControllers = GetValidFaderGroupControllersBeingEdited();
122 Объявляет — const bool bAreAllFaderGroupControllersUnlocked = Algo::AllOf(SelectedFaderGroupControllers, [](const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController) { return SelectedFaderGroupController && !SelectedFaderGroupController->IsLocked(); });
128 Если (bAreAllFaderGroupControllersUnlocked)
130   Возвращает ECheckBoxState::Unchecked
133 Объявляет — const bool bIsAnyFaderGroupControllerUnlocked = Algo::AnyOf(SelectedFaderGroupControllers, [](const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController) { return SelectedFaderGroupController && !SelectedFaderGroupController->IsLocked(); });
139 Возвращает bIsAnyFaderGroupControllerUnlocked ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
```

<a id="sym-864055"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked::__anon5fbf6f760302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 124 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked::__anon5fbf6f760302(const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает SelectedFaderGroupController && !SelectedFaderGroupController->IsLocked()
```

<a id="sym-864056"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked::__anon5fbf6f760402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 135 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked::__anon5fbf6f760402(const UDMXControlConsoleFaderGroupController* SelectedFaderGroupController)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает SelectedFaderGroupController && !SelectedFaderGroupController->IsLocked()
```

<a id="sym-864057"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 142 · function

```
FReply UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnClearButtonClicked()
```

AST · строки 142–230

```
144 Если (!WeakEditorModel.IsValid())
146   Возвращает FReply::Handled()
149 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakEditorModel->GetControlConsoleLayouts();
150 Если (!ControlConsoleLayouts)
152   Возвращает FReply::Handled()
155 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
156 Если (!ActiveLayout || ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
158   Возвращает FReply::Handled()
161 Объявляет — const FScopedTransaction FaderGroupControllerFixturePatchClearTransaction(LOCTEXT("FaderGroupControllerFixturePatchClearTransaction", "Clear Fixture Patch"));
163 Объявляет — TArray<UObject*> FaderGroupControllersToSelect;
164 Объявляет — TArray<UObject*> FaderGroupControllersToUnselect;
165 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> SelectedFaderGroupControllers = GetValidFaderGroupControllersBeingEdited();
167 Объявляет — const float NumSteps = SelectedFaderGroupControllers.Num();
168 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnClearControllerSlowTask", "Updating Control Console..."));
169 Вызывает Task.MakeDialogDelayed(.5f)
171 Перебор — for (UDMXControlConsoleFaderGroupController* SelectedFaderGroupController : SelectedFaderGroupControllers)
173   Вызывает Task.EnterProgressFrame()
175   Если (!SelectedFaderGroupController || !SelectedFaderGroupController->HasFixturePatch())
177     Переходит к следующей итерации — continue;
180   Объявляет — UDMXControlConsoleData* ControlConsoleData = WeakEditorModel->GetControlConsoleData();
181   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = SelectedFaderGroupController->GetFaderGroups();
182   Если (!ControlConsoleData || FaderGroups.IsEmpty())
184     Переходит к следующей итерации — continue;
188   Объявляет — UDMXControlConsoleFaderGroupRow& OwnerRow = FaderGroups[0]->GetOwnerFaderGroupRowChecked();
189   Вызывает OwnerRow.PreEditChange(nullptr)
190   Объявляет — UDMXControlConsoleFaderGroup* NewFaderGroup = OwnerRow.AddFaderGroup(FaderGroups[0]->GetIndex());
191   Вызывает OwnerRow.PostEditChange()
192   Если (!NewFaderGroup)
194     Переходит к следующей итерации — continue;
197   Объявляет — const int32 RowIndex = ActiveLayout->GetFaderGroupControllerRowIndex(SelectedFaderGroupController);
198   Объявляет — const int32 ColumnIndex = ActiveLayout->GetFaderGroupControllerColumnIndex(SelectedFaderGroupController);
201   Вызывает ActiveLayout->PreEditChange(nullptr)
202   Вызывает ActiveLayout->RemoveFromActiveFaderGroupControllers(SelectedFaderGroupController)
203   Объявляет — UDMXControlConsoleFaderGroupController* NewController = ActiveLayout->AddToLayout(NewFaderGroup, NewFaderGroup->GetFaderGroupName(), RowIndex, ColumnIndex);
204   Если (NewController)
206     Вызывает NewController->Modify()
207     Вызывает NewController->SetIsActive(true)
208     Вызывает NewController->SetIsExpanded(SelectedFaderGroupController->IsExpanded())
210     Вызывает ActiveLayout->AddToActiveFaderGroupControllers(NewController)
212   Вызывает ActiveLayout->PostEditChange()
214   Вызывает SelectedFaderGroupController->Modify()
215   Вызывает SelectedFaderGroupController->SetIsActive(false)
216   Вызывает SelectedFaderGroupController->Destroy()
218   Вызывает FaderGroupControllersToSelect.Add(NewController)
219   Вызывает FaderGroupControllersToUnselect.Add(SelectedFaderGroupController)
222 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = WeakEditorModel->GetSelectionHandler();
223 Объявляет — constexpr bool bNotifySelectionChange = false;
224 Вызывает SelectionHandler->AddToSelection(FaderGroupControllersToSelect, bNotifySelectionChange)
225 Вызывает SelectionHandler->RemoveFromSelection(FaderGroupControllersToUnselect)
227 Вызывает WeakEditorModel->RequestUpdateEditorModel()
229 Возвращает FReply::Handled()
```

<a id="sym-864058"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnLockToggleChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 232 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnLockToggleChanged(ECheckBoxState CheckState)
```

AST · строки 232–243

```
234 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> SelectedFaderGroupControllers = GetValidFaderGroupControllersBeingEdited();
235 Перебор — for (UDMXControlConsoleFaderGroupController* SelectedFaderGroupController : SelectedFaderGroupControllers)
237   Если (SelectedFaderGroupController && SelectedFaderGroupController->IsMatchingFilter())
239     Объявляет — const bool bIsLocked = CheckState == ECheckBoxState::Checked;
240     Вызывает SelectedFaderGroupController->SetLocked(bIsLocked)
```

<a id="sym-864059"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetEditorColorVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 245 · function

```
EVisibility UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetEditorColorVisibility() const
```

AST · строки 245–248

```
247 Возвращает IsFaderGroupControllersColorEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-864060"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetClearButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 250 · function

```
EVisibility UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetClearButtonVisibility() const
```

AST · строки 250–260

```
252 Объявляет — bool bIsVisible = !AreAllFaderGroupControllersUnpatched();
253 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakEditorModel.IsValid() ? WeakEditorModel->GetControlConsoleLayouts() : nullptr;
254 Если (ControlConsoleLayouts)
256   Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
257   Обновляет bIsVisible операцией &= с ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked()
259 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-864061"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 262 · function

```
TArray<UDMXControlConsoleFaderGroupController * > UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited() const
```

AST · строки 262–277

```
264 Объявляет — const TArray<TWeakObjectPtr<UObject>>& EditedObjects = PropertyUtilities->GetSelectedObjects();
265 Объявляет — TArray<UDMXControlConsoleFaderGroupController*> Result;
266 Вызывает Algo::TransformIf(EditedObjects, Result, [](TWeakObjectPtr<UObject> Object) { return IsValid(Cast<UDMXControlConsoleFaderGroupController>(Object.Get())); }, [](TWeakObjectPtr<UObject> Object) { return Cast<UDMXControlConsoleFaderGroupController>(Object.Get()); })
276 Возвращает Result
```

<a id="sym-864062"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited::__anon5fbf6f760502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 268 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited::__anon5fbf6f760502(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — []
269 Возвращает IsValid(Cast<UDMXControlConsoleFaderGroupController>(Object.Get()))
```

<a id="sym-864063"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited::__anon5fbf6f760602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.cpp, строка 272 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited::__anon5fbf6f760602(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — []
273 Возвращает Cast<UDMXControlConsoleFaderGroupController>(Object.Get())
```

<a id="sym-864064"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::FDMXControlConsoleFaderGroupControllerDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 24 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::FDMXControlConsoleFaderGroupControllerDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864047)

Комментарий исходника

```
Constructor
```

<a id="sym-864065"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864048)

Комментарий исходника

```
Makes an instance of this Details Customization
```

<a id="sym-864066"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 30 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864049)

Комментарий исходника

```
~ Begin of IDetailCustomization interface
```

<a id="sym-864067"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 35 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::AreAllFaderGroupControllersUnpatched() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864050)

Комментарий исходника

```
True if all the selected controllers have only unpatched fader groups
```

<a id="sym-864068"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 38 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsFaderGroupControllersColorEditable() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864052)

Комментарий исходника

```
True if the editor color of the selected controllers can be edited
```

<a id="sym-864069"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnLockToggleChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 41 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnLockToggleChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-0865.md#sym-864058)

Комментарий исходника

```
Called to toggle the lock state of the selected fader group controllers
```

<a id="sym-864070"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 44 · prototype

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::IsLockChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864054)

Комментарий исходника

```
Gets the current lock state of the selected fader group controllers
```

<a id="sym-864071"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 47 · prototype

```
FReply UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-0865.md#sym-864057)

Комментарий исходника

```
Called when Clear button is clicked
```

<a id="sym-864072"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetEditorColorVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 50 · prototype

```
EVisibility UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetEditorColorVisibility() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864059)

Комментарий исходника

```
Gets the visibility of the Editor Color Property
```

<a id="sym-864073"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetClearButtonVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 53 · prototype

```
EVisibility UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetClearButtonVisibility() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864060)

Комментарий исходника

```
Gets the visibility of the Clear button
```

<a id="sym-864074"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupControllerDetails.h, строка 56 · prototype

```
TArray<UDMXControlConsoleFaderGroupController * > UE::DMX::Private::FDMXControlConsoleFaderGroupControllerDetails::GetValidFaderGroupControllersBeingEdited() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864061)

Комментарий исходника

```
Returns the fader gorup controllers being edited in these details. Only returns currently valid objects.
```

<a id="sym-864075"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::FDMXControlConsoleFaderGroupDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 22 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::FDMXControlConsoleFaderGroupDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 22–24

```
23 Инициализирует — : WeakEditorModel(InWeakEditorModel)
24 Пустое тело функции.
```

<a id="sym-864076"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 26 · function

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 26–29

```
28 Возвращает MakeShared<FDMXControlConsoleFaderGroupDetails>(InWeakEditorModel)
```

<a id="sym-864077"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 31 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 31–57

```
33 Записывает в PropertyUtilities значение InDetailLayout.GetPropertyUtilities()
35 Объявляет — IDetailCategoryBuilder& FaderGroupCategory = InDetailLayout.EditCategory("DMX Fader Group", FText::GetEmpty());
37 Объявляет — const TSharedRef<IPropertyHandle> FaderGroupNameHandle = InDetailLayout.GetProperty(UDMXControlConsoleFaderGroup::GetFaderGroupNamePropertyName());
38 Вызывает InDetailLayout.HideProperty(FaderGroupNameHandle)
40 Вызывает FaderGroupCategory.AddProperty(FaderGroupNameHandle)
43 Операция — FaderGroupCategory.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("FixturePatch", "Fixture Patch")) ] .ValueContent() [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .IsReadOnly(true) .Text(this, &FDMXControlConsoleFaderGroupDetails::GetFixturePatchText) ]
```

<a id="sym-864078"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 59 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched() const
```

AST · строки 59–68

```
61 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> SelectedFaderGroups = GetValidFaderGroupsBeingEdited();
62 Объявляет — const bool bIsAnyFaderGroupPatched = Algo::AnyOf(SelectedFaderGroups, [](const UDMXControlConsoleFaderGroup* SelectedFaderGroup) { return SelectedFaderGroup && SelectedFaderGroup->HasFixturePatch(); });
67 Возвращает bIsAnyFaderGroupPatched
```

<a id="sym-864079"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched::__anoncbf53b920102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 63 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched::__anoncbf53b920102(const UDMXControlConsoleFaderGroup* SelectedFaderGroup)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает SelectedFaderGroup && SelectedFaderGroup->HasFixturePatch()
```

<a id="sym-864080"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetFixturePatchText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 70 · function

```
FText UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetFixturePatchText() const
```

AST · строки 70–101

```
72 Если (!WeakEditorModel.IsValid())
74   Возвращает FText::GetEmpty()
77 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> SelectedFaderGroups = GetValidFaderGroupsBeingEdited();
79 Если (SelectedFaderGroups.IsEmpty())
81   Возвращает FText::GetEmpty()
83 Иначе
83   Если (SelectedFaderGroups.Num() > 1 && IsAnyFaderGroupPatched())
85     Возвращает FText::FromString(TEXT("Multiple Values"))
88 Объявляет — const UDMXControlConsoleFaderGroup* SelectedFaderGroup = SelectedFaderGroups[0];
89 Если (!SelectedFaderGroup)
91   Возвращает FText::GetEmpty()
94 Если (!SelectedFaderGroup->HasFixturePatch())
96   Возвращает LOCTEXT("FaderGroupFixturePatchNoneName", "None")
99 Объявляет — UDMXEntityFixturePatch* FixturePatch = SelectedFaderGroup->GetFixturePatch();
100 Возвращает FText::FromString(FixturePatch->GetDisplayName())
```

<a id="sym-864081"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 103 · function

```
TArray<UDMXControlConsoleFaderGroup * > UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited() const
```

AST · строки 103–119

```
105 Объявляет — const TArray<TWeakObjectPtr<UObject>> EditedObjects = PropertyUtilities->GetSelectedObjects();
106 Объявляет — TArray<UDMXControlConsoleFaderGroup*> Result;
107 Вызывает Algo::TransformIf(EditedObjects, Result, [](TWeakObjectPtr<UObject> Object) { return IsValid(Cast<UDMXControlConsoleFaderGroup>(Object.Get())); }, [](TWeakObjectPtr<UObject> Object) { return Cast<UDMXControlConsoleFaderGroup>(Object.Get()); } )
118 Возвращает Result
```

<a id="sym-864082"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited::__anoncbf53b920202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 109 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited::__anoncbf53b920202(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Возвращает IsValid(Cast<UDMXControlConsoleFaderGroup>(Object.Get()))
```

<a id="sym-864083"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited::__anoncbf53b920302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.cpp, строка 113 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited::__anoncbf53b920302(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает Cast<UDMXControlConsoleFaderGroup>(Object.Get())
```

<a id="sym-864084"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::FDMXControlConsoleFaderGroupDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 21 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::FDMXControlConsoleFaderGroupDetails(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864075)

Комментарий исходника

```
Constructor
```

<a id="sym-864085"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::MakeInstance(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864076)

Комментарий исходника

```
Makes an instance of this Details Customization
```

<a id="sym-864086"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 27 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864077)

Комментарий исходника

```
~ Begin of IDetailCustomization interface
```

<a id="sym-864087"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 32 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::IsAnyFaderGroupPatched() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864078)

Комментарий исходника

```
True if at least one selected fader group has any fixture patch bound
```

<a id="sym-864088"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetFixturePatchText

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 35 · prototype

```
FText UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetFixturePatchText() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864080)

Комментарий исходника

```
Gets the name of the current selected fader group's Fixture Patch
```

<a id="sym-864089"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Customizations/DMXControlConsoleFaderGroupDetails.h, строка 38 · prototype

```
TArray<UDMXControlConsoleFaderGroup * > UE::DMX::Private::FDMXControlConsoleFaderGroupDetails::GetValidFaderGroupsBeingEdited() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864081)

Комментарий исходника

```
Returns the fader groups being edited in these details. Only returns currently valid objects.
```

<a id="sym-864090"></a>

## UDMXControlConsoleEditorData::AddUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 11 · function

```
void UDMXControlConsoleEditorData::AddUserFilter(const FString & FilterLabel,const FString & FilterString,const FLinearColor FilterColor,bool bIsEnabled)
```

AST · строки 11–22

```
13 Объявляет — FDMXControlConsoleEditorUserFilter NewUserFilter;
14 Записывает в NewUserFilter.FilterLabel значение FilterLabel
15 Записывает в NewUserFilter.FilterString значение FilterString
16 Записывает в NewUserFilter.FilterColor значение FilterColor
17 Записывает в NewUserFilter.bIsEnabled значение bIsEnabled
19 Вызывает FiltersCollection.UserFilters.Add(NewUserFilter)
21 Вызывает OnUserFiltersChanged.Broadcast()
```

<a id="sym-864091"></a>

## UDMXControlConsoleEditorData::RemoveUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 24 · function

```
void UDMXControlConsoleEditorData::RemoveUserFilter(const FString & FilterLabel)
```

AST · строки 24–33

```
26 Вызывает FiltersCollection.UserFilters.RemoveAll( [FilterLabel](const FDMXControlConsoleEditorUserFilter& UserFilter) { return UserFilter.FilterLabel == FilterLabel; })
32 Вызывает OnUserFiltersChanged.Broadcast()
```

<a id="sym-864092"></a>

## UDMXControlConsoleEditorData::RemoveUserFilter::__anonc54c6d230102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 28 · function

```
UDMXControlConsoleEditorData::RemoveUserFilter::__anonc54c6d230102(const FDMXControlConsoleEditorUserFilter& UserFilter)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [FilterLabel]
29 Возвращает UserFilter.FilterLabel == FilterLabel
```

<a id="sym-864093"></a>

## UDMXControlConsoleEditorData::FindUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 35 · function

```
FDMXControlConsoleEditorUserFilter * UDMXControlConsoleEditorData::FindUserFilter(const FString & FilterLabel)
```

Возвращает результат Algo::FindBy с аргументами FiltersCollection.UserFilters, FilterLabel, &FDMXControlConsoleEditorUserFilter::FilterLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Algo::FindBy(FiltersCollection.UserFilters, FilterLabel, &FDMXControlConsoleEditorUserFilter::FilterLabel)
```

<a id="sym-864094"></a>

## UDMXControlConsoleEditorData::UpdateFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 40 · function

```
void UDMXControlConsoleEditorData::UpdateFilters(UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 40–99

```
42 Если (!ControlConsoleData)
44   Завершает вызов без значения
48 Вызывает FiltersCollection.AttributeNameFilterStrings.Reset()
49 Вызывает FiltersCollection.UniverseIDFilterStrings.Reset()
50 Вызывает FiltersCollection.FixtureIDFilterStrings.Reset()
52 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = ControlConsoleData->GetAllFaderGroups();
53 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : AllFaderGroups)
55   Если (!FaderGroup)
57     Переходит к следующей итерации — continue;
60   Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
61   Если (!FixturePatch)
63     Переходит к следующей итерации — continue;
67   Объявляет — const int32 UniverseID = FixturePatch->GetUniverseID();
68   Объявляет — const FString UniverseIDAsString = TEXT("Uni ") + FString::FromInt(UniverseID);
69   Вызывает FiltersCollection.UniverseIDFilterStrings.AddUnique(UniverseIDAsString)
72   Объявляет — const int32 FixtureID = FixturePatch->GetFixtureID();
74   Объявляет — const FString FIDAsString = FString::FromInt(FixtureID);
75   Вызывает FiltersCollection.FixtureIDFilterStrings.AddUnique(FIDAsString)
79   Объявляет — const TMap<FDMXAttributeName, FDMXFixtureFunction> AttributeNameToFixtureFuncionMap = FixturePatch->GetAttributeFunctionsMap();
80   Перебор — for (const TTuple<FDMXAttributeName, FDMXFixtureFunction>& AttributeNameToFixtureFuncion : AttributeNameToFixtureFuncionMap)
82     Объявляет — const FName& AttributeName = AttributeNameToFixtureFuncion.Key.Name;
83     Объявляет — const FString AttributeNameAsString = AttributeName.ToString();
84     Вызывает FiltersCollection.AttributeNameFilterStrings.AddUnique(AttributeNameAsString)
87   Объявляет — FDMXFixtureMatrix FixtureMatrix;
88   Если (FixturePatch->GetMatrixProperties(FixtureMatrix))
90     Объявляет — const TArray<FDMXFixtureCellAttribute>& CellAttriubutes = FixtureMatrix.CellAttributes;
91     Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : CellAttriubutes)
93       Объявляет — const FName& AttributeName = CellAttribute.Attribute.Name;
94       Объявляет — const FString AttributeNameAsString = AttributeName.ToString();
95       Вызывает FiltersCollection.AttributeNameFilterStrings.AddUnique(AttributeNameAsString)
```

<a id="sym-864095"></a>

## UDMXControlConsoleEditorData::GetUserFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 101 · function

```
const TArray<FDMXControlConsoleEditorUserFilter> & UDMXControlConsoleEditorData::GetUserFilters() const
```

Границы Ctags · строки 101–104

```
103 Возвращает FiltersCollection.UserFilters
```

<a id="sym-864096"></a>

## UDMXControlConsoleEditorData::GetAttributeNameFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 106 · function

```
const TArray<FString> & UDMXControlConsoleEditorData::GetAttributeNameFilters() const
```

Границы Ctags · строки 106–109

```
108 Возвращает FiltersCollection.AttributeNameFilterStrings
```

<a id="sym-864097"></a>

## UDMXControlConsoleEditorData::GetUniverseIDFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 111 · function

```
const TArray<FString> & UDMXControlConsoleEditorData::GetUniverseIDFilters() const
```

Границы Ctags · строки 111–114

```
113 Возвращает FiltersCollection.UniverseIDFilterStrings
```

<a id="sym-864098"></a>

## UDMXControlConsoleEditorData::GetFixtureIDFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 116 · function

```
const TArray<FString> & UDMXControlConsoleEditorData::GetFixtureIDFilters() const
```

Границы Ctags · строки 116–119

```
118 Возвращает FiltersCollection.FixtureIDFilterStrings
```

<a id="sym-864099"></a>

## UDMXControlConsoleEditorData::SetFaderGroupsViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 121 · function

```
void UDMXControlConsoleEditorData::SetFaderGroupsViewMode(EDMXControlConsoleEditorViewMode ViewMode)
```

AST · строки 121–125

```
123 Записывает в FaderGroupsViewMode значение ViewMode
124 Вызывает OnFaderGroupsViewModeChanged.Broadcast()
```

<a id="sym-864100"></a>

## UDMXControlConsoleEditorData::SetFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 127 · function

```
void UDMXControlConsoleEditorData::SetFadersViewMode(EDMXControlConsoleEditorViewMode ViewMode)
```

AST · строки 127–131

```
129 Записывает в FadersViewMode значение ViewMode
130 Вызывает OnFadersViewModeChanged.Broadcast()
```

<a id="sym-864101"></a>

## UDMXControlConsoleEditorData::ToggleAutoGroupActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 133 · function

```
void UDMXControlConsoleEditorData::ToggleAutoGroupActivePatches()
```

AST · строки 133–138

```
135 Записывает в bAutoGroupActivePatches значение !bAutoGroupActivePatches
137 Вызывает OnAutoGroupStateChanged.Broadcast()
```

<a id="sym-864102"></a>

## UDMXControlConsoleEditorData::ToggleAutoSelectActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 140 · function

```
void UDMXControlConsoleEditorData::ToggleAutoSelectActivePatches()
```

AST · строки 140–143

```
142 Записывает в bAutoSelectActivePatches значение !bAutoSelectActivePatches
```

<a id="sym-864103"></a>

## UDMXControlConsoleEditorData::ToggleAutoSelectFilteredElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.cpp, строка 145 · function

```
void UDMXControlConsoleEditorData::ToggleAutoSelectFilteredElements()
```

AST · строки 145–148

```
147 Записывает в bAutoSelectFilteredElements значение !bAutoSelectFilteredElements
```

<a id="sym-864104"></a>

## UDMXControlConsoleEditorData::AddUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 94 · prototype

```
void UDMXControlConsoleEditorData::AddUserFilter(const FString & FilterLabel,const FString & FilterString,const FLinearColor FilterColor,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0865.md#sym-864090)

Комментарий исходника

```
Adds a new User Filter with the given parameters
```

<a id="sym-864105"></a>

## UDMXControlConsoleEditorData::RemoveUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 97 · prototype

```
void UDMXControlConsoleEditorData::RemoveUserFilter(const FString & FilterLabel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864091)

Комментарий исходника

```
Removes all the User Filters with the given filter name
```

<a id="sym-864106"></a>

## UDMXControlConsoleEditorData::FindUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 100 · prototype

```
FDMXControlConsoleEditorUserFilter * UDMXControlConsoleEditorData::FindUserFilter(const FString & FilterLabel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864093)

Комментарий исходника

```
Finds the User Filter which matches the given filter label, or nullptr if none exists
```

<a id="sym-864107"></a>

## UDMXControlConsoleEditorData::UpdateFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 103 · prototype

```
void UDMXControlConsoleEditorData::UpdateFilters(UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864094)

Комментарий исходника

```
Updates the filters collection based on the given Control Console Data
```

<a id="sym-864108"></a>

## UDMXControlConsoleEditorData::GetUserFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 106 · prototype

```
const TArray<FDMXControlConsoleEditorUserFilter> & UDMXControlConsoleEditorData::GetUserFilters() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864095)

Комментарий исходника

```
Gets the array of the User created filter strings.
```

<a id="sym-864109"></a>

## UDMXControlConsoleEditorData::GetAttributeNameFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 109 · prototype

```
const TArray<FString> & UDMXControlConsoleEditorData::GetAttributeNameFilters() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864096)

Комментарий исходника

```
Gets the array of Attribute Name filter strings besed on the current Control Console Data
```

<a id="sym-864110"></a>

## UDMXControlConsoleEditorData::GetUniverseIDFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 112 · prototype

```
const TArray<FString> & UDMXControlConsoleEditorData::GetUniverseIDFilters() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864097)

Комментарий исходника

```
Gets the array of Universe ID filter strings besed on the current Control Console Data
```

<a id="sym-864111"></a>

## UDMXControlConsoleEditorData::GetFixtureIDFilters

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 115 · prototype

```
const TArray<FString> & UDMXControlConsoleEditorData::GetFixtureIDFilters() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864098)

Комментарий исходника

```
Gets the array of Fixture ID filter strings besed on the current Control Console Data
```

<a id="sym-864112"></a>

## UDMXControlConsoleEditorData::GetControlMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 118 · function

```
EDMXControlConsoleEditorControlMode UDMXControlConsoleEditorData::GetControlMode() const
```

AST · строки 118–118

```
118 Возвращает ControlMode
```

<a id="sym-864113"></a>

## UDMXControlConsoleEditorData::SetControlMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 121 · function

```
void UDMXControlConsoleEditorData::SetControlMode(EDMXControlConsoleEditorControlMode NewControlMode)
```

Выполняет присваивание ControlMode из NewControlMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в ControlMode значение NewControlMode
```

<a id="sym-864114"></a>

## UDMXControlConsoleEditorData::GetFaderGroupsViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 124 · function

```
EDMXControlConsoleEditorViewMode UDMXControlConsoleEditorData::GetFaderGroupsViewMode() const
```

AST · строки 124–124

```
124 Возвращает FaderGroupsViewMode
```

<a id="sym-864115"></a>

## UDMXControlConsoleEditorData::SetFaderGroupsViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 127 · prototype

```
void UDMXControlConsoleEditorData::SetFaderGroupsViewMode(EDMXControlConsoleEditorViewMode ViewMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864099)

Комментарий исходника

```
Sets the current View Mode for Fader Groups
```

<a id="sym-864116"></a>

## UDMXControlConsoleEditorData::GetFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 130 · function

```
EDMXControlConsoleEditorViewMode UDMXControlConsoleEditorData::GetFadersViewMode() const
```

AST · строки 130–130

```
130 Возвращает FadersViewMode
```

<a id="sym-864117"></a>

## UDMXControlConsoleEditorData::SetFadersViewMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 133 · prototype

```
void UDMXControlConsoleEditorData::SetFadersViewMode(EDMXControlConsoleEditorViewMode ViewMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864100)

Комментарий исходника

```
Sets the current View Mode for Faders
```

<a id="sym-864118"></a>

## UDMXControlConsoleEditorData::GetValueType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 136 · function

```
EDMXControlConsoleEditorValueType UDMXControlConsoleEditorData::GetValueType() const
```

AST · строки 136–136

```
136 Возвращает ValueType
```

<a id="sym-864119"></a>

## UDMXControlConsoleEditorData::SetValueType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 139 · function

```
void UDMXControlConsoleEditorData::SetValueType(EDMXControlConsoleEditorValueType NewValueType)
```

Выполняет присваивание ValueType из NewValueType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в ValueType значение NewValueType
```

<a id="sym-864120"></a>

## UDMXControlConsoleEditorData::GetAutoGroupActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 142 · function

```
bool UDMXControlConsoleEditorData::GetAutoGroupActivePatches() const
```

AST · строки 142–142

```
142 Возвращает bAutoGroupActivePatches
```

<a id="sym-864121"></a>

## UDMXControlConsoleEditorData::GetAutoSelectActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 145 · function

```
bool UDMXControlConsoleEditorData::GetAutoSelectActivePatches() const
```

AST · строки 145–145

```
145 Возвращает bAutoSelectActivePatches
```

<a id="sym-864122"></a>

## UDMXControlConsoleEditorData::GetAutoSelectFilteredElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 148 · function

```
bool UDMXControlConsoleEditorData::GetAutoSelectFilteredElements() const
```

AST · строки 148–148

```
148 Возвращает bAutoSelectFilteredElements
```

<a id="sym-864123"></a>

## UDMXControlConsoleEditorData::ToggleAutoGroupActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 151 · prototype

```
void UDMXControlConsoleEditorData::ToggleAutoGroupActivePatches()
```

[Разбор связанной реализации](symbols-0865.md#sym-864101)

Комментарий исходника

```
Toggles the auto-grouping state for the activated Fader Groups
```

<a id="sym-864124"></a>

## UDMXControlConsoleEditorData::ToggleAutoSelectActivePatches

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 154 · prototype

```
void UDMXControlConsoleEditorData::ToggleAutoSelectActivePatches()
```

[Разбор связанной реализации](symbols-0865.md#sym-864102)

Комментарий исходника

```
Toggles the auto-selection state for the activated Fader Groups
```

<a id="sym-864125"></a>

## UDMXControlConsoleEditorData::ToggleAutoSelectFilteredElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 157 · prototype

```
void UDMXControlConsoleEditorData::ToggleAutoSelectFilteredElements()
```

[Разбор связанной реализации](symbols-0865.md#sym-864103)

Комментарий исходника

```
Toggles the auto-selection state for the filtered Elements
```

<a id="sym-864126"></a>

## UDMXControlConsoleEditorData::GetOnUserFiltersChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 160 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorData::GetOnUserFiltersChanged()
```

Границы Ctags · строки 160–160

```
160 Возвращает OnUserFiltersChanged
```

<a id="sym-864127"></a>

## UDMXControlConsoleEditorData::GetOnFaderGroupsViewModeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 163 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorData::GetOnFaderGroupsViewModeChanged()
```

Границы Ctags · строки 163–163

```
163 Возвращает OnFaderGroupsViewModeChanged
```

<a id="sym-864128"></a>

## UDMXControlConsoleEditorData::GetOnFadersViewModeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 166 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorData::GetOnFadersViewModeChanged()
```

Границы Ctags · строки 166–166

```
166 Возвращает OnFadersViewModeChanged
```

<a id="sym-864129"></a>

## UDMXControlConsoleEditorData::GetOnAutoGroupStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorData.h, строка 169 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorData::GetOnAutoGroupStateChanged()
```

Границы Ctags · строки 169–169

```
169 Возвращает OnAutoGroupStateChanged
```

<a id="sym-864130"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::TryUpgradePathFromLegacy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.cpp, строка 24 · function

```
bool FDMXControlConsoleEditorFromLegacyUpgradeHandler::TryUpgradePathFromLegacy()
```

AST с фрагментами · строки 24–74

```
26 Объявляет — const UDMXEditorSettings* DMXEditorSettings = GetDefault<UDMXEditorSettings>();
27 Если (!DMXEditorSettings)
29   Возвращает false
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FDMXOutputConsoleFaderDescriptor>& FaderDescriptorArray = DMXEditorSettings->OutputConsoleFaders_DEPRECATED;
34 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (FaderDescriptorArray.IsEmpty())
37 Возвращает false
40 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXControlConsoleData* ControlConsoleData = CreateControlConsoleDataFromFaderDescriptorArray(FaderDescriptorArray);
42 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!ControlConsoleData)
45 Возвращает false
48 Объявляет — const FString AssetPath = TEXT("/Game");
49 Объявляет — const FString AssetName = TEXT("DefaultControlConsole");
51 Объявляет — FString UniquePackageName;
52 Объявляет — FString UniqueAssetName;
53 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
54 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(AssetPath / AssetName, TEXT(""), UniquePackageName, UniqueAssetName)
56 Объявляет — const UDMXControlConsoleFactory* ControlConsoleFactory = NewObject<UDMXControlConsoleFactory>();
57 Записывает в UpgradePathControlConsole значение ControlConsoleFactory->CreateConsoleAssetFromData(AssetPath, UniqueAssetName, ControlConsoleData)
58 Если (!UpgradePathControlConsole.IsValid())
60   Возвращает false
63 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = NewObject<UDMXControlConsoleEditorLayouts>(UpgradePathControlConsole.Get(), NAME_None, RF_Transactional);
64 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* UserLayout = ControlConsoleLayouts->AddUserLayout(TEXT(""));
65 Если (UserLayout)
67   Вызывает UserLayout->GenerateLayoutByControlConsoleData(ControlConsoleData)
70 Записывает в UpgradePathControlConsole->ControlConsoleEditorLayouts значение ControlConsoleLayouts
71 Вызывает UpgradePathControlConsole->GetOnControlConsoleSaved().AddStatic(&FDMXControlConsoleEditorFromLegacyUpgradeHandler::OnUpgradePathControlConsoleSaved)
73 Возвращает true
```

<a id="sym-864131"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateControlConsoleDataFromFaderDescriptorArray

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.cpp, строка 77 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXControlConsoleData * FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateControlConsoleDataFromFaderDescriptorArray(const TArray<FDMXOutputConsoleFaderDescriptor> & FaderDescriptorArray)
```

AST · строки 77–100

```
79 Объявляет — UDMXControlConsoleData* ControlConsoleData = NewObject<UDMXControlConsoleData>(GetTransientPackage(), NAME_None, RF_Transactional);
81 Объявляет — UDMXControlConsoleFaderGroupRow* FaderGroupRow = ControlConsoleData->AddFaderGroupRow(0);
82 Если (!FaderGroupRow)
84   Возвращает nullptr
87 Объявляет — TArray<UDMXControlConsoleFaderGroup*> FaderGroups = FaderGroupRow->GetFaderGroups();
88 Объявляет — UDMXControlConsoleFaderGroup* FirstFaderGroup = FaderGroups.IsEmpty() ? FaderGroupRow->AddFaderGroup(0) : FaderGroups[0];
89 Если (!FirstFaderGroup)
91   Возвращает nullptr
94 Перебор — for (const FDMXOutputConsoleFaderDescriptor& FaderDescriptor : FaderDescriptorArray)
96   Вызывает CreateRawFaderFromFaderDescriptor(FirstFaderGroup, FaderDescriptor)
99 Возвращает ControlConsoleData
```

<a id="sym-864132"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateRawFaderFromFaderDescriptor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.cpp, строка 104 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXControlConsoleRawFader * FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateRawFaderFromFaderDescriptor(UDMXControlConsoleFaderGroup * FaderGroup,const FDMXOutputConsoleFaderDescriptor & FaderDescriptor)
```

AST · строки 104–122

```
106 Если (!FaderGroup)
108   Возвращает nullptr
111 Объявляет — UDMXControlConsoleRawFader* Fader = FaderGroup->AddRawFader();
112 Если (!Fader)
114   Возвращает nullptr
117 Вызывает Fader->SetFaderName(FaderDescriptor.FaderName)
118 Вызывает Fader->SetUniverseID(FaderDescriptor.UniversID)
119 Вызывает Fader->SetAddressRange(FaderDescriptor.StartingAddress)
120 Вызывает Fader->SetValue(FaderDescriptor.Value)
121 Возвращает Fader
```

<a id="sym-864133"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::OnUpgradePathControlConsoleSaved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.cpp, строка 125 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDMXControlConsoleEditorFromLegacyUpgradeHandler::OnUpgradePathControlConsoleSaved(const UDMXControlConsole * ControlConsole)
```

AST с фрагментами · строки 125–146

```
127 Если (!UpgradePathControlConsole.IsValid())
129   Завершает вызов без значения
132 Если (UpgradePathControlConsole == ControlConsole)
134   Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
135   Если (!DMXEditorSettings)
137     Завершает вызов без значения
140   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DMXEditorSettings->OutputConsoleFaders_DEPRECATED.Empty();
142   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DMXEditorSettings->SaveConfig();
```

<a id="sym-864134"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::TryUpgradePathFromLegacy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.h, строка 19 · prototype

```
bool FDMXControlConsoleEditorFromLegacyUpgradeHandler::TryUpgradePathFromLegacy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864130)

Комментарий исходника

```
Tries to upgrade configuration settings from previous DMXControlConsole versions. Returns true if the upgrade path was taken.
```

<a id="sym-864135"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateControlConsoleDataFromFaderDescriptorArray

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.h, строка 23 · prototype

```
UDMXControlConsoleData * FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateControlConsoleDataFromFaderDescriptorArray(const TArray<FDMXOutputConsoleFaderDescriptor> & FaderDescriptorArray)
```

[Разбор связанной реализации](symbols-0865.md#sym-864131)

Комментарий исходника

```
Creates Fader Groups based on FaderDescriptor array. Used only for compatibility with DMXControlConsole previous versions
```

<a id="sym-864136"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateRawFaderFromFaderDescriptor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.h, строка 26 · prototype

```
UDMXControlConsoleRawFader * FDMXControlConsoleEditorFromLegacyUpgradeHandler::CreateRawFaderFromFaderDescriptor(UDMXControlConsoleFaderGroup * FaderGroup,const FDMXOutputConsoleFaderDescriptor & FaderDescriptor)
```

[Разбор связанной реализации](symbols-0865.md#sym-864132)

Комментарий исходника

```
Creates a raw fader for the given Fader Group based on a FaderDescriptor. Used only for compatibility with DMXControlConsole previous versions
```

<a id="sym-864137"></a>

## FDMXControlConsoleEditorFromLegacyUpgradeHandler::OnUpgradePathControlConsoleSaved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorFromLegacyUpgradeHandler.h, строка 29 · prototype

```
void FDMXControlConsoleEditorFromLegacyUpgradeHandler::OnUpgradePathControlConsoleSaved(const UDMXControlConsole * ControlConsole)
```

[Разбор связанной реализации](symbols-0865.md#sym-864133)

Комментарий исходника

```
Called when UpgradePathControlConsole asset is saved
```

<a id="sym-864138"></a>

## FDMXControlConsoleEditorModule::FDMXControlConsoleEditorModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 31 · function

```
FDMXControlConsoleEditorModule::FDMXControlConsoleEditorModule()
```

AST · строки 31–33

```
32 Инициализирует — : ControlConsoleCategory(LOCTEXT("ControlConsoleAssetTypeCategory", "DMX"))
33 Пустое тело функции.
```

<a id="sym-864139"></a>

## FDMXControlConsoleEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 35 · function

```
void FDMXControlConsoleEditorModule::StartupModule()
```

AST · строки 35–50

```
37 Вызывает FDMXControlConsoleEditorCommands::Register()
38 Вызывает RegisterLevelEditorCommands()
41 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
42 Записывает в DMXEditorAssetCategory значение AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
44 Объявляет — FAssetCategoryPath VPCategory = FAssetCategoryPath(LOCTEXT("VirtualProductionCategory", "Virtual Production"));
45 Записывает в ControlConsoleCategory значение FAssetCategoryPath(VPCategory, LOCTEXT("DMXCategorySection", "DMX"), ECategoryMenuType::Section)
47 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDMXControlConsoleEditorModule::OnPostEnginInit)
49 Вызывает RegisterCompactEditorTabSpawner()
```

<a id="sym-864140"></a>

## FDMXControlConsoleEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 52 · function

```
void FDMXControlConsoleEditorModule::ShutdownModule()
```

AST · строки 52–58

```
54 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
57 Вызывает CompactEditorTab.Reset()
```

<a id="sym-864141"></a>

## FDMXControlConsoleEditorModule::OpenControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 60 · function

```
void FDMXControlConsoleEditorModule::OpenControlConsole()
```

AST · строки 60–100

```
62 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
63 Если (!DMXEditorSettings)
65   Завершает вызов без значения
68 Объявляет — const FString& LastOpenedConsolePath = DMXEditorSettings->LastOpenedControlConsolePath;
70 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
71 Объявляет — const FAssetData& ControlConsoleAsset = AssetRegistryModule.Get().GetAssetByObjectPath(LastOpenedConsolePath);
72 Если (ControlConsoleAsset.IsValid())
75   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ControlConsoleAsset.GetAsset())
77 Иначе
80   Объявляет — const FString AssetPath = TEXT("/Game");
81   Объявляет — const FString AssetName = TEXT("NewDMXControlConsole");
83   Объявляет — FString UniquePackageName;
84   Объявляет — FString UniqueAssetName;
85   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
86   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(AssetPath / AssetName, TEXT(""), UniquePackageName, UniqueAssetName)
88   Объявляет — const UDMXControlConsoleFactory* ControlConsoleFactory = NewObject<UDMXControlConsoleFactory>();
89   Объявляет — UObject* DMXControlConsoleObject = ControlConsoleFactory->CreateConsoleAssetFromData(AssetPath, UniqueAssetName, nullptr);
90   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DMXControlConsoleObject)
93 Объявляет — const FDMXControlConsoleEditorModule& ThisModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
94 Объявляет — const bool bFloatingWindow = ThisModule.CompactEditorTab.IsValid() && ThisModule.CompactEditorTab->GetParentWindow().IsValid();
95 Если (bFloatingWindow)
98   Вызывает ThisModule.CompactEditorTab->RequestCloseTab()
```

<a id="sym-864142"></a>

## FDMXControlConsoleEditorModule::RegisterLevelEditorCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 102 · function

```
void FDMXControlConsoleEditorModule::RegisterLevelEditorCommands()
```

AST · строки 102–112

```
104 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
105 Объявляет — const TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
107 Вызывает CommandList->MapAction ( FDMXControlConsoleEditorCommands::Get().OpenControlConsole, FExecuteAction::CreateStatic(&FDMXControlConsoleEditorModule::OpenControlConsole) )
```

<a id="sym-864143"></a>

## FDMXControlConsoleEditorModule::RegisterDMXMenuExtender

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 114 · function

```
void FDMXControlConsoleEditorModule::RegisterDMXMenuExtender()
```

AST · строки 114–123

```
116 Объявляет — FDMXEditorModule& DMXEditorModule = FModuleManager::GetModuleChecked<FDMXEditorModule>(TEXT("DMXEditor"));
117 Объявляет — const TSharedPtr<FExtender> LevelEditorToolbarDMXMenuExtender = DMXEditorModule.GetLevelEditorToolbarDMXMenuExtender();
119 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
120 Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
122 Вызывает LevelEditorToolbarDMXMenuExtender->AddMenuExtension("ConflictMonitor", EExtensionHook::Position::After, CommandList, FMenuExtensionDelegate::CreateStatic(&FDMXControlConsoleEditorModule::ExtendDMXMenu))
```

<a id="sym-864144"></a>

## FDMXControlConsoleEditorModule::ExtendDMXMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 125 · function

```
void FDMXControlConsoleEditorModule::ExtendDMXMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 125–133

```
127 Вызывает MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().OpenControlConsole, NAME_None, LOCTEXT("DMXControlConsoleMenuLabel", "Control Console"), LOCTEXT("DMXControlConsoleMenuTooltip", "Opens a control console asset that can send DMX locally or over the network"), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.TabIcon") )
```

<a id="sym-864145"></a>

## FDMXControlConsoleEditorModule::RegisterCompactEditorTabSpawner

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 135 · function

```
void FDMXControlConsoleEditorModule::RegisterCompactEditorTabSpawner()
```

AST · строки 135–142

```
137 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( CompactEditorTabId, FOnSpawnTab::CreateStatic(&FDMXControlConsoleEditorModule::OnSpawnCompactEditorTab)) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.TabIcon"))
```

<a id="sym-864146"></a>

## FDMXControlConsoleEditorModule::OnSpawnCompactEditorTab

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 144 · function

```
TSharedRef<SDockTab> FDMXControlConsoleEditorModule::OnSpawnCompactEditorTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 144–158

```
146 Объявляет — using namespace UE::DMX::Private;
148 Объявляет — FDMXControlConsoleEditorModule& ThisModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
149 Записывает в ThisModule.CompactEditorTab значение SNew(SDockTab) .Label(LOCTEXT("CompactEditorTabTitle", "Compact DMX Control Console")) .TabRole(ETabRole::NomadTab) .OnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic(&FDMXControlConsoleEditorModule::OnCompactEditorTabClosed)) [ SNew(SDMXControlConsoleCompactEditorView) ]
157 Возвращает ThisModule.CompactEditorTab.ToSharedRef()
```

<a id="sym-864147"></a>

## FDMXControlConsoleEditorModule::OnCompactEditorTabClosed

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 160 · function

```
void FDMXControlConsoleEditorModule::OnCompactEditorTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 160–167

```
162 Объявляет — UDMXControlConsoleCompactEditorModel* CompactEditorModel = GetMutableDefault<UDMXControlConsoleCompactEditorModel>();
163 Вызывает CompactEditorModel->StopPlayingDMX()
165 Объявляет — FDMXControlConsoleEditorModule& ThisModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
166 Вызывает ThisModule.CompactEditorTab.Reset()
```

<a id="sym-864148"></a>

## FDMXControlConsoleEditorModule::OnPostEnginInit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.cpp, строка 169 · function

```
void FDMXControlConsoleEditorModule::OnPostEnginInit()
```

AST · строки 169–175

```
171 Вызывает RegisterDMXMenuExtender()
174 Вызывает FDMXControlConsoleEditorFromLegacyUpgradeHandler::TryUpgradePathFromLegacy()
```

<a id="sym-864149"></a>

## FDMXControlConsoleEditorModule::FDMXControlConsoleEditorModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 21 · prototype

```
FDMXControlConsoleEditorModule::FDMXControlConsoleEditorModule()
```

[Разбор связанной реализации](symbols-0865.md#sym-864138)

Комментарий исходника

```
Constructor
```

<a id="sym-864150"></a>

## FDMXControlConsoleEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 24 · prototype

```
void FDMXControlConsoleEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0865.md#sym-864139)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-864151"></a>

## FDMXControlConsoleEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 25 · prototype

```
void FDMXControlConsoleEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0865.md#sym-864140)

<a id="sym-864152"></a>

## FDMXControlConsoleEditorModule::GetControlConsoleCategory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 29 · function

```
FAssetCategoryPath FDMXControlConsoleEditorModule::GetControlConsoleCategory() const
```

AST · строки 29–29

```
29 Возвращает ControlConsoleCategory
```

<a id="sym-864153"></a>

## FDMXControlConsoleEditorModule::GetDMXEditorAssetCategory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 33 · function

```
EAssetTypeCategories::Type FDMXControlConsoleEditorModule::GetDMXEditorAssetCategory()
```

AST · строки 33–33

```
33 Возвращает DMXEditorAssetCategory
```

<a id="sym-864154"></a>

## FDMXControlConsoleEditorModule::OpenControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 36 · prototype

```
void FDMXControlConsoleEditorModule::OpenControlConsole()
```

[Разбор связанной реализации](symbols-0865.md#sym-864141)

Комментарий исходника

```
Opens the ControlConsole
```

<a id="sym-864155"></a>

## FDMXControlConsoleEditorModule::GetCompactEditorTab

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 39 · function

```
TSharedPtr<SDockTab> FDMXControlConsoleEditorModule::GetCompactEditorTab() const
```

AST · строки 39–39

```
39 Возвращает CompactEditorTab
```

<a id="sym-864156"></a>

## FDMXControlConsoleEditorModule::RegisterLevelEditorCommands

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 49 · prototype

```
void FDMXControlConsoleEditorModule::RegisterLevelEditorCommands()
```

[Разбор связанной реализации](symbols-0865.md#sym-864142)

Комментарий исходника

```
Registers Control Console commands in the Level Editor
```

<a id="sym-864157"></a>

## FDMXControlConsoleEditorModule::RegisterDMXMenuExtender

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 52 · prototype

```
void FDMXControlConsoleEditorModule::RegisterDMXMenuExtender()
```

[Разбор связанной реализации](symbols-0865.md#sym-864143)

Комментарий исходника

```
Registers an extender for the Level Editor Toolbar DMX Menu
```

<a id="sym-864158"></a>

## FDMXControlConsoleEditorModule::ExtendDMXMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 55 · prototype

```
void FDMXControlConsoleEditorModule::ExtendDMXMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0865.md#sym-864144)

Комментарий исходника

```
Extends the Level Editor Toolbar DMX Menu
```

<a id="sym-864159"></a>

## FDMXControlConsoleEditorModule::RegisterCompactEditorTabSpawner

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 58 · prototype

```
void FDMXControlConsoleEditorModule::RegisterCompactEditorTabSpawner()
```

[Разбор связанной реализации](symbols-0865.md#sym-864145)

Комментарий исходника

```
Registers a tab spawner for the compact editor
```

<a id="sym-864160"></a>

## FDMXControlConsoleEditorModule::OnSpawnCompactEditorTab

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 61 · prototype

```
TSharedRef<SDockTab> FDMXControlConsoleEditorModule::OnSpawnCompactEditorTab(const FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0865.md#sym-864146)

Комментарий исходника

```
Called when the compact editor tab is spawned
```

<a id="sym-864161"></a>

## FDMXControlConsoleEditorModule::OnCompactEditorTabClosed

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 64 · prototype

```
void FDMXControlConsoleEditorModule::OnCompactEditorTabClosed(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0865.md#sym-864147)

Комментарий исходника

```
Called when the compact editor tab was closed
```

<a id="sym-864162"></a>

## FDMXControlConsoleEditorModule::OnPostEnginInit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorModule.h, строка 67 · prototype

```
void FDMXControlConsoleEditorModule::OnPostEnginInit()
```

[Разбор связанной реализации](symbols-0865.md#sym-864148)

Комментарий исходника

```
Called at the end of UEngine::Init, right before loading PostEngineInit modules for both normal execution and commandlets
```

<a id="sym-864163"></a>

## FDMXControlConsoleEditorSelection::FDMXControlConsoleEditorSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 20 · function

```
FDMXControlConsoleEditorSelection::FDMXControlConsoleEditorSelection(UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 20–22

```
21 Инициализирует — : EditorModel(InEditorModel)
22 Пустое тело функции.
```

<a id="sym-864164"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 24 · function

```
void FDMXControlConsoleEditorSelection::AddToSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange)
```

AST · строки 24–37

```
26 Если (FaderGroupController && FaderGroupController->IsActive())
28   Вызывает SelectedFaderGroupControllers.AddUnique(FaderGroupController)
30   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleFaderGroupController::StaticClass())
32   Если (bNotifySelectionChange)
34     Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864165"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 39 · function

```
void FDMXControlConsoleEditorSelection::AddToSelection(UDMXControlConsoleElementController * ElementController,bool bNotifySelectionChange)
```

AST · строки 39–55

```
41 Если (ElementController && ElementController->IsActive())
43   Вызывает SelectedElementControllers.AddUnique(ElementController)
45   Объявляет — UDMXControlConsoleFaderGroupController& FaderGroupController = ElementController->GetOwnerFaderGroupControllerChecked();
46   Вызывает SelectedFaderGroupControllers.AddUnique(&FaderGroupController)
48   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleElementController::StaticClass())
50   Если (bNotifySelectionChange)
52     Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864166"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 57 · function

```
void FDMXControlConsoleEditorSelection::AddToSelection(const TArray<UObject * > Objects,bool bNotifySelectionChange)
```

AST · строки 57–82

```
59 Если (Objects.IsEmpty())
61   Завершает вызов без значения
64 Перебор — for (UObject* Object : Objects)
66   Если (UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(Object))
68     Объявляет — constexpr bool bNotifyFaderGroupSelectionChange = false;
69     Вызывает AddToSelection(FaderGroupController, bNotifyFaderGroupSelectionChange)
71   Иначе
71     Если (UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Object))
73       Объявляет — constexpr bool bNotifyFaderSelectionChange = false;
74       Вызывает AddToSelection(ElementController, bNotifyFaderSelectionChange)
78 Если (bNotifySelectionChange)
80   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864167"></a>

## FDMXControlConsoleEditorSelection::AddAllElementControllersFromFaderGroupControllerToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 84 · function

```
void FDMXControlConsoleEditorSelection::AddAllElementControllersFromFaderGroupControllerToSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bOnlyMatchingFilter,bool bNotifySelectionChange)
```

AST · строки 84–113

```
86 Если (FaderGroupController && FaderGroupController->IsActive())
88   Объявляет — const TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController->GetAllElementControllers();
89   Перебор — for (UDMXControlConsoleElementController* ElementController : AllElementControllers)
91     Если (!ElementController || !ElementController->IsActive())
93       Переходит к следующей итерации — continue;
96     Если (bOnlyMatchingFilter && !ElementController->IsMatchingFilter())
98       Переходит к следующей итерации — continue;
101     Вызывает SelectedElementControllers.AddUnique(ElementController)
104   Вызывает SelectedFaderGroupControllers.AddUnique(FaderGroupController)
106   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleFaderGroupController::StaticClass())
108   Если (bNotifySelectionChange)
110     Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864168"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 115 · function

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange)
```

AST · строки 115–130

```
117 Если (FaderGroupController && SelectedFaderGroupControllers.Contains(FaderGroupController))
119   Объявляет — constexpr bool bNotifyFadersSelectionChange = false;
120   Вызывает ClearElementControllersSelection(FaderGroupController, bNotifyFadersSelectionChange)
121   Вызывает SelectedFaderGroupControllers.Remove(FaderGroupController)
123   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleFaderGroupController::StaticClass())
125   Если (bNotifySelectionChange)
127     Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864169"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 132 · function

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(UDMXControlConsoleElementController * ElementController,bool bNotifySelectionChange)
```

AST · строки 132–145

```
134 Если (ElementController && SelectedElementControllers.Contains(ElementController))
136   Вызывает SelectedElementControllers.Remove(ElementController)
138   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleElementController::StaticClass())
140   Если (bNotifySelectionChange)
142     Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864170"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 147 · function

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(const TArray<UObject * > Objects,bool bNotifySelectionChange)
```

AST · строки 147–172

```
149 Если (Objects.IsEmpty())
151   Завершает вызов без значения
154 Перебор — for (UObject* Object : Objects)
156   Если (UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(Object))
158     Объявляет — constexpr bool bNotifyFaderGroupSelectionChange = false;
159     Вызывает RemoveFromSelection(FaderGroupController, bNotifyFaderGroupSelectionChange)
161   Иначе
161     Если (UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Object))
163       Объявляет — constexpr bool bNotifyFaderSelectionChange = false;
164       Вызывает RemoveFromSelection(ElementController, bNotifyFaderSelectionChange)
168 Если (bNotifySelectionChange)
170   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864171"></a>

## FDMXControlConsoleEditorSelection::Multiselect

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 174 · function

```
void FDMXControlConsoleEditorSelection::Multiselect(UObject * ElementControllerOrFaderGroupControllerObject)
```

AST · строки 174–282

```
176 Объявляет — const UClass* MultiSelectClass = ElementControllerOrFaderGroupControllerObject->GetClass();
177 Если (!ensureMsgf(MultiSelectClass == UDMXControlConsoleFaderGroupController::StaticClass() || ElementControllerOrFaderGroupControllerObject->IsA(UDMXControlConsoleElementController::StaticClass()), TEXT("Invalid type when trying to multiselect")))
179   Завершает вызов без значения
182 Объявляет — constexpr bool bNotifySelectionChange = false;
183 Вызывает RemoveInvalidObjectsFromSelection(bNotifySelectionChange)
186 Если (!MultiSelectAnchor.IsValid() || (SelectedFaderGroupControllers.IsEmpty() && SelectedElementControllers.IsEmpty()))
189   Если (UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(ElementControllerOrFaderGroupControllerObject))
191     Объявляет — constexpr bool bNotifyFaderGroupSelectionChange = false;
192     Вызывает AddToSelection(FaderGroupController, bNotifyFaderGroupSelectionChange)
194   Иначе
194     Если (UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(ElementControllerOrFaderGroupControllerObject))
196       Объявляет — constexpr bool bFaderSelectionChange = false;
197       Вызывает AddToSelection(ElementController, bFaderSelectionChange)
199   Завершает вызов без значения
202 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
203 Если (!ControlConsoleLayouts)
205   Завершает вызов без значения
208 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
209 Если (!ActiveLayout)
211   Завершает вызов без значения
214 Объявляет — TArray<UObject*> ElementControllersAndFaderGroupControllers;
215 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
216 Перебор — for (UDMXControlConsoleFaderGroupController* AnyFaderGroupController : AllFaderGroupControllers)
218   Если (!AnyFaderGroupController)
220     Переходит к следующей итерации — continue;
223   Вызывает ElementControllersAndFaderGroupControllers.AddUnique(AnyFaderGroupController)
224   Перебор — for (UDMXControlConsoleElementController* AnyElementController : AnyFaderGroupController->GetAllElementControllers())
226     Вызывает ElementControllersAndFaderGroupControllers.AddUnique(AnyElementController)
230 Объявляет — const int32 IndexOfFaderGroupControllerAnchor = ElementControllersAndFaderGroupControllers.IndexOfByPredicate([this](const UObject* Object) { return MultiSelectAnchor == Object; });
234 Объявляет — const int32 IndexOfElementControllerAnchor = ElementControllersAndFaderGroupControllers.IndexOfByPredicate([this](const UObject* Object) { return MultiSelectAnchor == Object; });
239 Объявляет — const int32 IndexOfAnchor = FMath::Max(IndexOfFaderGroupControllerAnchor, IndexOfElementControllerAnchor);
240 Если (!ensureAlwaysMsgf(IndexOfAnchor != INDEX_NONE, TEXT("No previous selection when multi selecting, cannot multiselect.")))
242   Завершает вызов без значения
245 Объявляет — const int32 IndexOfSelection = ElementControllersAndFaderGroupControllers.IndexOfByKey(ElementControllerOrFaderGroupControllerObject);
247 Объявляет — const int32 StartIndex = FMath::Min(IndexOfAnchor, IndexOfSelection);
248 Объявляет — const int32 EndIndex = FMath::Max(IndexOfAnchor, IndexOfSelection);
250 Вызывает SelectedFaderGroupControllers.Reset()
251 Вызывает SelectedElementControllers.Reset()
252 Цикл — for (int32 IndexToSelect = StartIndex; IndexToSelect <= EndIndex; IndexToSelect++)
254   Если (!ensureMsgf(ElementControllersAndFaderGroupControllers.IsValidIndex(IndexToSelect), TEXT("Invalid index when multiselecting")))
256     Выходит из ближайшего цикла или switch — break;
259   Если (UDMXControlConsoleFaderGroupController* FaderGroupControllerToSelect = Cast<UDMXControlConsoleFaderGroupController>(ElementControllersAndFaderGroupControllers[IndexToSelect]))
261     Если (FaderGroupControllerToSelect && FaderGroupControllerToSelect->IsActive() && FaderGroupControllerToSelect->IsMatchingFilter())
263       Вызывает SelectedFaderGroupControllers.AddUnique(FaderGroupControllerToSelect)
266   Иначе
266     Если (UDMXControlConsoleElementController* ElementControllerToSelect = Cast<UDMXControlConsoleElementController>(ElementControllersAndFaderGroupControllers[IndexToSelect]))
268       Если (ElementControllerToSelect && ElementControllerToSelect->IsActive() && ElementControllerToSelect->IsMatchingFilter())
270         Вызывает SelectedElementControllers.AddUnique(ElementControllerToSelect)
274 Если (!SelectedElementControllers.IsEmpty())
277   Объявляет — UDMXControlConsoleElementController* FirstSelectedElementController = CastChecked<UDMXControlConsoleElementController>(SelectedElementControllers[0]);
278   Вызывает SelectedFaderGroupControllers.AddUnique(&FirstSelectedElementController->GetOwnerFaderGroupControllerChecked())
281 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864172"></a>

## FDMXControlConsoleEditorSelection::Multiselect::__anon9137e4af0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 231 · function

```
FDMXControlConsoleEditorSelection::Multiselect::__anon9137e4af0102(const UObject* Object)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [this]
232 Возвращает MultiSelectAnchor == Object
```

<a id="sym-864173"></a>

## FDMXControlConsoleEditorSelection::Multiselect::__anon9137e4af0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 235 · function

```
FDMXControlConsoleEditorSelection::Multiselect::__anon9137e4af0202(const UObject* Object)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this]
236 Возвращает MultiSelectAnchor == Object
```

<a id="sym-864174"></a>

## FDMXControlConsoleEditorSelection::ReplaceInSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 284 · function

```
void FDMXControlConsoleEditorSelection::ReplaceInSelection(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 284–326

```
286 Если (!FaderGroupController || !IsSelected(FaderGroupController))
288   Завершает вызов без значения
291 Вызывает RemoveFromSelection(FaderGroupController)
293 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
294 Если (!ControlConsoleLayouts)
296   Завершает вызов без значения
299 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
300 Если (!ActiveLayout)
302   Завершает вызов без значения
305 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllActiveFaderGroupControllers = ActiveLayout->GetAllActiveFaderGroupControllers();
306 Если (AllActiveFaderGroupControllers.Num() <= 1)
308   Завершает вызов без значения
311 Объявляет — const int32 Index = AllActiveFaderGroupControllers.IndexOfByKey(FaderGroupController);
313 Объявляет — int32 NewIndex = Index - 1;
314 Если (!AllActiveFaderGroupControllers.IsValidIndex(NewIndex))
316   Записывает в NewIndex значение Index + 1
319 Объявляет — UDMXControlConsoleFaderGroupController* NewSelectedFaderGroupController = AllActiveFaderGroupControllers.IsValidIndex(NewIndex) ? AllActiveFaderGroupControllers[NewIndex] : nullptr;
320 Если (!NewSelectedFaderGroupController)
322   Завершает вызов без значения
325 Вызывает AddToSelection(NewSelectedFaderGroupController)
```

<a id="sym-864175"></a>

## FDMXControlConsoleEditorSelection::ReplaceInSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 328 · function

```
void FDMXControlConsoleEditorSelection::ReplaceInSelection(UDMXControlConsoleElementController * ElementController)
```

AST · строки 328–353

```
330 Если (!ElementController || !IsSelected(ElementController))
332   Завершает вызов без значения
335 Вызывает RemoveFromSelection(ElementController)
337 Объявляет — const UDMXControlConsoleFaderGroupController& FaderGroupController = ElementController->GetOwnerFaderGroupControllerChecked();
338 Объявляет — const TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController.GetAllElementControllers();
339 Если (AllElementControllers.Num() <= 1)
341   Завершает вызов без значения
344 Объявляет — const int32 IndexToReplace = AllElementControllers.IndexOfByKey(ElementController);
345 Объявляет — int32 NewIndex = IndexToReplace - 1;
346 Если (!AllElementControllers.IsValidIndex(NewIndex))
348   Записывает в NewIndex значение IndexToReplace + 1
351 Объявляет — UDMXControlConsoleElementController* NewSelectedElementController = AllElementControllers.IsValidIndex(NewIndex) ? AllElementControllers[NewIndex] : nullptr;
352 Вызывает AddToSelection(NewSelectedElementController)
```

<a id="sym-864176"></a>

## FDMXControlConsoleEditorSelection::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 355 · function

```
bool FDMXControlConsoleEditorSelection::IsSelected(UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

Возвращает результат SelectedFaderGroupControllers.Contains с аргументами FaderGroupController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает SelectedFaderGroupControllers.Contains(FaderGroupController)
```

<a id="sym-864177"></a>

## FDMXControlConsoleEditorSelection::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 360 · function

```
bool FDMXControlConsoleEditorSelection::IsSelected(UDMXControlConsoleElementController * ElementController) const
```

Возвращает результат SelectedElementControllers.Contains с аргументами ElementController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает SelectedElementControllers.Contains(ElementController)
```

<a id="sym-864178"></a>

## FDMXControlConsoleEditorSelection::SelectAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 365 · function

```
void FDMXControlConsoleEditorSelection::SelectAll(bool bOnlyMatchingFilter)
```

AST · строки 365–392

```
367 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
368 Если (!ControlConsoleLayouts)
370   Завершает вызов без значения
373 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
374 Если (!ActiveLayout)
376   Завершает вызов без значения
379 Вызывает ClearSelection(false)
381 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
382 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
384   Если (FaderGroupController && FaderGroupController->IsActive())
386     Объявляет — constexpr bool bNotifyFaderSelectionChange = false;
387     Вызывает AddAllElementControllersFromFaderGroupControllerToSelection(FaderGroupController, bOnlyMatchingFilter, bNotifyFaderSelectionChange)
391 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864179"></a>

## FDMXControlConsoleEditorSelection::RemoveInvalidObjectsFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 394 · function

```
void FDMXControlConsoleEditorSelection::RemoveInvalidObjectsFromSelection(bool bNotifySelectionChange)
```

AST · строки 394–403

```
396 Вызывает SelectedFaderGroupControllers.Remove(nullptr)
397 Вызывает SelectedElementControllers.Remove(nullptr)
399 Если (bNotifySelectionChange)
401   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864180"></a>

## FDMXControlConsoleEditorSelection::ClearElementControllersSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 405 · function

```
void FDMXControlConsoleEditorSelection::ClearElementControllersSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange)
```

AST · строки 405–441

```
407 Если (!FaderGroupController || !SelectedFaderGroupControllers.Contains(FaderGroupController))
409   Завершает вызов без значения
412 Объявляет — TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController->GetAllElementControllers();
414 Объявляет — auto IsFaderGroupOwnerLambda = [AllElementControllers](const TWeakObjectPtr<UObject> SelectedObject) { const UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedObject); if (!SelectedElementController) { return true; } if (AllElementControllers.Contains(SelectedElementController)) { return true; } return false; };
430 Вызывает SelectedElementControllers.RemoveAll(IsFaderGroupOwnerLambda)
432 Если (!MultiSelectAnchor.IsValid() || MultiSelectAnchor->IsA(UDMXControlConsoleElementController::StaticClass()))
434   Вызывает UpdateMultiSelectAnchor(UDMXControlConsoleElementController::StaticClass())
437 Если (bNotifySelectionChange)
439   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864181"></a>

## FDMXControlConsoleEditorSelection::ClearElementControllersSelection::__anon9137e4af0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 415 · function

```
FDMXControlConsoleEditorSelection::ClearElementControllersSelection::__anon9137e4af0302(const TWeakObjectPtr<UObject> SelectedObject)
```

Лямбда AST · строки 415–428

```
414 Захват лямбды — [AllElementControllers]
416 Объявляет — const UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedObject);
417 Если (!SelectedElementController)
419   Возвращает true
422 Если (AllElementControllers.Contains(SelectedElementController))
424   Возвращает true
427 Возвращает false
```

<a id="sym-864182"></a>

## FDMXControlConsoleEditorSelection::ClearSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 443 · function

```
void FDMXControlConsoleEditorSelection::ClearSelection(bool bNotifySelectionChange)
```

AST · строки 443–452

```
445 Вызывает SelectedFaderGroupControllers.Reset()
446 Вызывает SelectedElementControllers.Reset()
448 Если (bNotifySelectionChange)
450   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-864183"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 454 · function

```
UDMXControlConsoleFaderGroupController * FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController(bool bReverse) const
```

AST · строки 454–497

```
456 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
457 Если (!ControlConsoleLayouts)
459   Возвращает nullptr
462 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
463 Если (!ActiveLayout)
465   Возвращает nullptr
468 Объявляет — auto SortSelectedFaderGroupControllersLambda = [ActiveLayout](TWeakObjectPtr<UObject> FaderGroupControllerObjectA, TWeakObjectPtr<UObject> FaderGroupControllerObjectB) { const UDMXControlConsoleFaderGroupController* FaderGroupControllerA = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObjectA); const UDMXControlConsoleFaderGroupController* FaderGroupControllerB = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObjectB); if (!FaderGroupControllerA || !FaderGroupControllerB) { return false; } const int32 RowIndexA = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupControllerA); const int32 RowIndexB = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupControllerB); if (RowIndexA != RowIndexB) { return RowIndexA < RowIndexB; } const int32 IndexA = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupControllerA); const int32 IndexB = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupControllerB); return IndexA < IndexB; };
492 Объявляет — TArray<TWeakObjectPtr<UObject>> CurrentSelectedFaderGroupControllers = GetSelectedFaderGroupControllers();
493 Вызывает Algo::Sort(CurrentSelectedFaderGroupControllers, SortSelectedFaderGroupControllersLambda)
495 Объявляет — const TWeakObjectPtr<UObject> FirstFaderGroupController = bReverse ? CurrentSelectedFaderGroupControllers.Last() : CurrentSelectedFaderGroupControllers[0];
496 Возвращает Cast<UDMXControlConsoleFaderGroupController>(FirstFaderGroupController)
```

<a id="sym-864184"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController::__anon9137e4af0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 469 · function

```
FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController::__anon9137e4af0402(TWeakObjectPtr<UObject> FaderGroupControllerObjectA, TWeakObjectPtr<UObject> FaderGroupControllerObjectB)
```

Лямбда AST · строки 469–490

```
468 Захват лямбды — [ActiveLayout]
470 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupControllerA = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObjectA);
471 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupControllerB = Cast<UDMXControlConsoleFaderGroupController>(FaderGroupControllerObjectB);
473 Если (!FaderGroupControllerA || !FaderGroupControllerB)
475   Возвращает false
478 Объявляет — const int32 RowIndexA = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupControllerA);
479 Объявляет — const int32 RowIndexB = ActiveLayout->GetFaderGroupControllerRowIndex(FaderGroupControllerB);
481 Если (RowIndexA != RowIndexB)
483   Возвращает RowIndexA < RowIndexB
486 Объявляет — const int32 IndexA = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupControllerA);
487 Объявляет — const int32 IndexB = ActiveLayout->GetFaderGroupControllerColumnIndex(FaderGroupControllerB);
489 Возвращает IndexA < IndexB
```

<a id="sym-864185"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 499 · function

```
UDMXControlConsoleElementController * FDMXControlConsoleEditorSelection::GetFirstSelectedElementController(bool bReverse) const
```

AST · строки 499–550

```
501 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
502 Если (!ControlConsoleLayouts)
504   Возвращает nullptr
507 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
508 Если (!ActiveLayout)
510   Возвращает nullptr
513 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
514 Если (FaderGroupControllers.IsEmpty())
516   Возвращает nullptr
519 Объявляет — const auto SortSelectedElementControllerLambda = [FaderGroupControllers](const TWeakObjectPtr<UObject>& ElementControllerObjectA, const TWeakObjectPtr<UObject>& ElementControllerObjectB) { const UDMXControlConsoleElementController* ElementControllerA = Cast<UDMXControlConsoleElementController>(ElementControllerObjectA); const UDMXControlConsoleElementController* ElementControllerB = Cast<UDMXControlConsoleElementController>(ElementControllerObjectB); if (!ElementControllerA || !ElementControllerB) { return false; } const UDMXControlConsoleFaderGroupController& FaderGroupControllerA = ElementControllerA->GetOwnerFaderGroupControllerChecked(); const UDMXControlConsoleFaderGroupController& FaderGroupControllerB = ElementControllerB->GetOwnerFaderGroupControllerChecked(); const int32 FaderGroupControllerIndexA = FaderGroupControllers.IndexOfByKey(&FaderGroupControllerA); const int32 FaderGroupControllerIndexB = FaderGroupControllers.IndexOfByKey(&FaderGroupControllerB); if (FaderGroupControllerIndexA != FaderGroupControllerIndexB) { return FaderGroupControllerIndexA < FaderGroupControllerIndexB; } const int32 IndexA = FaderGroupControllerA.GetAllElementControllers().IndexOfByKey(ElementControllerA); const int32 IndexB = FaderGroupControllerB.GetAllElementControllers().IndexOfByKey(ElementControllerB); return IndexA < IndexB; };
545 Объявляет — TArray<TWeakObjectPtr<UObject>> CurrentSelectedElementControllers = GetSelectedElementControllers();
546 Вызывает Algo::Sort(CurrentSelectedElementControllers, SortSelectedElementControllerLambda)
548 Объявляет — const TWeakObjectPtr<UObject> FirstElementController = bReverse ? CurrentSelectedElementControllers.Last() : CurrentSelectedElementControllers[0];
549 Возвращает Cast<UDMXControlConsoleElementController>(FirstElementController)
```

<a id="sym-864186"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedElementController::__anon9137e4af0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 520 · function

```
FDMXControlConsoleEditorSelection::GetFirstSelectedElementController::__anon9137e4af0502(const TWeakObjectPtr<UObject>& ElementControllerObjectA, const TWeakObjectPtr<UObject>& ElementControllerObjectB)
```

Лямбда AST · строки 520–543

```
519 Захват лямбды — [FaderGroupControllers]
521 Объявляет — const UDMXControlConsoleElementController* ElementControllerA = Cast<UDMXControlConsoleElementController>(ElementControllerObjectA);
522 Объявляет — const UDMXControlConsoleElementController* ElementControllerB = Cast<UDMXControlConsoleElementController>(ElementControllerObjectB);
523 Если (!ElementControllerA || !ElementControllerB)
525   Возвращает false
528 Объявляет — const UDMXControlConsoleFaderGroupController& FaderGroupControllerA = ElementControllerA->GetOwnerFaderGroupControllerChecked();
529 Объявляет — const UDMXControlConsoleFaderGroupController& FaderGroupControllerB = ElementControllerB->GetOwnerFaderGroupControllerChecked();
531 Объявляет — const int32 FaderGroupControllerIndexA = FaderGroupControllers.IndexOfByKey(&FaderGroupControllerA);
532 Объявляет — const int32 FaderGroupControllerIndexB = FaderGroupControllers.IndexOfByKey(&FaderGroupControllerB);
534 Если (FaderGroupControllerIndexA != FaderGroupControllerIndexB)
536   Возвращает FaderGroupControllerIndexA < FaderGroupControllerIndexB
539 Объявляет — const int32 IndexA = FaderGroupControllerA.GetAllElementControllers().IndexOfByKey(ElementControllerA);
540 Объявляет — const int32 IndexB = FaderGroupControllerB.GetAllElementControllers().IndexOfByKey(ElementControllerB);
542 Возвращает IndexA < IndexB
```

<a id="sym-864187"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElementControllersFromFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 552 · function

```
TArray<UDMXControlConsoleElementController * > FDMXControlConsoleEditorSelection::GetSelectedElementControllersFromFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 552–578

```
554 Объявляет — TArray<UDMXControlConsoleElementController*> CurrentSelectedElementControllers;
556 Если (!FaderGroupController)
558   Возвращает CurrentSelectedElementControllers
561 Объявляет — TArray<UDMXControlConsoleElementController*> AllElementControllers = FaderGroupController->GetAllElementControllers();
562 Перебор — for (UDMXControlConsoleElementController* ElementController : AllElementControllers)
564   Если (!ElementController)
566     Переходит к следующей итерации — continue;
569   Если (!SelectedElementControllers.Contains(ElementController))
571     Переходит к следующей итерации — continue;
574   Вызывает CurrentSelectedElementControllers.Add(ElementController)
577 Возвращает CurrentSelectedElementControllers
```

<a id="sym-864188"></a>

## FDMXControlConsoleEditorSelection::GetSelectedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 580 · function

```
TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FDMXControlConsoleEditorSelection::GetSelectedFaderGroups(bool bSort) const
```

AST · строки 580–611

```
582 Объявляет — TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> SelectedFaderGroups;
583 Перебор — for (const TWeakObjectPtr<UObject>& SelectedFaderGroupControllerObject : SelectedFaderGroupControllers)
585   Объявляет — UDMXControlConsoleFaderGroupController* SelectedFaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(SelectedFaderGroupControllerObject);
586   Если (!SelectedFaderGroupController || !SelectedFaderGroupController->IsMatchingFilter())
588     Переходит к следующей итерации — continue;
591   Вызывает SelectedFaderGroups.Append(SelectedFaderGroupController->GetFaderGroups())
594 Если (bSort)
596   Объявляет — const auto SortFaderGroupsByAbsoluteAddressLambda = [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item) { const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr; if (FixturePatch) { return (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); } return TNumericLimits<int64>::Max(); };
607   Вызывает Algo::StableSortBy(SelectedFaderGroups, SortFaderGroupsByAbsoluteAddressLambda)
610 Возвращает SelectedFaderGroups
```

<a id="sym-864189"></a>

## FDMXControlConsoleEditorSelection::GetSelectedFaderGroups::__anon9137e4af0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 597 · function

```
FDMXControlConsoleEditorSelection::GetSelectedFaderGroups::__anon9137e4af0602(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item)
```

Лямбда AST · строки 597–605

```
596 Захват лямбды — []
598 Объявляет — const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr;
599 Если (FixturePatch)
601   Возвращает (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
604 Возвращает TNumericLimits<int64>::Max()
```

<a id="sym-864190"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 613 · function

```
TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> FDMXControlConsoleEditorSelection::GetSelectedElements(bool bSort) const
```

AST · строки 613–638

```
615 Объявляет — TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> SelectedElements;
616 Перебор — for (const TWeakObjectPtr<UObject>& SelectedElementControllerObject : SelectedElementControllers)
618   Объявляет — UDMXControlConsoleElementController* SelectedElementController = Cast<UDMXControlConsoleElementController>(SelectedElementControllerObject);
619   Если (!SelectedElementController || !SelectedElementController->IsMatchingFilter())
621     Переходит к следующей итерации — continue;
624   Вызывает SelectedElements.Append(SelectedElementController->GetElements())
627 Если (bSort)
629   Объявляет — const auto SortElementsByStartingAddressLambda = [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& InElement) { return InElement->GetStartingAddress(); };
634   Вызывает Algo::SortBy(SelectedElements, SortElementsByStartingAddressLambda)
637 Возвращает SelectedElements
```

<a id="sym-864191"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElements::__anon9137e4af0702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 630 · function

```
FDMXControlConsoleEditorSelection::GetSelectedElements::__anon9137e4af0702(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& InElement)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — []
631 Возвращает InElement->GetStartingAddress()
```

<a id="sym-864192"></a>

## FDMXControlConsoleEditorSelection::UpdateMultiSelectAnchor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.cpp, строка 640 · function

```
void FDMXControlConsoleEditorSelection::UpdateMultiSelectAnchor(UClass * PreferedClass)
```

AST · строки 640–663

```
642 Если (!ensureMsgf(PreferedClass == UDMXControlConsoleFaderGroupController::StaticClass() || PreferedClass == UDMXControlConsoleElementController::StaticClass(), TEXT("Invalid class when trying to update multi select anchor")))
644   Завершает вызов без значения
647 Если (PreferedClass == UDMXControlConsoleFaderGroupController::StaticClass() && !SelectedFaderGroupControllers.IsEmpty())
649   Записывает в MultiSelectAnchor значение SelectedFaderGroupControllers.Last()
651 Иначе
651   Если (!SelectedElementControllers.IsEmpty())
653     Записывает в MultiSelectAnchor значение SelectedElementControllers.Last()
655   Иначе
655     Если (!SelectedFaderGroupControllers.IsEmpty())
657       Записывает в MultiSelectAnchor значение SelectedFaderGroupControllers.Last()
659     Иначе
661       Записывает в MultiSelectAnchor значение nullptr
```

<a id="sym-864193"></a>

## FDMXControlConsoleEditorSelection::DECLARE_EVENT

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 19 · prototype

```
FDMXControlConsoleEditorSelection::DECLARE_EVENT(FDMXControlConsoleEditorSelection,FDMXControlConsoleSelectionEvent)
```

Явное объявление · строки 19–19

```
Объявляет событие. Аргументы объявления — (FDMXControlConsoleEditorSelection,FDMXControlConsoleSelectionEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-864194"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 25 · prototype

```
void FDMXControlConsoleEditorSelection::AddToSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864164)

Комментарий исходника

```
Adds the given Fader Group Controller to the selection
```

<a id="sym-864195"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 28 · prototype

```
void FDMXControlConsoleEditorSelection::AddToSelection(UDMXControlConsoleElementController * ElementController,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864165)

Комментарий исходника

```
Adds the given Element Controller to the selection
```

<a id="sym-864196"></a>

## FDMXControlConsoleEditorSelection::AddToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 31 · prototype

```
void FDMXControlConsoleEditorSelection::AddToSelection(const TArray<UObject * > Objects,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864166)

Комментарий исходника

```
Adds the objects in the given array to the selection
```

<a id="sym-864197"></a>

## FDMXControlConsoleEditorSelection::AddAllElementControllersFromFaderGroupControllerToSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 34 · prototype

```
void FDMXControlConsoleEditorSelection::AddAllElementControllersFromFaderGroupControllerToSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bOnlyMatchingFilter=false,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864167)

Комментарий исходника

```
Adds to the selection all the Element Controllers from the given Fader Group Controller
```

<a id="sym-864198"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 37 · prototype

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864168)

Комментарий исходника

```
Removes the given Fader Group Controller from selection
```

<a id="sym-864199"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 40 · prototype

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(UDMXControlConsoleElementController * ElementController,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864169)

Комментарий исходника

```
Removes the given Element Controller from selection
```

<a id="sym-864200"></a>

## FDMXControlConsoleEditorSelection::RemoveFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 43 · prototype

```
void FDMXControlConsoleEditorSelection::RemoveFromSelection(const TArray<UObject * > Objects,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864170)

Комментарий исходника

```
Removes the objects in the given array from selection
```

<a id="sym-864201"></a>

## FDMXControlConsoleEditorSelection::Multiselect

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 46 · prototype

```
void FDMXControlConsoleEditorSelection::Multiselect(UObject * ElementControllerOrFaderGroupControllerObject)
```

[Разбор связанной реализации](symbols-0865.md#sym-864171)

Комментарий исходника

```
Multiselects the Element Controller or Fader Group Controller in the current selection
```

<a id="sym-864202"></a>

## FDMXControlConsoleEditorSelection::ReplaceInSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 49 · prototype

```
void FDMXControlConsoleEditorSelection::ReplaceInSelection(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864174)

Комментарий исходника

```
Replaces the given selected Fader Group Controller with the next available one
```

<a id="sym-864203"></a>

## FDMXControlConsoleEditorSelection::ReplaceInSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 52 · prototype

```
void FDMXControlConsoleEditorSelection::ReplaceInSelection(UDMXControlConsoleElementController * ElementController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864175)

Комментарий исходника

```
Replaces the given selected Element Controller with the next available one
```

<a id="sym-864204"></a>

## FDMXControlConsoleEditorSelection::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 55 · prototype

```
bool FDMXControlConsoleEditorSelection::IsSelected(UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864176)

Комментарий исходника

```
Gets wheter the given Fader Group Controller is selected or not
```

<a id="sym-864205"></a>

## FDMXControlConsoleEditorSelection::IsSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 58 · prototype

```
bool FDMXControlConsoleEditorSelection::IsSelected(UDMXControlConsoleElementController * ElementController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864177)

Комментарий исходника

```
Gets wheter the given Element Controller is selected or not
```

<a id="sym-864206"></a>

## FDMXControlConsoleEditorSelection::SelectAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 61 · prototype

```
void FDMXControlConsoleEditorSelection::SelectAll(bool bOnlyMatchingFilter=false)
```

[Разбор связанной реализации](symbols-0865.md#sym-864178)

Комментарий исходника

```
Selects all the Fader Group Controllers and Element Controllers in the current layout
```

<a id="sym-864207"></a>

## FDMXControlConsoleEditorSelection::RemoveInvalidObjectsFromSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 64 · prototype

```
void FDMXControlConsoleEditorSelection::RemoveInvalidObjectsFromSelection(bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864179)

Комментарий исходника

```
Removes all the invalid object in the selected objects arrays
```

<a id="sym-864208"></a>

## FDMXControlConsoleEditorSelection::ClearElementControllersSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 67 · prototype

```
void FDMXControlConsoleEditorSelection::ClearElementControllersSelection(UDMXControlConsoleFaderGroupController * FaderGroupController,bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864180)

Комментарий исходника

```
Clears all Element Controllers owned by the given Fader Group Controller from the selection
```

<a id="sym-864209"></a>

## FDMXControlConsoleEditorSelection::ClearSelection

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 70 · prototype

```
void FDMXControlConsoleEditorSelection::ClearSelection(bool bNotifySelectionChange=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864182)

Комментарий исходника

```
Clears all the selected objects arrays
```

<a id="sym-864210"></a>

## FDMXControlConsoleEditorSelection::GetSelectedFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 73 · function

```
TArray<TWeakObjectPtr<UObject>> FDMXControlConsoleEditorSelection::GetSelectedFaderGroupControllers() const
```

AST · строки 73–73

```
73 Возвращает SelectedFaderGroupControllers
```

<a id="sym-864211"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 76 · prototype

```
UDMXControlConsoleFaderGroupController * FDMXControlConsoleEditorSelection::GetFirstSelectedFaderGroupController(bool bReverse=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864183)

Комментарий исходника

```
Gets the first selected Fader Group Controller sorted by index
```

<a id="sym-864212"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 79 · function

```
TArray<TWeakObjectPtr<UObject>> FDMXControlConsoleEditorSelection::GetSelectedElementControllers() const
```

AST · строки 79–79

```
79 Возвращает SelectedElementControllers
```

<a id="sym-864213"></a>

## FDMXControlConsoleEditorSelection::GetFirstSelectedElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 82 · prototype

```
UDMXControlConsoleElementController * FDMXControlConsoleEditorSelection::GetFirstSelectedElementController(bool bReverse=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864185)

Комментарий исходника

```
Gets the first selected Element Controller sorted by index
```

<a id="sym-864214"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElementControllersFromFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 85 · prototype

```
TArray<UDMXControlConsoleElementController * > FDMXControlConsoleEditorSelection::GetSelectedElementControllersFromFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864187)

Комментарий исходника

```
Gets all the selected Element Controller from the given Fader Group Controller
```

<a id="sym-864215"></a>

## FDMXControlConsoleEditorSelection::GetSelectedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 88 · prototype

```
TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FDMXControlConsoleEditorSelection::GetSelectedFaderGroups(bool bSort=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864188)

Комментарий исходника

```
Gets all the selected Fader Groups from the selected Fader Group Controllers array
```

<a id="sym-864216"></a>

## FDMXControlConsoleEditorSelection::GetSelectedElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 91 · prototype

```
TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> FDMXControlConsoleEditorSelection::GetSelectedElements(bool bSort=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864190)

Комментарий исходника

```
Gets all the selected Elements from the selected Element Controllers array
```

<a id="sym-864217"></a>

## FDMXControlConsoleEditorSelection::GetOnSelectionChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 94 · function

```
FDMXControlConsoleSelectionEvent & FDMXControlConsoleEditorSelection::GetOnSelectionChanged()
```

Границы Ctags · строки 94–94

```
94 Возвращает OnSelectionChanged
```

<a id="sym-864218"></a>

## FDMXControlConsoleEditorSelection::UpdateMultiSelectAnchor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorSelection.h, строка 98 · prototype

```
void FDMXControlConsoleEditorSelection::UpdateMultiSelectAnchor(UClass * PreferedClass)
```

[Разбор связанной реализации](symbols-0865.md#sym-864192)

Комментарий исходника

```
Updates the multi select anchor
```

<a id="sym-864219"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::FDMXControlConsoleEditorToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 37 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::FDMXControlConsoleEditorToolbar(TSharedPtr<FDMXControlConsoleEditorToolkit> InToolkit)
```

AST · строки 37–39

```
38 Инициализирует — : WeakToolkit(InToolkit)
39 Пустое тело функции.
```

<a id="sym-864220"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 41 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 41–59

```
43 Объявляет — TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
44 Вызывает check(Toolkit.IsValid())
47 Записывает в PortSelector значение SNew(SDMXControlConsoleEditorPortSelector) .OnPortsSelected(this, &FDMXControlConsoleEditorToolbar::OnSelectedPortsChanged)
50 Вызывает OnSelectedPortsChanged()
52 Вызывает Extender->AddToolBarExtension ( "PlayMenu", EExtensionHook::After, Toolkit->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FDMXControlConsoleEditorToolbar::BuildToolbarCallback) )
```

<a id="sym-864221"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 61 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 61–283

```
63 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
64 Если (!Toolkit.IsValid())
66   Завершает вызов без значения
69 Объявляет — const auto GenerateButtonContentLambda = [](const FSlateColor& ImageColor, const FSlateBrush* ImageBrush, const FText& ButtonText) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(ImageColor) .Image(ImageBrush) ] + SHorizontalBox::Slot() .Padding(8.f, 2.f, 2.f, 2.f) .AutoWidth() [ SNew(STextBlock) .Text(ButtonText) ]; };
94 Вызывает ToolbarBuilder.BeginSection("Clear")
96 Объявляет — const TSharedRef<SComboButton> ClearComboButton = SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FDMXControlConsoleEditorToolbar::GenerateClearMenuWidget) .HasDownArrow(true) .ButtonContent() [ GenerateButtonContentLambda ( FSlateColor::UseForeground(), FAppStyle::GetBrush("Icons.Delete"), LOCTEXT("ClearToolbarButtonText", "Clear") ) ];
112 Вызывает ToolbarBuilder.AddWidget(ClearComboButton)
114 Вызывает ToolbarBuilder.EndSection()
116 Вызывает ToolbarBuilder.BeginSection("Modes")
119 Объявляет — const TSharedRef<SComboButton> ControlModeComboButton = SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget) .HasDownArrow(true) .ButtonContent() [ GenerateButtonContentLambda ( FSlateColor::UseForeground(), FDMXControlConsoleEditorStyle::Get().GetBrush("DMXControlConsole.ControlMode"), LOCTEXT("ControlModeToolbarButtonText", "Control") ) ];
135 Вызывает ToolbarBuilder.AddWidget(ControlModeComboButton)
138 Объявляет — const TSharedRef<SComboButton> ViewModeComboButton = SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget) .HasDownArrow(true) .ButtonContent() [ GenerateButtonContentLambda ( FSlateColor::UseForeground(), FAppStyle::Get().GetBrush("Icons.Layout"), LOCTEXT("ViewModeToolbarButtonText", "View") ) ];
154 Вызывает ToolbarBuilder.AddWidget(ViewModeComboButton)
157 Объявляет — const TSharedRef<SComboButton> LayoutModeComboButton = SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget) .HasDownArrow(true) .ButtonContent() [ GenerateButtonContentLambda ( FSlateColor::UseForeground(), FAppStyle::Get().GetBrush("EditorViewport.LocationGridSnap"), LOCTEXT("LayoutModeToolbarButtonText", "Layout") ) ];
173 Вызывает ToolbarBuilder.AddWidget(LayoutModeComboButton)
175 Вызывает ToolbarBuilder.EndSection()
177 Вызывает ToolbarBuilder.BeginSection("Selection")
179 Объявляет — const TSharedRef<SComboButton> SelectionComboButton = SNew(SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget) .HasDownArrow(true) .ButtonContent() [ GenerateButtonContentLambda ( FSlateColor::UseForeground(), FAppStyle::GetBrush("LevelEditor.Tabs.Viewports"), LOCTEXT("SelectionToolbarButtonText", "Selection") ) ];
195 Вызывает ToolbarBuilder.AddWidget(SelectionComboButton)
197 Вызывает ToolbarBuilder.EndSection()
199 Вызывает ToolbarBuilder.BeginSection("Search")
201 Объявляет — const TSharedRef<SWidget> SearchBarWidget = SNew(SHorizontalBox) // SearchBox section + SHorizontalBox::Slot() .Padding(2.f) [ SNew(SBox) .VAlign(VAlign_Center) .WidthOverride(200.f) [ SAssignNew(GlobalFilterSearchBox, SFilterSearchBox) .DelayChangeNotificationsWhileTyping(true) .ShowSearchHistory(true) .OnTextChanged(this, &FDMXControlConsoleEditorToolbar::OnSearchTextChanged) .OnSaveSearchClicked(this, &FDMXControlConsoleEditorToolbar::OnSaveSearchButtonClicked) .HintText(LOCTEXT("SearchBarHintText", "Search")) .ToolTipText(LOCTEXT("SearchBarTooltip", "Searches for Fader Name, Attributes, Fixture ID, Universe or Patch. Examples:\n\n* FaderName\n* Dimmer\n* Pan, Tilt\n* 1\n* 1.\n* 1.1\n* Universe 1\n* Uni 1-3\n* Uni 1, 3\n* Uni 1, 4-5'.")) ] ] // Autoselection CheckBox section + SHorizontalBox::Slot() .Padding(4.f, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FDMXControlConsoleEditorToolbar::IsFilteredElementsAutoSelectChecked) .OnCheckStateChanged(this, &FDMXControlConsoleEditorToolbar::OnFilteredElementsAutoSelectStateChanged) .ToolTipText(LOCTEXT("SearchBarCheckBoxToolTipText", "Checked if filtered elements must be automatically selected.")) ] + SHorizontalBox::Slot() .Padding(4.f, 0.f, 2.f, 0.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("SearchBarAutoselectText", "Auto-Select Searched Elements")) .ToolTipText(LOCTEXT("SearchBarAutoselectToolTipText", "Checked if filtered elements must be automatically selected.")) ] ];
248 Вызывает RestoreGlobalFilter()
250 Вызывает ToolbarBuilder.AddWidget(SearchBarWidget)
252 Вызывает ToolbarBuilder.EndSection()
254 Вызывает ToolbarBuilder.BeginSection("EditorMode")
256 Объявляет — const TSharedRef<SWidget> ShowCompactEditorButton = SNew(SButton) .OnClicked(this, &FDMXControlConsoleEditorToolbar::OnShowCompactEditorButtonClicked) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ShowCompactWindowLabel", "Show Compact Editor")) .ToolTipText(LOCTEXT("ShowCompactWindowTooltip", "Creates a compact window that can be docked in the level editor.")) ] ];
271 Вызывает ToolbarBuilder.AddWidget(ShowCompactEditorButton)
273 Вызывает ToolbarBuilder.EndSection()
275 Вызывает ToolbarBuilder.BeginSection("CueStack")
277 Объявляет — const TSharedRef<SWidget> CueStackComboBoxWidget = SNew(SDMXControlConsoleEditorCueStackComboBox, Toolkit->GetControlConsoleCueStackModel());
280 Вызывает ToolbarBuilder.AddWidget(CueStackComboBoxWidget, NAME_None, true, HAlign_Right)
282 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-864222"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback::__anon9a956cbc0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 70 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback::__anon9a956cbc0102(const FSlateColor& ImageColor, const FSlateBrush* ImageBrush, const FText& ButtonText)
```

Лямбда AST · строки 70–90

```
69 Захват лямбды — []
71 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(ImageColor) .Image(ImageBrush) ] + SHorizontalBox::Slot() .Padding(8.f, 2.f, 2.f, 2.f) .AutoWidth() [ SNew(STextBlock) .Text(ButtonText) ]
```

<a id="sym-864223"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateClearMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 285 · function

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateClearMenuWidget()
```

AST · строки 285–340

```
287 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
288 Объявляет — UDMXControlConsoleEditorData* EditorData = Toolkit.IsValid() ? Toolkit->GetControlConsoleEditorData() : nullptr;
289 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, can't generate control console toolbar correctly.")))
291   Возвращает SNullWidget::NullWidget
294 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = false;
295 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, Toolkit->GetToolkitCommands());
297 Вызывает MenuBuilder.BeginSection("Options", LOCTEXT("ClearMenuOptionsCategory", "Options"))
299 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().ClearAll, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.Clear") )
308 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().ResetToDefault, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.ResetToDefault") )
317 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().ResetToZero, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXControlConsoleEditorStyle::Get().GetStyleSetName(), "DMXControlConsole.ResetToZero") )
326 Вызывает MenuBuilder.AddSeparator()
328 Вызывает MenuBuilder.AddMenuEntry ( FDMXControlConsoleEditorCommands::Get().Reload, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Refresh") )
337 Вызывает MenuBuilder.EndSection()
339 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864224"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 342 · function

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget()
```

AST · строки 342–449

```
344 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
345 Объявляет — UDMXControlConsoleEditorData* EditorData = Toolkit.IsValid() ? Toolkit->GetControlConsoleEditorData() : nullptr;
346 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, can't generate control console toolbar correctly.")))
348   Возвращает SNullWidget::NullWidget
351 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = false;
352 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
354 Вызывает MenuBuilder.BeginSection("Faders", LOCTEXT("FadersControlModeCategory", "Faders"))
356 Объявляет — const auto AddControlModeMenuEntryLambda = [&MenuBuilder, EditorData](const FText& Label, const FText& ToolTip, EDMXControlConsoleEditorControlMode ControlMode) { MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateUObject(EditorData, &UDMXControlConsoleEditorData::SetControlMode, ControlMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ControlMode]() { return IsValid(EditorData) ? EditorData->GetControlMode() == ControlMode : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
375 Вызывает AddControlModeMenuEntryLambda ( LOCTEXT("RelativeControlModeRadioButtonLabel", "Relative"), LOCTEXT("RelativeControlModeRadioButton_ToolTip", "Values of all selected Faders are increased/decreased by the same percentage."), EDMXControlConsoleEditorControlMode::Relative )
383 Вызывает AddControlModeMenuEntryLambda ( LOCTEXT("AbsoluteControlModeRadioButtonLabel", "Absolute"), LOCTEXT("AbsoluteControlModeRadioButton_ToolTip", "Values of all selected Faders are set to the same percentage."), EDMXControlConsoleEditorControlMode::Absolute )
390 Вызывает MenuBuilder.AddSeparator()
392 Объявляет — const auto AddValueTypeMenuEntryLambda = [&MenuBuilder, EditorData](const FText& Label, const FText& ToolTip, EDMXControlConsoleEditorValueType ValueType) { MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateUObject(EditorData, &UDMXControlConsoleEditorData::SetValueType, ValueType), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ValueType]() { return IsValid(EditorData) ? EditorData->GetValueType() == ValueType : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
411 Вызывает AddValueTypeMenuEntryLambda ( LOCTEXT("DMXValueTypeRadioButtonLabel", "DMX"), LOCTEXT("DMXValueTypeRadioButton_ToolTip", "Values are displayed as 8bit multiples."), EDMXControlConsoleEditorValueType::DMX )
419 Вызывает AddValueTypeMenuEntryLambda ( LOCTEXT("NormalizedValueTypeRadioButtonLabel", "Normalized"), LOCTEXT("NormalizedValueTypeRadioButton_ToolTip", "Values are displayed in a 0 to 1 range."), EDMXControlConsoleEditorValueType::Normalized )
427 Вызывает AddValueTypeMenuEntryLambda ( LOCTEXT("PhysicalValueTypeRadioButtonLabel", "Physical"), LOCTEXT("PhysicalValueTypeRadioButton_ToolTip", "Values are displayed according to specified physical unit."), EDMXControlConsoleEditorValueType::Physical )
434 Вызывает MenuBuilder.AddSeparator()
437 Объявляет — const TSharedRef<SWidget> PortSelectorWidget = SNew(SBox) .Padding(4.f, 0.f) [ PortSelector.ToSharedRef() ];
444 Вызывает MenuBuilder.AddWidget(PortSelectorWidget, FText::GetEmpty())
446 Вызывает MenuBuilder.EndSection()
448 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864225"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 357 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0202(const FText& Label, const FText& ToolTip, EDMXControlConsoleEditorControlMode ControlMode)
```

Лямбда AST · строки 357–372

```
356 Захват лямбды — [&MenuBuilder, EditorData]
358 Вызывает MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateUObject(EditorData, &UDMXControlConsoleEditorData::SetControlMode, ControlMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ControlMode]() { return IsValid(EditorData) ? EditorData->GetControlMode() == ControlMode : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-864226"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0202::__anon9a956cbc0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 367 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0202::__anon9a956cbc0302()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [EditorData, ControlMode]
367 Возвращает IsValid(EditorData) ? EditorData->GetControlMode() == ControlMode : false
```

<a id="sym-864227"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 393 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0402(const FText& Label, const FText& ToolTip, EDMXControlConsoleEditorValueType ValueType)
```

Лямбда AST · строки 393–408

```
392 Захват лямбды — [&MenuBuilder, EditorData]
394 Вызывает MenuBuilder.AddMenuEntry ( Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateUObject(EditorData, &UDMXControlConsoleEditorData::SetValueType, ValueType), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ValueType]() { return IsValid(EditorData) ? EditorData->GetValueType() == ValueType : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-864228"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0402::__anon9a956cbc0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 403 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget::__anon9a956cbc0402::__anon9a956cbc0502()
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [EditorData, ValueType]
403 Возвращает IsValid(EditorData) ? EditorData->GetValueType() == ValueType : false
```

<a id="sym-864229"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 451 · function

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget()
```

AST · строки 451–514

```
453 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
454 Объявляет — UDMXControlConsoleEditorData* EditorData = Toolkit.IsValid() ? Toolkit->GetControlConsoleEditorData() : nullptr;
455 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, can't generate control console toolbar correctly.")))
457   Возвращает SNullWidget::NullWidget
460 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = false;
461 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
463 Вызывает MenuBuilder.BeginSection("Fader Groups", LOCTEXT("FaderGroupsViewModeCategory", "Fader Groups"))
465 Объявляет — const auto AddMenuEntryLambda = [&MenuBuilder, this](const FText& Label, EDMXControlConsoleEditorViewMode ViewMode) { MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected, ViewMode) ), NAME_None, EUserInterfaceActionType::Button ); };
482 Вызывает AddMenuEntryLambda(LOCTEXT("FaderGroupsViewModeCollapseAllButtonLabel", "Collapse All"), EDMXControlConsoleEditorViewMode::Collapsed)
483 Вызывает AddMenuEntryLambda(LOCTEXT("FaderGroupsViewModeExpandAllButtonLabel", "Expand All"), EDMXControlConsoleEditorViewMode::Expanded)
485 Вызывает MenuBuilder.EndSection()
487 Вызывает MenuBuilder.BeginSection("Faders", LOCTEXT("FadersViewModeCategory", "Faders"))
489 Объявляет — const auto AddMenuEntryLambda = [&MenuBuilder, EditorData, this](const FText& Label, EDMXControlConsoleEditorViewMode ViewMode) { MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected, ViewMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ViewMode]() { return IsValid(EditorData) ? EditorData->GetFadersViewMode() == ViewMode : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
508 Вызывает AddMenuEntryLambda(LOCTEXT("FadersViewModeCollapsedRadioButtonLabel", "Basic"), EDMXControlConsoleEditorViewMode::Collapsed)
509 Вызывает AddMenuEntryLambda(LOCTEXT("FadersViewModeExpandedRadioButtonLabel", "Advanced"), EDMXControlConsoleEditorViewMode::Expanded)
511 Вызывает MenuBuilder.EndSection()
513 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864230"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 466 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0602(const FText& Label, EDMXControlConsoleEditorViewMode ViewMode)
```

Лямбда AST · строки 466–479

```
465 Захват лямбды — [&MenuBuilder, this]
467 Вызывает MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected, ViewMode) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-864231"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 490 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0702(const FText& Label, EDMXControlConsoleEditorViewMode ViewMode)
```

Лямбда AST · строки 490–505

```
489 Захват лямбды — [&MenuBuilder, EditorData, this]
491 Вызывает MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected, ViewMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([EditorData, ViewMode]() { return IsValid(EditorData) ? EditorData->GetFadersViewMode() == ViewMode : false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-864232"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0702::__anon9a956cbc0802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 500 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget::__anon9a956cbc0702::__anon9a956cbc0802()
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — [EditorData, ViewMode]
500 Возвращает IsValid(EditorData) ? EditorData->GetFadersViewMode() == ViewMode : false
```

<a id="sym-864233"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 516 · function

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget()
```

AST · строки 516–570

```
518 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
519 Объявляет — UDMXControlConsoleEditorData* EditorData = Toolkit.IsValid() ? Toolkit->GetControlConsoleEditorData() : nullptr;
520 Если (!ensureMsgf(EditorData, TEXT("Invalid control console editor data, can't generate control console toolbar correctly.")))
522   Возвращает SNullWidget::NullWidget
525 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = true;
526 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
528 Вызывает MenuBuilder.BeginSection("Fader Groups", LOCTEXT("FaderGroupsSelectionCategory", "Fader Groups"))
531 Объявляет — const auto AddMenuEntryLambda = [&MenuBuilder, this](const FText& Label, bool bOnlyVisible = false) { MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnSelectAll, bOnlyVisible) ), NAME_None, EUserInterfaceActionType::Button ); };
548 Вызывает AddMenuEntryLambda(LOCTEXT("EditorViewSelectAllButtonLabel", "Select All"))
549 Вызывает AddMenuEntryLambda(LOCTEXT("EditorViewSelectOnlyFilteredLabel", "Select Only Filtered"), true)
552 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("EditorViewAutoSelectLabel", "Auto-Select"), LOCTEXT("EditorViewAutoSelectToolTip", "Checked if activated Fader Groups must be automatically selected."), FSlateIcon(), FUIAction ( FExecuteAction::CreateUObject(EditorData, &UDMXControlConsoleEditorData::ToggleAutoSelectActivePatches), FCanExecuteAction(), FIsActionChecked::CreateUObject(EditorData, &UDMXControlConsoleEditorData::GetAutoSelectActivePatches) ), NAME_None, EUserInterfaceActionType::ToggleButton )
567 Вызывает MenuBuilder.EndSection()
569 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864234"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget::__anon9a956cbc0902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 532 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget::__anon9a956cbc0902(const FText& Label, bool bOnlyVisible = false)
```

Лямбда AST · строки 532–545

```
531 Захват лямбды — [&MenuBuilder, this]
533 Вызывает MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnSelectAll, bOnlyVisible) ), NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-864235"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 572 · function

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget()
```

AST · строки 572–605

```
574 Объявляет — constexpr bool bShouldCloseWindowAfterClosing = false;
575 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
577 Вызывает MenuBuilder.BeginSection("Global", LOCTEXT("SortingModeCategory", "Global"))
579 Объявляет — const auto AddMenuEntryLambda = [&MenuBuilder, this](const FText& Label, EDMXControlConsoleLayoutMode LayoutMode) { MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnLayoutModeSelected, LayoutMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode, LayoutMode) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
598 Вызывает AddMenuEntryLambda(LOCTEXT("HorizontalSortingModeRadioButtonLabel", "Horizontal"), EDMXControlConsoleLayoutMode::Horizontal)
599 Вызывает AddMenuEntryLambda(LOCTEXT("VerticalSortingModeRadioButtonLabel", "Vertical"), EDMXControlConsoleLayoutMode::Vertical)
600 Вызывает AddMenuEntryLambda(LOCTEXT("GridSortingModeRadioButtonLabel", "Grid"), EDMXControlConsoleLayoutMode::Grid)
602 Вызывает MenuBuilder.EndSection()
604 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864236"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget::__anon9a956cbc0a02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 580 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget::__anon9a956cbc0a02(const FText& Label, EDMXControlConsoleLayoutMode LayoutMode)
```

Лямбда AST · строки 580–595

```
579 Захват лямбды — [&MenuBuilder, this]
581 Вызывает MenuBuilder.AddMenuEntry ( Label, FText::GetEmpty(), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &FDMXControlConsoleEditorToolbar::OnLayoutModeSelected, LayoutMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode, LayoutMode) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-864237"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::RestoreGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 607 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::RestoreGlobalFilter()
```

AST · строки 607–616

```
609 Объявляет — const UDMXControlConsoleData* ControlConsoleData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleData() : nullptr;
610 Если (ControlConsoleData && GlobalFilterSearchBox.IsValid())
612   Объявляет — const FString& FilterString = ControlConsoleData->FilterString;
613   Объявляет — const FText FilterText = FText::FromString(FilterString);
614   Вызывает GlobalFilterSearchBox->SetText(FilterText)
```

<a id="sym-864238"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 618 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 618–647

```
620 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
621 Если (!Toolkit.IsValid())
623   Завершает вызов без значения
626 Объявляет — UDMXControlConsoleEditorModel* EditorModel = Toolkit->GetControlConsoleEditorModel();
627 Объявляет — const UDMXControlConsoleEditorData* EditorData = Toolkit->GetControlConsoleEditorData();
628 Если (!EditorModel || !EditorData)
630   Завершает вызов без значения
633 Объявляет — const TSharedRef<FDMXControlConsoleGlobalFilterModel> GlobalFilterModel = EditorModel->GetGlobalFilterModel();
634 Объявляет — const FString SearchString = SearchText.ToString();
635 Вызывает GlobalFilterModel->SetGlobalFilter(SearchString)
637 Если (EditorData->GetAutoSelectFilteredElements() && !SearchString.IsEmpty())
640   Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
641   Объявляет — constexpr bool bNotifySelection = false;
642   Вызывает SelectionHandler->ClearSelection(bNotifySelection)
644   Объявляет — constexpr bool bSelectOnlyFiltered = true;
645   Вызывает SelectionHandler->SelectAll(bSelectOnlyFiltered)
```

<a id="sym-864239"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSaveSearchButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 649 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSaveSearchButtonClicked(const FText & InSearchText)
```

AST · строки 649–681

```
652 Если (WeakCustomTextFilterWindow.IsValid())
654   Вызывает WeakCustomTextFilterWindow.Pin()->RequestDestroyWindow()
657 Объявляет — const FText WindowTitle = LOCTEXT("CreateCustomTextFilterWindow", "Create Custom Filter");
659 Объявляет — const TSharedRef<SWindow> NewTextFilterWindow = SNew(SWindow) .Title(WindowTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(724, 183));
667 Объявляет — FCustomTextFilterData TextFilterData;
668 Записывает в TextFilterData.FilterString значение InSearchText
670 Объявляет — const TSharedRef<SCustomTextFilterDialog> CustomTextFilterDialog = SNew(SCustomTextFilterDialog) .FilterData(TextFilterData) .InEditMode(false) .OnCreateFilter(this, &FDMXControlConsoleEditorToolbar::OnCreateCustomTextFilter) .OnCancelClicked(this, &FDMXControlConsoleEditorToolbar::OnCancelCustomFilterWindowClicked);
677 Вызывает NewTextFilterWindow->SetContent(CustomTextFilterDialog)
678 Вызывает FSlateApplication::Get().AddWindow(NewTextFilterWindow)
680 Записывает в WeakCustomTextFilterWindow значение NewTextFilterWindow
```

<a id="sym-864240"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCreateCustomTextFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 683 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

AST · строки 683–698

```
685 Объявляет — const TSharedPtr<SWindow> CustomTextFilterWindow = WeakCustomTextFilterWindow.Pin();
686 Если (!CustomTextFilterWindow.IsValid())
688   Завершает вызов без значения
691 Объявляет — UDMXControlConsoleEditorData* EditorData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorData() : nullptr;
692 Если (EditorData)
694   Вызывает EditorData->AddUserFilter(InFilterData.FilterLabel.ToString(), InFilterData.FilterString.ToString(), InFilterData.FilterColor, bApplyFilter)
697 Вызывает CustomTextFilterWindow->RequestDestroyWindow()
```

<a id="sym-864241"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCancelCustomFilterWindowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 700 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCancelCustomFilterWindowClicked()
```

AST · строки 700–706

```
702 Если (WeakCustomTextFilterWindow.IsValid())
704   Вызывает WeakCustomTextFilterWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-864242"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectedPortsChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 708 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectedPortsChanged()
```

AST · строки 708–723

```
710 Если (!WeakToolkit.IsValid() || !PortSelector.IsValid())
712   Завершает вызов без значения
715 Объявляет — UDMXControlConsoleData* ControlConsoleData = WeakToolkit.Pin()->GetControlConsoleData();
716 Если (!ControlConsoleData)
718   Завершает вызов без значения
721 Объявляет — const TArray<FDMXOutputPortSharedRef> SelectedOutputPorts = PortSelector->GetSelectedOutputPorts();
722 Вызывает ControlConsoleData->UpdateOutputPorts(SelectedOutputPorts)
```

<a id="sym-864243"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsFilteredElementsAutoSelectChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 725 · function

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsFilteredElementsAutoSelectChecked() const
```

AST · строки 725–734

```
727 Объявляет — const UDMXControlConsoleEditorData* EditorData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorData() : nullptr;
728 Если (EditorData)
730   Возвращает EditorData->GetAutoSelectFilteredElements() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
733 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-864244"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFilteredElementsAutoSelectStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 736 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFilteredElementsAutoSelectStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 736–743

```
738 Объявляет — UDMXControlConsoleEditorData* EditorData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorData() : nullptr;
739 Если (EditorData)
741   Вызывает EditorData->ToggleAutoSelectFilteredElements()
```

<a id="sym-864245"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 745 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected(const EDMXControlConsoleEditorViewMode ViewMode) const
```

AST · строки 745–752

```
747 Объявляет — UDMXControlConsoleEditorData* EditorData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorData() : nullptr;
748 Если (EditorData)
750   Вызывает EditorData->SetFaderGroupsViewMode(ViewMode)
```

<a id="sym-864246"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 754 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected(const EDMXControlConsoleEditorViewMode ViewMode) const
```

AST · строки 754–761

```
756 Объявляет — UDMXControlConsoleEditorData* EditorData = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorData() : nullptr;
757 Если (EditorData)
759   Вызывает EditorData->SetFadersViewMode(ViewMode)
```

<a id="sym-864247"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnLayoutModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 763 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnLayoutModeSelected(const EDMXControlConsoleLayoutMode LayoutMode) const
```

AST · строки 763–783

```
765 Если (!WeakToolkit.IsValid())
767   Завершает вызов без значения
770 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakToolkit.Pin()->GetControlConsoleLayouts();
771 Если (!ControlConsoleLayouts)
773   Завершает вызов без значения
776 Если (UDMXControlConsoleEditorGlobalLayoutBase* CurrentLayout = ControlConsoleLayouts->GetActiveLayout())
778   Объявляет — const FScopedTransaction LayouModeSelectedTransaction(LOCTEXT("LayouModeSelectedTransaction", "Change Layout Mode"));
779   Вызывает CurrentLayout->PreEditChange(UDMXControlConsoleEditorGlobalLayoutBase::StaticClass()->FindPropertyByName(UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutModePropertyName()))
780   Вызывает CurrentLayout->SetLayoutMode(LayoutMode)
781   Вызывает CurrentLayout->PostEditChange()
```

<a id="sym-864248"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 785 · function

```
bool UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode(const EDMXControlConsoleLayoutMode LayoutMode) const
```

AST · строки 785–800

```
787 Если (!WeakToolkit.IsValid())
789   Возвращает false
792 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakToolkit.Pin()->GetControlConsoleLayouts();
793 Если (!ControlConsoleLayouts)
795   Возвращает false
798 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* CurrentLayout = ControlConsoleLayouts->GetActiveLayout();
799 Возвращает CurrentLayout && CurrentLayout->GetLayoutMode() == LayoutMode
```

<a id="sym-864249"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 802 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectAll(bool bOnlyMatchingFilter) const
```

AST · строки 802–812

```
804 Объявляет — UDMXControlConsoleEditorModel* EditorModel = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetControlConsoleEditorModel() : nullptr;
805 Если (!EditorModel)
807   Завершает вызов без значения
810 Объявляет — const TSharedRef<FDMXControlConsoleEditorSelection> SelectionHandler = EditorModel->GetSelectionHandler();
811 Вызывает SelectionHandler->SelectAll(bOnlyMatchingFilter)
```

<a id="sym-864250"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 814 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnClearAll()
```

AST · строки 814–820

```
816 Если (WeakToolkit.IsValid())
818   Вызывает WeakToolkit.Pin()->ClearAll()
```

<a id="sym-864251"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnShowCompactEditorButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.cpp, строка 822 · function

```
FReply UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnShowCompactEditorButtonClicked()
```

AST · строки 822–832

```
824 Объявляет — const TSharedPtr<FDMXControlConsoleEditorToolkit> Toolkit = WeakToolkit.Pin();
825 Объявляет — UDMXControlConsole* ControlConsole = Toolkit.IsValid() ? Toolkit->GetControlConsole() : nullptr;
826 Если (ControlConsole)
828   Вызывает Toolkit->ShowCompactEditor()
831 Возвращает FReply::Handled()
```

<a id="sym-864252"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::FDMXControlConsoleEditorToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 32 · prototype

```
UE::DMX::Private::FDMXControlConsoleEditorToolbar::FDMXControlConsoleEditorToolbar(TSharedPtr<FDMXControlConsoleEditorToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0865.md#sym-864219)

Комментарий исходника

```
Constructor
```

<a id="sym-864253"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbar

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 35 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0865.md#sym-864220)

Комментарий исходника

```
Builds the toolbar
```

<a id="sym-864254"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GetFilterSearchBox

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 38 · function

```
const TSharedPtr<SFilterSearchBox> & UE::DMX::Private::FDMXControlConsoleEditorToolbar::GetFilterSearchBox() const
```

Границы Ctags · строки 38–38

```
38 Возвращает GlobalFilterSearchBox
```

<a id="sym-864255"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 42 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::BuildToolbarCallback(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0865.md#sym-864221)

Комментарий исходника

```
Callback, raised when the menu extender requests to build the toolbar
```

<a id="sym-864256"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateClearMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateClearMenuWidget()
```

[Разбор связанной реализации](symbols-0865.md#sym-864223)

Комментарий исходника

```
Generates a widget for the clear options
```

<a id="sym-864257"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateControlModeMenuWidget()
```

[Разбор связанной реализации](symbols-0865.md#sym-864224)

Комментарий исходника

```
Generates a widget to select the current control mode
```

<a id="sym-864258"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateViewModeMenuWidget()
```

[Разбор связанной реализации](symbols-0865.md#sym-864229)

Комментарий исходника

```
Generates a widget to select the current view mode
```

<a id="sym-864259"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateSelectionMenuWidget()
```

[Разбор связанной реализации](symbols-0865.md#sym-864233)

Комментарий исходника

```
Generates a widget for the selection options
```

<a id="sym-864260"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::DMX::Private::FDMXControlConsoleEditorToolbar::GenerateLayoutModeMenuWidget()
```

[Разбор связанной реализации](symbols-0865.md#sym-864235)

Комментарий исходника

```
Generates a widget to select the current layout mode
```

<a id="sym-864261"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::RestoreGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 60 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::RestoreGlobalFilter()
```

[Разбор связанной реализации](symbols-0865.md#sym-864237)

Комментарий исходника

```
Restores the global search filter text from Constrol Console Data
```

<a id="sym-864262"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 63 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0865.md#sym-864238)

Комментарий исходника

```
Called when the search text has changed
```

<a id="sym-864263"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSaveSearchButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 66 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSaveSearchButtonClicked(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0865.md#sym-864239)

Комментарий исходника

```
Called when the save search button is clicked
```

<a id="sym-864264"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCreateCustomTextFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 69 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

[Разбор связанной реализации](symbols-0865.md#sym-864240)

Комментарий исходника

```
Called to create a custom filter from the filtering data
```

<a id="sym-864265"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCancelCustomFilterWindowClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 72 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnCancelCustomFilterWindowClicked()
```

[Разбор связанной реализации](symbols-0865.md#sym-864241)

Комментарий исходника

```
Called when the cancel button in the custom filter window is clicked
```

<a id="sym-864266"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectedPortsChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 75 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectedPortsChanged()
```

[Разбор связанной реализации](symbols-0865.md#sym-864242)

Комментарий исходника

```
Called when the Port selection has changed
```

<a id="sym-864267"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsFilteredElementsAutoSelectChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 78 · prototype

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsFilteredElementsAutoSelectChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864243)

Комментарий исходника

```
Called to get the filtered Elements auto-selection state
```

<a id="sym-864268"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFilteredElementsAutoSelectStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 81 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFilteredElementsAutoSelectStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0865.md#sym-864244)

Комментарий исходника

```
Called to set the filtered Elements auto-selection state
```

<a id="sym-864269"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 84 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFaderGroupsViewModeSelected(const EDMXControlConsoleEditorViewMode ViewMode) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864245)

Комментарий исходника

```
Called when a Fader Groups view mode is selected
```

<a id="sym-864270"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 87 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnFadersViewModeSelected(const EDMXControlConsoleEditorViewMode ViewMode) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864246)

Комментарий исходника

```
Called when a Faders view mode is selected
```

<a id="sym-864271"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnLayoutModeSelected

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 90 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnLayoutModeSelected(const EDMXControlConsoleLayoutMode LayoutMode) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864247)

Комментарий исходника

```
Called when a Layout mode is selected
```

<a id="sym-864272"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 93 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleEditorToolbar::IsCurrentLayoutMode(const EDMXControlConsoleLayoutMode LayoutMode) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864248)

Комментарий исходника

```
True if the current layout mode matches the given one
```

<a id="sym-864273"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 96 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnSelectAll(bool bOnlyMatchingFilter=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864249)

Комментарий исходника

```
Called when a Selection option is selected
```

<a id="sym-864274"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 99 · prototype

```
void UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnClearAll()
```

[Разбор связанной реализации](symbols-0865.md#sym-864250)

Комментарий исходника

```
Called when the Control Console gets cleared
```

<a id="sym-864275"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnShowCompactEditorButtonClicked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsoleEditorToolbar.h, строка 102 · prototype

```
FReply UE::DMX::Private::FDMXControlConsoleEditorToolbar::OnShowCompactEditorButtonClicked()
```

[Разбор связанной реализации](symbols-0865.md#sym-864251)

Комментарий исходника

```
Called when the show compact editor button was clicked
```

<a id="sym-864276"></a>

## UE::DMX::FDMXControlConsolePhysicalUnitToUnitNameLabel::GetNameLabel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsolePhysicalUnitToUnitNameLabel.cpp, строка 7 · function

```
const FName & UE::DMX::FDMXControlConsolePhysicalUnitToUnitNameLabel::GetNameLabel(EDMXGDTFPhysicalUnit PhysicalUnit)
```

Возвращает результат PhysicalUnitToUnitNameLabelMap.FindChecked с аргументами PhysicalUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7–10

```
9 Возвращает PhysicalUnitToUnitNameLabelMap.FindChecked(PhysicalUnit)
```

<a id="sym-864277"></a>

## UE::DMX::FDMXControlConsolePhysicalUnitToUnitNameLabel::GetNameLabel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/DMXControlConsolePhysicalUnitToUnitNameLabel.h, строка 13 · prototype

```
const FName & UE::DMX::FDMXControlConsolePhysicalUnitToUnitNameLabel::GetNameLabel(EDMXGDTFPhysicalUnit PhysicalUnit)
```

[Разбор связанной реализации](symbols-0865.md#sym-864276)

Комментарий исходника

```
Returns the name label for the specified physical unit
```

<a id="sym-864278"></a>

## UDMXControlConsoleActorFactory::UDMXControlConsoleActorFactory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.cpp, строка 16 · function

```
UDMXControlConsoleActorFactory::UDMXControlConsoleActorFactory()
```

AST · строки 16–20

```
18 Записывает в DisplayName значение LOCTEXT("DMXControlConsoleActorFactoryDisplayName", "Control Console Actor")
19 Записывает в NewActorClass значение ADMXControlConsoleActor::StaticClass()
```

<a id="sym-864279"></a>

## UDMXControlConsoleActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.cpp, строка 22 · function

```
bool UDMXControlConsoleActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 22–34

```
24 Если (AssetData.IsValid())
26   Объявляет — const UClass* AssetClass = AssetData.GetClass();
27   Если (AssetClass && AssetClass == UDMXControlConsole::StaticClass())
29     Возвращает true
33 Возвращает false
```

<a id="sym-864280"></a>

## UDMXControlConsoleActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.cpp, строка 36 · function

```
AActor * UDMXControlConsoleActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

AST · строки 36–78

```
38 Объявляет — const UDMXControlConsole* ControlConsole = Cast<UDMXControlConsole>(Asset);
39 Если (!ControlConsole)
41   Возвращает nullptr
44 Если (InSpawnParams.ObjectFlags & RF_Transient)
47   Объявляет — FActorSpawnParameters SpawnInfo(InSpawnParams);
48   Записывает в SpawnInfo.OverrideLevel значение InLevel
49   Объявляет — AStaticMeshActor* DragActor = Cast<AStaticMeshActor>(InLevel->GetWorld()->SpawnActor(AStaticMeshActor::StaticClass(), &Transform, SpawnInfo));
50   Вызывает DragActor->GetStaticMeshComponent()->SetStaticMesh(Cast< UStaticMesh >(FSoftObjectPath(TEXT("StaticMesh'/Engine/EditorMeshes/EditorSphere.EditorSphere'")).TryLoad()))
51   Вызывает DragActor->SetActorScale3D(FVector(0.1f))
53   Возвращает DragActor
55 Иначе
57   Если (!InLevel)
59     Возвращает nullptr
62   Объявляет — UWorld* World = InLevel->GetWorld();
63   Если (!World)
65     Возвращает nullptr
68   Объявляет — ADMXControlConsoleActor* ControlConsoleActor = World->SpawnActor<ADMXControlConsoleActor>(ADMXControlConsoleActor::StaticClass());
69   Если (ControlConsoleActor)
71     Вызывает ControlConsoleActor->SetDMXControlConsoleData(ControlConsole->GetControlConsoleData())
73     Возвращает ControlConsoleActor
77 Возвращает nullptr
```

<a id="sym-864281"></a>

## UDMXControlConsoleActorFactory::UDMXControlConsoleActorFactory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.h, строка 24 · prototype

```
UDMXControlConsoleActorFactory::UDMXControlConsoleActorFactory()
```

[Разбор связанной реализации](symbols-0865.md#sym-864278)

Комментарий исходника

```
Constructor
```

<a id="sym-864282"></a>

## UDMXControlConsoleActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.h, строка 27 · prototype

```
bool UDMXControlConsoleActorFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0865.md#sym-864279)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-864283"></a>

## UDMXControlConsoleActorFactory::SpawnActor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleActorFactory.h, строка 28 · prototype

```
AActor * UDMXControlConsoleActorFactory::SpawnActor(UObject * Asset,ULevel * InLevel,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0865.md#sym-864280)

<a id="sym-864284"></a>

## UDMXControlConsoleFactory::UDMXControlConsoleFactory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.cpp, строка 15 · function

```
UDMXControlConsoleFactory::UDMXControlConsoleFactory()
```

AST · строки 15–20

```
17 Записывает в SupportedClass значение UDMXControlConsole::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-864285"></a>

## UDMXControlConsoleFactory::GetNewAssetThumbnailOverride

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.cpp, строка 22 · function

```
FName UDMXControlConsoleFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "DMXControlConsole.TabIcon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("DMXControlConsole.TabIcon")
```

<a id="sym-864286"></a>

## UDMXControlConsoleFactory::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.cpp, строка 27 · function

```
UObject * UDMXControlConsoleFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–31

```
29 Объявляет — UDMXControlConsole* DMXControlConsole = NewObject<UDMXControlConsole>(InParent, Name, Flags);
30 Возвращает DMXControlConsole
```

<a id="sym-864287"></a>

## UDMXControlConsoleFactory::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.cpp, строка 33 · function

```
uint32 UDMXControlConsoleFactory::GetMenuCategories() const
```

AST · строки 33–36

```
35 Возвращает (uint32)FDMXControlConsoleEditorModule::GetDMXEditorAssetCategory()
```

<a id="sym-864288"></a>

## UDMXControlConsoleFactory::CreateConsoleAssetFromData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.cpp, строка 38 · function

```
UDMXControlConsole * UDMXControlConsoleFactory::CreateConsoleAssetFromData(const FString & SavePackagePath,const FString & SaveAssetName,UDMXControlConsoleData * SourceConsoleData) const
```

AST · строки 38–68

```
40 Если (!ensureMsgf(FPackageName::IsValidLongPackageName(SavePackagePath / SaveAssetName), TEXT("Invalid package name when trying to create Control Console asset. Failed to create asset.")))
42   Возвращает nullptr
45 Объявляет — const FString PackageName = SavePackagePath / SaveAssetName;
46 Объявляет — UPackage* Package = CreatePackage(*PackageName);
47 Вызывает check(Package)
48 Вызывает Package->FullyLoad()
50 Объявляет — UDMXControlConsole* NewConsole = NewObject<UDMXControlConsole>(Package, FName(SaveAssetName), RF_Public | RF_Standalone | RF_Transactional);
51 Если (SourceConsoleData)
53   Вызывает NewConsole->CopyControlConsoleData(SourceConsoleData)
56 Объявляет — constexpr bool bCheckDirty = false;
57 Объявляет — constexpr bool bPromptToSave = false;
58 Объявляет — FEditorFileUtils::EPromptReturnCode PromptReturnCode = FEditorFileUtils::PromptForCheckoutAndSave({ NewConsole->GetPackage() }, bCheckDirty, bPromptToSave);
59 Если (PromptReturnCode != FEditorFileUtils::EPromptReturnCode::PR_Success)
61   Возвращает nullptr
64 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
65 Вызывает FAssetRegistryModule::AssetCreated(NewConsole)
67 Возвращает NewConsole
```

<a id="sym-864289"></a>

## UDMXControlConsoleFactory::UDMXControlConsoleFactory

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 22 · prototype

```
UDMXControlConsoleFactory::UDMXControlConsoleFactory()
```

[Разбор связанной реализации](symbols-0865.md#sym-864284)

Комментарий исходника

```
Constructor
```

<a id="sym-864290"></a>

## UDMXControlConsoleFactory::GetDisplayName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 25 · function

```
FText UDMXControlConsoleFactory::GetDisplayName() const
```

AST · строки 25–25

```
25 Возвращает FText::FromString(TEXT("DMX Control Console"))
```

<a id="sym-864291"></a>

## UDMXControlConsoleFactory::GetNewAssetThumbnailOverride

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 26 · prototype

```
FName UDMXControlConsoleFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864285)

<a id="sym-864292"></a>

## UDMXControlConsoleFactory::FactoryCreateNew

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 27 · prototype

```
UObject * UDMXControlConsoleFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0865.md#sym-864286)

<a id="sym-864293"></a>

## UDMXControlConsoleFactory::GetMenuCategories

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 28 · prototype

```
uint32 UDMXControlConsoleFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864287)

<a id="sym-864294"></a>

## UDMXControlConsoleFactory::CreateConsoleAssetFromData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Factories/DMXControlConsoleFactory.h, строка 39 · prototype

```
UDMXControlConsole * UDMXControlConsoleFactory::CreateConsoleAssetFromData(const FString & SavePackagePath,const FString & SaveAssetName,UDMXControlConsoleData * SourceConsoleData) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864288)

Комментарий исходника

```
Creates a new Control Console asset from provided source control console in desired package name.

@param SavePackagePath				The package path
@param SaveAssetName					The desired asset name
@param SourceControlConsole			The control console copied into the new console
@return								The newly created console, or nullptr if no console could be created
```

<a id="sym-864295"></a>

## UDMXControlConsoleCellAttributeController::GetOwnerFaderGroupControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.cpp, строка 9 · function

```
UDMXControlConsoleFaderGroupController & UDMXControlConsoleCellAttributeController::GetOwnerFaderGroupControllerChecked() const
```

Границы Ctags · строки 9–13

```
11 Объявляет — const UDMXControlConsoleMatrixCellController& OwnerMatrixCellController = GetOwnerMatrixCellControllerChecked();
12 Возвращает OwnerMatrixCellController.GetOwnerFaderGroupControllerChecked()
```

<a id="sym-864296"></a>

## UDMXControlConsoleCellAttributeController::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.cpp, строка 15 · function

```
int32 UDMXControlConsoleCellAttributeController::GetIndex() const
```

AST · строки 15–22

```
17 Объявляет — const UDMXControlConsoleMatrixCellController& OwnerMatrixCellController = GetOwnerMatrixCellControllerChecked();
19 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*> Controllers = OwnerMatrixCellController.GetCellAttributeControllers();
20 Объявляет — const int32 Index = Controllers.IndexOfByKey(this);
21 Возвращает Index
```

<a id="sym-864297"></a>

## UDMXControlConsoleCellAttributeController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.cpp, строка 24 · function

```
void UDMXControlConsoleCellAttributeController::Destroy()
```

AST · строки 24–33

```
26 Вызывает ClearElements()
28 Объявляет — UDMXControlConsoleMatrixCellController& OwnerMatrixCellController = GetOwnerMatrixCellControllerChecked();
30 Вызывает OwnerMatrixCellController.PreEditChange(UDMXControlConsoleMatrixCellController::StaticClass()->FindPropertyByName(UDMXControlConsoleMatrixCellController::GetCellAttributeControllersPropertyName()))
31 Вызывает OwnerMatrixCellController.DeleteCellAttributeController(this)
32 Вызывает OwnerMatrixCellController.PostEditChange()
```

<a id="sym-864298"></a>

## UDMXControlConsoleCellAttributeController::GetOwnerMatrixCellControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.cpp, строка 35 · function

```
UDMXControlConsoleMatrixCellController & UDMXControlConsoleCellAttributeController::GetOwnerMatrixCellControllerChecked() const
```

Границы Ctags · строки 35–41

```
37 Объявляет — UDMXControlConsoleMatrixCellController* OwnerMatrixCellController = Cast<UDMXControlConsoleMatrixCellController>(GetOuter());
38 Вызывает checkf(OwnerMatrixCellController, TEXT("Invalid outer for '%s', cannot get controller owner correctly."), *GetName())
40 Возвращает *OwnerMatrixCellController
```

<a id="sym-864299"></a>

## UDMXControlConsoleCellAttributeController::GetOwnerFaderGroupControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.h, строка 22 · prototype

```
UDMXControlConsoleFaderGroupController & UDMXControlConsoleCellAttributeController::GetOwnerFaderGroupControllerChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864295)

Комментарий исходника

```
~ Being UDMXControlConsoleElementController interface
```

<a id="sym-864300"></a>

## UDMXControlConsoleCellAttributeController::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.h, строка 23 · prototype

```
int32 UDMXControlConsoleCellAttributeController::GetIndex() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864296)

<a id="sym-864301"></a>

## UDMXControlConsoleCellAttributeController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.h, строка 24 · prototype

```
void UDMXControlConsoleCellAttributeController::Destroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864297)

<a id="sym-864302"></a>

## UDMXControlConsoleCellAttributeController::GetOwnerMatrixCellControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleCellAttributeController.h, строка 28 · prototype

```
UDMXControlConsoleMatrixCellController & UDMXControlConsoleCellAttributeController::GetOwnerMatrixCellControllerChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864298)

Комментарий исходника

```
Returns the Matrix Cell Controller this Controller resides in
```

<a id="sym-864303"></a>

## UDMXControlConsoleElementController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 19 · function

```
void UDMXControlConsoleElementController::Possess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

AST · строки 19–37

```
21 Если (!InElement)
23   Завершает вызов без значения
26 Объявляет — UDMXControlConsoleElementController* OldController = Cast<UDMXControlConsoleElementController>(InElement->GetElementController());
27 Если (OldController == this)
29   Завершает вызов без значения
32 Вызывает InElement->SetElementController(this)
33 Если (!Elements.Contains(InElement))
35   Вызывает Elements.AddUnique(InElement)
```

<a id="sym-864304"></a>

## UDMXControlConsoleElementController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 39 · function

```
void UDMXControlConsoleElementController::Possess(TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements)
```

AST · строки 39–65

```
41 Вызывает InElements.RemoveAll([this](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { if (Element) { const UDMXControlConsoleElementController* OldController = Cast<UDMXControlConsoleElementController>(Element->GetElementController()); return OldController == this; } return true; })
51 Если (!InElements.IsEmpty())
53   Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : InElements)
55     Если (!Element)
57       Переходит к следующей итерации — continue;
60     Вызывает Element->SetElementController(this)
63   Вызывает Elements.Append(InElements)
```

<a id="sym-864305"></a>

## UDMXControlConsoleElementController::Possess::__anonb66fd0f60102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 42 · function

```
UDMXControlConsoleElementController::Possess::__anonb66fd0f60102(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — [this]
43 Если (Element)
45   Объявляет — const UDMXControlConsoleElementController* OldController = Cast<UDMXControlConsoleElementController>(Element->GetElementController());
46   Возвращает OldController == this
48 Возвращает true
```

<a id="sym-864306"></a>

## UDMXControlConsoleElementController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 67 · function

```
void UDMXControlConsoleElementController::UnPossess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

AST · строки 67–76

```
69 Если (!InElement || !Elements.Contains(InElement))
71   Завершает вызов без значения
74 Вызывает InElement->SetElementController(nullptr)
75 Вызывает Elements.Remove(InElement)
```

<a id="sym-864307"></a>

## UDMXControlConsoleElementController::ClearElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 78 · function

```
void UDMXControlConsoleElementController::ClearElements()
```

AST · строки 78–88

```
80 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
82   Если (Element)
84     Вызывает Element->SetElementController(nullptr)
87 Вызывает Elements.Reset()
```

<a id="sym-864308"></a>

## UDMXControlConsoleElementController::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 90 · function

```
void UDMXControlConsoleElementController::SortElementsByStartingAddress()
```

AST · строки 90–105

```
92 Вызывает Algo::Sort(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemA, const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemB) { if (!ItemA || !ItemB) { return false; } const int32 StartingAddressA = ItemA->GetStartingAddress(); const int32 StartingAddressB = ItemB->GetStartingAddress(); return StartingAddressA < StartingAddressB; })
```

<a id="sym-864309"></a>

## UDMXControlConsoleElementController::SortElementsByStartingAddress::__anonb66fd0f60202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 94 · function

```
UDMXControlConsoleElementController::SortElementsByStartingAddress::__anonb66fd0f60202(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemA, const TScriptInterface<IDMXControlConsoleFaderGroupElement>& ItemB)
```

Лямбда AST · строки 94–104

```
93 Захват лямбды — []
95 Если (!ItemA || !ItemB)
97   Возвращает false
100 Объявляет — const int32 StartingAddressA = ItemA->GetStartingAddress();
101 Объявляет — const int32 StartingAddressB = ItemB->GetStartingAddress();
103 Возвращает StartingAddressA < StartingAddressB
```

<a id="sym-864310"></a>

## UDMXControlConsoleElementController::GetOwnerFaderGroupControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 107 · function

```
UDMXControlConsoleFaderGroupController & UDMXControlConsoleElementController::GetOwnerFaderGroupControllerChecked() const
```

Границы Ctags · строки 107–113

```
109 Объявляет — UDMXControlConsoleFaderGroupController* Outer = Cast<UDMXControlConsoleFaderGroupController>(GetOuter());
110 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get controller owner correctly."), *GetName())
112 Возвращает *Outer
```

<a id="sym-864311"></a>

## UDMXControlConsoleElementController::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 115 · function

```
int32 UDMXControlConsoleElementController::GetIndex() const
```

AST · строки 115–122

```
117 Объявляет — const UDMXControlConsoleFaderGroupController& OwnerFaderGroupController = GetOwnerFaderGroupControllerChecked();
119 Объявляет — const TArray<UDMXControlConsoleElementController*> ElementControllers = OwnerFaderGroupController.GetElementControllers();
120 Объявляет — const int32 Index = ElementControllers.IndexOfByKey(this);
121 Возвращает Index
```

<a id="sym-864312"></a>

## UDMXControlConsoleElementController::GetFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 124 · function

```
TArray<UDMXControlConsoleFaderBase * > UDMXControlConsoleElementController::GetFaders() const
```

AST · строки 124–138

```
126 Объявляет — TArray<UDMXControlConsoleFaderBase*> Faders;
127 Вызывает Algo::TransformIf(Elements, Faders, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return IsValid(Cast<UDMXControlConsoleFaderBase>(Element.GetObject())); }, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Cast<UDMXControlConsoleFaderBase>(Element.GetObject()); })
137 Возвращает Faders
```

<a id="sym-864313"></a>

## UDMXControlConsoleElementController::GetFaders::__anonb66fd0f60302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 129 · function

```
UDMXControlConsoleElementController::GetFaders::__anonb66fd0f60302(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Возвращает IsValid(Cast<UDMXControlConsoleFaderBase>(Element.GetObject()))
```

<a id="sym-864314"></a>

## UDMXControlConsoleElementController::GetFaders::__anonb66fd0f60402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 133 · function

```
UDMXControlConsoleElementController::GetFaders::__anonb66fd0f60402(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает Cast<UDMXControlConsoleFaderBase>(Element.GetObject())
```

<a id="sym-864315"></a>

## UDMXControlConsoleElementController::GenerateUserNameByElementsNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 140 · function

```
FString UDMXControlConsoleElementController::GenerateUserNameByElementsNames() const
```

AST · строки 140–165

```
142 Объявляет — FString NewName = TEXT("");
143 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
145   Если (!Element)
147     Переходит к следующей итерации — continue;
150   Объявляет — const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
151   Объявляет — const FString ElementName = Fader ? Fader->GetFaderName() : FString();
152   Если (NewName.Contains(ElementName))
154     Переходит к следующей итерации — continue;
157   Вызывает NewName.Append(ElementName)
158   Если (Elements.Last() != Element)
160     Вызывает NewName.Append(TEXT("_"))
164 Возвращает NewName
```

<a id="sym-864316"></a>

## UDMXControlConsoleElementController::SetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 167 · function

```
void UDMXControlConsoleElementController::SetUserName(const FString & NewName)
```

Выполняет присваивание UserName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в UserName значение NewName
```

<a id="sym-864317"></a>

## UDMXControlConsoleElementController::SetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 172 · function

```
void UDMXControlConsoleElementController::SetValue(float NewValue,bool bSyncElements)
```

AST · строки 172–192

```
174 Записывает в Value значение FMath::Clamp(NewValue, MinValue, MaxValue)
176 Если (bSyncElements)
178   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = GetFaders();
179   Перебор — for (TWeakObjectPtr<UDMXControlConsoleFaderBase> Fader : Faders)
181     Если (!Fader.IsValid())
183       Переходит к следующей итерации — continue;
186     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
187     Объявляет — const uint32 ValueRange = static_cast<uint32>(FMath::Pow(2.f, 8.f * NumChannels) - 1);
188     Объявляет — const uint32 NewFaderValue = static_cast<uint32>(FMath::RoundToInt(ValueRange * Value));
189     Вызывает Fader->SetValue(NewFaderValue)
```

<a id="sym-864318"></a>

## UDMXControlConsoleElementController::SetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 194 · function

```
void UDMXControlConsoleElementController::SetMinValue(float NewMinValue,bool bSyncElements)
```

AST · строки 194–215

```
196 Записывает в MinValue значение FMath::Clamp(NewMinValue, 0.f, MaxValue)
197 Записывает в Value значение FMath::Clamp(Value, MinValue, MaxValue)
199 Если (bSyncElements)
201   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = GetFaders();
202   Перебор — for (TWeakObjectPtr<UDMXControlConsoleFaderBase> Fader : Faders)
204     Если (!Fader.IsValid())
206       Переходит к следующей итерации — continue;
209     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
210     Объявляет — const uint32 ValueRange = static_cast<uint32>(FMath::Pow(2.f, 8.f * NumChannels) - 1);
211     Объявляет — const uint32 NewFaderMinValue = static_cast<uint32>(FMath::RoundToInt((ValueRange * MinValue)));
212     Вызывает Fader->SetMinValue(NewFaderMinValue)
```

<a id="sym-864319"></a>

## UDMXControlConsoleElementController::SetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 217 · function

```
void UDMXControlConsoleElementController::SetMaxValue(float NewMaxValue,bool bSyncElements)
```

AST · строки 217–238

```
219 Записывает в MaxValue значение FMath::Clamp(NewMaxValue, MinValue, 1.f)
220 Записывает в Value значение FMath::Clamp(Value, MinValue, MaxValue)
222 Если (bSyncElements)
224   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = GetFaders();
225   Перебор — for (TWeakObjectPtr<UDMXControlConsoleFaderBase> Fader : Faders)
227     Если (!Fader.IsValid())
229       Переходит к следующей итерации — continue;
232     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
233     Объявляет — const uint32 ValueRange = static_cast<uint32>(FMath::Pow(2.f, 8.f * NumChannels) - 1);
234     Объявляет — const uint32 NewFaderMaxValue = static_cast<uint32>(FMath::RoundToInt(ValueRange * MaxValue));
235     Вызывает Fader->SetMaxValue(NewFaderMaxValue)
```

<a id="sym-864320"></a>

## UDMXControlConsoleElementController::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 240 · function

```
void UDMXControlConsoleElementController::ResetToDefault()
```

AST · строки 240–275

```
242 Если (Elements.IsEmpty())
244   Завершает вызов без значения
247 Вызывает SetMinValue(0.f)
248 Вызывает SetMaxValue(1.f)
250 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
252   Если (!Element)
254     Переходит к следующей итерации — continue;
257   Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
258   Если (!Fader)
260     Переходит к следующей итерации — continue;
263   Вызывает Fader->ResetToDefault()
266   Если (Elements.IndexOfByKey(Element) == 0)
268     Объявляет — const uint8 NumBytes = static_cast<uint8>(Fader->GetDataType()) + 1;
269     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumBytes) - 1;
270     Объявляет — const float NormalizedValue = Fader->GetValue() / ValueRange;
272     Вызывает SetValue(NormalizedValue)
```

<a id="sym-864321"></a>

## UDMXControlConsoleElementController::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 277 · function

```
void UDMXControlConsoleElementController::SetLocked(bool bLock)
```

AST · строки 277–292

```
279 Записывает в bIsLocked значение bLock
281 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = GetFaders();
282 Перебор — for (TWeakObjectPtr<UDMXControlConsoleFaderBase> Fader : Faders)
284   Если (!Fader.IsValid())
286     Переходит к следующей итерации — continue;
289   Вызывает Fader->Modify()
290   Вызывает Fader->SetLocked(bIsLocked)
```

<a id="sym-864322"></a>

## UDMXControlConsoleElementController::IsActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 294 · function

```
bool UDMXControlConsoleElementController::IsActive() const
```

AST · строки 294–297

```
296 Возвращает GetOwnerFaderGroupControllerChecked().IsActive()
```

<a id="sym-864323"></a>

## UDMXControlConsoleElementController::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 299 · function

```
bool UDMXControlConsoleElementController::IsMatchingFilter() const
```

AST · строки 299–308

```
301 Объявляет — const bool bIsAnyElementMatchingFilter = Algo::AnyOf(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element && Element->IsMatchingFilter(); });
307 Возвращает bIsAnyElementMatchingFilter
```

<a id="sym-864324"></a>

## UDMXControlConsoleElementController::IsMatchingFilter::__anonb66fd0f60502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 303 · function

```
UDMXControlConsoleElementController::IsMatchingFilter::__anonb66fd0f60502(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — []
304 Возвращает Element && Element->IsMatchingFilter()
```

<a id="sym-864325"></a>

## UDMXControlConsoleElementController::IsInActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 310 · function

```
bool UDMXControlConsoleElementController::IsInActiveLayout() const
```

AST · строки 310–314

```
312 Объявляет — UDMXControlConsoleFaderGroupController& OwnerFaderGroupController = GetOwnerFaderGroupControllerChecked();
313 Возвращает OwnerFaderGroupController.IsInActiveLayout()
```

<a id="sym-864326"></a>

## UDMXControlConsoleElementController::GetEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 316 · function

```
ECheckBoxState UDMXControlConsoleElementController::GetEnabledState() const
```

AST · строки 316–338

```
318 Объявляет — const bool bAreAllElementsEnabled = Algo::AllOf(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject()); return Fader && Fader->IsEnabled(); });
325 Если (bAreAllElementsEnabled)
327   Возвращает ECheckBoxState::Checked
330 Объявляет — const bool bIsAnyElementEnabled = Algo::AnyOf(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject()); return Fader && Fader->IsEnabled(); });
337 Возвращает bIsAnyElementEnabled ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked
```

<a id="sym-864327"></a>

## UDMXControlConsoleElementController::GetEnabledState::__anonb66fd0f60602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 320 · function

```
UDMXControlConsoleElementController::GetEnabledState::__anonb66fd0f60602(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — []
321 Объявляет — const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
322 Возвращает Fader && Fader->IsEnabled()
```

<a id="sym-864328"></a>

## UDMXControlConsoleElementController::GetEnabledState::__anonb66fd0f60702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 332 · function

```
UDMXControlConsoleElementController::GetEnabledState::__anonb66fd0f60702(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — []
333 Объявляет — const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
334 Возвращает Fader && Fader->IsEnabled()
```

<a id="sym-864329"></a>

## UDMXControlConsoleElementController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 340 · function

```
void UDMXControlConsoleElementController::Destroy()
```

AST · строки 340–349

```
342 Вызывает ClearElements()
344 Объявляет — UDMXControlConsoleFaderGroupController& OwnerFaderGroupController = GetOwnerFaderGroupControllerChecked();
346 Вызывает OwnerFaderGroupController.PreEditChange(UDMXControlConsoleFaderGroupController::StaticClass()->FindPropertyByName(UDMXControlConsoleFaderGroupController::GetElementControllersPropertyName()))
347 Вызывает OwnerFaderGroupController.DeleteElementController(this)
348 Вызывает OwnerFaderGroupController.PostEditChange()
```

<a id="sym-864330"></a>

## UDMXControlConsoleElementController::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 351 · function

```
void UDMXControlConsoleElementController::PostInitProperties()
```

AST · строки 351–361

```
353 Вызывает Super::PostInitProperties()
355 Записывает в UserName значение GetName()
357 Если (!ADMXControlConsoleActor::GetOnControlConsoleReset().IsBoundToObject(this))
359   Вызывает ADMXControlConsoleActor::GetOnControlConsoleReset().AddUObject(this, &UDMXControlConsoleElementController::UpdateControllerValueByElements)
```

<a id="sym-864331"></a>

## UDMXControlConsoleElementController::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 363 · function

```
void UDMXControlConsoleElementController::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 363–379

```
365 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
367 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
368 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, FloatOscillatorClass))
370   Если (UClass* StrongFloatOscillatorClass = FloatOscillatorClass.Get())
372     Записывает в FloatOscillator значение NewObject<UDMXControlConsoleFloatOscillator>(this, StrongFloatOscillatorClass, NAME_None, RF_Transactional | RF_Public)
374   Иначе
376     Записывает в FloatOscillator значение nullptr
```

<a id="sym-864332"></a>

## UDMXControlConsoleElementController::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 381 · function

```
void UDMXControlConsoleElementController::Tick(float DeltaTime)
```

AST · строки 381–389

```
383 Если (FloatOscillator)
385   Объявляет — const float ValueRange = MaxValue - MinValue;
386   Объявляет — const float NewValue = FMath::Clamp(MinValue + FloatOscillator->GetNormalizedValue(DeltaTime) * ValueRange, MinValue, MaxValue);
387   Вызывает SetValue(NewValue)
```

<a id="sym-864333"></a>

## UDMXControlConsoleElementController::IsTickable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 391 · function

```
bool UDMXControlConsoleElementController::IsTickable() const
```

AST · строки 391–397

```
393 Возвращает !bIsLocked && FloatOscillator && IsInActiveLayout()
```

<a id="sym-864334"></a>

## UDMXControlConsoleElementController::GetStatId

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 399 · function

```
TStatId UDMXControlConsoleElementController::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDMXControlConsoleElementController, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDMXControlConsoleElementController, STATGROUP_Tickables)
```

<a id="sym-864335"></a>

## UDMXControlConsoleElementController::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 404 · function

```
ETickableTickType UDMXControlConsoleElementController::GetTickableTickType() const
```

AST · строки 404–407

```
406 Возвращает ETickableTickType::Conditional
```

<a id="sym-864336"></a>

## UDMXControlConsoleElementController::UpdateControllerValueByElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.cpp, строка 409 · function

```
void UDMXControlConsoleElementController::UpdateControllerValueByElements()
```

AST · строки 409–425

```
411 Если (Elements.IsEmpty())
413   Завершает вызов без значения
416 Если (const UDMXControlConsoleFaderBase* FirstFader = Cast<UDMXControlConsoleFaderBase>(Elements[0].GetObject()))
418   Объявляет — const uint8 NumBytes = static_cast<uint8>(FirstFader->GetDataType()) + 1;
419   Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumBytes) - 1;
420   Объявляет — const float NormalizedValue = FirstFader->GetValue() / ValueRange;
422   Объявляет — constexpr bool bSyncElements = false;
423   Вызывает SetValue(NormalizedValue, bSyncElements)
```

<a id="sym-864337"></a>

## UDMXControlConsoleElementController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 30 · prototype

```
void UDMXControlConsoleElementController::Possess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

[Разбор связанной реализации](symbols-0865.md#sym-864303)

Комментарий исходника

```
Possesses the given Element. An Element Controller can possess more than one Element at once.
```

<a id="sym-864338"></a>

## UDMXControlConsoleElementController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 33 · prototype

```
void UDMXControlConsoleElementController::Possess(TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements)
```

[Разбор связанной реализации](symbols-0865.md#sym-864304)

Комментарий исходника

```
Possesses the given array of Elements. An Element Controller can possess more than one Element at once.
```

<a id="sym-864339"></a>

## UDMXControlConsoleElementController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 36 · prototype

```
void UDMXControlConsoleElementController::UnPossess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

[Разбор связанной реализации](symbols-0865.md#sym-864306)

Комментарий исходника

```
Unpossesses the given Element, if valid
```

<a id="sym-864340"></a>

## UDMXControlConsoleElementController::ClearElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 39 · prototype

```
void UDMXControlConsoleElementController::ClearElements()
```

[Разбор связанной реализации](symbols-0865.md#sym-864307)

Комментарий исходника

```
Clears all the Elements in this Controller
```

<a id="sym-864341"></a>

## UDMXControlConsoleElementController::SortElementsByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 42 · prototype

```
void UDMXControlConsoleElementController::SortElementsByStartingAddress()
```

[Разбор связанной реализации](symbols-0865.md#sym-864308)

Комментарий исходника

```
Sorts all the Elements in this Controller by their starting address
```

<a id="sym-864342"></a>

## UDMXControlConsoleElementController::GetOwnerFaderGroupControllerChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 45 · prototype

```
UDMXControlConsoleFaderGroupController & UDMXControlConsoleElementController::GetOwnerFaderGroupControllerChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864310)

Комментарий исходника

```
Returns the Fader Group Controller this Controller resides in
```

<a id="sym-864343"></a>

## UDMXControlConsoleElementController::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 48 · prototype

```
int32 UDMXControlConsoleElementController::GetIndex() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864311)

Комментарий исходника

```
Returns the index of the Controller in the owner Fader Group Controller
```

<a id="sym-864344"></a>

## UDMXControlConsoleElementController::GetElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 51 · function

```
const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> & UDMXControlConsoleElementController::GetElements() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Elements
```

<a id="sym-864345"></a>

## UDMXControlConsoleElementController::GetFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 54 · prototype

```
TArray<UDMXControlConsoleFaderBase * > UDMXControlConsoleElementController::GetFaders() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864312)

Комментарий исходника

```
Gets the array of Faders in this Controller
```

<a id="sym-864346"></a>

## UDMXControlConsoleElementController::GetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 57 · function

```
const FString & UDMXControlConsoleElementController::GetUserName() const
```

Границы Ctags · строки 57–57

```
57 Возвращает UserName
```

<a id="sym-864347"></a>

## UDMXControlConsoleElementController::GenerateUserNameByElementsNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 60 · prototype

```
FString UDMXControlConsoleElementController::GenerateUserNameByElementsNames() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864315)

Комментарий исходника

```
Generates a string using the names of all the Elements in the Controller
```

<a id="sym-864348"></a>

## UDMXControlConsoleElementController::SetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 63 · prototype

```
void UDMXControlConsoleElementController::SetUserName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0865.md#sym-864316)

Комментарий исходника

```
Sets the name of the Controller
```

<a id="sym-864349"></a>

## UDMXControlConsoleElementController::GetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 66 · function

```
float UDMXControlConsoleElementController::GetValue() const
```

AST · строки 66–66

```
66 Возвращает Value
```

<a id="sym-864350"></a>

## UDMXControlConsoleElementController::SetValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 69 · prototype

```
void UDMXControlConsoleElementController::SetValue(float NewValue,bool bSyncElements=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864317)

Комментарий исходника

```
Sets the value of the Controller and all its Elements
```

<a id="sym-864351"></a>

## UDMXControlConsoleElementController::GetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 72 · function

```
float UDMXControlConsoleElementController::GetMinValue() const
```

AST · строки 72–72

```
72 Возвращает MinValue
```

<a id="sym-864352"></a>

## UDMXControlConsoleElementController::SetMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 75 · prototype

```
void UDMXControlConsoleElementController::SetMinValue(float NewMinValue,bool bSyncElements=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864318)

Комментарий исходника

```
Sets the min value of the Controller and all its Elements
```

<a id="sym-864353"></a>

## UDMXControlConsoleElementController::GetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 78 · function

```
float UDMXControlConsoleElementController::GetMaxValue() const
```

AST · строки 78–78

```
78 Возвращает MaxValue
```

<a id="sym-864354"></a>

## UDMXControlConsoleElementController::SetMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 81 · prototype

```
void UDMXControlConsoleElementController::SetMaxValue(float NewMaxValue,bool bSyncElements=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864319)

Комментарий исходника

```
Sets the max value of the Controller and all its Elements
```

<a id="sym-864355"></a>

## UDMXControlConsoleElementController::ResetToDefault

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 84 · prototype

```
void UDMXControlConsoleElementController::ResetToDefault()
```

[Разбор связанной реализации](symbols-0865.md#sym-864320)

Комментарий исходника

```
Resets all the Elements in this Controller to their default attribute values
```

<a id="sym-864356"></a>

## UDMXControlConsoleElementController::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 87 · prototype

```
void UDMXControlConsoleElementController::SetLocked(bool bLock)
```

[Разбор связанной реализации](symbols-0865.md#sym-864321)

Комментарий исходника

```
Sets the lock state of this Controller
```

<a id="sym-864357"></a>

## UDMXControlConsoleElementController::IsActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 90 · prototype

```
bool UDMXControlConsoleElementController::IsActive() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864322)

Комментарий исходника

```
Gets the activity state of the Controller
```

<a id="sym-864358"></a>

## UDMXControlConsoleElementController::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 93 · prototype

```
bool UDMXControlConsoleElementController::IsMatchingFilter() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864323)

Комментарий исходника

```
True if any of the Elements in the Controller matches the Control Console filtering system
```

<a id="sym-864359"></a>

## UDMXControlConsoleElementController::IsInActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 96 · prototype

```
bool UDMXControlConsoleElementController::IsInActiveLayout() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864325)

Комментарий исходника

```
True if the Controller is in the currently active layout
```

<a id="sym-864360"></a>

## UDMXControlConsoleElementController::GetEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 99 · prototype

```
ECheckBoxState UDMXControlConsoleElementController::GetEnabledState() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864326)

Комментарий исходника

```
Gets the enable state of the controller according to the possesed fader groups
```

<a id="sym-864361"></a>

## UDMXControlConsoleElementController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 102 · prototype

```
void UDMXControlConsoleElementController::Destroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864329)

Комментарий исходника

```
Destroys the Controller
```

<a id="sym-864362"></a>

## UDMXControlConsoleElementController::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 105 · prototype

```
void UDMXControlConsoleElementController::PostInitProperties()
```

[Разбор связанной реализации](symbols-0865.md#sym-864330)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-864363"></a>

## UDMXControlConsoleElementController::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 106 · prototype

```
void UDMXControlConsoleElementController::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0865.md#sym-864331)

<a id="sym-864364"></a>

## UDMXControlConsoleElementController::GetUserNamePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 110 · function

```
FName UDMXControlConsoleElementController::GetUserNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, UserName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, UserName)
```

<a id="sym-864365"></a>

## UDMXControlConsoleElementController::GetValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 111 · function

```
FName UDMXControlConsoleElementController::GetValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, Value)
```

<a id="sym-864366"></a>

## UDMXControlConsoleElementController::GetMinValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 112 · function

```
FName UDMXControlConsoleElementController::GetMinValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, MinValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, MinValue)
```

<a id="sym-864367"></a>

## UDMXControlConsoleElementController::GetMaxValuePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 113 · function

```
FName UDMXControlConsoleElementController::GetMaxValuePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, MaxValue)
```

<a id="sym-864368"></a>

## UDMXControlConsoleElementController::GetElementsPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 114 · function

```
FName UDMXControlConsoleElementController::GetElementsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, Elements)
```

<a id="sym-864369"></a>

## UDMXControlConsoleElementController::GetFloatOscillatorClassPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 115 · function

```
FName UDMXControlConsoleElementController::GetFloatOscillatorClassPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, FloatOscillatorClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, FloatOscillatorClass)
```

<a id="sym-864370"></a>

## UDMXControlConsoleElementController::GetFloatOscillatorPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 116 · function

```
FName UDMXControlConsoleElementController::GetFloatOscillatorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleElementController, FloatOscillator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleElementController, FloatOscillator)
```

<a id="sym-864371"></a>

## UDMXControlConsoleElementController::Tick

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 120 · prototype

```
void UDMXControlConsoleElementController::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0865.md#sym-864332)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-864372"></a>

## UDMXControlConsoleElementController::IsTickable

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 121 · prototype

```
bool UDMXControlConsoleElementController::IsTickable() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864333)

<a id="sym-864373"></a>

## UDMXControlConsoleElementController::IsTickableInEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 122 · function

```
bool UDMXControlConsoleElementController::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-864374"></a>

## UDMXControlConsoleElementController::GetTickableTickType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 123 · prototype

```
ETickableTickType UDMXControlConsoleElementController::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864335)

<a id="sym-864375"></a>

## UDMXControlConsoleElementController::GetStatId

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 124 · prototype

```
TStatId UDMXControlConsoleElementController::GetStatId() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864334)

<a id="sym-864376"></a>

## UDMXControlConsoleElementController::UpdateControllerValueByElements

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleElementController.h, строка 137 · prototype

```
void UDMXControlConsoleElementController::UpdateControllerValueByElements()
```

[Разбор связанной реализации](symbols-0865.md#sym-864336)

Комментарий исходника

```
Updates the value of the Controller according to its Elements
```

<a id="sym-864377"></a>

## UDMXControlConsoleFaderGroupController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 27 · function

```
void UDMXControlConsoleFaderGroupController::Possess(UDMXControlConsoleFaderGroup * InFaderGroup)
```

AST · строки 27–50

```
29 Если (!InFaderGroup)
31   Завершает вызов без значения
34 Объявляет — UDMXControlConsoleFaderGroupController* OldController = Cast<UDMXControlConsoleFaderGroupController>(InFaderGroup->GetFaderGroupController());
35 Если (OldController == this)
37   Завершает вызов без значения
40 Вызывает InFaderGroup->SetFaderGroupController(this)
41 Если (!InFaderGroup->GetOnFixturePatchChanged().IsBoundToObject(this))
43   Вызывает InFaderGroup->GetOnFixturePatchChanged().AddUObject(this, &UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged)
46 Вызывает GenerateElementControllers(InFaderGroup)
48 Вызывает FaderGroups.AddUnique(InFaderGroup)
49 Вызывает SyncControllerEditorColor()
```

<a id="sym-864378"></a>

## UDMXControlConsoleFaderGroupController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 52 · function

```
void UDMXControlConsoleFaderGroupController::Possess(TArray<UDMXControlConsoleFaderGroup * > InFaderGroups)
```

AST · строки 52–78

```
54 Вызывает InFaderGroups.RemoveAll([this](const UDMXControlConsoleFaderGroup* FaderGroup) { if (FaderGroup) { const UDMXControlConsoleFaderGroupController* OldController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController()); return OldController == this; } return true; })
64 Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : InFaderGroups)
66   Если (!FaderGroup)
68     Переходит к следующей итерации — continue;
71   Вызывает FaderGroup->SetFaderGroupController(this)
72   Вызывает FaderGroup->GetOnFixturePatchChanged().AddUObject(this, &UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged)
73   Вызывает GenerateElementControllers(FaderGroup)
76 Вызывает FaderGroups.Append(InFaderGroups)
77 Вызывает SyncControllerEditorColor()
```

<a id="sym-864379"></a>

## UDMXControlConsoleFaderGroupController::Possess::__anon575a0cbb0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 55 · function

```
UDMXControlConsoleFaderGroupController::Possess::__anon575a0cbb0102(const UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — [this]
56 Если (FaderGroup)
58   Объявляет — const UDMXControlConsoleFaderGroupController* OldController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController());
59   Возвращает OldController == this
61 Возвращает true
```

<a id="sym-864380"></a>

## UDMXControlConsoleFaderGroupController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 80 · function

```
void UDMXControlConsoleFaderGroupController::UnPossess(UDMXControlConsoleFaderGroup * InFaderGroup)
```

AST · строки 80–113

```
82 Если (!InFaderGroup || !FaderGroups.Contains(InFaderGroup))
84   Завершает вызов без значения
87 Объявляет — TArray<UDMXControlConsoleElementController*> Controllers = GetAllElementControllersFromFaderGroup(InFaderGroup);
89 Вызывает Algo::StableSortBy(Controllers, [](const UDMXControlConsoleElementController* ElementController) { const bool bIsMatrixCellController = IsValid(Cast<UDMXControlConsoleMatrixCellController>(ElementController)); return bIsMatrixCellController; })
96 Перебор — for (UDMXControlConsoleElementController* Controller : Controllers)
98   Если (Controller)
100     Вызывает Controller->Modify()
101     Вызывает Controller->Destroy()
105 Вызывает InFaderGroup->SetFaderGroupController(nullptr)
106 Если (InFaderGroup->GetOnFixturePatchChanged().IsBoundToObject(this))
108   Вызывает InFaderGroup->GetOnFixturePatchChanged().RemoveAll(this)
111 Вызывает FaderGroups.Remove(InFaderGroup)
112 Вызывает SyncControllerEditorColor()
```

<a id="sym-864381"></a>

## UDMXControlConsoleFaderGroupController::UnPossess::__anon575a0cbb0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 91 · function

```
UDMXControlConsoleFaderGroupController::UnPossess::__anon575a0cbb0202(const UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — []
92 Объявляет — const bool bIsMatrixCellController = IsValid(Cast<UDMXControlConsoleMatrixCellController>(ElementController));
93 Возвращает bIsMatrixCellController
```

<a id="sym-864382"></a>

## UDMXControlConsoleFaderGroupController::Group

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 115 · function

```
void UDMXControlConsoleFaderGroupController::Group()
```

AST · строки 115–220

```
117 Если (!HasFixturePatch())
119   Завершает вызов без значения
122 Вызывает ClearElementControllers()
124 Объявляет — TMap<FName, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>> AttributeNameToElementsMap;
125 Объявляет — TMap<int32, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>> CellIDToElementsMap;
126 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
128   Если (!FaderGroup.IsValid())
130     Переходит к следующей итерации — continue;
133   Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> Elements = FaderGroup->GetElements();
134   Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
136     Если (!Element)
138       Переходит к следующей итерации — continue;
141     Если (UDMXControlConsoleFixturePatchFunctionFader* FunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Element.GetObject()))
143       Объявляет — const FName& AttributeName = FunctionFader->GetAttributeName().Name;
144       Если (AttributeNameToElementsMap.Contains(AttributeName))
146         Вызывает AttributeNameToElementsMap[AttributeName].Add(Element)
148       Иначе
150         Вызывает AttributeNameToElementsMap.Add(AttributeName, { Element })
153     Иначе
153       Если (UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject()))
155         Объявляет — const int32 CellID = MatrixCell->GetCellID();
156         Если (CellIDToElementsMap.Contains(CellID))
158           Вызывает CellIDToElementsMap[CellID].Add(Element)
160         Иначе
162           Вызывает CellIDToElementsMap.Add(CellID, { Element })
168 Объявляет — const float NumSteps = AttributeNameToElementsMap.Num();
169 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GroupFaderGroupControllerSlowTask", "Updating Control Console..."));
170 Вызывает Task.MakeDialogDelayed(.5f)
173 Перебор — for (const TTuple<FName, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>>& AttributeNameToElements : AttributeNameToElementsMap)
175   Вызывает Task.EnterProgressFrame()
177   Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = AttributeNameToElements.Value;
178   Если (Elements.IsEmpty())
180     Переходит к следующей итерации — continue;
183   Объявляет — float ControllerValue = 0.f;
184   Объявляет — float ControllerMinValue = 0.f;
185   Объявляет — float ControllerMaxValue = 1.f;
187   Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Elements[0].GetObject());
188   Если (Fader)
190     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
191     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
192     Записывает в ControllerValue значение Fader->GetValue() / ValueRange
193     Записывает в ControllerMinValue значение Fader->GetMinValue() / ValueRange
194     Записывает в ControllerMaxValue значение Fader->GetMaxValue() / ValueRange
197   Объявляет — UDMXControlConsoleElementController* NewController = CreateElementController(AttributeNameToElements.Value, AttributeNameToElements.Key.ToString());
198   Если (NewController)
200     Объявляет — constexpr bool bSyncElements = false;
201     Вызывает NewController->SetValue(ControllerValue, bSyncElements)
202     Вызывает NewController->SetMinValue(ControllerMinValue, bSyncElements)
203     Вызывает NewController->SetMaxValue(ControllerMaxValue, bSyncElements)
208 Перебор — for (const TTuple<int32, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>>& CellIDToElements : CellIDToElementsMap)
210   Объявляет — UDMXControlConsoleElementController* NewController = CreateElementController(CellIDToElements.Value, FString::FromInt(CellIDToElements.Key));
211   Если (UDMXControlConsoleMatrixCellController* MatrixCellController = Cast<UDMXControlConsoleMatrixCellController>(NewController))
213     Вызывает MatrixCellController->Group()
217 Вызывает SortElementControllersByStartingAddress()
219 Вызывает OnControllerGrouped.Broadcast()
```

<a id="sym-864383"></a>

## UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 222 · function

```
void UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress()
```

AST · строки 222–235

```
224 Вызывает Algo::StableSortBy(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item) { const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr; if (FixturePatch) { return (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); } return TNumericLimits<int64>::Max(); })
```

<a id="sym-864384"></a>

## UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress::__anon575a0cbb0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 226 · function

```
UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress::__anon575a0cbb0302(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item)
```

Лямбда AST · строки 226–234

```
225 Захват лямбды — []
227 Объявляет — const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr;
228 Если (FixturePatch)
230   Возвращает (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
233 Возвращает TNumericLimits<int64>::Max()
```

<a id="sym-864385"></a>

## UDMXControlConsoleFaderGroupController::GetOwnerLayoutRowChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 237 · function

```
UDMXControlConsoleEditorGlobalLayoutRow & UDMXControlConsoleFaderGroupController::GetOwnerLayoutRowChecked() const
```

Границы Ctags · строки 237–243

```
239 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* Outer = Cast<UDMXControlConsoleEditorGlobalLayoutRow>(GetOuter());
240 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get controller owner correctly."), *GetName())
242 Возвращает *Outer
```

<a id="sym-864386"></a>

## UDMXControlConsoleFaderGroupController::CreateElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 245 · function

```
UDMXControlConsoleElementController * UDMXControlConsoleFaderGroupController::CreateElementController(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement,const FString & InControllerName)
```

AST · строки 245–255

```
247 Если (!InElement)
249   Возвращает nullptr
252 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> ElementAsArray = { InElement };
253 Объявляет — UDMXControlConsoleElementController* ElementController = CreateElementController(ElementAsArray, InControllerName);
254 Возвращает ElementController
```

<a id="sym-864387"></a>

## UDMXControlConsoleFaderGroupController::CreateElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 257 · function

```
UDMXControlConsoleElementController * UDMXControlConsoleFaderGroupController::CreateElementController(const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements,const FString & InControllerName)
```

AST · строки 257–286

```
259 Если (InElements.IsEmpty())
261   Возвращает nullptr
264 Объявляет — const bool bIsAnyElementAMatrixCell = Algo::AnyOf(InElements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element && IsValid(Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject())); });
270 Объявляет — UDMXControlConsoleElementController* ElementController = nullptr;
271 Если (bIsAnyElementAMatrixCell)
273   Записывает в ElementController значение NewObject<UDMXControlConsoleMatrixCellController>(this, NAME_None, RF_Transactional)
275 Иначе
277   Записывает в ElementController значение NewObject<UDMXControlConsoleElementController>(this, NAME_None, RF_Transactional)
280 Объявляет — const FString NewName = InControllerName.IsEmpty() ? FString::FromInt(ElementControllers.Num() + 1) : InControllerName;
281 Вызывает ElementController->SetUserName(NewName)
282 Вызывает ElementController->Possess(InElements)
284 Вызывает ElementControllers.Add(ElementController)
285 Возвращает ElementController
```

<a id="sym-864388"></a>

## UDMXControlConsoleFaderGroupController::CreateElementController::__anon575a0cbb0402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 266 · function

```
UDMXControlConsoleFaderGroupController::CreateElementController::__anon575a0cbb0402(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — []
267 Возвращает Element && IsValid(Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject()))
```

<a id="sym-864389"></a>

## UDMXControlConsoleFaderGroupController::GenerateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 288 · function

```
void UDMXControlConsoleFaderGroupController::GenerateElementControllers()
```

AST · строки 288–292

```
290 Вызывает ClearElementControllers()
291 Вызывает UpdateElementControllers()
```

<a id="sym-864390"></a>

## UDMXControlConsoleFaderGroupController::DeleteElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 294 · function

```
void UDMXControlConsoleFaderGroupController::DeleteElementController(UDMXControlConsoleElementController * ElementController)
```

AST · строки 294–307

```
296 Если (!ensureMsgf(ElementController, TEXT("Invalid element controller, cannot delete from '%s'."), *GetName()))
298   Завершает вызов без значения
301 Если (!ensureMsgf(ElementControllers.Contains(ElementController), TEXT("'%s' fader group is not owner of '%s'. Cannot delete element controller correctly."), *GetName(), *ElementController->GetUserName()))
303   Завершает вызов без значения
306 Вызывает ElementControllers.Remove(ElementController)
```

<a id="sym-864391"></a>

## UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 309 · function

```
void UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress() const
```

AST · строки 309–344

```
312 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
314   Если (ElementController)
316     Вызывает ElementController->SortElementsByStartingAddress()
321 Вызывает Algo::StableSortBy(ElementControllers, [](const UDMXControlConsoleElementController* Item) { if (!Item) { return TNumericLimits<int32>::Max(); } const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = Item->GetElements(); if (Elements.IsEmpty()) { return TNumericLimits<int32>::Max(); } const TScriptInterface<IDMXControlConsoleFaderGroupElement> Element = Elements[0]; if (Element) { const int32 StartingAddress = Element->GetStartingAddress(); return StartingAddress; } return TNumericLimits<int32>::Max(); })
```

<a id="sym-864392"></a>

## UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress::__anon575a0cbb0502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 323 · function

```
UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress::__anon575a0cbb0502(const UDMXControlConsoleElementController* Item)
```

Лямбда AST · строки 323–343

```
322 Захват лямбды — []
324 Если (!Item)
326   Возвращает TNumericLimits<int32>::Max()
329 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = Item->GetElements();
330 Если (Elements.IsEmpty())
332   Возвращает TNumericLimits<int32>::Max()
335 Объявляет — const TScriptInterface<IDMXControlConsoleFaderGroupElement> Element = Elements[0];
336 Если (Element)
338   Объявляет — const int32 StartingAddress = Element->GetStartingAddress();
339   Возвращает StartingAddress
342 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-864393"></a>

## UDMXControlConsoleFaderGroupController::GetAllElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 346 · function

```
TArray<UDMXControlConsoleElementController * > UDMXControlConsoleFaderGroupController::GetAllElementControllers() const
```

AST · строки 346–364

```
348 Объявляет — TArray<UDMXControlConsoleElementController*> AllElementControllers;
349 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
351   Если (!ElementController)
353     Переходит к следующей итерации — continue;
356   Вызывает AllElementControllers.Add(ElementController)
357   Если (UDMXControlConsoleMatrixCellController* MatrixCellController = Cast<UDMXControlConsoleMatrixCellController>(ElementController))
359     Вызывает AllElementControllers.Append(MatrixCellController->GetCellAttributeControllers())
363 Возвращает AllElementControllers
```

<a id="sym-864394"></a>

## UDMXControlConsoleFaderGroupController::GetAllElementControllersFromFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 366 · function

```
TArray<UDMXControlConsoleElementController * > UDMXControlConsoleFaderGroupController::GetAllElementControllersFromFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup) const
```

AST · строки 366–396

```
368 Объявляет — TArray<UDMXControlConsoleElementController*> AllElementControllers;
369 Если (!FaderGroup || !FaderGroups.Contains(FaderGroup))
371   Возвращает AllElementControllers
374 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> Elements = FaderGroup->GetElements();
375 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
377   Если (!Element)
379     Переходит к следующей итерации — continue;
382   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Element->GetElementController());
383   Если (!ElementController || !ElementControllers.Contains(ElementController))
385     Переходит к следующей итерации — continue;
388   Вызывает AllElementControllers.AddUnique(ElementController)
389   Если (UDMXControlConsoleMatrixCellController* MatrixCellController = Cast<UDMXControlConsoleMatrixCellController>(ElementController))
391     Вызывает AllElementControllers.Append(MatrixCellController->GetCellAttributeControllers())
395 Возвращает AllElementControllers
```

<a id="sym-864395"></a>

## UDMXControlConsoleFaderGroupController::GenerateUserNameByFaderGroupsNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 398 · function

```
FString UDMXControlConsoleFaderGroupController::GenerateUserNameByFaderGroupsNames() const
```

AST · строки 398–422

```
400 Объявляет — FString NewName = FaderGroups.Num() > 1 ? TEXT("Group_") : TEXT("");
401 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
403   Если (!FaderGroup.IsValid())
405     Переходит к следующей итерации — continue;
408   Объявляет — const FString& FaderGroupName = FaderGroup->GetFaderGroupName();
409   Если (NewName.Contains(FaderGroupName))
411     Переходит к следующей итерации — continue;
414   Вызывает NewName.Append(FaderGroupName)
415   Если (FaderGroups.Last() != FaderGroup)
417     Вызывает NewName.Append(TEXT("_"))
421 Возвращает NewName
```

<a id="sym-864396"></a>

## UDMXControlConsoleFaderGroupController::SetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 424 · function

```
void UDMXControlConsoleFaderGroupController::SetUserName(const FString & NewName)
```

Выполняет присваивание UserName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в UserName значение NewName
```

<a id="sym-864397"></a>

## UDMXControlConsoleFaderGroupController::HasFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 429 · function

```
bool UDMXControlConsoleFaderGroupController::HasFixturePatch() const
```

AST · строки 429–438

```
431 Объявляет — const bool bIsAnyFaderGroupPatched = Algo::AnyOf(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->HasFixturePatch(); });
437 Возвращает bIsAnyFaderGroupPatched
```

<a id="sym-864398"></a>

## UDMXControlConsoleFaderGroupController::HasFixturePatch::__anon575a0cbb0602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 433 · function

```
UDMXControlConsoleFaderGroupController::HasFixturePatch::__anon575a0cbb0602(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — []
434 Возвращает FaderGroup.IsValid() && FaderGroup->HasFixturePatch()
```

<a id="sym-864399"></a>

## UDMXControlConsoleFaderGroupController::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 440 · function

```
void UDMXControlConsoleFaderGroupController::SetLocked(bool bLock)
```

AST · строки 440–454

```
442 Записывает в bIsLocked значение bLock
444 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
446   Если (!ElementController)
448     Переходит к следующей итерации — continue;
451   Вызывает ElementController->Modify()
452   Вызывает ElementController->SetLocked(bIsLocked)
```

<a id="sym-864400"></a>

## UDMXControlConsoleFaderGroupController::SetIsExpanded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 456 · function

```
void UDMXControlConsoleFaderGroupController::SetIsExpanded(bool bExpanded,bool bNotify)
```

AST · строки 456–463

```
458 Записывает в bIsExpanded значение bExpanded
459 Если (bNotify)
461   Вызывает OnFaderGroupControllerExpanded.Broadcast()
```

<a id="sym-864401"></a>

## UDMXControlConsoleFaderGroupController::IsActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 465 · function

```
bool UDMXControlConsoleFaderGroupController::IsActive() const
```

AST · строки 465–468

```
467 Возвращает HasFixturePatch() ? bIsActive : true
```

<a id="sym-864402"></a>

## UDMXControlConsoleFaderGroupController::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 470 · function

```
bool UDMXControlConsoleFaderGroupController::IsMatchingFilter() const
```

AST · строки 470–479

```
472 Объявляет — const bool bIsAnyFaderGroupMatchingFilter = Algo::AnyOf(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->IsMatchingFilter(); });
478 Возвращает bIsAnyFaderGroupMatchingFilter
```

<a id="sym-864403"></a>

## UDMXControlConsoleFaderGroupController::IsMatchingFilter::__anon575a0cbb0702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 474 · function

```
UDMXControlConsoleFaderGroupController::IsMatchingFilter::__anon575a0cbb0702(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — []
475 Возвращает FaderGroup.IsValid() && FaderGroup->IsMatchingFilter()
```

<a id="sym-864404"></a>

## UDMXControlConsoleFaderGroupController::IsInActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 481 · function

```
bool UDMXControlConsoleFaderGroupController::IsInActiveLayout() const
```

AST · строки 481–487

```
483 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow& OwnerLayoutRow = GetOwnerLayoutRowChecked();
484 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase& OwnerLayout = OwnerLayoutRow.GetOwnerLayoutChecked();
485 Объявляет — UDMXControlConsoleEditorLayouts& OwnerEditorLayouts = OwnerLayout.GetOwnerEditorLayoutsChecked();
486 Возвращает OwnerEditorLayouts.GetActiveLayout() == &OwnerLayout
```

<a id="sym-864405"></a>

## UDMXControlConsoleFaderGroupController::GetEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 489 · function

```
ECheckBoxState UDMXControlConsoleFaderGroupController::GetEnabledState() const
```

AST · строки 489–509

```
491 Объявляет — const bool bAreAllFaderGorupsEnabled = Algo::AllOf(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->IsEnabled(); });
497 Если (bAreAllFaderGorupsEnabled)
499   Возвращает ECheckBoxState::Checked
502 Объявляет — const bool bIsAnyFaderGroupEnabled = Algo::AnyOf(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->IsEnabled(); });
508 Возвращает bIsAnyFaderGroupEnabled ? ECheckBoxState::Undetermined : ECheckBoxState::Unchecked
```

<a id="sym-864406"></a>

## UDMXControlConsoleFaderGroupController::GetEnabledState::__anon575a0cbb0802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 493 · function

```
UDMXControlConsoleFaderGroupController::GetEnabledState::__anon575a0cbb0802(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — []
494 Возвращает FaderGroup.IsValid() && FaderGroup->IsEnabled()
```

<a id="sym-864407"></a>

## UDMXControlConsoleFaderGroupController::GetEnabledState::__anon575a0cbb0902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 504 · function

```
UDMXControlConsoleFaderGroupController::GetEnabledState::__anon575a0cbb0902(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Возвращает FaderGroup.IsValid() && FaderGroup->IsEnabled()
```

<a id="sym-864408"></a>

## UDMXControlConsoleFaderGroupController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 511 · function

```
void UDMXControlConsoleFaderGroupController::Destroy()
```

AST · строки 511–520

```
513 Вызывает ClearElementControllers()
514 Вызывает ClearFaderGroups()
516 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow& OwnerLayoutRow = GetOwnerLayoutRowChecked();
517 Вызывает OwnerLayoutRow.PreEditChange(UDMXControlConsoleEditorGlobalLayoutRow::StaticClass()->FindPropertyByName(UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllersPropertyName()))
518 Вызывает OwnerLayoutRow.DeleteFaderGroupController(this)
519 Вызывает OwnerLayoutRow.PostEditChange()
```

<a id="sym-864409"></a>

## UDMXControlConsoleFaderGroupController::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 522 · function

```
void UDMXControlConsoleFaderGroupController::PostLoad()
```

AST · строки 522–535

```
524 Вызывает Super::PostLoad()
527 Цикл — for (auto FaderGroupIt = FaderGroups.CreateIterator(); FaderGroupIt; FaderGroupIt++)
529   Объявляет — const TWeakObjectPtr<UDMXControlConsoleFaderGroup> WeakFaderGroup = *FaderGroupIt;
530   Если (!WeakFaderGroup.IsValid() || !WeakFaderGroup->HasValidData())
532     Вызывает FaderGroupIt.RemoveCurrent()
```

<a id="sym-864410"></a>

## UDMXControlConsoleFaderGroupController::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 537 · function

```
void UDMXControlConsoleFaderGroupController::PostInitProperties()
```

AST · строки 537–542

```
539 Вызывает Super::PostInitProperties()
541 Записывает в UserName значение GetName()
```

<a id="sym-864411"></a>

## UDMXControlConsoleFaderGroupController::ClearFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 544 · function

```
void UDMXControlConsoleFaderGroupController::ClearFaderGroups()
```

AST · строки 544–561

```
546 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
548   Если (!FaderGroup.IsValid())
550     Переходит к следующей итерации — continue;
553   Вызывает FaderGroup->SetFaderGroupController(nullptr)
554   Если (FaderGroup->GetOnFixturePatchChanged().IsBoundToObject(this))
556     Вызывает FaderGroup->GetOnFixturePatchChanged().RemoveAll(this)
560 Вызывает FaderGroups.Reset()
```

<a id="sym-864412"></a>

## UDMXControlConsoleFaderGroupController::ClearElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 563 · function

```
void UDMXControlConsoleFaderGroupController::ClearElementControllers()
```

AST · строки 563–581

```
565 Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
567   Если (!ElementController)
569     Переходит к следующей итерации — continue;
572   Вызывает ElementController->Modify()
573   Если (UDMXControlConsoleMatrixCellController* MatrixCellController = Cast<UDMXControlConsoleMatrixCellController>(ElementController))
575     Вызывает MatrixCellController->ClearCellAttributeControllers()
578   Вызывает ElementController->ClearElements()
580 Вызывает ElementControllers.Reset(ElementControllers.Num())
```

<a id="sym-864413"></a>

## UDMXControlConsoleFaderGroupController::GenerateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 583 · function

```
void UDMXControlConsoleFaderGroupController::GenerateElementControllers(UDMXControlConsoleFaderGroup * FaderGroup)
```

AST · строки 583–636

```
585 Если (!FaderGroup)
587   Завершает вызов без значения
590 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> Elements = FaderGroup->GetElements();
592 Объявляет — const float NumSteps = Elements.Num();
593 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GenerateElementControllerSlowTask", "Updating Control Console..."));
594 Вызывает Task.MakeDialogDelayed(.5f)
597 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
599   Вызывает Task.EnterProgressFrame()
601   Если (!Element)
603     Переходит к следующей итерации — continue;
606   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Element->GetElementController());
607   Если (ElementController && ElementControllers.Contains(ElementController))
609     Переходит к следующей итерации — continue;
612   Объявляет — const UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(Element.GetObject());
613   Объявляет — FString NewControllerName = TEXT("");
614   Объявляет — float ControllerValue = 0.f;
615   Объявляет — float ControllerMinValue = 0.f;
616   Объявляет — float ControllerMaxValue = 1.f;
617   Если (Fader)
619     Записывает в NewControllerName значение Fader->GetFaderName()
621     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
622     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
623     Записывает в ControllerValue значение Fader->GetValue() / ValueRange
624     Записывает в ControllerMinValue значение Fader->GetMinValue() / ValueRange
625     Записывает в ControllerMaxValue значение Fader->GetMaxValue() / ValueRange
628   Объявляет — UDMXControlConsoleElementController* NewController = CreateElementController(Element, NewControllerName);
629   Если (NewController)
631     Вызывает NewController->SetValue(ControllerValue)
632     Вызывает NewController->SetMinValue(ControllerMinValue)
633     Вызывает NewController->SetMaxValue(ControllerMaxValue)
```

<a id="sym-864414"></a>

## UDMXControlConsoleFaderGroupController::UpdateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 638 · function

```
void UDMXControlConsoleFaderGroupController::UpdateElementControllers()
```

AST · строки 638–655

```
640 Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
642   Если (FaderGroup.IsValid())
644     Вызывает GenerateElementControllers(FaderGroup.Get())
649 Вызывает ElementControllers.RemoveAll([](const UDMXControlConsoleElementController* ElementController) { return ElementController && ElementController->GetElements().IsEmpty(); })
654 Вызывает SortElementControllersByStartingAddress()
```

<a id="sym-864415"></a>

## UDMXControlConsoleFaderGroupController::UpdateElementControllers::__anon575a0cbb0a02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 650 · function

```
UDMXControlConsoleFaderGroupController::UpdateElementControllers::__anon575a0cbb0a02(const UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — []
651 Возвращает ElementController && ElementController->GetElements().IsEmpty()
```

<a id="sym-864416"></a>

## UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 657 · function

```
void UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged(UDMXControlConsoleFaderGroup * FaderGroup,UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 657–672

```
659 Если (!FaderGroup || !FixturePatch || !FaderGroups.Contains(FaderGroup))
661   Завершает вызов без значения
664 Вызывает GenerateElementControllers()
665 Вызывает SyncControllerEditorColor()
666 Если (FaderGroups.Num() > 1)
668   Вызывает Group()
671 Вызывает OnFixturePatchChanged.Broadcast()
```

<a id="sym-864417"></a>

## UDMXControlConsoleFaderGroupController::SyncControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.cpp, строка 674 · function

```
void UDMXControlConsoleFaderGroupController::SyncControllerEditorColor()
```

AST · строки 674–686

```
676 Если (FaderGroups.IsEmpty())
678   Завершает вызов без значения
681 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroups[0]->GetFixturePatch();
682 Если (FixturePatch)
684   Записывает в EditorColor значение FixturePatch->EditorColor
```

<a id="sym-864418"></a>

## UDMXControlConsoleFaderGroupController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 31 · prototype

```
void UDMXControlConsoleFaderGroupController::Possess(UDMXControlConsoleFaderGroup * InFaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864377)

Комментарий исходника

```
Possesses the given Fader Group. A Fader Group Controller can possess more than one Fader Group at once.
```

<a id="sym-864419"></a>

## UDMXControlConsoleFaderGroupController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 34 · prototype

```
void UDMXControlConsoleFaderGroupController::Possess(TArray<UDMXControlConsoleFaderGroup * > InFaderGroups)
```

[Разбор связанной реализации](symbols-0865.md#sym-864378)

Комментарий исходника

```
Possesses the given array of Fader Groups. A Fader Group Controller can possess more than one Fader Group at once.
```

<a id="sym-864420"></a>

## UDMXControlConsoleFaderGroupController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 37 · prototype

```
void UDMXControlConsoleFaderGroupController::UnPossess(UDMXControlConsoleFaderGroup * InFaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864380)

Комментарий исходника

```
Unpossesses the given Fader Group, if valid
```

<a id="sym-864421"></a>

## UDMXControlConsoleFaderGroupController::Group

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 40 · prototype

```
void UDMXControlConsoleFaderGroupController::Group()
```

[Разбор связанной реализации](symbols-0865.md#sym-864382)

Комментарий исходника

```
Groups all the possessed Fader Groups to minimize the number of Element Controllers
```

<a id="sym-864422"></a>

## UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 43 · prototype

```
void UDMXControlConsoleFaderGroupController::SortFaderGroupsByAbsoluteAddress()
```

[Разбор связанной реализации](symbols-0865.md#sym-864383)

Комментарий исходника

```
Sorts the array of Fader Groups by their absolute address
```

<a id="sym-864423"></a>

## UDMXControlConsoleFaderGroupController::GetOwnerLayoutRowChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 46 · prototype

```
UDMXControlConsoleEditorGlobalLayoutRow & UDMXControlConsoleFaderGroupController::GetOwnerLayoutRowChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864385)

Комментарий исходника

```
Returns the Layout Row this Controller resides in
```

<a id="sym-864424"></a>

## UDMXControlConsoleFaderGroupController::CreateElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 49 · prototype

```
UDMXControlConsoleElementController * UDMXControlConsoleFaderGroupController::CreateElementController(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement,const FString & InControllerName="")
```

[Разбор связанной реализации](symbols-0865.md#sym-864386)

Комментарий исходника

```
Creates a Controller for the given Element
```

<a id="sym-864425"></a>

## UDMXControlConsoleFaderGroupController::CreateElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 52 · prototype

```
UDMXControlConsoleElementController * UDMXControlConsoleFaderGroupController::CreateElementController(const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements,const FString & InControllerName="")
```

[Разбор связанной реализации](symbols-0865.md#sym-864387)

Комментарий исходника

```
Creates a Controller for the given array of Elements
```

<a id="sym-864426"></a>

## UDMXControlConsoleFaderGroupController::GenerateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 55 · prototype

```
void UDMXControlConsoleFaderGroupController::GenerateElementControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864389)

Комментарий исходника

```
Generates an Element Controller for each Element of each Fader Group possesed by the Controller
```

<a id="sym-864427"></a>

## UDMXControlConsoleFaderGroupController::DeleteElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 58 · prototype

```
void UDMXControlConsoleFaderGroupController::DeleteElementController(UDMXControlConsoleElementController * ElementController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864390)

Комментарий исходника

```
Deletes the given Element Controller
```

<a id="sym-864428"></a>

## UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 61 · prototype

```
void UDMXControlConsoleFaderGroupController::SortElementControllersByStartingAddress() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864391)

Комментарий исходника

```
Sorts the array of Element Controllers by the starting address of their Elements
```

<a id="sym-864429"></a>

## UDMXControlConsoleFaderGroupController::GetElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 64 · function

```
TArray<UDMXControlConsoleElementController * > UDMXControlConsoleFaderGroupController::GetElementControllers() const
```

AST · строки 64–64

```
64 Возвращает ElementControllers
```

<a id="sym-864430"></a>

## UDMXControlConsoleFaderGroupController::GetAllElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 67 · prototype

```
TArray<UDMXControlConsoleElementController * > UDMXControlConsoleFaderGroupController::GetAllElementControllers() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864393)

Комментарий исходника

```
Gets all single (even nested) Element Controllers for this Fader Group Controller
```

<a id="sym-864431"></a>

## UDMXControlConsoleFaderGroupController::GetAllElementControllersFromFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 70 · prototype

```
TArray<UDMXControlConsoleElementController * > UDMXControlConsoleFaderGroupController::GetAllElementControllersFromFaderGroup(UDMXControlConsoleFaderGroup * FaderGroup) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864394)

Комментарий исходника

```
Gets an array of all Element Controllers which posses Elements of the given Fader Group Controller
```

<a id="sym-864432"></a>

## UDMXControlConsoleFaderGroupController::GetFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 73 · function

```
const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> & UDMXControlConsoleFaderGroupController::GetFaderGroups() const
```

Границы Ctags · строки 73–73

```
73 Возвращает FaderGroups
```

<a id="sym-864433"></a>

## UDMXControlConsoleFaderGroupController::GetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 76 · function

```
const FString & UDMXControlConsoleFaderGroupController::GetUserName() const
```

Границы Ctags · строки 76–76

```
76 Возвращает UserName
```

<a id="sym-864434"></a>

## UDMXControlConsoleFaderGroupController::GenerateUserNameByFaderGroupsNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 79 · prototype

```
FString UDMXControlConsoleFaderGroupController::GenerateUserNameByFaderGroupsNames() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864395)

Комментарий исходника

```
Generates a string using the names of all the Fader Groups in the Controller
```

<a id="sym-864435"></a>

## UDMXControlConsoleFaderGroupController::SetUserName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 82 · prototype

```
void UDMXControlConsoleFaderGroupController::SetUserName(const FString & NewName)
```

[Разбор связанной реализации](symbols-0865.md#sym-864396)

Комментарий исходника

```
Sets the name of the Controller
```

<a id="sym-864436"></a>

## UDMXControlConsoleFaderGroupController::HasFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 85 · prototype

```
bool UDMXControlConsoleFaderGroupController::HasFixturePatch() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864397)

Комментарий исходника

```
True if the Controller has any patched Fader Group
```

<a id="sym-864437"></a>

## UDMXControlConsoleFaderGroupController::SetLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 88 · prototype

```
void UDMXControlConsoleFaderGroupController::SetLocked(bool bLock)
```

[Разбор связанной реализации](symbols-0865.md#sym-864399)

Комментарий исходника

```
Sets the lock state of this Controller
```

<a id="sym-864438"></a>

## UDMXControlConsoleFaderGroupController::GetEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 91 · function

```
const FLinearColor & UDMXControlConsoleFaderGroupController::GetEditorColor() const
```

Границы Ctags · строки 91–91

```
91 Возвращает EditorColor
```

<a id="sym-864439"></a>

## UDMXControlConsoleFaderGroupController::IsExpanded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 94 · function

```
bool UDMXControlConsoleFaderGroupController::IsExpanded() const
```

AST · строки 94–94

```
94 Возвращает bIsExpanded
```

<a id="sym-864440"></a>

## UDMXControlConsoleFaderGroupController::SetIsExpanded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 97 · prototype

```
void UDMXControlConsoleFaderGroupController::SetIsExpanded(bool bExpanded,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0865.md#sym-864400)

Комментарий исходника

```
Sets the expansion state of the Fader Group Controller
```

<a id="sym-864441"></a>

## UDMXControlConsoleFaderGroupController::IsActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 100 · prototype

```
bool UDMXControlConsoleFaderGroupController::IsActive() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864401)

Комментарий исходника

```
Gets the activity state of the Fader Group Controller
```

<a id="sym-864442"></a>

## UDMXControlConsoleFaderGroupController::SetIsActive

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 103 · function

```
void UDMXControlConsoleFaderGroupController::SetIsActive(bool bActive)
```

Выполняет присваивание bIsActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в bIsActive значение bActive
```

<a id="sym-864443"></a>

## UDMXControlConsoleFaderGroupController::IsMatchingFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 106 · prototype

```
bool UDMXControlConsoleFaderGroupController::IsMatchingFilter() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864402)

Комментарий исходника

```
True if any of the Fader Groups in the Controller matches the Control Console filtering system
```

<a id="sym-864444"></a>

## UDMXControlConsoleFaderGroupController::IsInActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 109 · prototype

```
bool UDMXControlConsoleFaderGroupController::IsInActiveLayout() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864404)

Комментарий исходника

```
True if the Controller is in the currently active layout
```

<a id="sym-864445"></a>

## UDMXControlConsoleFaderGroupController::GetEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 112 · prototype

```
ECheckBoxState UDMXControlConsoleFaderGroupController::GetEnabledState() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864405)

Комментарий исходника

```
Gets the enable state of the controller according to the possesed fader groups
```

<a id="sym-864446"></a>

## UDMXControlConsoleFaderGroupController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 115 · prototype

```
void UDMXControlConsoleFaderGroupController::Destroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864408)

Комментарий исходника

```
Destroys the Controller
```

<a id="sym-864447"></a>

## UDMXControlConsoleFaderGroupController::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 118 · prototype

```
void UDMXControlConsoleFaderGroupController::PostLoad()
```

[Разбор связанной реализации](symbols-0865.md#sym-864409)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-864448"></a>

## UDMXControlConsoleFaderGroupController::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 119 · prototype

```
void UDMXControlConsoleFaderGroupController::PostInitProperties()
```

[Разбор связанной реализации](symbols-0865.md#sym-864410)

<a id="sym-864449"></a>

## UDMXControlConsoleFaderGroupController::GetOnControllerGrouped

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 123 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleFaderGroupController::GetOnControllerGrouped()
```

Границы Ctags · строки 123–123

```
123 Возвращает OnControllerGrouped
```

<a id="sym-864450"></a>

## UDMXControlConsoleFaderGroupController::GetOnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 126 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleFaderGroupController::GetOnFixturePatchChanged()
```

Границы Ctags · строки 126–126

```
126 Возвращает OnFixturePatchChanged
```

<a id="sym-864451"></a>

## UDMXControlConsoleFaderGroupController::GetOnFaderGroupControllerExpanded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 129 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleFaderGroupController::GetOnFaderGroupControllerExpanded()
```

Границы Ctags · строки 129–129

```
129 Возвращает OnFaderGroupControllerExpanded
```

<a id="sym-864452"></a>

## UDMXControlConsoleFaderGroupController::GetUserNamePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 132 · function

```
FName UDMXControlConsoleFaderGroupController::GetUserNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroupController, UserName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroupController, UserName)
```

<a id="sym-864453"></a>

## UDMXControlConsoleFaderGroupController::GetFaderGroupsPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 133 · function

```
FName UDMXControlConsoleFaderGroupController::GetFaderGroupsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroupController, FaderGroups. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroupController, FaderGroups)
```

<a id="sym-864454"></a>

## UDMXControlConsoleFaderGroupController::GetElementControllersPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 134 · function

```
FName UDMXControlConsoleFaderGroupController::GetElementControllersPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroupController, ElementControllers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroupController, ElementControllers)
```

<a id="sym-864455"></a>

## UDMXControlConsoleFaderGroupController::GetEditorColorPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 135 · function

```
FName UDMXControlConsoleFaderGroupController::GetEditorColorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleFaderGroupController, EditorColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleFaderGroupController, EditorColor)
```

<a id="sym-864456"></a>

## UDMXControlConsoleFaderGroupController::ClearFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 139 · prototype

```
void UDMXControlConsoleFaderGroupController::ClearFaderGroups()
```

[Разбор связанной реализации](symbols-0865.md#sym-864411)

Комментарий исходника

```
Clears all the Fader Groups in this Controller
```

<a id="sym-864457"></a>

## UDMXControlConsoleFaderGroupController::ClearElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 142 · prototype

```
void UDMXControlConsoleFaderGroupController::ClearElementControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864412)

Комментарий исходника

```
Clears all the Element Controllers in this Controller
```

<a id="sym-864458"></a>

## UDMXControlConsoleFaderGroupController::GenerateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 145 · prototype

```
void UDMXControlConsoleFaderGroupController::GenerateElementControllers(UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864413)

Комментарий исходника

```
Generates an Element Controller for each Element of the given Fader Group
```

<a id="sym-864459"></a>

## UDMXControlConsoleFaderGroupController::UpdateElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 148 · prototype

```
void UDMXControlConsoleFaderGroupController::UpdateElementControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864414)

Комментарий исходника

```
Updates the Element Controllers array to ensure that each Element has its own Controller
```

<a id="sym-864460"></a>

## UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 151 · prototype

```
void UDMXControlConsoleFaderGroupController::OnFaderGroupFixturePatchChanged(UDMXControlConsoleFaderGroup * FaderGroup,UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0865.md#sym-864416)

Комментарий исходника

```
Called when the Fixture Patch of a Fader Group possessed by the Controller has changed
```

<a id="sym-864461"></a>

## UDMXControlConsoleFaderGroupController::SyncControllerEditorColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleFaderGroupController.h, строка 154 · prototype

```
void UDMXControlConsoleFaderGroupController::SyncControllerEditorColor()
```

[Разбор связанной реализации](symbols-0865.md#sym-864417)

Комментарий исходника

```
Syncs the Controller's Editor Color according to its patched Fader Groups
```

<a id="sym-864462"></a>

## UDMXControlConsoleMatrixCellController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 16 · function

```
void UDMXControlConsoleMatrixCellController::Possess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

AST · строки 16–21

```
18 Вызывает UDMXControlConsoleElementController::Possess(InElement)
20 Вызывает GenerateCellAttributeControllers(InElement)
```

<a id="sym-864463"></a>

## UDMXControlConsoleMatrixCellController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 23 · function

```
void UDMXControlConsoleMatrixCellController::Possess(TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements)
```

AST · строки 23–34

```
25 Вызывает UDMXControlConsoleElementController::Possess(InElements)
27 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : InElements)
29   Если (Element)
31     Вызывает GenerateCellAttributeControllers(Element)
```

<a id="sym-864464"></a>

## UDMXControlConsoleMatrixCellController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 36 · function

```
void UDMXControlConsoleMatrixCellController::UnPossess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

AST · строки 36–55

```
38 Если (!InElement || !Elements.Contains(InElement))
40   Завершает вызов без значения
43 Объявляет — const TArray<UDMXControlConsoleCellAttributeController*> Controllers = GetAllCellAttributeControllersFromElement(InElement);
44 Перебор — for (UDMXControlConsoleCellAttributeController* Controller : Controllers)
46   Если (Controller)
48     Вызывает Controller->Modify()
49     Вызывает Controller->Destroy()
53 Вызывает InElement->SetElementController(nullptr)
54 Вызывает Elements.Remove(InElement)
```

<a id="sym-864465"></a>

## UDMXControlConsoleMatrixCellController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 57 · function

```
void UDMXControlConsoleMatrixCellController::Destroy()
```

AST · строки 57–61

```
59 Вызывает ClearCellAttributeControllers()
60 Вызывает UDMXControlConsoleElementController::Destroy()
```

<a id="sym-864466"></a>

## UDMXControlConsoleMatrixCellController::Group

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 63 · function

```
void UDMXControlConsoleMatrixCellController::Group()
```

AST · строки 63–134

```
65 Вызывает ClearCellAttributeControllers()
67 Объявляет — TMap<FName, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>> AttributeNameToElementsMap;
68 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
70   Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject());
71   Если (!MatrixCell)
73     Переходит к следующей итерации — continue;
76   Объявляет — const TArray<UDMXControlConsoleFaderBase*>& Faders = MatrixCell->GetFaders();
77   Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
79     Если (UDMXControlConsoleFixturePatchCellAttributeFader* CellAttributeFader = Cast<UDMXControlConsoleFixturePatchCellAttributeFader>(Fader))
81       Объявляет — const FName& AttributeName = CellAttributeFader->GetAttributeName().Name;
82       Если (AttributeNameToElementsMap.Contains(AttributeName))
84         Вызывает AttributeNameToElementsMap[AttributeName].Add(Fader)
86       Иначе
88         Вызывает AttributeNameToElementsMap.Add(AttributeName, { Fader })
94 Объявляет — const float NumSteps = AttributeNameToElementsMap.Num();
95 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GroupMatrixControllerSlowTask", "Updating Control Console..."));
96 Вызывает Task.MakeDialogDelayed(.5f)
99 Перебор — for (const TTuple<FName, TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>>& AttributeNameToElements : AttributeNameToElementsMap)
101   Вызывает Task.EnterProgressFrame()
103   Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& ElementsToGroup = AttributeNameToElements.Value;
104   Если (ElementsToGroup.IsEmpty())
106     Переходит к следующей итерации — continue;
109   Объявляет — float ControllerValue = 0.f;
110   Объявляет — float ControllerMinValue = 0.f;
111   Объявляет — float ControllerMaxValue = 1.f;
113   Объявляет — UDMXControlConsoleFaderBase* Fader = Cast<UDMXControlConsoleFaderBase>(ElementsToGroup[0].GetObject());
114   Если (Fader)
116     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
117     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
118     Записывает в ControllerValue значение Fader->GetValue() / ValueRange
119     Записывает в ControllerMinValue значение Fader->GetMinValue() / ValueRange
120     Записывает в ControllerMaxValue значение Fader->GetMaxValue() / ValueRange
123   Объявляет — UDMXControlConsoleCellAttributeController* NewController = CreateCellAttributeController(AttributeNameToElements.Value, AttributeNameToElements.Key.ToString());
124   Если (NewController)
126     Объявляет — constexpr bool bSyncElements = false;
127     Вызывает NewController->SetValue(ControllerValue, bSyncElements)
128     Вызывает NewController->SetMinValue(ControllerMinValue, bSyncElements)
129     Вызывает NewController->SetMaxValue(ControllerMaxValue, bSyncElements)
133 Вызывает SortCellAttributeControllersByStartingAddress()
```

<a id="sym-864467"></a>

## UDMXControlConsoleMatrixCellController::CreateCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 136 · function

```
UDMXControlConsoleCellAttributeController * UDMXControlConsoleMatrixCellController::CreateCellAttributeController(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement,const FString & InControllerName)
```

AST · строки 136–146

```
138 Если (!InElement)
140   Возвращает nullptr
143 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> ElementAsArray = { InElement };
144 Объявляет — UDMXControlConsoleCellAttributeController* CellAttributeController = CreateCellAttributeController(ElementAsArray, InControllerName);
145 Возвращает CellAttributeController
```

<a id="sym-864468"></a>

## UDMXControlConsoleMatrixCellController::CreateCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 148 · function

```
UDMXControlConsoleCellAttributeController * UDMXControlConsoleMatrixCellController::CreateCellAttributeController(const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements,const FString & InControllerName)
```

AST · строки 148–163

```
150 Если (InElements.IsEmpty())
152   Возвращает nullptr
155 Объявляет — UDMXControlConsoleCellAttributeController* CellAttributeController = NewObject<UDMXControlConsoleCellAttributeController>(this, NAME_None, RF_Transactional);
156 Вызывает CellAttributeController->Possess(InElements)
158 Объявляет — const FString NewName = InControllerName.IsEmpty() ? FString::FromInt(CellAttributeControllers.Num() + 1) : InControllerName;
159 Вызывает CellAttributeController->SetUserName(NewName)
161 Вызывает CellAttributeControllers.Add(CellAttributeController)
162 Возвращает CellAttributeController
```

<a id="sym-864469"></a>

## UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 165 · function

```
void UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers()
```

AST · строки 165–169

```
167 Вызывает ClearCellAttributeControllers()
168 Вызывает UpdateCellAttributeControllers()
```

<a id="sym-864470"></a>

## UDMXControlConsoleMatrixCellController::DeleteCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 171 · function

```
void UDMXControlConsoleMatrixCellController::DeleteCellAttributeController(UDMXControlConsoleCellAttributeController * CellAttributeController)
```

AST · строки 171–184

```
173 Если (!ensureMsgf(CellAttributeController, TEXT("Invalid cell attribute controller, cannot delete from '%s'."), *GetName()))
175   Завершает вызов без значения
178 Если (!ensureMsgf(CellAttributeControllers.Contains(CellAttributeController), TEXT("'%s' matrix cell controller is not owner of '%s'. Cannot delete cell attribute controller correctly."), *GetName(), *CellAttributeController->GetUserName()))
180   Завершает вызов без значения
183 Вызывает CellAttributeControllers.Remove(CellAttributeController)
```

<a id="sym-864471"></a>

## UDMXControlConsoleMatrixCellController::ClearCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 186 · function

```
void UDMXControlConsoleMatrixCellController::ClearCellAttributeControllers()
```

AST · строки 186–197

```
188 Перебор — for (UDMXControlConsoleCellAttributeController* CellAttributeController : CellAttributeControllers)
190   Если (CellAttributeController)
192     Вызывает CellAttributeController->Modify()
193     Вызывает CellAttributeController->ClearElements()
196 Вызывает CellAttributeControllers.Reset()
```

<a id="sym-864472"></a>

## UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 199 · function

```
void UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress() const
```

AST · строки 199–238

```
202 Перебор — for (UDMXControlConsoleCellAttributeController* CellAttributeController : CellAttributeControllers)
204   Если (CellAttributeController)
206     Вызывает CellAttributeController->SortElementsByStartingAddress()
211 Вызывает Algo::Sort(CellAttributeControllers, [](const UDMXControlConsoleCellAttributeController* ItemA, const UDMXControlConsoleCellAttributeController* ItemB) { if (!ItemA || !ItemB) { return false; } const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& ElementsA = ItemA->GetElements(); const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& ElementsB = ItemB->GetElements(); if (ElementsA.IsEmpty() || ElementsB.IsEmpty()) { return false; } const TScriptInterface<IDMXControlConsoleFaderGroupElement> ElementA = ElementsA[0]; const TScriptInterface<IDMXControlConsoleFaderGroupElement> ElementB = ElementsB[0]; if (!ElementA || !ElementB) { return false; } const int32 StartingAddressA = ElementA->GetStartingAddress(); const int32 StartingAddressB = ElementB->GetStartingAddress(); return StartingAddressA < StartingAddressB; })
```

<a id="sym-864473"></a>

## UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress::__anon87077c810102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 213 · function

```
UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress::__anon87077c810102(const UDMXControlConsoleCellAttributeController* ItemA, const UDMXControlConsoleCellAttributeController* ItemB)
```

Лямбда AST · строки 213–237

```
212 Захват лямбды — []
214 Если (!ItemA || !ItemB)
216   Возвращает false
219 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& ElementsA = ItemA->GetElements();
220 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& ElementsB = ItemB->GetElements();
221 Если (ElementsA.IsEmpty() || ElementsB.IsEmpty())
223   Возвращает false
226 Объявляет — const TScriptInterface<IDMXControlConsoleFaderGroupElement> ElementA = ElementsA[0];
227 Объявляет — const TScriptInterface<IDMXControlConsoleFaderGroupElement> ElementB = ElementsB[0];
228 Если (!ElementA || !ElementB)
230   Возвращает false
233 Объявляет — const int32 StartingAddressA = ElementA->GetStartingAddress();
234 Объявляет — const int32 StartingAddressB = ElementB->GetStartingAddress();
236 Возвращает StartingAddressA < StartingAddressB
```

<a id="sym-864474"></a>

## UDMXControlConsoleMatrixCellController::GetAllCellAttributeControllersFromElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 240 · function

```
TArray<UDMXControlConsoleCellAttributeController * > UDMXControlConsoleMatrixCellController::GetAllCellAttributeControllersFromElement(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement) const
```

AST · строки 240–275

```
242 Объявляет — TArray<UDMXControlConsoleCellAttributeController*> AllCellAttributeControllers;
243 Если (!InElement || !Elements.Contains(InElement))
245   Возвращает AllCellAttributeControllers
248 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(InElement.GetObject());
249 Если (!MatrixCell)
251   Возвращает AllCellAttributeControllers
254 Объявляет — const TArray<UDMXControlConsoleFaderBase*>& Faders = MatrixCell->GetFaders();
255 Перебор — for (const UDMXControlConsoleFaderBase* Fader : Faders)
257   Если (!Fader)
259     Переходит к следующей итерации — continue;
262   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
263   Если (!ElementController || !CellAttributeControllers.Contains(ElementController))
265     Переходит к следующей итерации — continue;
268   Если (UDMXControlConsoleCellAttributeController* CellAttributeController = Cast<UDMXControlConsoleCellAttributeController>(ElementController))
270     Вызывает AllCellAttributeControllers.AddUnique(CellAttributeController)
274 Возвращает AllCellAttributeControllers
```

<a id="sym-864475"></a>

## UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 277 · function

```
void UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

AST · строки 277–326

```
279 Если (!InElement)
281   Завершает вызов без значения
284 Объявляет — const UDMXControlConsoleFixturePatchMatrixCell* MatrixCell = Cast<UDMXControlConsoleFixturePatchMatrixCell>(InElement.GetObject());
285 Если (!MatrixCell)
287   Завершает вызов без значения
291 Объявляет — const TArray<UDMXControlConsoleFaderBase*>& Faders = MatrixCell->GetFaders();
293 Объявляет — const float NumSteps = Faders.Num();
294 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GenerateCellAttributeControllersSlowTask", "Updating Control Console..."));
295 Вызывает Task.MakeDialogDelayed(.5f)
297 Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
299   Вызывает Task.EnterProgressFrame()
301   Если (!Fader)
303     Переходит к следующей итерации — continue;
306   Объявляет — UDMXControlConsoleCellAttributeController* CellAttributeController = Cast<UDMXControlConsoleCellAttributeController>(Fader->GetElementController());
307   Если (CellAttributeController && CellAttributeControllers.Contains(CellAttributeController))
309     Переходит к следующей итерации — continue;
312   Объявляет — UDMXControlConsoleCellAttributeController* NewController = CreateCellAttributeController(Fader, Fader->GetFaderName());
313   Если (NewController)
315     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
316     Объявляет — const float ValueRange = FMath::Pow(2.f, 8.f * NumChannels) - 1;
317     Объявляет — float ControllerValue = Fader->GetValue() / ValueRange;
318     Объявляет — float ControllerMinValue = Fader->GetMinValue() / ValueRange;
319     Объявляет — float ControllerMaxValue = Fader->GetMaxValue() / ValueRange;
321     Вызывает NewController->SetValue(ControllerValue)
322     Вызывает NewController->SetMinValue(ControllerMinValue)
323     Вызывает NewController->SetMaxValue(ControllerMaxValue)
```

<a id="sym-864476"></a>

## UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 328 · function

```
void UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers()
```

AST · строки 328–345

```
330 Перебор — for (const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element : Elements)
332   Если (Element)
334     Вызывает GenerateCellAttributeControllers(Element)
339 Вызывает CellAttributeControllers.RemoveAll([](const UDMXControlConsoleCellAttributeController* CellAttributeController) { return CellAttributeController && CellAttributeController->GetElements().IsEmpty(); })
344 Вызывает SortCellAttributeControllersByStartingAddress()
```

<a id="sym-864477"></a>

## UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers::__anon87077c810202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.cpp, строка 340 · function

```
UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers::__anon87077c810202(const UDMXControlConsoleCellAttributeController* CellAttributeController)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает CellAttributeController && CellAttributeController->GetElements().IsEmpty()
```

<a id="sym-864478"></a>

## UDMXControlConsoleMatrixCellController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 24 · prototype

```
void UDMXControlConsoleMatrixCellController::Possess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

[Разбор связанной реализации](symbols-0865.md#sym-864462)

Комментарий исходника

```
~ Being UDMXControlConsoleElementController interface
```

<a id="sym-864479"></a>

## UDMXControlConsoleMatrixCellController::Possess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 25 · prototype

```
void UDMXControlConsoleMatrixCellController::Possess(TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements)
```

[Разбор связанной реализации](symbols-0865.md#sym-864463)

<a id="sym-864480"></a>

## UDMXControlConsoleMatrixCellController::UnPossess

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 26 · prototype

```
void UDMXControlConsoleMatrixCellController::UnPossess(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

[Разбор связанной реализации](symbols-0865.md#sym-864464)

<a id="sym-864481"></a>

## UDMXControlConsoleMatrixCellController::Destroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 27 · prototype

```
void UDMXControlConsoleMatrixCellController::Destroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864465)

<a id="sym-864482"></a>

## UDMXControlConsoleMatrixCellController::Group

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 31 · prototype

```
void UDMXControlConsoleMatrixCellController::Group()
```

[Разбор связанной реализации](symbols-0865.md#sym-864466)

Комментарий исходника

```
Groups all the possessed Elements to minimize the number of Cell Attribute Controllers
```

<a id="sym-864483"></a>

## UDMXControlConsoleMatrixCellController::CreateCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 34 · prototype

```
UDMXControlConsoleCellAttributeController * UDMXControlConsoleMatrixCellController::CreateCellAttributeController(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement,const FString & InControllerName="")
```

[Разбор связанной реализации](symbols-0865.md#sym-864467)

Комментарий исходника

```
Creates a Cell Attribute Controller for the given Element
```

<a id="sym-864484"></a>

## UDMXControlConsoleMatrixCellController::CreateCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 37 · prototype

```
UDMXControlConsoleCellAttributeController * UDMXControlConsoleMatrixCellController::CreateCellAttributeController(const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> InElements,const FString & InControllerName="")
```

[Разбор связанной реализации](symbols-0865.md#sym-864468)

Комментарий исходника

```
Creates a Cell Attribute Controller for the given array of Elements
```

<a id="sym-864485"></a>

## UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 40 · prototype

```
void UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864469)

Комментарий исходника

```
Generates a Cell Attribute Controller for each Element of each Matrix Cell possesed by the Controller
```

<a id="sym-864486"></a>

## UDMXControlConsoleMatrixCellController::DeleteCellAttributeController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 43 · prototype

```
void UDMXControlConsoleMatrixCellController::DeleteCellAttributeController(UDMXControlConsoleCellAttributeController * CellAttributeController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864470)

Комментарий исходника

```
Deletes the given Cell Attribute Controller
```

<a id="sym-864487"></a>

## UDMXControlConsoleMatrixCellController::ClearCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 46 · prototype

```
void UDMXControlConsoleMatrixCellController::ClearCellAttributeControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864471)

Комментарий исходника

```
Clears all the Cell Attribute Controllers in this Controller
```

<a id="sym-864488"></a>

## UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 49 · prototype

```
void UDMXControlConsoleMatrixCellController::SortCellAttributeControllersByStartingAddress() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864472)

Комментарий исходника

```
Sorts the array of Cell Attribute Controllers by the starting address of their Elements
```

<a id="sym-864489"></a>

## UDMXControlConsoleMatrixCellController::GetCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 52 · function

```
TArray<UDMXControlConsoleCellAttributeController * > UDMXControlConsoleMatrixCellController::GetCellAttributeControllers() const
```

AST · строки 52–52

```
52 Возвращает CellAttributeControllers
```

<a id="sym-864490"></a>

## UDMXControlConsoleMatrixCellController::GetAllCellAttributeControllersFromElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 55 · prototype

```
TArray<UDMXControlConsoleCellAttributeController * > UDMXControlConsoleMatrixCellController::GetAllCellAttributeControllersFromElement(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864474)

Комментарий исходника

```
Gets an array of all Cell Attribute Controllers which posses Faders of the given Element
```

<a id="sym-864491"></a>

## UDMXControlConsoleMatrixCellController::GetCellAttributeControllersPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 58 · function

```
FName UDMXControlConsoleMatrixCellController::GetCellAttributeControllersPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleMatrixCellController, CellAttributeControllers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleMatrixCellController, CellAttributeControllers)
```

<a id="sym-864492"></a>

## UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 62 · prototype

```
void UDMXControlConsoleMatrixCellController::GenerateCellAttributeControllers(const TScriptInterface<IDMXControlConsoleFaderGroupElement> & InElement)
```

[Разбор связанной реализации](symbols-0865.md#sym-864475)

Комментарий исходника

```
Generates a Cell Attribute Controller for each Fader of the given Element
```

<a id="sym-864493"></a>

## UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Controllers/DMXControlConsoleMatrixCellController.h, строка 65 · prototype

```
void UDMXControlConsoleMatrixCellController::UpdateCellAttributeControllers()
```

[Разбор связанной реализации](symbols-0865.md#sym-864476)

Комментарий исходника

```
Updates the Cell Attribute Controllers array to ensure that each Element has its own Controller
```

<a id="sym-864494"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 28 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout(UDMXControlConsoleFaderGroup * InFaderGroup,const FString & ControllerName,const int32 RowIndex,const int32 ColumnIndex)
```

AST · строки 28–38

```
30 Если (!InFaderGroup)
32   Возвращает nullptr
35 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroupAsArray = { InFaderGroup };
36 Объявляет — UDMXControlConsoleFaderGroupController* NewController = AddToLayout(FaderGroupAsArray, ControllerName, RowIndex, ColumnIndex);
37 Возвращает NewController
```

<a id="sym-864495"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 40 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout(const TArray<UDMXControlConsoleFaderGroup * > InFaderGroups,const FString & ControllerName,const int32 RowIndex,const int32 ColumnIndex)
```

AST · строки 40–55

```
42 Если (InFaderGroups.IsEmpty() || !LayoutRows.IsValidIndex(RowIndex))
44   Возвращает nullptr
47 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = LayoutRows[RowIndex];
48 Если (!LayoutRow)
50   Возвращает nullptr
53 Вызывает LayoutRow->Modify()
54 Возвращает LayoutRow->CreateFaderGroupController(InFaderGroups, ControllerName, ColumnIndex)
```

<a id="sym-864496"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddNewRowToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 57 · function

```
UDMXControlConsoleEditorGlobalLayoutRow * UDMXControlConsoleEditorGlobalLayoutBase::AddNewRowToLayout(const int32 RowIndex)
```

AST · строки 57–69

```
59 Если (RowIndex > LayoutRows.Num())
61   Возвращает nullptr
64 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = NewObject<UDMXControlConsoleEditorGlobalLayoutRow>(this, NAME_None, RF_Transactional);
65 Объявляет — const int32 ValidRowIndex = RowIndex < 0 ? LayoutRows.Num() : RowIndex;
66 Вызывает LayoutRows.Insert(LayoutRow, ValidRowIndex)
68 Возвращает LayoutRow
```

<a id="sym-864497"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetOwnerEditorLayoutsChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 71 · function

```
UDMXControlConsoleEditorLayouts & UDMXControlConsoleEditorGlobalLayoutBase::GetOwnerEditorLayoutsChecked() const
```

Границы Ctags · строки 71–77

```
73 Объявляет — UDMXControlConsoleEditorLayouts* Outer = Cast<UDMXControlConsoleEditorLayouts>(GetOuter());
74 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get layout owner correctly."), *GetName())
76 Возвращает *Outer
```

<a id="sym-864498"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 79 · function

```
UDMXControlConsoleEditorGlobalLayoutRow * UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRow(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 79–83

```
81 Объявляет — const int32 RowIndex = GetFaderGroupControllerRowIndex(FaderGroupController);
82 Возвращает LayoutRows.IsValidIndex(RowIndex) ? LayoutRows[RowIndex] : nullptr
```

<a id="sym-864499"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetAllFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 85 · function

```
TArray<UDMXControlConsoleFaderGroupController * > UDMXControlConsoleEditorGlobalLayoutBase::GetAllFaderGroupControllers() const
```

AST · строки 85–97

```
87 Объявляет — TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers;
88 Перебор — for (const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow : LayoutRows)
90   Если (LayoutRow)
92     Вызывает AllFaderGroupControllers.Append(LayoutRow->GetFaderGroupControllers())
96 Возвращает AllFaderGroupControllers
```

<a id="sym-864500"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 99 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::AddToActiveFaderGroupControllers(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 99–105

```
101 Если (FaderGroupController)
103   Вызывает ActiveFaderGroupControllers.AddUnique(FaderGroupController)
```

<a id="sym-864501"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::RemoveFromActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 107 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::RemoveFromActiveFaderGroupControllers(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 107–113

```
109 Если (FaderGroupController)
111   Вызывает ActiveFaderGroupControllers.Remove(FaderGroupController)
```

<a id="sym-864502"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 115 · function

```
TArray<UDMXControlConsoleFaderGroupController * > UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers() const
```

AST · строки 115–124

```
117 Объявляет — TArray<UDMXControlConsoleFaderGroupController*> AllActiveFaderGroupControllers = GetAllFaderGroupControllers();
118 Вызывает AllActiveFaderGroupControllers.RemoveAll([](const UDMXControlConsoleFaderGroupController* FaderGroupController) { return FaderGroupController && !FaderGroupController->IsActive(); })
123 Возвращает AllActiveFaderGroupControllers
```

<a id="sym-864503"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers::__anon98e12e730102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 119 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers::__anon98e12e730102(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает FaderGroupController && !FaderGroupController->IsActive()
```

<a id="sym-864504"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SetActiveFaderGroupControllersInLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 126 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::SetActiveFaderGroupControllersInLayout(bool bActive)
```

AST · строки 126–140

```
128 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
129 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
131   Если (!FaderGroupController)
133     Переходит к следующей итерации — continue;
136   Объявляет — const bool bActivate = ActiveFaderGroupControllers.Contains(FaderGroupController) ? bActive : !bActive;
137   Вызывает FaderGroupController->Modify()
138   Вызывает FaderGroupController->SetIsActive(bActivate)
```

<a id="sym-864505"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 142 · function

```
int32 UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerRowIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 142–159

```
144 Если (!FaderGroupController)
146   Возвращает INDEX_NONE
149 Перебор — for (const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow : LayoutRows)
151   Если (LayoutRow && LayoutRow->GetFaderGroupControllers().Contains(FaderGroupController))
154     Возвращает LayoutRows.IndexOfByKey(LayoutRow)
158 Возвращает INDEX_NONE
```

<a id="sym-864506"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerColumnIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 161 · function

```
int32 UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerColumnIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 161–178

```
163 Если (!FaderGroupController)
165   Возвращает INDEX_NONE
168 Перебор — for (const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow : LayoutRows)
170   Если (LayoutRow && LayoutRow->GetFaderGroupControllers().Contains(FaderGroupController))
173     Возвращает LayoutRow->GetIndex(FaderGroupController)
177 Возвращает INDEX_NONE
```

<a id="sym-864507"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SetLayoutMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 180 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::SetLayoutMode(const EDMXControlConsoleLayoutMode NewLayoutMode)
```

AST · строки 180–191

```
182 Если (LayoutMode == NewLayoutMode)
184   Завершает вызов без значения
187 Записывает в LayoutMode значение NewLayoutMode
189 Объявляет — const UDMXControlConsoleEditorLayouts& OwnerEditorLayouts = GetOwnerEditorLayoutsChecked();
190 Вызывает OwnerEditorLayouts.OnLayoutModeChanged.Broadcast()
```

<a id="sym-864508"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 193 · function

```
bool UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroupController(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

AST · строки 193–196

```
195 Возвращает GetFaderGroupControllerRowIndex(FaderGroupController) != INDEX_NONE
```

<a id="sym-864509"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 198 · function

```
bool UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup(const UDMXControlConsoleFaderGroup * FaderGroup) const
```

AST · строки 198–213

```
200 Если (!FaderGroup)
202   Возвращает false
205 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
206 Объявляет — const bool bIsFaderGroupPossessedByAnyControllerInLayout = Algo::AnyOf(AllFaderGroupControllers, [FaderGroup](const UDMXControlConsoleFaderGroupController* FaderGroupController) { return FaderGroupController && FaderGroupController->GetFaderGroups().Contains(FaderGroup); });
212 Возвращает bIsFaderGroupPossessedByAnyControllerInLayout
```

<a id="sym-864510"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup::__anon98e12e730202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 208 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup::__anon98e12e730202(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [FaderGroup]
209 Возвращает FaderGroupController && FaderGroupController->GetFaderGroups().Contains(FaderGroup)
```

<a id="sym-864511"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 215 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch(const UDMXEntityFixturePatch * InFixturePatch) const
```

AST · строки 215–244

```
217 Если (!InFixturePatch)
219   Возвращает nullptr
222 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
223 Объявляет — UDMXControlConsoleFaderGroupController* const* FaderGroupControllerPtr = Algo::FindByPredicate(AllFaderGroupControllers, [InFixturePatch](const UDMXControlConsoleFaderGroupController* FaderGroupController) { if (!FaderGroupController) { return false; } const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups(); const TWeakObjectPtr<UDMXControlConsoleFaderGroup>* FaderGroupPtr = Algo::FindByPredicate(FaderGroups, [InFixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch; }); return FaderGroupPtr != nullptr; });
243 Возвращает FaderGroupControllerPtr ? *FaderGroupControllerPtr : nullptr
```

<a id="sym-864512"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch::__anon98e12e730302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 226 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch::__anon98e12e730302(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 226–241

```
225 Захват лямбды — [InFixturePatch]
227 Если (!FaderGroupController)
229   Возвращает false
232 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
233 Объявляет — const TWeakObjectPtr<UDMXControlConsoleFaderGroup>* FaderGroupPtr = Algo::FindByPredicate(FaderGroups, [InFixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch; });
240 Возвращает FaderGroupPtr != nullptr
```

<a id="sym-864513"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch::__anon98e12e730302::__anon98e12e730402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 236 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch::__anon98e12e730302::__anon98e12e730402(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [InFixturePatch]
237 Возвращает FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == InFixturePatch
```

<a id="sym-864514"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 246 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData(const UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 246–303

```
248 Если (!ControlConsoleData)
250   Завершает вызов без значения
253 Вызывает LayoutRows.Reset(LayoutRows.Num())
255 Объявляет — const TArray<UDMXControlConsoleFaderGroupRow*> FaderGroupRows = ControlConsoleData->GetFaderGroupRows();
257 Объявляет — const float NumSteps = FaderGroupRows.Num();
258 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("GenerateLayoutByDataSlowTask", "Updating Control Console..."));
259 Вызывает Task.MakeDialogDelayed(.5f)
261 Перебор — for (const UDMXControlConsoleFaderGroupRow* FaderGroupRow : FaderGroupRows)
263   Вызывает Task.EnterProgressFrame()
265   Если (!FaderGroupRow)
267     Переходит к следующей итерации — continue;
270   Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = NewObject<UDMXControlConsoleEditorGlobalLayoutRow>(this, NAME_None, RF_Transactional);
271   Перебор — for (UDMXControlConsoleFaderGroup* FaderGroup : FaderGroupRow->GetFaderGroups())
273     Если (!FaderGroup)
275       Переходит к следующей итерации — continue;
278     Если (ContainsFaderGroup(FaderGroup))
280       Переходит к следующей итерации — continue;
283     Вызывает LayoutRow->Modify()
284     Вызывает LayoutRow->CreateFaderGroupController(FaderGroup, FaderGroup->GetFaderGroupName())
287   Вызывает LayoutRows.Add(LayoutRow)
291 Вызывает ActiveFaderGroupControllers.RemoveAll( [this](const TWeakObjectPtr<UDMXControlConsoleFaderGroupController>& ActiveFaderGroupController) { return !ActiveFaderGroupController.IsValid() || !ContainsFaderGroupController(ActiveFaderGroupController.Get()); })
298 Если (IsDefaultLayout())
300   Объявляет — constexpr bool bHasFixturePatch = false;
301   Вызывает CleanLayoutFromFaderGroupControllers(bHasFixturePatch)
```

<a id="sym-864515"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData::__anon98e12e730502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 293 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData::__anon98e12e730502(const TWeakObjectPtr<UDMXControlConsoleFaderGroupController>& ActiveFaderGroupController)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Возвращает !ActiveFaderGroupController.IsValid() || !ContainsFaderGroupController(ActiveFaderGroupController.Get())
```

<a id="sym-864516"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 305 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID()
```

AST · строки 305–385

```
307 Объявляет — TMap<int32, TArray<UDMXControlConsoleFaderGroupController*>> UniverseIDToControllersMap = GetUniverseIDToControllersMap();
309 Объявляет — constexpr bool bClearPatchedControllers = true;
310 Объявляет — constexpr bool bClearUnpatchedControllers = true;
311 Вызывает ClearAll(bClearPatchedControllers, bClearUnpatchedControllers)
314 Вызывает UniverseIDToControllersMap.KeySort([](const int32 KeyA, const int32 KeyB) { return KeyA < KeyB; })
320 Перебор — for (const TPair<int32, TArray<UDMXControlConsoleFaderGroupController*>>& UniverseIDToControllers : UniverseIDToControllersMap)
322   Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* NewLayoutRow = AddNewRowToLayout();
323   Если (!NewLayoutRow)
325     Переходит к следующей итерации — continue;
328   Объявляет — const TArray<UDMXControlConsoleFaderGroupController*>& Controllers = UniverseIDToControllers.Value;
330   Объявляет — const float NumSteps = Controllers.Num();
331   Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("SortLayoutSlowTask", "Updating Control Console..."));
332   Вызывает Task.MakeDialogDelayed(.5f)
334   Перебор — for (UDMXControlConsoleFaderGroupController* Controller : Controllers)
336     Вызывает Task.EnterProgressFrame()
338     Если (!Controller)
340       Переходит к следующей итерации — continue;
344     Объявляет — const bool bIsActive = Controller->IsActive();
346     Вызывает Controller->Modify()
347     Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = Controller->GetFaderGroups();
348     Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
350       Если (FaderGroup.IsValid())
352         Вызывает Controller->UnPossess(FaderGroup.Get())
356     Объявляет — TArray<UDMXControlConsoleFaderGroup*> Result;
357     Вызывает Algo::TransformIf(FaderGroups, Result, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid(); }, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.Get(); })
367     Вызывает NewLayoutRow->Modify()
368     Объявляет — UDMXControlConsoleFaderGroupController* SortedController = NewLayoutRow->CreateFaderGroupController(Result, Controller->GetUserName());
369     Если (SortedController)
371       Вызывает SortedController->Modify()
372       Если (FaderGroups.Num() > 1)
374         Вызывает SortedController->Group()
377       Вызывает SortedController->SetIsActive(bIsActive)
378       Если (bIsActive)
380         Вызывает AddToActiveFaderGroupControllers(SortedController)
```

<a id="sym-864517"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 315 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730602(const int32 KeyA, const int32 KeyB)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — []
316 Возвращает KeyA < KeyB
```

<a id="sym-864518"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 359 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730702(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — []
360 Возвращает FaderGroup.IsValid()
```

<a id="sym-864519"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 363 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID::__anon98e12e730802(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает FaderGroup.Get()
```

<a id="sym-864520"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 387 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::ClearAll(const bool bPatchedControllers,const bool bUnpatchedControllers)
```

AST · строки 387–404

```
389 Если (bPatchedControllers && bUnpatchedControllers)
391   Вызывает LayoutRows.Reset()
392   Вызывает ActiveFaderGroupControllers.Reset()
394 Иначе
394   Если (bPatchedControllers)
396     Объявляет — constexpr bool bHasFixturePatch = true;
397     Вызывает CleanLayoutFromFaderGroupControllers(bHasFixturePatch)
399   Иначе
399     Если (bUnpatchedControllers)
401       Объявляет — constexpr bool bHasFixturePatch = false;
402       Вызывает CleanLayoutFromFaderGroupControllers(bHasFixturePatch)
```

<a id="sym-864521"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 406 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows()
```

AST · строки 406–422

```
408 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
409 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
411   Если (FaderGroupController && FaderGroupController->GetFaderGroups().IsEmpty())
413     Вызывает FaderGroupController->Modify()
414     Вызывает FaderGroupController->Destroy()
418 Вызывает LayoutRows.RemoveAll([](const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow) { return LayoutRow && LayoutRow->GetFaderGroupControllers().IsEmpty(); })
```

<a id="sym-864522"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows::__anon98e12e730902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 419 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows::__anon98e12e730902(const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — []
420 Возвращает LayoutRow && LayoutRow->GetFaderGroupControllers().IsEmpty()
```

<a id="sym-864523"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::Register

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 424 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::Register(UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 424–456

```
426 Если (!ensureMsgf(ControlConsoleData, TEXT("Invalid control console data, cannot register layout correctly.")))
428   Завершает вызов без значения
431 Если (!ensureMsgf(!bIsRegistered, TEXT("Layout already registered to dmx library delegates.")))
433   Завершает вызов без значения
436 Объявляет — UDMXControlConsoleEditorLayouts& OwnerEditorLayouts = GetOwnerEditorLayoutsChecked();
437 Если (!OwnerEditorLayouts.GetOnActiveLayoutChanged().IsBoundToObject(this))
439   Вызывает OwnerEditorLayouts.GetOnActiveLayoutChanged().AddUObject(this, &UDMXControlConsoleEditorGlobalLayoutBase::OnActiveLayoutChanged)
442 Если (IsDefaultLayout())
444   Если (!UDMXLibrary::GetOnEntitiesRemoved().IsBoundToObject(this))
446     Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddUObject(this, &UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary)
449   Если (!ControlConsoleData->GetOnFaderGroupAdded().IsBoundToObject(this))
451     Вызывает ControlConsoleData->GetOnFaderGroupAdded().AddUObject(this, &UDMXControlConsoleEditorGlobalLayoutBase::OnFaderGroupAddedToData)
455 Записывает в bIsRegistered значение true
```

<a id="sym-864524"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::Unregister

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 458 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::Unregister(UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 458–490

```
460 Если (!ensureMsgf(ControlConsoleData, TEXT("Invalid control console data, cannot register layout correctly.")))
462   Завершает вызов без значения
465 Если (!ensureMsgf(bIsRegistered, TEXT("Layout already unregistered from dmx library delegates.")))
467   Завершает вызов без значения
470 Объявляет — UDMXControlConsoleEditorLayouts& OwnerEditorLayouts = GetOwnerEditorLayoutsChecked();
471 Если (OwnerEditorLayouts.GetOnActiveLayoutChanged().IsBoundToObject(this))
473   Вызывает OwnerEditorLayouts.GetOnActiveLayoutChanged().RemoveAll(this)
476 Если (IsDefaultLayout())
478   Если (UDMXLibrary::GetOnEntitiesRemoved().IsBoundToObject(this))
480     Вызывает UDMXLibrary::GetOnEntitiesRemoved().RemoveAll(this)
483   Если (ControlConsoleData->GetOnFaderGroupAdded().IsBoundToObject(this))
485     Вызывает ControlConsoleData->GetOnFaderGroupAdded().RemoveAll(this)
489 Записывает в bIsRegistered значение false
```

<a id="sym-864525"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 492 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::PostLoad()
```

AST · строки 492–515

```
494 Вызывает Super::PostLoad()
496 Вызывает ClearEmptyLayoutRows()
498 Если (IsDefaultLayout())
502   Объявляет — UDMXControlConsoleEditorLayouts* Layouts = Cast<UDMXControlConsoleEditorLayouts>(GetOuter());
503   Объявляет — UDMXControlConsole* OwnerControlConsole = Layouts ? Cast<UDMXControlConsole>(Layouts->GetOuter()) : nullptr;
504   Объявляет — UDMXControlConsoleData* ControlConsoleData = OwnerControlConsole ? OwnerControlConsole->GetControlConsoleData() : nullptr;
505   Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = ControlConsoleData ? ControlConsoleData->GetAllFaderGroups() : TArray<UDMXControlConsoleFaderGroup*>();
506   Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : FaderGroups)
508     Если (FaderGroup && FaderGroup->HasFixturePatch() && !ContainsFaderGroup(FaderGroup))
511       Вызывает OnFaderGroupAddedToData(FaderGroup)
```

<a id="sym-864526"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::IsDefaultLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 517 · function

```
bool UDMXControlConsoleEditorGlobalLayoutBase::IsDefaultLayout() const
```

AST · строки 517–521

```
519 Объявляет — const UDMXControlConsoleEditorLayouts& OwnerEditorLayouts = GetOwnerEditorLayoutsChecked();
520 Возвращает &OwnerEditorLayouts.GetDefaultLayoutChecked() == this
```

<a id="sym-864527"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 523 · function

```
TMap<int32,TArray<UDMXControlConsoleFaderGroupController * >> UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap() const
```

AST · строки 523–574

```
525 Объявляет — TMap<int32, TArray<UDMXControlConsoleFaderGroupController*>> UniverseIDToControllersMap;
526 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = GetAllFaderGroupControllers();
527 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
529   Если (!FaderGroupController)
531     Переходит к следующей итерации — continue;
534   Объявляет — TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = FaderGroupController->GetFaderGroups();
535   Если (FaderGroups.IsEmpty())
537     Переходит к следующей итерации — continue;
540   Объявляет — int32 UniverseID = 0;
541   Если (FaderGroupController->HasFixturePatch())
544     Вызывает Algo::StableSortBy(FaderGroups, [](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item) -> int64 { if (!Item.IsValid()) { return TNumericLimits<int64>::Max(); } const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr; if (FixturePatch) { return (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); } else { return TNumericLimits<int64>::Max(); } })
563     Если (const UDMXEntityFixturePatch* FixturePatch = FaderGroups[0]->GetFixturePatch())
565       Записывает в UniverseID значение FixturePatch->GetUniverseID()
569   Объявляет — TArray<UDMXControlConsoleFaderGroupController*>& Controllers = UniverseIDToControllersMap.FindOrAdd(UniverseID);
570   Вызывает Controllers.Add(FaderGroupController)
573 Возвращает UniverseIDToControllersMap
```

<a id="sym-864528"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap::__anon98e12e730a02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 546 · function

```
int64 UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap::__anon98e12e730a02(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& Item)
```

Лямбда AST · строки 546–561

```
545 Захват лямбды — []
547 Если (!Item.IsValid())
549   Возвращает TNumericLimits<int64>::Max()
552 Объявляет — const UDMXEntityFixturePatch* FixturePatch = Item.IsValid() ? Item->GetFixturePatch() : nullptr;
553 Если (FixturePatch)
555   Возвращает (int64)FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
557 Иначе
559   Возвращает TNumericLimits<int64>::Max()
```

<a id="sym-864529"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::UpdateActiveLayoutByControllersData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 576 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::UpdateActiveLayoutByControllersData() const
```

AST · строки 576–617

```
578 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = GetOwnerEditorLayoutsChecked().GetActiveLayout();
579 Если (ActiveLayout != this)
581   Завершает вызов без значения
584 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
586 Объявляет — const float NumSteps = AllFaderGroupControllers.Num();
587 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("UpdateLayoutByControllersDataSlowTask", "Updating Control Console..."));
588 Вызывает Task.MakeDialogDelayed(.5f)
590 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
592   Вызывает Task.EnterProgressFrame()
594   Если (!FaderGroupController)
596     Переходит к следующей итерации — continue;
599   Вызывает FaderGroupController->Modify()
602   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
603   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
605     Если (FaderGroup.IsValid())
607       Вызывает FaderGroupController->Possess(FaderGroup.Get())
611   Вызывает FaderGroupController->GenerateElementControllers()
612   Если (FaderGroups.Num() > 1)
614     Вызывает FaderGroupController->Group()
```

<a id="sym-864530"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 619 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

AST · строки 619–625

```
621 Если (ActiveLayout == this)
623   Вызывает UpdateActiveLayoutByControllersData()
```

<a id="sym-864531"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 627 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

AST · строки 627–679

```
629 Если (Entities.IsEmpty())
631   Завершает вызов без значения
634 Вызывает Modify()
636 Перебор — for (const UDMXEntity* Entity : Entities)
638   Объявляет — const UDMXEntityFixturePatch* FixturePatch = Cast<UDMXEntityFixturePatch>(Entity);
639   Если (!FixturePatch)
641     Переходит к следующей итерации — continue;
644   Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = FindFaderGroupControllerByFixturePatch(FixturePatch);
645   Если (!FaderGroupController)
647     Переходит к следующей итерации — continue;
650   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = FaderGroupController->GetFaderGroups();
651   Объявляет — const TWeakObjectPtr<UDMXControlConsoleFaderGroup>* PatchedFaderGroup = Algo::FindByPredicate(FaderGroups, [FixturePatch](const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup) { return FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == FixturePatch; });
657   Если (!PatchedFaderGroup)
659     Переходит к следующей итерации — continue;
662   Вызывает FaderGroupController->Modify()
663   Вызывает FaderGroupController->UnPossess(PatchedFaderGroup->Get())
664   Вызывает FaderGroupController->GenerateElementControllers()
665   Если (FaderGroupController->GetFaderGroups().Num() > 1)
667     Вызывает FaderGroupController->Group()
669   Иначе
669     Если (FaderGroupController->GetFaderGroups().IsEmpty())
671       Вызывает RemoveFromActiveFaderGroupControllers(FaderGroupController)
672       Вызывает FaderGroupController->Destroy()
676 Объявляет — constexpr bool bHasFixturePatch = false;
677 Вызывает CleanLayoutFromFaderGroupControllers(bHasFixturePatch)
678 Вызывает ClearEmptyLayoutRows()
```

<a id="sym-864532"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary::__anon98e12e730b02

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 653 · function

```
UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary::__anon98e12e730b02(const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup)
```

Лямбда AST · строки 653–655

```
652 Захват лямбды — [FixturePatch]
654 Возвращает FaderGroup.IsValid() && FaderGroup->GetFixturePatch() == FixturePatch
```

<a id="sym-864533"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnFaderGroupAddedToData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 681 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnFaderGroupAddedToData(const UDMXControlConsoleFaderGroup * FaderGroup)
```

AST · строки 681–703

```
683 Если (!FaderGroup || !FaderGroup->HasFixturePatch() || ContainsFaderGroup(FaderGroup))
685   Завершает вызов без значения
688 Вызывает Modify()
690 Объявляет — UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = AddNewRowToLayout();
691 Вызывает LayoutRow->Modify()
692 Вызывает LayoutRow->CreateFaderGroupController(const_cast<UDMXControlConsoleFaderGroup*>(FaderGroup), FaderGroup->GetFaderGroupName())
693 Вызывает LayoutRows.Add(LayoutRow)
695 Вызывает SortLayoutByUniverseID()
698 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = GetOwnerEditorLayoutsChecked().GetActiveLayout();
699 Если (ActiveLayout && ActiveLayout != &GetOwnerEditorLayoutsChecked().GetDefaultLayoutChecked())
701   Вызывает ActiveLayout->UpdateActiveLayoutByControllersData()
```

<a id="sym-864534"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::CleanLayoutFromFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 705 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::CleanLayoutFromFaderGroupControllers(const bool bHasFixturePatch)
```

AST · строки 705–735

```
707 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
708 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
710   Если (!FaderGroupController)
712     Переходит к следующей итерации — continue;
716   Объявляет — const bool bMatchCondition = (FaderGroupController->HasFixturePatch() && bHasFixturePatch) || (!FaderGroupController->HasFixturePatch() && !bHasFixturePatch);
720   Если (bMatchCondition)
722     Вызывает RemoveFromActiveFaderGroupControllers(FaderGroupController)
724     Вызывает FaderGroupController->Modify()
725     Вызывает FaderGroupController->Destroy()
729 Если (!bHasFixturePatch)
731   Вызывает CleanDefaultLayoutFromUnpatchedFaderGroups()
734 Вызывает ClearEmptyLayoutRows()
```

<a id="sym-864535"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::CleanDefaultLayoutFromUnpatchedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.cpp, строка 737 · function

```
void UDMXControlConsoleEditorGlobalLayoutBase::CleanDefaultLayoutFromUnpatchedFaderGroups()
```

AST · строки 737–776

```
740 Если (!IsDefaultLayout())
742   Завершает вызов без значения
745 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = GetAllFaderGroupControllers();
746 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
748   Если (!FaderGroupController)
750     Переходит к следующей итерации — continue;
753   Вызывает FaderGroupController->Modify()
755   Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>> FaderGroups = FaderGroupController->GetFaderGroups();
756   Перебор — for (const TWeakObjectPtr<UDMXControlConsoleFaderGroup>& FaderGroup : FaderGroups)
758     Если (!FaderGroup.IsValid() || FaderGroup->HasFixturePatch())
760       Переходит к следующей итерации — continue;
763     Вызывает FaderGroupController->UnPossess(FaderGroup.Get())
764     Вызывает FaderGroupController->GenerateElementControllers()
765     Если (FaderGroupController->GetFaderGroups().Num() > 1)
767       Вызывает FaderGroupController->Group()
769     Иначе
769       Если (FaderGroupController->GetFaderGroups().IsEmpty())
771         Вызывает RemoveFromActiveFaderGroupControllers(FaderGroupController)
772         Вызывает FaderGroupController->Destroy()
```

<a id="sym-864536"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 39 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout(UDMXControlConsoleFaderGroup * InFaderGroup,const FString & ControllerName="",const int32 RowIndex=INDEX_NONE,const int32 ColumnIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0865.md#sym-864494)

Комментарий исходника

```
Adds a new Controller for the given Fader Group to the layout, at the given row/column index
```

<a id="sym-864537"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 42 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::AddToLayout(const TArray<UDMXControlConsoleFaderGroup * > InFaderGroups,const FString & ControllerName="",const int32 RowIndex=INDEX_NONE,const int32 ColumnIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0865.md#sym-864495)

Комментарий исходника

```
Adds a new Controller for the given array of Fader Groups to the layout, at the given row/column index
```

<a id="sym-864538"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddNewRowToLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 45 · prototype

```
UDMXControlConsoleEditorGlobalLayoutRow * UDMXControlConsoleEditorGlobalLayoutBase::AddNewRowToLayout(const int32 RowIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0865.md#sym-864496)

Комментарий исходника

```
Adds a new Layout Row at the given index
```

<a id="sym-864539"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetOwnerEditorLayoutsChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 48 · prototype

```
UDMXControlConsoleEditorLayouts & UDMXControlConsoleEditorGlobalLayoutBase::GetOwnerEditorLayoutsChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864497)

Комментарий исходника

```
Gets the editor layouts object which owns this layout
```

<a id="sym-864540"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRows

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 51 · function

```
const TArray<UDMXControlConsoleEditorGlobalLayoutRow * > & UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRows() const
```

Границы Ctags · строки 51–51

```
51 Возвращает LayoutRows
```

<a id="sym-864541"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 54 · prototype

```
UDMXControlConsoleEditorGlobalLayoutRow * UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutRow(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864498)

Комментарий исходника

```
Gets the Layout Row which owns the given Fader Group Controller, if valid
```

<a id="sym-864542"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetAllFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 57 · prototype

```
TArray<UDMXControlConsoleFaderGroupController * > UDMXControlConsoleEditorGlobalLayoutBase::GetAllFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864499)

Комментарий исходника

```
Gets an array of all the Fader Group Controllers in this layout
```

<a id="sym-864543"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::AddToActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 60 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::AddToActiveFaderGroupControllers(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864500)

Комментарий исходника

```
Adds the given Fader Group Controller to the array of active Controllers
```

<a id="sym-864544"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::RemoveFromActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 63 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::RemoveFromActiveFaderGroupControllers(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864501)

Комментарий исходника

```
Removes the given Fader Group Controller form the array of active Controllers
```

<a id="sym-864545"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 66 · prototype

```
TArray<UDMXControlConsoleFaderGroupController * > UDMXControlConsoleEditorGlobalLayoutBase::GetAllActiveFaderGroupControllers() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864502)

Комментарий исходника

```
Gets an array of all the active Fader Group Controllers in this layout
```

<a id="sym-864546"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SetActiveFaderGroupControllersInLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 69 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::SetActiveFaderGroupControllersInLayout(bool bActive)
```

[Разбор связанной реализации](symbols-0865.md#sym-864504)

Комментарий исходника

```
Sets the activity state of all the Fader Group Controllers in the layout
```

<a id="sym-864547"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 72 · prototype

```
int32 UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerRowIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864505)

Комментарий исходника

```
Gets the row index of the given Fader Group Controller, if valid
```

<a id="sym-864548"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerColumnIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 75 · prototype

```
int32 UDMXControlConsoleEditorGlobalLayoutBase::GetFaderGroupControllerColumnIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864506)

Комментарий исходника

```
Gets the column index of the given Fader Group Controller, if valid
```

<a id="sym-864549"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 78 · function

```
EDMXControlConsoleLayoutMode UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutMode() const
```

AST · строки 78–78

```
78 Возвращает LayoutMode
```

<a id="sym-864550"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SetLayoutMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 81 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::SetLayoutMode(const EDMXControlConsoleLayoutMode NewLayoutMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864507)

Комментарий исходника

```
Sets the current layout mode
```

<a id="sym-864551"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 84 · prototype

```
bool UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroupController(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864508)

Комментарий исходника

```
True if the layout contains the given Fader Group Controller
```

<a id="sym-864552"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 87 · prototype

```
bool UDMXControlConsoleEditorGlobalLayoutBase::ContainsFaderGroup(const UDMXControlConsoleFaderGroup * FaderGroup) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864509)

Комментарий исходника

```
True if one of the Controllers in the layout possesses the given Fader Group
```

<a id="sym-864553"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 90 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutBase::FindFaderGroupControllerByFixturePatch(const UDMXEntityFixturePatch * InFixturePatch) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864511)

Комментарий исходника

```
Finds the Fader Group Controller matching the given Fixture Patch in the layout, if valid
```

<a id="sym-864554"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 93 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::GenerateLayoutByControlConsoleData(const UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864514)

Комментарий исходника

```
Generates Layout Rows by the given Control Console Data
```

<a id="sym-864555"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 96 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::SortLayoutByUniverseID()
```

[Разбор связанной реализации](symbols-0865.md#sym-864516)

Комментарий исходника

```
Sorts the the Controllers in the layout by their universe id
```

<a id="sym-864556"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ClearAll

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 104 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::ClearAll(const bool bPatchedControllers,const bool bUnpatchedControllers)
```

[Разбор связанной реализации](symbols-0865.md#sym-864520)

Комментарий исходника

```
Clears all Layout Rows

@param bPatchedControllers True to clear all patched Fader Group Controllers
@param bUnpatchedControllers True to clear all unpatched Fader Group Controllers
```

<a id="sym-864557"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 107 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::ClearEmptyLayoutRows()
```

[Разбор связанной реализации](symbols-0865.md#sym-864521)

Комментарий исходника

```
Clears all empty Layout Rows in the layout
```

<a id="sym-864558"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::Register

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 110 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::Register(UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864523)

Комментарий исходника

```
Registers this layout
```

<a id="sym-864559"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::Unregister

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 113 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::Unregister(UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864524)

Комментарий исходника

```
Unregisters this layout
```

<a id="sym-864560"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::IsRegistered

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 116 · function

```
bool UDMXControlConsoleEditorGlobalLayoutBase::IsRegistered() const
```

AST · строки 116–116

```
116 Возвращает bIsRegistered
```

<a id="sym-864561"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 119 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::PostLoad()
```

[Разбор связанной реализации](symbols-0865.md#sym-864525)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-864562"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutModePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 123 · function

```
FName UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutModePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleEditorGlobalLayoutBase, LayoutMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleEditorGlobalLayoutBase, LayoutMode)
```

<a id="sym-864563"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutNamePropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 124 · function

```
FName UDMXControlConsoleEditorGlobalLayoutBase::GetLayoutNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleEditorGlobalLayoutBase, LayoutName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleEditorGlobalLayoutBase, LayoutName)
```

<a id="sym-864564"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::IsDefaultLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 132 · prototype

```
bool UDMXControlConsoleEditorGlobalLayoutBase::IsDefaultLayout() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864526)

Комментарий исходника

```
True if this layout is the Default Layout
```

<a id="sym-864565"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 135 · prototype

```
TMap<int32,TArray<UDMXControlConsoleFaderGroupController * >> UDMXControlConsoleEditorGlobalLayoutBase::GetUniverseIDToControllersMap() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864527)

Комментарий исходника

```
Gets a map where each Fader Group Controllers in this layout is sorted by universe id
```

<a id="sym-864566"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::UpdateActiveLayoutByControllersData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 138 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::UpdateActiveLayoutByControllersData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864529)

Комментарий исходника

```
Updates this layout according to its Controllers data, if it's the active layout
```

<a id="sym-864567"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 141 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnActiveLayoutChanged(const UDMXControlConsoleEditorGlobalLayoutBase * ActiveLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864530)

Комментарий исходника

```
Called when the active layout has changed
```

<a id="sym-864568"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 144 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnFixturePatchRemovedFromLibrary(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0865.md#sym-864531)

Комментарий исходника

```
Called when a Fixture Patch was removed from a DMX Library
```

<a id="sym-864569"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::OnFaderGroupAddedToData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 147 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::OnFaderGroupAddedToData(const UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864533)

Комментарий исходника

```
Called when a Fader Group was added to the Control Console Data
```

<a id="sym-864570"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::CleanLayoutFromFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 150 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::CleanLayoutFromFaderGroupControllers(const bool bHasFixturePatch)
```

[Разбор связанной реализации](symbols-0865.md#sym-864534)

Комментарий исходника

```
Called to clean this layout from specified Fader Group Controllers
```

<a id="sym-864571"></a>

## UDMXControlConsoleEditorGlobalLayoutBase::CleanDefaultLayoutFromUnpatchedFaderGroups

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutBase.h, строка 153 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutBase::CleanDefaultLayoutFromUnpatchedFaderGroups()
```

[Разбор связанной реализации](symbols-0865.md#sym-864535)

Комментарий исходника

```
Called to clean the default layout from unpatched Fader Groups
```

<a id="sym-864572"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 11 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController(UDMXControlConsoleFaderGroup * InFaderGroup,const FString & ControllerName,const int32 Index)
```

AST · строки 11–21

```
13 Если (!InFaderGroup)
15   Возвращает nullptr
18 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroupAsArray = { InFaderGroup };
19 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = CreateFaderGroupController(FaderGroupAsArray, ControllerName, Index);
20 Возвращает FaderGroupController
```

<a id="sym-864573"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 23 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController(const TArray<UDMXControlConsoleFaderGroup * > InFaderGroups,const FString & ControllerName,const int32 Index)
```

AST · строки 23–40

```
25 Если (InFaderGroups.IsEmpty() || Index > FaderGroupControllers.Num())
27   Возвращает nullptr
30 Объявляет — UDMXControlConsoleFaderGroupController* FaderGroupController = NewObject<UDMXControlConsoleFaderGroupController>(this, NAME_None, RF_Transactional);
31 Вызывает FaderGroupController->Possess(InFaderGroups)
33 Объявляет — const FString NewName = ControllerName.IsEmpty() ? FString::FromInt(FaderGroupControllers.Num() + 1) : ControllerName;
34 Вызывает FaderGroupController->SetUserName(NewName)
36 Объявляет — const int32 ValidIndex = Index < 0 ? FaderGroupControllers.Num() : Index;
37 Вызывает FaderGroupControllers.Insert(FaderGroupController, ValidIndex)
39 Возвращает FaderGroupController
```

<a id="sym-864574"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::DeleteFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 42 · function

```
void UDMXControlConsoleEditorGlobalLayoutRow::DeleteFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 42–55

```
44 Если (!ensureMsgf(FaderGroupController, TEXT("Invalid fader group controller, cannot delete from '%s'."), *GetName()))
46   Завершает вызов без значения
49 Если (!ensureMsgf(FaderGroupControllers.Contains(FaderGroupController), TEXT("'%s' layout row is not owner of '%s'. Cannot delete fader group controller correctly."), *GetName(), *FaderGroupController->GetUserName()))
51   Завершает вызов без значения
54 Вызывает FaderGroupControllers.Remove(FaderGroupController)
```

<a id="sym-864575"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 57 · function

```
int32 UDMXControlConsoleEditorGlobalLayoutRow::GetRowIndex() const
```

AST · строки 57–63

```
59 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase& OwnerLayout = GetOwnerLayoutChecked();
61 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutRow*> LayoutRows = OwnerLayout.GetLayoutRows();
62 Возвращает LayoutRows.IndexOfByKey(this)
```

<a id="sym-864576"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetOwnerLayoutChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 65 · function

```
UDMXControlConsoleEditorGlobalLayoutBase & UDMXControlConsoleEditorGlobalLayoutRow::GetOwnerLayoutChecked() const
```

Границы Ctags · строки 65–71

```
67 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* Outer = Cast<UDMXControlConsoleEditorGlobalLayoutBase>(GetOuter());
68 Вызывает checkf(Outer, TEXT("Invalid outer for '%s', cannot get layout row owner correctly."), *GetName())
70 Возвращает *Outer
```

<a id="sym-864577"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllerAt

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 73 · function

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllerAt(int32 Index) const
```

AST · строки 73–76

```
75 Возвращает FaderGroupControllers.IsValidIndex(Index) ? FaderGroupControllers[Index].Get() : nullptr
```

<a id="sym-864578"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.cpp, строка 78 · function

```
int32 UDMXControlConsoleEditorGlobalLayoutRow::GetIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

Возвращает результат FaderGroupControllers.IndexOfByKey с аргументами FaderGroupController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FaderGroupControllers.IndexOfByKey(FaderGroupController)
```

<a id="sym-864579"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 24 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController(UDMXControlConsoleFaderGroup * InFaderGroup,const FString & ControllerName="",const int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0865.md#sym-864572)

Комментарий исходника

```
Creates a Controller for the given Fader Group
```

<a id="sym-864580"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 27 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::CreateFaderGroupController(const TArray<UDMXControlConsoleFaderGroup * > InFaderGroups,const FString & ControllerName="",const int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0865.md#sym-864573)

Комментарий исходника

```
Creates a Controller for the given array of Fader Groups
```

<a id="sym-864581"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::DeleteFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 30 · prototype

```
void UDMXControlConsoleEditorGlobalLayoutRow::DeleteFaderGroupController(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864574)

Комментарий исходника

```
Deletes the given Fader Group Controller
```

<a id="sym-864582"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 33 · function

```
const TArray<UDMXControlConsoleFaderGroupController * > & UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllers() const
```

Границы Ctags · строки 33–33

```
33 Возвращает FaderGroupControllers
```

<a id="sym-864583"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetRowIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 36 · prototype

```
int32 UDMXControlConsoleEditorGlobalLayoutRow::GetRowIndex() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864575)

Комментарий исходника

```
Gets the Index of this row according to the owner layout
```

<a id="sym-864584"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetOwnerLayoutChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 39 · prototype

```
UDMXControlConsoleEditorGlobalLayoutBase & UDMXControlConsoleEditorGlobalLayoutRow::GetOwnerLayoutChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864576)

Комментарий исходника

```
Gets the layout that owns this row
```

<a id="sym-864585"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllerAt

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 42 · prototype

```
UDMXControlConsoleFaderGroupController * UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllerAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864577)

Комментарий исходника

```
Gets the Fader Group Controller at the given index, if valid
```

<a id="sym-864586"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetIndex

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 45 · prototype

```
int32 UDMXControlConsoleEditorGlobalLayoutRow::GetIndex(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864578)

Комментарий исходника

```
Gets index of the given Fader Group Controller, if valid
```

<a id="sym-864587"></a>

## UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllersPropertyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorGlobalLayoutRow.h, строка 48 · function

```
FName UDMXControlConsoleEditorGlobalLayoutRow::GetFaderGroupControllersPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXControlConsoleEditorGlobalLayoutRow, FaderGroupControllers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает GET_MEMBER_NAME_CHECKED(UDMXControlConsoleEditorGlobalLayoutRow, FaderGroupControllers)
```

<a id="sym-864588"></a>

## UDMXControlConsoleEditorLayouts::UDMXControlConsoleEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 13 · function

```
UDMXControlConsoleEditorLayouts::UDMXControlConsoleEditorLayouts()
```

AST · строки 13–16

```
15 Записывает в DefaultLayout значение CreateDefaultSubobject<UDMXControlConsoleEditorGlobalLayoutBase>(TEXT("DefaultLayout"))
```

<a id="sym-864589"></a>

## UDMXControlConsoleEditorLayouts::AddUserLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 18 · function

```
UDMXControlConsoleEditorGlobalLayoutBase * UDMXControlConsoleEditorLayouts::AddUserLayout(const FString & LayoutName)
```

AST · строки 18–31

```
20 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase* NewUserLayout = NewObject<UDMXControlConsoleEditorGlobalLayoutBase>(this, NAME_None, RF_Transactional);
21 Записывает в NewUserLayout->LayoutName значение GenerateUniqueUserLayoutName(LayoutName)
23 Объявляет — const UDMXControlConsole* OwnerConsole = Cast<UDMXControlConsole>(GetOuter());
24 Если (OwnerConsole)
26   Вызывает NewUserLayout->Register(OwnerConsole->GetControlConsoleData())
29 Вызывает UserLayouts.Add(NewUserLayout)
30 Возвращает NewUserLayout
```

<a id="sym-864590"></a>

## UDMXControlConsoleEditorLayouts::DeleteUserLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 33 · function

```
void UDMXControlConsoleEditorLayouts::DeleteUserLayout(UDMXControlConsoleEditorGlobalLayoutBase * UserLayout)
```

AST · строки 33–52

```
35 Если (!ensureMsgf(UserLayout, TEXT("Invalid layout, cannot delete from '%s'."), *GetName()))
37   Завершает вызов без значения
40 Если (!ensureMsgf(UserLayouts.Contains(UserLayout), TEXT("'%s' is not owner of '%s'. Cannot delete layout correctly."), *GetName(), *UserLayout->LayoutName))
42   Завершает вызов без значения
45 Объявляет — const UDMXControlConsole* OwnerConsole = Cast<UDMXControlConsole>(GetOuter());
46 Если (OwnerConsole)
48   Вызывает UserLayout->Unregister(OwnerConsole->GetControlConsoleData())
51 Вызывает UserLayouts.Remove(UserLayout)
```

<a id="sym-864591"></a>

## UDMXControlConsoleEditorLayouts::FindUserLayoutByName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 54 · function

```
UDMXControlConsoleEditorGlobalLayoutBase * UDMXControlConsoleEditorLayouts::FindUserLayoutByName(const FString & LayoutName) const
```

AST · строки 54–63

```
56 Объявляет — const TObjectPtr<UDMXControlConsoleEditorGlobalLayoutBase>* UserLayout = Algo::FindByPredicate(UserLayouts, [LayoutName](const UDMXControlConsoleEditorGlobalLayoutBase* CustomLayout) { return IsValid(CustomLayout) && CustomLayout->LayoutName == LayoutName; });
62 Возвращает UserLayout ? UserLayout->Get() : nullptr
```

<a id="sym-864592"></a>

## UDMXControlConsoleEditorLayouts::FindUserLayoutByName::__anon592a0f1a0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 58 · function

```
UDMXControlConsoleEditorLayouts::FindUserLayoutByName::__anon592a0f1a0102(const UDMXControlConsoleEditorGlobalLayoutBase* CustomLayout)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [LayoutName]
59 Возвращает IsValid(CustomLayout) && CustomLayout->LayoutName == LayoutName
```

<a id="sym-864593"></a>

## UDMXControlConsoleEditorLayouts::ClearUserLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 65 · function

```
void UDMXControlConsoleEditorLayouts::ClearUserLayouts()
```

AST · строки 65–82

```
67 Записывает в ActiveLayout значение DefaultLayout
69 Объявляет — const UDMXControlConsole* OwnerConsole = Cast<UDMXControlConsole>(GetOuter());
70 Если (OwnerConsole)
72   Перебор — for (UDMXControlConsoleEditorGlobalLayoutBase* UserLayout : UserLayouts)
74     Если (UserLayout)
76       Вызывает UserLayout->Unregister(OwnerConsole->GetControlConsoleData())
81 Вызывает UserLayouts.Reset()
```

<a id="sym-864594"></a>

## UDMXControlConsoleEditorLayouts::GetDefaultLayoutChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 84 · function

```
UDMXControlConsoleEditorGlobalLayoutBase & UDMXControlConsoleEditorLayouts::GetDefaultLayoutChecked() const
```

Границы Ctags · строки 84–88

```
86 Вызывает checkf(DefaultLayout, TEXT("Invalid default layout, cannot get from '%s'."), *GetName())
87 Возвращает *DefaultLayout
```

<a id="sym-864595"></a>

## UDMXControlConsoleEditorLayouts::SetActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 90 · function

```
void UDMXControlConsoleEditorLayouts::SetActiveLayout(UDMXControlConsoleEditorGlobalLayoutBase * InLayout)
```

AST · строки 90–100

```
92 Если (InLayout && InLayout != ActiveLayout)
94   Записывает в ActiveLayout значение InLayout
95   Вызывает ActiveLayout->SetActiveFaderGroupControllersInLayout(true)
97   Вызывает OnActiveLayoutChanged.Broadcast(ActiveLayout)
98   Вызывает OnLayoutModeChanged.Broadcast()
```

<a id="sym-864596"></a>

## UDMXControlConsoleEditorLayouts::UpdateDefaultLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 102 · function

```
void UDMXControlConsoleEditorLayouts::UpdateDefaultLayout()
```

AST · строки 102–117

```
104 Если (!DefaultLayout)
106   Завершает вызов без значения
109 Объявляет — const UDMXControlConsole* OwnerConsole = Cast<UDMXControlConsole>(GetOuter());
110 Если (!ensureMsgf(OwnerConsole, TEXT("Invalid outer for '%s', cannot update layouts correctly."), *GetName()))
112   Завершает вызов без значения
115 Вызывает DefaultLayout->Modify()
116 Вызывает DefaultLayout->GenerateLayoutByControlConsoleData(OwnerConsole->GetControlConsoleData())
```

<a id="sym-864597"></a>

## UDMXControlConsoleEditorLayouts::Register

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 119 · function

```
void UDMXControlConsoleEditorLayouts::Register(UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 119–133

```
121 Если (DefaultLayout && !DefaultLayout->IsRegistered())
123   Вызывает DefaultLayout->Register(ControlConsoleData)
126 Перебор — for (UDMXControlConsoleEditorGlobalLayoutBase* UserLayout : UserLayouts)
128   Если (UserLayout && !UserLayout->IsRegistered())
130     Вызывает UserLayout->Register(ControlConsoleData)
```

<a id="sym-864598"></a>

## UDMXControlConsoleEditorLayouts::Unregister

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 135 · function

```
void UDMXControlConsoleEditorLayouts::Unregister(UDMXControlConsoleData * ControlConsoleData)
```

AST · строки 135–149

```
137 Если (DefaultLayout && DefaultLayout->IsRegistered())
139   Вызывает DefaultLayout->Unregister(ControlConsoleData)
142 Перебор — for (UDMXControlConsoleEditorGlobalLayoutBase* UserLayout : UserLayouts)
144   Если (UserLayout && UserLayout->IsRegistered())
146     Вызывает UserLayout->Unregister(ControlConsoleData)
```

<a id="sym-864599"></a>

## UDMXControlConsoleEditorLayouts::BeginDestroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 151 · function

```
void UDMXControlConsoleEditorLayouts::BeginDestroy()
```

AST · строки 151–170

```
153 Вызывает Super::BeginDestroy()
155 Если (IsTemplate())
157   Завершает вызов без значения
160 Объявляет — const UDMXControlConsole* OwnerConsole = Cast<UDMXControlConsole>(GetOuter());
161 Если (!ensureMsgf(OwnerConsole, TEXT("Invalid outer for '%s', cannot destroy layouts correctly."), *GetName()))
163   Завершает вызов без значения
166 Если (UDMXControlConsoleData* ControlConsoleData = OwnerConsole->GetControlConsoleData())
168   Вызывает Unregister(ControlConsoleData)
```

<a id="sym-864600"></a>

## UDMXControlConsoleEditorLayouts::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 172 · function

```
void UDMXControlConsoleEditorLayouts::PostLoad()
```

AST · строки 172–187

```
174 Вызывает Super::PostLoad()
176 Вызывает UserLayouts.Remove(nullptr)
178 Если (!DefaultLayout)
180   Записывает в DefaultLayout значение NewObject<UDMXControlConsoleEditorGlobalLayoutBase>(this, TEXT("DefaultLayout"), RF_Transactional)
183 Если (!ActiveLayout)
185   Вызывает SetActiveLayout(DefaultLayout)
```

<a id="sym-864601"></a>

## UDMXControlConsoleEditorLayouts::GenerateUniqueUserLayoutName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.cpp, строка 189 · function

```
FString UDMXControlConsoleEditorLayouts::GenerateUniqueUserLayoutName(const FString & LayoutName)
```

AST · строки 189–217

```
191 Объявляет — FString NewLayoutName = LayoutName;
192 Если (!NewLayoutName.IsEmpty() && !FindUserLayoutByName(NewLayoutName))
194   Возвращает NewLayoutName
196 Иначе
196   Если (NewLayoutName.IsEmpty() && UserLayouts.IsEmpty())
198     Записывает в NewLayoutName значение TEXT("Layout 0")
201 Цикл — for (int32 Index = 0; Index < UserLayouts.Num(); ++Index)
203   Записывает в NewLayoutName значение FString::Format(TEXT("Layout {0}"), { Index })
205   Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* UserLayout = FindUserLayoutByName(NewLayoutName);
206   Если (UserLayout == nullptr)
208     Выходит из ближайшего цикла или switch — break;
210   Иначе
210     Если (Index == UserLayouts.Num() - 1)
212       Записывает в NewLayoutName значение FString::Format(TEXT("Layout {0}"), { UserLayouts.Num() })
216 Возвращает NewLayoutName
```

<a id="sym-864602"></a>

## UDMXControlConsoleEditorLayouts::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 20 · prototype

```
UDMXControlConsoleEditorLayouts::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXControlConsoleEditorLayoutDelegate,const UDMXControlConsoleEditorGlobalLayoutBase *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXControlConsoleEditorLayoutDelegate,const UDMXControlConsoleEditorGlobalLayoutBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-864603"></a>

## UDMXControlConsoleEditorLayouts::UDMXControlConsoleEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 27 · prototype

```
UDMXControlConsoleEditorLayouts::UDMXControlConsoleEditorLayouts()
```

[Разбор связанной реализации](symbols-0865.md#sym-864588)

Комментарий исходника

```
Constructor
```

<a id="sym-864604"></a>

## UDMXControlConsoleEditorLayouts::AddUserLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 30 · prototype

```
UDMXControlConsoleEditorGlobalLayoutBase * UDMXControlConsoleEditorLayouts::AddUserLayout(const FString & LayoutName)
```

[Разбор связанной реализации](symbols-0865.md#sym-864589)

Комментарий исходника

```
Adds a new User Layout
```

<a id="sym-864605"></a>

## UDMXControlConsoleEditorLayouts::DeleteUserLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 33 · prototype

```
void UDMXControlConsoleEditorLayouts::DeleteUserLayout(UDMXControlConsoleEditorGlobalLayoutBase * UserLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864590)

Комментарий исходника

```
Deletes the given User Layout
```

<a id="sym-864606"></a>

## UDMXControlConsoleEditorLayouts::FindUserLayoutByName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 36 · prototype

```
UDMXControlConsoleEditorGlobalLayoutBase * UDMXControlConsoleEditorLayouts::FindUserLayoutByName(const FString & LayoutName) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864591)

Комментарий исходника

```
Finds the User Layout with the given name, if valid
```

<a id="sym-864607"></a>

## UDMXControlConsoleEditorLayouts::ClearUserLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 39 · prototype

```
void UDMXControlConsoleEditorLayouts::ClearUserLayouts()
```

[Разбор связанной реализации](symbols-0865.md#sym-864593)

Комментарий исходника

```
Clears UserLayouts array
```

<a id="sym-864608"></a>

## UDMXControlConsoleEditorLayouts::GetDefaultLayoutChecked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 42 · prototype

```
UDMXControlConsoleEditorGlobalLayoutBase & UDMXControlConsoleEditorLayouts::GetDefaultLayoutChecked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864594)

Комментарий исходника

```
Gets a reference to the Default Layout
```

<a id="sym-864609"></a>

## UDMXControlConsoleEditorLayouts::GetUserLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 45 · function

```
const TArray<UDMXControlConsoleEditorGlobalLayoutBase * > & UDMXControlConsoleEditorLayouts::GetUserLayouts() const
```

Границы Ctags · строки 45–45

```
45 Возвращает UserLayouts
```

<a id="sym-864610"></a>

## UDMXControlConsoleEditorLayouts::GetActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 48 · function

```
UDMXControlConsoleEditorGlobalLayoutBase * UDMXControlConsoleEditorLayouts::GetActiveLayout() const
```

AST · строки 48–48

```
48 Возвращает ActiveLayout
```

<a id="sym-864611"></a>

## UDMXControlConsoleEditorLayouts::SetActiveLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 51 · prototype

```
void UDMXControlConsoleEditorLayouts::SetActiveLayout(UDMXControlConsoleEditorGlobalLayoutBase * InLayout)
```

[Разбор связанной реализации](symbols-0865.md#sym-864595)

Комментарий исходника

```
Sets the active Layout
```

<a id="sym-864612"></a>

## UDMXControlConsoleEditorLayouts::UpdateDefaultLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 54 · prototype

```
void UDMXControlConsoleEditorLayouts::UpdateDefaultLayout()
```

[Разбор связанной реализации](symbols-0865.md#sym-864596)

Комментарий исходника

```
Updates the default Layout to Control Console Data
```

<a id="sym-864613"></a>

## UDMXControlConsoleEditorLayouts::Register

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 57 · prototype

```
void UDMXControlConsoleEditorLayouts::Register(UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864597)

Комментарий исходника

```
Registers all the layouts
```

<a id="sym-864614"></a>

## UDMXControlConsoleEditorLayouts::Unregister

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 60 · prototype

```
void UDMXControlConsoleEditorLayouts::Unregister(UDMXControlConsoleData * ControlConsoleData)
```

[Разбор связанной реализации](symbols-0865.md#sym-864598)

Комментарий исходника

```
Unregisters all the layouts
```

<a id="sym-864615"></a>

## UDMXControlConsoleEditorLayouts::BeginDestroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 63 · prototype

```
void UDMXControlConsoleEditorLayouts::BeginDestroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864599)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-864616"></a>

## UDMXControlConsoleEditorLayouts::PostLoad

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 64 · prototype

```
void UDMXControlConsoleEditorLayouts::PostLoad()
```

[Разбор связанной реализации](symbols-0865.md#sym-864600)

<a id="sym-864617"></a>

## UDMXControlConsoleEditorLayouts::GetOnActiveLayoutChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 68 · function

```
FDMXControlConsoleEditorLayoutDelegate & UDMXControlConsoleEditorLayouts::GetOnActiveLayoutChanged()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnActiveLayoutChanged
```

<a id="sym-864618"></a>

## UDMXControlConsoleEditorLayouts::GetOnLayoutModeChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 71 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorLayouts::GetOnLayoutModeChanged()
```

Границы Ctags · строки 71–71

```
71 Возвращает OnLayoutModeChanged
```

<a id="sym-864619"></a>

## UDMXControlConsoleEditorLayouts::GenerateUniqueUserLayoutName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/DMXControlConsoleEditorLayouts.h, строка 75 · prototype

```
FString UDMXControlConsoleEditorLayouts::GenerateUniqueUserLayoutName(const FString & LayoutName)
```

[Разбор связанной реализации](symbols-0865.md#sym-864601)

Комментарий исходника

```
Generates a unique name for a user layout
```

<a id="sym-864620"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 29 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::Construct(const FArguments & InArgs,UDMXControlConsoleEditorGlobalLayoutBase * InLayout,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 29–88

```
31 Если (!ensureMsgf(InEditorModel && InLayout, TEXT("Invalid control console editor model, can't create layout view correctly.")))
33   Завершает вызов без значения
36 Записывает в EditorModel значение InEditorModel
37 Записывает в EditorLayout значение InLayout
39 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorGridLayout::Refresh)
40 Вызывает EditorModel->GetOnScrollFaderGroupControllerIntoView().AddSP(this, &SDMXControlConsoleEditorGridLayout::OnScrollIntoView)
42 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
45 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
48 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(HorizontalScrollBox, SScrollBox) .ExternalScrollbar(HorizontalScrollBar) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SAssignNew(VerticalScrollBox, SScrollBox) .ExternalScrollbar(VerticalScrollBar) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SAssignNew(LayoutRowsVerticalBox, SVerticalBox) ] ] ] // Horizontal ScrollBar slot + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] // Vertical Scrollbar slot + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ]
```

<a id="sym-864621"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 90 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorGridLayout::CanRefresh() const
```

AST · строки 90–110

```
92 Если (!EditorModel.IsValid() || !EditorLayout.IsValid())
94   Возвращает false
97 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
98 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
99 Если (!ActiveLayout)
101   Возвращает false
104 Если (ActiveLayout->GetLayoutRows().Num() == LayoutRowViews.Num())
106   Возвращает false
109 Возвращает true
```

<a id="sym-864622"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 112 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementAdded()
```

AST · строки 112–176

```
114 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, can't add new element to layout correctly.")))
116   Завершает вызов без значения
119 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
120 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
121 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't add new element to layout correctly.")))
123   Завершает вызов без значения
126 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutRow*>& LayoutRows = ActiveLayout->GetLayoutRows();
128 Объявляет — const float NumSteps = LayoutRows.Num();
129 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnGridLayoutElementAddedSlowTask", "Updating Control Console..."));
130 Вызывает Task.MakeDialogDelayed(.5f)
132 Перебор — for (UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow : LayoutRows)
134   Вызывает Task.EnterProgressFrame()
136   Если (!LayoutRow)
138     Переходит к следующей итерации — continue;
141   Если (IsLayoutRowContained(LayoutRow))
143     Переходит к следующей итерации — continue;
146   Объявляет — const TSharedRef<SDMXControlConsoleEditorLayoutRowView> LayoutRowWidget = SNew(SDMXControlConsoleEditorLayoutRowView, LayoutRow, EditorModel.Get()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility, LayoutRow));
150   Объявляет — const int32 RowIndex = LayoutRow->GetRowIndex();
151   Если (ensureMsgf(RowIndex == 0 || LayoutRowViews.IsValidIndex(RowIndex - 1), TEXT("Unexpected, invalid layout row index when trying to add layout row view.")))
153     Вызывает LayoutRowViews.Insert(LayoutRowWidget, RowIndex)
155     Операция — LayoutRowsVerticalBox->InsertSlot(RowIndex) .AutoHeight() .VAlign(VAlign_Top) .Padding(0.f, 8.f) [ LayoutRowWidget ]
163   Иначе
165     Вызывает LayoutRowViews.Add(LayoutRowWidget)
167     Операция — LayoutRowsVerticalBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .Padding(0.f, 8.f) [ LayoutRowWidget ]
```

<a id="sym-864623"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 178 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved()
```

AST · строки 178–209

```
180 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
181 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
182 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't remove element from the layout correctly.")))
184   Завершает вызов без значения
187 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutRow*>& LayoutRows = ActiveLayout->GetLayoutRows();
189 Объявляет — TArray<TWeakPtr<SDMXControlConsoleEditorLayoutRowView>> LayoutRowViewsToRemove;
190 Перебор — for (TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowView : LayoutRowViews)
192   Если (!LayoutRowView.IsValid())
194     Переходит к следующей итерации — continue;
197   Объявляет — const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = LayoutRowView.Pin()->GetLayoutRow();
198   Если (!LayoutRow || !LayoutRows.Contains(LayoutRow))
200     Вызывает LayoutRowsVerticalBox->RemoveSlot(LayoutRowView.Pin().ToSharedRef())
201     Вызывает LayoutRowViewsToRemove.Add(LayoutRowView)
205 Вызывает LayoutRowViews.RemoveAll([&LayoutRowViewsToRemove](const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowView) { return !LayoutRowView.IsValid() || LayoutRowViewsToRemove.Contains(LayoutRowView); })
```

<a id="sym-864624"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved::__anon5796dc060102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 206 · function

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved::__anon5796dc060102(const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowView)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&LayoutRowViewsToRemove]
207 Возвращает !LayoutRowView.IsValid() || LayoutRowViewsToRemove.Contains(LayoutRowView)
```

<a id="sym-864625"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 211 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained(UDMXControlConsoleEditorGlobalLayoutRow * LayoutRow)
```

AST · строки 211–231

```
213 Если (!LayoutRow)
215   Возвращает false
218 Объявляет — const bool bContainsLayoutRow = Algo::FindByPredicate(LayoutRowViews, [LayoutRow](const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowViewWeakPtr) { if (const TSharedPtr<SDMXControlConsoleEditorLayoutRowView> LayoutRowView = LayoutRowViewWeakPtr.Pin()) { const UDMXControlConsoleEditorGlobalLayoutRow* OtherLayoutRow = LayoutRowView->GetLayoutRow(); return LayoutRow == OtherLayoutRow; } return false; }) != nullptr;
230 Возвращает bContainsLayoutRow
```

<a id="sym-864626"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained::__anon5796dc060202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 220 · function

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained::__anon5796dc060202(const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowViewWeakPtr)
```

Лямбда AST · строки 220–228

```
219 Захват лямбды — [LayoutRow]
221 Если (const TSharedPtr<SDMXControlConsoleEditorLayoutRowView> LayoutRowView = LayoutRowViewWeakPtr.Pin())
223   Объявляет — const UDMXControlConsoleEditorGlobalLayoutRow* OtherLayoutRow = LayoutRowView->GetLayoutRow();
224   Возвращает LayoutRow == OtherLayoutRow
227 Возвращает false
```

<a id="sym-864627"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 233 · function

```
TSharedPtr<SDMXControlConsoleEditorLayoutRowView> UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView(const UDMXControlConsoleEditorGlobalLayoutRow * LayoutRow)
```

AST · строки 233–251

```
235 Если (LayoutRow)
237   Объявляет — const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>* LayoutRowViewPtr = Algo::FindByPredicate(LayoutRowViews, [LayoutRow](const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowViewWeakPtr) { const TSharedPtr<SDMXControlConsoleEditorLayoutRowView> LayoutRowView = LayoutRowViewWeakPtr.Pin(); return LayoutRowView.IsValid() && LayoutRowView->GetLayoutRow() == LayoutRow; });
244   Если (LayoutRowViewPtr && LayoutRowViewPtr->IsValid())
246     Возвращает LayoutRowViewPtr->Pin()
250 Возвращает nullptr
```

<a id="sym-864628"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView::__anon5796dc060302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 239 · function

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView::__anon5796dc060302(const TWeakPtr<SDMXControlConsoleEditorLayoutRowView>& LayoutRowViewWeakPtr)
```

Лямбда AST · строки 239–242

```
238 Захват лямбды — [LayoutRow]
240 Объявляет — const TSharedPtr<SDMXControlConsoleEditorLayoutRowView> LayoutRowView = LayoutRowViewWeakPtr.Pin();
241 Возвращает LayoutRowView.IsValid() && LayoutRowView->GetLayoutRow() == LayoutRow
```

<a id="sym-864629"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 253 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 253–278

```
255 Если (!HorizontalScrollBox.IsValid() || !VerticalScrollBox.IsValid())
257   Завершает вызов без значения
260 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
261 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
262 Если (!ActiveLayout || !FaderGroupController)
264   Завершает вызов без значения
267 Объявляет — const UDMXControlConsoleEditorGlobalLayoutRow* LayoutRow = ActiveLayout->GetLayoutRow(FaderGroupController);
268 Объявляет — const TSharedPtr<SDMXControlConsoleEditorLayoutRowView> LayoutRowView = FindLayoutRowView(LayoutRow);
269 Если (LayoutRowView.IsValid())
271   Объявляет — const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = LayoutRowView->FindFaderGroupControllerView(FaderGroupController);
272   Если (FaderGroupControllerView.IsValid())
274     Вызывает VerticalScrollBox->ScrollDescendantIntoView(LayoutRowView, true, EDescendantScrollDestination::Center)
275     Вызывает HorizontalScrollBox->ScrollDescendantIntoView(FaderGroupControllerView, true, EDescendantScrollDestination::TopOrLeft)
```

<a id="sym-864630"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 280 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility(TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutRow> LayoutRow) const
```

AST · строки 280–300

```
282 Если (!LayoutRow.IsValid())
284   Возвращает EVisibility::Collapsed
287 Объявляет — const auto IsAnyFaderGroupControllerVisibleLambda = [](const UDMXControlConsoleFaderGroupController* FaderGroupController) { if (!FaderGroupController) { return false; } return FaderGroupController->IsActive() && FaderGroupController->IsMatchingFilter(); };
297 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*>& FaderGroupControllers = LayoutRow->GetFaderGroupControllers();
298 Объявляет — const bool bIsVisible = Algo::AnyOf(FaderGroupControllers, IsAnyFaderGroupControllerVisibleLambda);
299 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-864631"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility::__anon5796dc060402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.cpp, строка 288 · function

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility::__anon5796dc060402(const UDMXControlConsoleFaderGroupController* FaderGroupController)
```

Лямбда AST · строки 288–295

```
287 Захват лямбды — []
289 Если (!FaderGroupController)
291   Возвращает false
294 Возвращает FaderGroupController->IsActive() && FaderGroupController->IsMatchingFilter()
```

<a id="sym-864632"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 23 · function

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorGridLayout)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-864633"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 26 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorGridLayout::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-864634"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 32 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorGridLayout::CanRefresh() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864621)

Комментарий исходника

```
~ Begin SDMXControlConsoleEditorLayout interface
```

<a id="sym-864635"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 33 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementAdded()
```

[Разбор связанной реализации](symbols-0865.md#sym-864622)

<a id="sym-864636"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnLayoutElementRemoved()
```

[Разбор связанной реализации](symbols-0865.md#sym-864623)

<a id="sym-864637"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 39 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorGridLayout::IsLayoutRowContained(UDMXControlConsoleEditorGlobalLayoutRow * LayoutRow)
```

[Разбор связанной реализации](symbols-0865.md#sym-864625)

Комментарий исходника

```
Checks if the LayoutRowViews array contains a reference to the given
```

<a id="sym-864638"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 42 · prototype

```
TSharedPtr<SDMXControlConsoleEditorLayoutRowView> UE::DMX::Private::SDMXControlConsoleEditorGridLayout::FindLayoutRowView(const UDMXControlConsoleEditorGlobalLayoutRow * LayoutRow)
```

[Разбор связанной реализации](symbols-0865.md#sym-864627)

Комментарий исходника

```
Finds LayoutRowView by the given LayoutRow, if valid
```

<a id="sym-864639"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 45 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorGridLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864629)

Комментарий исходника

```
Called when a LayoutRowView needs to be scrolled into view
```

<a id="sym-864640"></a>

## UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorGridLayout.h, строка 48 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorGridLayout::GetLayoutRowViewVisibility(TWeakObjectPtr<UDMXControlConsoleEditorGlobalLayoutRow> LayoutRow) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864630)

Комментарий исходника

```
Gets visibility for each LayoutRowView widget
```

<a id="sym-864641"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 26 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::Construct(const FArguments & InArgs,UDMXControlConsoleEditorGlobalLayoutBase * InLayout,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 26–67

```
28 Если (!ensureMsgf(InEditorModel && InLayout, TEXT("Invalid control console editor model, can't create layout view correctly.")))
30   Завершает вызов без значения
33 Записывает в EditorModel значение InEditorModel
34 Записывает в EditorLayout значение InLayout
36 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorHorizontalLayout::Refresh)
37 Вызывает EditorModel->GetOnScrollFaderGroupControllerIntoView().AddSP(this, &SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView)
39 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(HorizontalScrollBox, SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoSize() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0.f, 8.f) [ SAssignNew(FaderGroupControllersHorizontalBox, SHorizontalBox) ] ] ] ] ]
```

<a id="sym-864642"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 69 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::CanRefresh() const
```

AST · строки 69–90

```
71 Если (!EditorModel.IsValid() || !EditorLayout.IsValid())
73   Возвращает false
76 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
77 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
78 Если (!ActiveLayout)
80   Возвращает false
83 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
84 Если (AllFaderGroupControllers.Num() == FaderGroupControllerViews.Num())
86   Возвращает false
89 Возвращает true
```

<a id="sym-864643"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 92 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementAdded()
```

AST · строки 92–142

```
94 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, can't add new element to layout correctly.")))
96   Завершает вызов без значения
99 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
100 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
101 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't add new element to layout correctly.")))
103   Завершает вызов без значения
106 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
108 Объявляет — const float NumSteps = AllFaderGroupControllers.Num();
109 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnHorizontalLayoutElementAddedSlowTask", "Updating Control Console..."));
110 Вызывает Task.MakeDialogDelayed(.5f)
112 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
114   Вызывает Task.EnterProgressFrame()
116   Если (!FaderGroupController)
118     Переходит к следующей итерации — continue;
121   Если (IsFaderGroupControllerContained(FaderGroupController))
123     Переходит к следующей итерации — continue;
126   Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = MakeShared<FDMXControlConsoleFaderGroupControllerModel>(FaderGroupController, EditorModel);
127   Объявляет — const TSharedRef<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerWidget = SNew(SDMXControlConsoleEditorFaderGroupControllerView, FaderGroupControllerModel, EditorModel.Get()) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorHorizontalLayout::GetFaderGroupControllerViewVisibility, FaderGroupController));
131   Объявляет — const int32 Index = AllFaderGroupControllers.IndexOfByKey(FaderGroupController);
132   Вызывает FaderGroupControllerViews.Insert(FaderGroupControllerWidget, Index)
134   Операция — FaderGroupControllersHorizontalBox->InsertSlot(Index) .AutoWidth() .HAlign(HAlign_Left) .Padding(8.f, 0.f) [ FaderGroupControllerWidget ]
```

<a id="sym-864644"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 144 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved()
```

AST · строки 144–175

```
146 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
147 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
148 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't remove element from the layout correctly.")))
150   Завершает вызов без значения
153 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
155 Объявляет — TArray<TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>>FaderGroupControllerViewsToRemove;
156 Перебор — for (TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView : FaderGroupControllerViews)
158   Если (!FaderGroupControllerView.IsValid())
160     Переходит к следующей итерации — continue;
163   Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerView.Pin()->GetFaderGroupController();
164   Если (!FaderGroupController || !AllFaderGroupControllers.Contains(FaderGroupController))
166     Вызывает FaderGroupControllersHorizontalBox->RemoveSlot(FaderGroupControllerView.Pin().ToSharedRef())
167     Вызывает FaderGroupControllerViewsToRemove.Add(FaderGroupControllerView)
171 Вызывает FaderGroupControllerViews.RemoveAll([&FaderGroupControllerViewsToRemove](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView) { return !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView); })
```

<a id="sym-864645"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved::__anonce4268ca0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 172 · function

```
UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved::__anonce4268ca0102(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&FaderGroupControllerViewsToRemove]
173 Возвращает !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView)
```

<a id="sym-864646"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 177 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 177–197

```
179 Если (!FaderGroupController)
181   Возвращает false
184 Объявляет — const bool bContainsFaderGroupController = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr) { if (const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin()) { const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView->GetFaderGroupController(); return FaderGroupController == OtherFaderGroupController; } return false; }) != nullptr;
196 Возвращает bContainsFaderGroupController
```

<a id="sym-864647"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained::__anonce4268ca0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 186 · function

```
UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained::__anonce4268ca0202(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr)
```

Лямбда AST · строки 186–194

```
185 Захват лямбды — [FaderGroupController]
187 Если (const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin())
189   Объявляет — const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView->GetFaderGroupController();
190   Возвращает FaderGroupController == OtherFaderGroupController
193 Возвращает false
```

<a id="sym-864648"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 199 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 199–218

```
201 Если (!FaderGroupController || !HorizontalScrollBox.IsValid())
203   Завершает вызов без значения
206 Объявляет — const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>* FaderGroupControllerViewPtr = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr) { const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin(); return FaderGroupControllerView.IsValid() && FaderGroupControllerView->GetFaderGroupController() == FaderGroupController; });
214 Если (FaderGroupControllerViewPtr && FaderGroupControllerViewPtr->IsValid())
216   Вызывает HorizontalScrollBox->ScrollDescendantIntoView(FaderGroupControllerViewPtr->Pin(), true, EDescendantScrollDestination::TopOrLeft)
```

<a id="sym-864649"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView::__anonce4268ca0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 209 · function

```
UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView::__anonce4268ca0302(TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr)
```

Лямбда AST · строки 209–212

```
208 Захват лямбды — [FaderGroupController]
210 Объявляет — const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin();
211 Возвращает FaderGroupControllerView.IsValid() && FaderGroupControllerView->GetFaderGroupController() == FaderGroupController
```

<a id="sym-864650"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.cpp, строка 220 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::GetFaderGroupControllerViewVisibility(TWeakObjectPtr<UDMXControlConsoleFaderGroupController> FaderGroupController) const
```

AST · строки 220–229

```
222 Если (!FaderGroupController.IsValid())
224   Возвращает EVisibility::Collapsed
227 Объявляет — const bool bIsVisible = FaderGroupController->IsActive() && FaderGroupController->IsMatchingFilter();
228 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-864651"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorHorizontalLayout)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-864652"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 25 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-864653"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 32 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::CanRefresh() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864642)

Комментарий исходника

```
~ Begin SDMXControlConsoleEditorLayout interface
```

<a id="sym-864654"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 33 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementAdded()
```

[Разбор связанной реализации](symbols-0865.md#sym-864643)

<a id="sym-864655"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnLayoutElementRemoved()
```

[Разбор связанной реализации](symbols-0865.md#sym-864644)

<a id="sym-864656"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 39 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::IsFaderGroupControllerContained(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864646)

Комментарий исходника

```
Return true if the Fader Group Controllers array contains a reference to the given Controller
```

<a id="sym-864657"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 42 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864648)

Комментарий исходника

```
Called when a Fader Group Controller needs to be scrolled into view
```

<a id="sym-864658"></a>

## UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorHorizontalLayout.h, строка 45 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorHorizontalLayout::GetFaderGroupControllerViewVisibility(TWeakObjectPtr<UDMXControlConsoleFaderGroupController> FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864650)

Комментарий исходника

```
Gets the visibility for each Fader Group Controller view in this layout
```

<a id="sym-864659"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.cpp, строка 12 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::Construct(const FArguments & InArgs,UDMXControlConsoleEditorGlobalLayoutBase * InLayout,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 12–21

```
14 Если (!ensureMsgf(InEditorModel && InLayout, TEXT("Invalid control console editor model, can't create layout view correctly.")))
16   Завершает вызов без значения
19 Записывает в EditorModel значение InEditorModel
20 Записывает в EditorLayout значение InLayout
```

<a id="sym-864660"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.cpp, строка 23 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::RequestRefresh()
```

AST · строки 23–29

```
25 Если (!RefreshLayoutTimerHandle.IsValid() && CanRefresh())
27   Записывает в RefreshLayoutTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXControlConsoleEditorLayout::Refresh))
```

<a id="sym-864661"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::Refresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.cpp, строка 31 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::Refresh()
```

AST · строки 31–37

```
33 Вызывает RefreshLayoutTimerHandle.Invalidate()
35 Вызывает OnLayoutElementAdded()
36 Вызывает OnLayoutElementRemoved()
```

<a id="sym-864662"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 19 · function

```
UE::DMX::Private::SDMXControlConsoleEditorLayout::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorLayout)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-864663"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 22 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorLayout::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-864664"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::GetEditorLayout

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 28 · function

```
UDMXControlConsoleEditorGlobalLayoutBase * UE::DMX::Private::SDMXControlConsoleEditorLayout::GetEditorLayout() const
```

AST · строки 28–28

```
28 Возвращает EditorLayout.IsValid() ? EditorLayout.Get() : nullptr
```

<a id="sym-864665"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::RequestRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 31 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::RequestRefresh()
```

[Разбор связанной реализации](symbols-0865.md#sym-864660)

Комментарий исходника

```
Requests this layout to be refreshed
```

<a id="sym-864666"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 35 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorLayout::CanRefresh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-864667"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::Refresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 38 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::Refresh()
```

[Разбор связанной реализации](symbols-0865.md#sym-864661)

Комментарий исходника

```
Refreshes layout
```

<a id="sym-864668"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 41 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::OnLayoutElementAdded()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-864669"></a>

## UE::DMX::Private::SDMXControlConsoleEditorLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorLayout.h, строка 44 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorLayout::OnLayoutElementRemoved()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-864670"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::Construct

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 27 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::Construct(const FArguments & InArgs,UDMXControlConsoleEditorGlobalLayoutBase * InLayout,UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 27–89

```
29 Если (!ensureMsgf(InEditorModel && InLayout, TEXT("Invalid control console editor model, can't create layout view correctly.")))
31   Завершает вызов без значения
34 Записывает в EditorModel значение InEditorModel
35 Записывает в EditorLayout значение InLayout
37 Вызывает EditorModel->GetOnEditorModelUpdated().AddSP(this, &SDMXControlConsoleEditorVerticalLayout::Refresh)
38 Вызывает EditorModel->GetOnScrollFaderGroupControllerIntoView().AddSP(this, &SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView)
40 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
43 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
46 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .ExternalScrollbar(HorizontalScrollBar) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SAssignNew(VerticalScrollBox, SScrollBox) .ExternalScrollbar(VerticalScrollBar) .Orientation(Orient_Vertical) + SScrollBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoSize() [ SAssignNew(FaderGroupControllersVerticalBox, SVerticalBox) ] ] ] // Horizontal ScrollBar slot + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] // Vertical Scrollbar slot + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ]
```

<a id="sym-864671"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 91 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::CanRefresh() const
```

AST · строки 91–112

```
93 Если (!EditorModel.IsValid() || !EditorLayout.IsValid())
95   Возвращает false
98 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
99 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
100 Если (!ActiveLayout)
102   Возвращает false
105 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
106 Если (AllFaderGroupControllers.Num() == FaderGroupControllerViews.Num())
108   Возвращает false
111 Возвращает true
```

<a id="sym-864672"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 114 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementAdded()
```

AST · строки 114–172

```
116 Если (!ensureMsgf(EditorModel.IsValid(), TEXT("Invalid control console editor model, can't add new element to layout correctly.")))
118   Завершает вызов без значения
121 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
122 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
123 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't add new element to layout correctly.")))
125   Завершает вызов без значения
128 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
130 Объявляет — const float NumSteps = AllFaderGroupControllers.Num();
131 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("OnVerticalLayoutElementAddedSlowTask", "Updating Control Console..."));
132 Вызывает Task.MakeDialogDelayed(.5f)
134 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : AllFaderGroupControllers)
136   Вызывает Task.EnterProgressFrame()
138   Если (!FaderGroupController)
140     Переходит к следующей итерации — continue;
143   Если (IsFaderGroupControllerContained(FaderGroupController))
145     Переходит к следующей итерации — continue;
148   Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupControllerModel> FaderGroupControllerModel = MakeShared<FDMXControlConsoleFaderGroupControllerModel>(FaderGroupController, EditorModel);
149   Объявляет — const TSharedRef<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerWidget = SNew(SDMXControlConsoleEditorFaderGroupControllerView, FaderGroupControllerModel, EditorModel.Get());
152   Объявляет — const int32 Index = AllFaderGroupControllers.IndexOfByKey(FaderGroupController);
153   Вызывает FaderGroupControllerViews.Insert(FaderGroupControllerWidget, Index)
155   Операция — FaderGroupControllersVerticalBox->InsertSlot(Index) .AutoHeight() .VAlign(VAlign_Top) .Padding(0.f, 8.f) [ SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::CreateSP(this, &SDMXControlConsoleEditorVerticalLayout::GetFaderGroupControllerViewVisibility, FaderGroupController)) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(8.f, 0.f) [ FaderGroupControllerWidget ] ]
```

<a id="sym-864673"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 174 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved()
```

AST · строки 174–209

```
176 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel.IsValid() ? EditorModel->GetControlConsoleLayouts() : nullptr;
177 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
178 Если (!ensureMsgf(ActiveLayout, TEXT("Invalid active layout, can't remove element from the layout correctly.")))
180   Завершает вызов без значения
183 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> AllFaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
185 Объявляет — TArray<TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>>FaderGroupControllerViewsToRemove;
186 Перебор — for (TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView : FaderGroupControllerViews)
188   Если (!FaderGroupControllerView.IsValid())
190     Переходит к следующей итерации — continue;
193   Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = FaderGroupControllerView.Pin()->GetFaderGroupController();
194   Если (!FaderGroupController || !AllFaderGroupControllers.Contains(FaderGroupController))
196     Объявляет — const TSharedPtr<SWidget> ParentWidget = FaderGroupControllerView.Pin()->GetParentWidget();
197     Если (ParentWidget.IsValid())
199       Вызывает FaderGroupControllersVerticalBox->RemoveSlot(ParentWidget.ToSharedRef())
200       Вызывает FaderGroupControllerViewsToRemove.Add(FaderGroupControllerView)
205 Вызывает FaderGroupControllerViews.RemoveAll([&FaderGroupControllerViewsToRemove](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView) { return !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView); })
```

<a id="sym-864674"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved::__anona2e38f7a0102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 206 · function

```
UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved::__anona2e38f7a0102(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerView)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&FaderGroupControllerViewsToRemove]
207 Возвращает !FaderGroupControllerView.IsValid() || FaderGroupControllerViewsToRemove.Contains(FaderGroupControllerView)
```

<a id="sym-864675"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 211 · function

```
bool UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 211–231

```
213 Если (!FaderGroupController)
215   Возвращает false
218 Объявляет — const bool bContainsFaderGroupController = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr) { if (const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin()) { const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView->GetFaderGroupController(); return FaderGroupController == OtherFaderGroupController; } return false; }) != nullptr;
230 Возвращает bContainsFaderGroupController
```

<a id="sym-864676"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained::__anona2e38f7a0202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 220 · function

```
UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained::__anona2e38f7a0202(const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr)
```

Лямбда AST · строки 220–228

```
219 Захват лямбды — [FaderGroupController]
221 Если (const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin())
223   Объявляет — const UDMXControlConsoleFaderGroupController* OtherFaderGroupController = FaderGroupControllerView->GetFaderGroupController();
224   Возвращает FaderGroupController == OtherFaderGroupController
227 Возвращает false
```

<a id="sym-864677"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 233 · function

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

AST · строки 233–252

```
235 Если (!FaderGroupController || !VerticalScrollBox.IsValid())
237   Завершает вызов без значения
240 Объявляет — const TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>* FaderGroupControllerViewPtr = Algo::FindByPredicate(FaderGroupControllerViews, [FaderGroupController](TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr) { const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin(); return FaderGroupControllerView.IsValid() && FaderGroupControllerView->GetFaderGroupController() == FaderGroupController; });
248 Если (FaderGroupControllerViewPtr && FaderGroupControllerViewPtr->IsValid())
250   Вызывает VerticalScrollBox->ScrollDescendantIntoView(FaderGroupControllerViewPtr->Pin(), true, EDescendantScrollDestination::Center)
```

<a id="sym-864678"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView::__anona2e38f7a0302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 243 · function

```
UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView::__anona2e38f7a0302(TWeakPtr<SDMXControlConsoleEditorFaderGroupControllerView>& FaderGroupControllerViewWeakPtr)
```

Лямбда AST · строки 243–246

```
242 Захват лямбды — [FaderGroupController]
244 Объявляет — const TSharedPtr<SDMXControlConsoleEditorFaderGroupControllerView> FaderGroupControllerView = FaderGroupControllerViewWeakPtr.Pin();
245 Возвращает FaderGroupControllerView.IsValid() && FaderGroupControllerView->GetFaderGroupController() == FaderGroupController
```

<a id="sym-864679"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.cpp, строка 254 · function

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::GetFaderGroupControllerViewVisibility(TWeakObjectPtr<UDMXControlConsoleFaderGroupController> FaderGroupController) const
```

AST · строки 254–263

```
256 Если (!FaderGroupController.IsValid())
258   Возвращает EVisibility::Collapsed
261 Объявляет — const bool bIsVisible = FaderGroupController->IsActive() && FaderGroupController->IsMatchingFilter();
262 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-864680"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 22 · function

```
UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::SLATE_BEGIN_ARGS(SDMXControlConsoleEditorVerticalLayout)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-864681"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 25 · prototype

```
UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-864682"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::CanRefresh

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 32 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::CanRefresh() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864671)

Комментарий исходника

```
~ Begin SDMXControlConsoleEditorLayout interface
```

<a id="sym-864683"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementAdded

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 33 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementAdded()
```

[Разбор связанной реализации](symbols-0865.md#sym-864672)

<a id="sym-864684"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 34 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnLayoutElementRemoved()
```

[Разбор связанной реализации](symbols-0865.md#sym-864673)

<a id="sym-864685"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 39 · prototype

```
bool UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::IsFaderGroupControllerContained(UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864675)

Комментарий исходника

```
Checks if the Fader Group Controllers array contains a reference to the given Controller
```

<a id="sym-864686"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 42 · prototype

```
void UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::OnScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController)
```

[Разбор связанной реализации](symbols-0865.md#sym-864677)

Комментарий исходника

```
Called when a Fader Group Controller view needs to be scrolled into view
```

<a id="sym-864687"></a>

## UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::GetFaderGroupControllerViewVisibility

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Layouts/Widgets/SDMXControlConsoleEditorVerticalLayout.h, строка 45 · prototype

```
EVisibility UE::DMX::Private::SDMXControlConsoleEditorVerticalLayout::GetFaderGroupControllerViewVisibility(TWeakObjectPtr<UDMXControlConsoleFaderGroupController> FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864679)

Комментарий исходника

```
Gets the visibility for each Fader Group Controller view in this layout
```

<a id="sym-864688"></a>

## UDMXControlConsoleCompactEditorModel::SetControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.cpp, строка 15 · function

```
void UDMXControlConsoleCompactEditorModel::SetControlConsole(UDMXControlConsole * InControlConsole)
```

AST · строки 15–46

```
17 Объявляет — using namespace UE::DMX::Private;
19 Если (InControlConsole != SoftControlConsole)
22   Вызывает StopPlayingDMX()
25 Записывает в SoftControlConsole значение InControlConsole
26 Вызывает SaveConfig()
28 Объявляет — const FDMXControlConsoleEditorModule& EditorModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
29 Объявляет — TSharedPtr<SDockTab> CompactEditorTab = EditorModule.GetCompactEditorTab();
30 Если (InControlConsole)
32   Если (CompactEditorTab.IsValid())
34     Вызывает FGlobalTabmanager::Get()->DrawAttention(CompactEditorTab.ToSharedRef())
36   Иначе
38     Записывает в CompactEditorTab значение FGlobalTabmanager::Get()->TryInvokeTab(EditorModule.CompactEditorTabId)
40   Вызывает CompactEditorTab->SetContent(SNew(SDMXControlConsoleCompactEditorView))
42 Иначе
42   Если (CompactEditorTab.IsValid())
44     Вызывает CompactEditorTab->SetContent(SNullWidget::NullWidget)
```

<a id="sym-864689"></a>

## UDMXControlConsoleCompactEditorModel::RestoreFullEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.cpp, строка 48 · function

```
void UDMXControlConsoleCompactEditorModel::RestoreFullEditor()
```

AST · строки 48–69

```
50 Если (UDMXControlConsole* ControlConsole = LoadControlConsoleSynchronous())
53   Записывает в SoftControlConsole значение nullptr
54   Вызывает SaveConfig()
56   Объявляет — FText ErrorMsg;
57   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
58   Если (ControlConsole && AssetEditorSubsystem->CanOpenEditorForAsset(ControlConsole, EAssetTypeActivationOpenedMethod::Edit, &ErrorMsg))
60     Вызывает AssetEditorSubsystem->OpenEditorForAsset(ControlConsole, EAssetTypeActivationOpenedMethod::Edit)
63   Объявляет — const FDMXControlConsoleEditorModule& EditorModule = FModuleManager::GetModuleChecked<FDMXControlConsoleEditorModule>(TEXT("DMXControlConsoleEditor"));
64   Если (const TSharedPtr<SDockTab> CompactEditorTab = EditorModule.GetCompactEditorTab())
66     Вызывает CompactEditorTab->SetContent(SNullWidget::NullWidget)
```

<a id="sym-864690"></a>

## UDMXControlConsoleCompactEditorModel::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.cpp, строка 71 · function

```
void UDMXControlConsoleCompactEditorModel::StopPlayingDMX()
```

AST · строки 71–77

```
73 Если (UDMXControlConsole* ControlConsole = LoadControlConsoleSynchronous())
75   Вызывает ControlConsole->GetControlConsoleData()->StopSendingDMX()
```

<a id="sym-864691"></a>

## UDMXControlConsoleCompactEditorModel::IsUsingControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.cpp, строка 79 · function

```
bool UDMXControlConsoleCompactEditorModel::IsUsingControlConsole(const UDMXControlConsole * ControlConsole) const
```

Результат определяет оператор == для левого операнда SoftControlConsole и правого операнда ControlConsole.

AST · строки 79–82

```
81 Возвращает SoftControlConsole == ControlConsole
```

<a id="sym-864692"></a>

## UDMXControlConsoleCompactEditorModel::LoadControlConsoleSynchronous

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.cpp, строка 84 · function

```
UDMXControlConsole * UDMXControlConsoleCompactEditorModel::LoadControlConsoleSynchronous() const
```

Возвращает результат SoftControlConsole.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает SoftControlConsole.LoadSynchronous()
```

<a id="sym-864693"></a>

## UDMXControlConsoleCompactEditorModel::SetControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.h, строка 24 · prototype

```
void UDMXControlConsoleCompactEditorModel::SetControlConsole(UDMXControlConsole * ControlConsole)
```

[Разбор связанной реализации](symbols-0865.md#sym-864688)

Комментарий исходника

```
Sets the control console for the compact editor. Opens the editor if it is closed.
```

<a id="sym-864694"></a>

## UDMXControlConsoleCompactEditorModel::RestoreFullEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.h, строка 27 · prototype

```
void UDMXControlConsoleCompactEditorModel::RestoreFullEditor()
```

[Разбор связанной реализации](symbols-0865.md#sym-864689)

Комментарий исходника

```
Restores the full editor for the current console.
```

<a id="sym-864695"></a>

## UDMXControlConsoleCompactEditorModel::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.h, строка 30 · prototype

```
void UDMXControlConsoleCompactEditorModel::StopPlayingDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864690)

Комментарий исходника

```
Stops playing DMX if the compact editor is currently playing DMX
```

<a id="sym-864696"></a>

## UDMXControlConsoleCompactEditorModel::IsUsingControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.h, строка 33 · prototype

```
bool UDMXControlConsoleCompactEditorModel::IsUsingControlConsole(const UDMXControlConsole * ControlConsole) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864691)

Комментарий исходника

```
Returns true if the specified control console is currently displayed in the compact editor, without loading the console
```

<a id="sym-864697"></a>

## UDMXControlConsoleCompactEditorModel::LoadControlConsoleSynchronous

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCompactEditorModel.h, строка 36 · prototype

```
UDMXControlConsole * UDMXControlConsoleCompactEditorModel::LoadControlConsoleSynchronous() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864692)

Комментарий исходника

```
Loads the current control console, or gets it if it's already loaded. Returns nullptr if no control console is set.
```

<a id="sym-864698"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::FDMXControlConsoleCueStackModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 23 · function

```
UE::DMX::Private::FDMXControlConsoleCueStackModel::FDMXControlConsoleCueStackModel(UDMXControlConsole * ControlConsole)
```

AST · строки 23–25

```
24 Инициализирует — : WeakControlConsole(ControlConsole)
25 Пустое тело функции.
```

<a id="sym-864699"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 27 · function

```
UDMXControlConsoleData * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleData() const
```

AST · строки 27–30

```
29 Возвращает WeakControlConsole.IsValid() ? WeakControlConsole->GetControlConsoleData() : nullptr
```

<a id="sym-864700"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 32 · function

```
UDMXControlConsoleEditorData * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorData() const
```

AST · строки 32–35

```
34 Возвращает WeakControlConsole.IsValid() ? Cast<UDMXControlConsoleEditorData>(WeakControlConsole->ControlConsoleEditorData) : nullptr
```

<a id="sym-864701"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 37 · function

```
UDMXControlConsoleEditorLayouts * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorLayouts() const
```

AST · строки 37–40

```
39 Возвращает WeakControlConsole.IsValid() ? Cast<UDMXControlConsoleEditorLayouts>(WeakControlConsole->ControlConsoleEditorLayouts) : nullptr
```

<a id="sym-864702"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleCueStack

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 42 · function

```
UDMXControlConsoleCueStack * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleCueStack() const
```

AST · строки 42–46

```
44 Объявляет — const UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
45 Возвращает ControlConsoleData ? ControlConsoleData->GetCueStack() : nullptr
```

<a id="sym-864703"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 48 · function

```
bool UE::DMX::Private::FDMXControlConsoleCueStackModel::IsAddNewCueButtonEnabled() const
```

AST · строки 48–52

```
50 Объявляет — const UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
51 Возвращает ControlConsoleData && !ControlConsoleData->GetAllFaderGroups().IsEmpty()
```

<a id="sym-864704"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 54 · function

```
bool UE::DMX::Private::FDMXControlConsoleCueStackModel::IsStoreCueButtonEnabled(const FDMXControlConsoleCue & Cue) const
```

AST · строки 54–69

```
56 Объявляет — const UDMXControlConsoleEditorData* ControlConsoleEditorData = GetControlConsoleEditorData();
57 Объявляет — const UDMXControlConsoleCueStack* ControlConsoleCueStack = GetControlConsoleCueStack();
58 Если (!ControlConsoleEditorData || !ControlConsoleCueStack)
60   Возвращает false
63 Если (Cue == ControlConsoleEditorData->LoadedCue)
65   Возвращает ControlConsoleCueStack->CanStore()
68 Возвращает true
```

<a id="sym-864705"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::AddNewCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 71 · function

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::AddNewCue() const
```

AST · строки 71–118

```
73 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = GetControlConsoleEditorData();
74 Объявляет — const UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
75 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = ControlConsoleData ? ControlConsoleData->GetCueStack() : nullptr;
76 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleEditorLayouts();
77 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
78 Если (!ControlConsoleEditorData || !ControlConsoleCueStack || !ActiveLayout)
80   Завершает вызов без значения
83 Объявляет — TArray<UDMXControlConsoleFaderBase*> FadersToCue;
84 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = ControlConsoleData->GetAllFaderGroups();
85 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : AllFaderGroups)
87   Если (!FaderGroup)
89     Переходит к следующей итерации — continue;
92   Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController());
93   Если (FaderGroupController && ActiveLayout->ContainsFaderGroupController(FaderGroupController) && FaderGroupController->IsActive())
95     Вызывает FadersToCue.Append(FaderGroup->GetAllFaders())
99 Если (FadersToCue.IsEmpty())
101   Завершает вызов без значения
104 Объявляет — const FScopedTransaction AddNewCueTransaction(LOCTEXT("AddNewCueTransaction", "Add Cue"));
107 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
108 Объявляет — const FDMXControlConsoleCue* NewCue = ControlConsoleCueStack->AddNewCue(FadersToCue);
109 Вызывает ControlConsoleCueStack->PostEditChange()
112 Если (ensureMsgf(NewCue, TEXT("Invalid newly created cue. Can't load the cue correctly")))
114   Вызывает ControlConsoleEditorData->PreEditChange(UDMXControlConsoleEditorData::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXControlConsoleEditorData, LoadedCue)))
115   Записывает в ControlConsoleEditorData->LoadedCue значение *NewCue
116   Вызывает ControlConsoleEditorData->PostEditChange()
```

<a id="sym-864706"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::StoreCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 120 · function

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::StoreCue(const FDMXControlConsoleCue & Cue) const
```

AST · строки 120–155

```
122 Объявляет — const UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
123 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = ControlConsoleData ? ControlConsoleData->GetCueStack() : nullptr;
124 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleEditorLayouts();
125 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
126 Если (!ControlConsoleCueStack || !ActiveLayout)
128   Завершает вызов без значения
132 Объявляет — const FText DialogText = LOCTEXT("StoreCueMessageDialog", "Are you sure you want to overwrite the data of the selected cue?");
133 Если (FMessageDialog::Open(EAppMsgType::YesNo, DialogText) != EAppReturnType::Yes)
135   Завершает вызов без значения
138 Объявляет — TArray<UDMXControlConsoleFaderBase*> FadersToCue;
139 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> AllFaderGroups = ControlConsoleData->GetAllFaderGroups();
140 Перебор — for (const UDMXControlConsoleFaderGroup* FaderGroup : AllFaderGroups)
142   Если (!FaderGroup)
144     Переходит к следующей итерации — continue;
147   Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = Cast<UDMXControlConsoleFaderGroupController>(FaderGroup->GetFaderGroupController());
148   Если (FaderGroupController && ActiveLayout->ContainsFaderGroupController(FaderGroupController) && FaderGroupController->IsActive())
150     Вызывает FadersToCue.Append(FaderGroup->GetAllFaders())
154 Вызывает ControlConsoleCueStack->UpdateCueData(Cue.CueID, FadersToCue)
```

<a id="sym-864707"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 157 · function

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue(const FDMXControlConsoleCue & Cue) const
```

AST · строки 157–222

```
159 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = GetControlConsoleEditorData();
160 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = GetControlConsoleCueStack();
161 Если (!ControlConsoleEditorData || !ControlConsoleCueStack)
163   Завершает вызов без значения
166 Объявляет — const FScopedTransaction RecallCueClickedTransaction(LOCTEXT("RecallCueTransaction", "Recall Cue"));
169 Вызывает ControlConsoleEditorData->PreEditChange(UDMXControlConsoleEditorData::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXControlConsoleEditorData, LoadedCue)))
170 Записывает в ControlConsoleEditorData->LoadedCue значение Cue
171 Вызывает ControlConsoleEditorData->PostEditChange()
174 Объявляет — const TMap<TWeakObjectPtr<UDMXControlConsoleFaderBase>, uint32>& FaderToValueMap = Cue.FaderToValueMap;
175 Перебор — for (const TTuple<TWeakObjectPtr<UDMXControlConsoleFaderBase>, uint32>& FaderToValue : FaderToValueMap)
177   Объявляет — const UDMXControlConsoleFaderBase* Fader = FaderToValue.Key.Get();
178   Если (!Fader)
180     Переходит к следующей итерации — continue;
183   Объявляет — UDMXControlConsoleElementController* ElementController = Cast<UDMXControlConsoleElementController>(Fader->GetElementController());
184   Если (!ElementController)
186     Переходит к следующей итерации — continue;
189   Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = ElementController->GetFaders();
190   Если (Faders.IsEmpty())
192     Переходит к следующей итерации — continue;
195   Объявляет — const UDMXControlConsoleFaderBase* FirstFader = Faders[0];
196   Объявляет — const bool bHasUniformDataType = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { return Fader && Fader->GetDataType() == FirstFader->GetDataType(); });
203   Если (bHasUniformDataType)
205     Объявляет — const uint32 Value = FaderToValue.Value;
207     Объявляет — const uint8 NumChannels = static_cast<uint8>(Fader->GetDataType()) + 1;
208     Объявляет — const uint32 ValueRange = static_cast<uint32>(FMath::Pow(2.f, 8.f * NumChannels) - 1);
209     Объявляет — const float NormalizedValue = static_cast<float>(Value) / ValueRange;
211     Вызывает ElementController->PreEditChange(UDMXControlConsoleElementController::StaticClass()->FindPropertyByName(UDMXControlConsoleElementController::GetValuePropertyName()))
212     Объявляет — constexpr bool bSynchElements = false;
213     Вызывает ElementController->SetValue(NormalizedValue, bSynchElements)
214     Вызывает ElementController->PostEditChange()
219 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
220 Вызывает ControlConsoleCueStack->Recall(Cue)
221 Вызывает ControlConsoleCueStack->PostEditChange()
```

<a id="sym-864708"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue::__anonf6165cf90102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 198 · function

```
UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue::__anonf6165cf90102(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [FirstFader]
199 Возвращает Fader && Fader->GetDataType() == FirstFader->GetDataType()
```

<a id="sym-864709"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::ClearCueStack

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.cpp, строка 224 · function

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::ClearCueStack() const
```

AST · строки 224–236

```
226 Объявляет — UDMXControlConsoleCueStack* ControlConsoleCueStack = GetControlConsoleCueStack();
227 Если (!ControlConsoleCueStack)
229   Завершает вызов без значения
232 Объявляет — const FScopedTransaction ClearAllCuesTransaction(LOCTEXT("ClearCueStackTransaction", "Clear Cue"));
233 Вызывает ControlConsoleCueStack->PreEditChange(nullptr)
234 Вызывает ControlConsoleCueStack->Clear()
235 Вызывает ControlConsoleCueStack->PostEditChange()
```

<a id="sym-864710"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::FDMXControlConsoleCueStackModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 24 · prototype

```
UE::DMX::Private::FDMXControlConsoleCueStackModel::FDMXControlConsoleCueStackModel(UDMXControlConsole * InControlConsole)
```

[Разбор связанной реализации](symbols-0865.md#sym-864698)

Комментарий исходника

```
Constructor
```

<a id="sym-864711"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 27 · prototype

```
UDMXControlConsoleData * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864699)

Комментарий исходника

```
Gets a reference to the control console data
```

<a id="sym-864712"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 30 · prototype

```
UDMXControlConsoleEditorData * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864700)

Комментарий исходника

```
Gets a reference to the control console editor data
```

<a id="sym-864713"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 33 · prototype

```
UDMXControlConsoleEditorLayouts * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleEditorLayouts() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864701)

Комментарий исходника

```
Gets a reference to the control console editor layouts
```

<a id="sym-864714"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleCueStack

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 36 · prototype

```
UDMXControlConsoleCueStack * UE::DMX::Private::FDMXControlConsoleCueStackModel::GetControlConsoleCueStack() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864702)

Комментарий исходника

```
Gets a reference to the control console cue stack
```

<a id="sym-864715"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::IsAddNewCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 39 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleCueStackModel::IsAddNewCueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864703)

Комментарий исходника

```
True if it is possible to add a new cue to the cue stack
```

<a id="sym-864716"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::IsStoreCueButtonEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 42 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleCueStackModel::IsStoreCueButtonEnabled(const FDMXControlConsoleCue & Cue) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864704)

Комментарий исходника

```
True if the cue stack is ready to store new cue data
```

<a id="sym-864717"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::AddNewCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 45 · prototype

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::AddNewCue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864705)

Комментарий исходника

```
Adds a new cue to the control console cue stack
```

<a id="sym-864718"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::StoreCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 48 · prototype

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::StoreCue(const FDMXControlConsoleCue & Cue) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864706)

Комментарий исходника

```
Stores the given cue in the control console cue stack
```

<a id="sym-864719"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 51 · prototype

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::RecallCue(const FDMXControlConsoleCue & Cue) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864707)

Комментарий исходника

```
Recalls the given cue
```

<a id="sym-864720"></a>

## UE::DMX::Private::FDMXControlConsoleCueStackModel::ClearCueStack

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleCueStackModel.h, строка 54 · prototype

```
void UE::DMX::Private::FDMXControlConsoleCueStackModel::ClearCueStack() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864709)

Комментарий исходника

```
Clears the control console cue stack
```

<a id="sym-864721"></a>

## UDMXControlConsoleEditorModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 21 · function

```
void UDMXControlConsoleEditorModel::Initialize(UDMXControlConsole * InControlConsole)
```

AST · строки 21–33

```
23 Если (!ensureMsgf(InControlConsole, TEXT("Invalid control console, can't initialize editor model correctly.")))
25   Завершает вызов без значения
27 Записывает в ControlConsole значение InControlConsole
29 Вызывает InitializeEditorLayouts()
30 Вызывает InitializeEditorData()
31 Вызывает BindToDMXLibraryChanges()
32 Вызывает LoadConfig()
```

<a id="sym-864722"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 35 · function

```
UDMXControlConsoleData * UDMXControlConsoleEditorModel::GetControlConsoleData() const
```

AST · строки 35–38

```
37 Возвращает ControlConsole.IsValid() ? ControlConsole->GetControlConsoleData() : nullptr
```

<a id="sym-864723"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 40 · function

```
UDMXControlConsoleEditorData * UDMXControlConsoleEditorModel::GetControlConsoleEditorData() const
```

AST · строки 40–43

```
42 Возвращает ControlConsole.IsValid() ? Cast<UDMXControlConsoleEditorData>(ControlConsole->ControlConsoleEditorData) : nullptr
```

<a id="sym-864724"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 45 · function

```
UDMXControlConsoleEditorLayouts * UDMXControlConsoleEditorModel::GetControlConsoleLayouts() const
```

AST · строки 45–48

```
47 Возвращает ControlConsole.IsValid() ? Cast<UDMXControlConsoleEditorLayouts>(ControlConsole->ControlConsoleEditorLayouts) : nullptr
```

<a id="sym-864725"></a>

## UDMXControlConsoleEditorModel::GetSelectionHandler

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 50 · function

```
TSharedRef<FDMXControlConsoleEditorSelection> UDMXControlConsoleEditorModel::GetSelectionHandler()
```

AST · строки 50–58

```
52 Если (!SelectionHandler.IsValid())
54   Записывает в SelectionHandler значение MakeShared<FDMXControlConsoleEditorSelection>(this)
57 Возвращает SelectionHandler.ToSharedRef()
```

<a id="sym-864726"></a>

## UDMXControlConsoleEditorModel::GetGlobalFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 60 · function

```
TSharedRef<UE::DMX::Private::FDMXControlConsoleGlobalFilterModel> UDMXControlConsoleEditorModel::GetGlobalFilterModel()
```

AST · строки 60–70

```
62 Объявляет — using namespace UE::DMX::Private;
63 Если (!GlobalFilterModel.IsValid())
65   Записывает в GlobalFilterModel значение MakeShared<FDMXControlConsoleGlobalFilterModel>(this)
66   Вызывает GlobalFilterModel->Initialize()
69 Возвращает GlobalFilterModel.ToSharedRef()
```

<a id="sym-864727"></a>

## UDMXControlConsoleEditorModel::ScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 72 · function

```
void UDMXControlConsoleEditorModel::ScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

Передаёт управление OnScrollFaderGroupControllerIntoView.Broadcast с аргументами FaderGroupController. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает OnScrollFaderGroupControllerIntoView.Broadcast(FaderGroupController)
```

<a id="sym-864728"></a>

## UDMXControlConsoleEditorModel::RequestUpdateEditorModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 77 · function

```
void UDMXControlConsoleEditorModel::RequestUpdateEditorModel()
```

AST · строки 77–83

```
79 Если (!UpdateEditorModelTimerHandle.IsValid())
81   Записывает в UpdateEditorModelTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UDMXControlConsoleEditorModel::UpdateEditorModel))
```

<a id="sym-864729"></a>

## UDMXControlConsoleEditorModel::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 85 · function

```
void UDMXControlConsoleEditorModel::PostInitProperties()
```

AST · строки 85–91

```
87 Вызывает Super::PostInitProperties()
90 Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UDMXControlConsoleEditorModel::OnEnginePreExit)
```

<a id="sym-864730"></a>

## UDMXControlConsoleEditorModel::BeginDestroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 93 · function

```
void UDMXControlConsoleEditorModel::BeginDestroy()
```

AST · строки 93–105

```
95 Вызывает Super::BeginDestroy()
97 Вызывает UnregisterEditorLayouts()
98 Вызывает UnbindFromDMXLibraryChanges()
100 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
101 Если (ControlConsoleData && ControlConsoleData->IsSendingDMX())
103   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-864731"></a>

## UDMXControlConsoleEditorModel::UpdateEditorModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 107 · function

```
void UDMXControlConsoleEditorModel::UpdateEditorModel()
```

AST · строки 107–112

```
109 Вызывает UpdateEditorModelTimerHandle.Invalidate()
111 Вызывает OnEditorModelUpdated.Broadcast()
```

<a id="sym-864732"></a>

## UDMXControlConsoleEditorModel::BindToDMXLibraryChanges

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 114 · function

```
void UDMXControlConsoleEditorModel::BindToDMXLibraryChanges()
```

AST · строки 114–131

```
116 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
117 Если (!ControlConsoleData)
119   Завершает вызов без значения
122 Если (!ControlConsoleData->GetOnDMXLibraryChanged().IsBoundToObject(this))
124   Вызывает ControlConsoleData->GetOnDMXLibraryChanged().AddUObject(this, &UDMXControlConsoleEditorModel::OnDMXLibraryChanged)
127 Если (!ControlConsoleData->GetOnFaderGroupAdded().IsBoundToObject(this))
129   Вызывает ControlConsoleData->GetOnFaderGroupAdded().AddUObject(this, &UDMXControlConsoleEditorModel::OnFaderGroupAddedToData)
```

<a id="sym-864733"></a>

## UDMXControlConsoleEditorModel::UnbindFromDMXLibraryChanges

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 133 · function

```
void UDMXControlConsoleEditorModel::UnbindFromDMXLibraryChanges()
```

AST · строки 133–150

```
135 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
136 Если (!ControlConsoleData)
138   Завершает вызов без значения
141 Если (ControlConsoleData->GetOnDMXLibraryChanged().IsBoundToObject(this))
143   Вызывает ControlConsoleData->GetOnDMXLibraryChanged().RemoveAll(this)
146 Если (ControlConsoleData->GetOnFaderGroupAdded().IsBoundToObject(this))
148   Вызывает ControlConsoleData->GetOnFaderGroupAdded().RemoveAll(this)
```

<a id="sym-864734"></a>

## UDMXControlConsoleEditorModel::InitializeEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 152 · function

```
void UDMXControlConsoleEditorModel::InitializeEditorData() const
```

AST · строки 152–167

```
154 Если (!ControlConsole.IsValid())
156   Завершает вызов без значения
159 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = Cast<UDMXControlConsoleEditorData>(ControlConsole->ControlConsoleEditorData);
160 Если (!ControlConsoleEditorData)
162   Записывает в ControlConsoleEditorData значение NewObject<UDMXControlConsoleEditorData>(ControlConsole.Get(), NAME_None, RF_Transactional)
163   Записывает в ControlConsole->ControlConsoleEditorData значение ControlConsoleEditorData
166 Вызывает ControlConsoleEditorData->UpdateFilters(ControlConsole->GetControlConsoleData())
```

<a id="sym-864735"></a>

## UDMXControlConsoleEditorModel::InitializeEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 169 · function

```
void UDMXControlConsoleEditorModel::InitializeEditorLayouts() const
```

AST · строки 169–200

```
171 Объявляет — const UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
172 Если (!ControlConsole.IsValid() || !ControlConsoleData)
174   Завершает вызов без значения
177 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = Cast<UDMXControlConsoleEditorLayouts>(ControlConsole->ControlConsoleEditorLayouts);
178 Если (!ControlConsoleLayouts)
180   Записывает в ControlConsoleLayouts значение NewObject<UDMXControlConsoleEditorLayouts>(ControlConsole.Get(), NAME_None, RF_Transactional)
181   Записывает в ControlConsole->ControlConsoleEditorLayouts значение ControlConsoleLayouts
183   Вызывает ControlConsoleLayouts->UpdateDefaultLayout()
184   Вызывает ControlConsoleLayouts->SetActiveLayout(&ControlConsoleLayouts->GetDefaultLayoutChecked())
188 Объявляет — UDMXControlConsoleEditorGlobalLayoutBase& DefaultLayout = ControlConsoleLayouts->GetDefaultLayoutChecked();
189 Объявляет — const bool bUpdateDefaultLayout = (!DefaultLayout.GetLayoutRows().IsEmpty() && ControlConsoleData->GetFaderGroupRows().IsEmpty()) || (DefaultLayout.GetLayoutRows().IsEmpty() && !ControlConsoleData->GetFaderGroupRows().IsEmpty() && ControlConsoleData->GetDMXLibrary());
193 Если (bUpdateDefaultLayout)
195   Вызывает ControlConsoleLayouts->UpdateDefaultLayout()
196   Вызывает ControlConsoleLayouts->SetActiveLayout(&DefaultLayout)
199 Вызывает RegisterEditorLayouts()
```

<a id="sym-864736"></a>

## UDMXControlConsoleEditorModel::RegisterEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 202 · function

```
void UDMXControlConsoleEditorModel::RegisterEditorLayouts() const
```

AST · строки 202–212

```
204 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
205 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
206 Если (!ControlConsoleData || !ControlConsoleLayouts)
208   Завершает вызов без значения
211 Вызывает ControlConsoleLayouts->Register(ControlConsoleData)
```

<a id="sym-864737"></a>

## UDMXControlConsoleEditorModel::UnregisterEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 214 · function

```
void UDMXControlConsoleEditorModel::UnregisterEditorLayouts() const
```

AST · строки 214–224

```
216 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
217 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
218 Если (!ControlConsoleData || !ControlConsoleLayouts)
220   Завершает вызов без значения
223 Вызывает ControlConsoleLayouts->Unregister(ControlConsoleData)
```

<a id="sym-864738"></a>

## UDMXControlConsoleEditorModel::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 226 · function

```
void UDMXControlConsoleEditorModel::OnDMXLibraryChanged()
```

AST · строки 226–270

```
228 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
229 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = GetControlConsoleEditorData();
230 Объявляет — UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = GetControlConsoleLayouts();
231 Если (!ControlConsoleData || !ControlConsoleEditorData || !ControlConsoleLayouts)
233   Завершает вызов без значения
237 Объявляет — const TArray<UDMXControlConsoleEditorGlobalLayoutBase*>& UserLayouts = ControlConsoleLayouts->GetUserLayouts();
238 Перебор — for (UDMXControlConsoleEditorGlobalLayoutBase* UserLayout : UserLayouts)
240   Если (!UserLayout)
242     Переходит к следующей итерации — continue;
245   Вызывает UserLayout->PreEditChange(nullptr)
247   Объявляет — constexpr bool bClearPatchedControllers = true;
248   Объявляет — constexpr bool bClearUnpatchedControllers = false;
249   Вызывает UserLayout->ClearAll(bClearPatchedControllers, bClearUnpatchedControllers)
251   Вызывает UserLayout->PostEditChange()
255 Вызывает ControlConsoleData->PreEditChange(nullptr)
256 Вызывает ControlConsoleData->GenerateFromDMXLibrary()
257 Вызывает ControlConsoleData->PostEditChange()
260 Вызывает ControlConsoleEditorData->PreEditChange(nullptr)
261 Вызывает ControlConsoleEditorData->UpdateFilters(ControlConsoleData)
262 Вызывает ControlConsoleEditorData->PostEditChange()
265 Вызывает ControlConsoleLayouts->PreEditChange(nullptr)
266 Вызывает ControlConsoleLayouts->UpdateDefaultLayout()
267 Вызывает ControlConsoleLayouts->PostEditChange()
269 Вызывает RequestUpdateEditorModel()
```

<a id="sym-864739"></a>

## UDMXControlConsoleEditorModel::OnFaderGroupAddedToData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 272 · function

```
void UDMXControlConsoleEditorModel::OnFaderGroupAddedToData(const UDMXControlConsoleFaderGroup * FaderGroup)
```

Передаёт управление RequestUpdateEditorModel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает RequestUpdateEditorModel()
```

<a id="sym-864740"></a>

## UDMXControlConsoleEditorModel::OnEnginePreExit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.cpp, строка 277 · function

```
void UDMXControlConsoleEditorModel::OnEnginePreExit() const
```

AST · строки 277–284

```
279 Объявляет — UDMXControlConsoleData* ControlConsoleData = GetControlConsoleData();
280 Если (ControlConsoleData)
282   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-864741"></a>

## UDMXControlConsoleEditorModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 29 · prototype

```
UDMXControlConsoleEditorModel::DECLARE_MULTICAST_DELEGATE_OneParam(FDMXControlConsoleFaderGroupControllerDelegate,const UDMXControlConsoleFaderGroupController *)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXControlConsoleFaderGroupControllerDelegate,const UDMXControlConsoleFaderGroupController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-864742"></a>

## UDMXControlConsoleEditorModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 33 · prototype

```
void UDMXControlConsoleEditorModel::Initialize(UDMXControlConsole * InControlConsole)
```

[Разбор связанной реализации](symbols-0865.md#sym-864721)

Комментарий исходника

```
Initializes the model
```

<a id="sym-864743"></a>

## UDMXControlConsoleEditorModel::GetControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 36 · function

```
UDMXControlConsole * UDMXControlConsoleEditorModel::GetControlConsole() const
```

AST · строки 36–36

```
36 Возвращает ControlConsole.IsValid() ? ControlConsole.Get() : nullptr
```

<a id="sym-864744"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 39 · prototype

```
UDMXControlConsoleData * UDMXControlConsoleEditorModel::GetControlConsoleData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864722)

Комментарий исходника

```
Returns the edited Control Console data
```

<a id="sym-864745"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 42 · prototype

```
UDMXControlConsoleEditorData * UDMXControlConsoleEditorModel::GetControlConsoleEditorData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864723)

Комментарий исходника

```
Returns the edited Control Console editor data
```

<a id="sym-864746"></a>

## UDMXControlConsoleEditorModel::GetControlConsoleLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 45 · prototype

```
UDMXControlConsoleEditorLayouts * UDMXControlConsoleEditorModel::GetControlConsoleLayouts() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864724)

Комментарий исходника

```
Returns the edited Control Console layouts
```

<a id="sym-864747"></a>

## UDMXControlConsoleEditorModel::GetSelectionHandler

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 48 · prototype

```
TSharedRef<FDMXControlConsoleEditorSelection> UDMXControlConsoleEditorModel::GetSelectionHandler()
```

[Разбор связанной реализации](symbols-0865.md#sym-864725)

Комментарий исходника

```
Gets a reference to the Selection Handler
```

<a id="sym-864748"></a>

## UDMXControlConsoleEditorModel::GetGlobalFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 51 · prototype

```
TSharedRef<UE::DMX::Private::FDMXControlConsoleGlobalFilterModel> UDMXControlConsoleEditorModel::GetGlobalFilterModel()
```

[Разбор связанной реализации](symbols-0865.md#sym-864726)

Комментарий исходника

```
Gets a reference to the Filter Model
```

<a id="sym-864749"></a>

## UDMXControlConsoleEditorModel::ScrollIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 54 · prototype

```
void UDMXControlConsoleEditorModel::ScrollIntoView(const UDMXControlConsoleFaderGroupController * FaderGroupController) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864727)

Комментарий исходника

```
Scrolls the given Fader Group Controller into view
```

<a id="sym-864750"></a>

## UDMXControlConsoleEditorModel::RequestUpdateEditorModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 57 · prototype

```
void UDMXControlConsoleEditorModel::RequestUpdateEditorModel()
```

[Разбор связанной реализации](symbols-0865.md#sym-864728)

Комментарий исходника

```
Requests the Editor Model to be updated
```

<a id="sym-864751"></a>

## UDMXControlConsoleEditorModel::PostInitProperties

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 60 · prototype

```
void UDMXControlConsoleEditorModel::PostInitProperties()
```

[Разбор связанной реализации](symbols-0865.md#sym-864729)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-864752"></a>

## UDMXControlConsoleEditorModel::BeginDestroy

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 61 · prototype

```
void UDMXControlConsoleEditorModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0865.md#sym-864730)

<a id="sym-864753"></a>

## UDMXControlConsoleEditorModel::GetOnScrollFaderGroupControllerIntoView

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 65 · function

```
FDMXControlConsoleFaderGroupControllerDelegate & UDMXControlConsoleEditorModel::GetOnScrollFaderGroupControllerIntoView()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnScrollFaderGroupControllerIntoView
```

<a id="sym-864754"></a>

## UDMXControlConsoleEditorModel::GetOnEditorModelUpdated

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 68 · function

```
FSimpleMulticastDelegate & UDMXControlConsoleEditorModel::GetOnEditorModelUpdated()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnEditorModelUpdated
```

<a id="sym-864755"></a>

## UDMXControlConsoleEditorModel::UpdateEditorModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 72 · prototype

```
void UDMXControlConsoleEditorModel::UpdateEditorModel()
```

[Разбор связанной реализации](symbols-0865.md#sym-864731)

Комментарий исходника

```
Updates the Editor Model
```

<a id="sym-864756"></a>

## UDMXControlConsoleEditorModel::BindToDMXLibraryChanges

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 75 · prototype

```
void UDMXControlConsoleEditorModel::BindToDMXLibraryChanges()
```

[Разбор связанной реализации](symbols-0865.md#sym-864732)

Комментарий исходника

```
Binds Editor Model to the current DMX Library changes
```

<a id="sym-864757"></a>

## UDMXControlConsoleEditorModel::UnbindFromDMXLibraryChanges

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 78 · prototype

```
void UDMXControlConsoleEditorModel::UnbindFromDMXLibraryChanges()
```

[Разбор связанной реализации](symbols-0865.md#sym-864733)

Комментарий исходника

```
Unbinds Editor Model from the current DMX Library changes
```

<a id="sym-864758"></a>

## UDMXControlConsoleEditorModel::InitializeEditorData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 81 · prototype

```
void UDMXControlConsoleEditorModel::InitializeEditorData() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864734)

Комментарий исходника

```
Initializes current Control Console's Editor Data, if not valid
```

<a id="sym-864759"></a>

## UDMXControlConsoleEditorModel::InitializeEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 84 · prototype

```
void UDMXControlConsoleEditorModel::InitializeEditorLayouts() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864735)

Комментарий исходника

```
Initializes current Control Console's Editor Layouts, if not valid
```

<a id="sym-864760"></a>

## UDMXControlConsoleEditorModel::RegisterEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 87 · prototype

```
void UDMXControlConsoleEditorModel::RegisterEditorLayouts() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864736)

Комментарий исходника

```
Registers current Editor Layouts to delegates
```

<a id="sym-864761"></a>

## UDMXControlConsoleEditorModel::UnregisterEditorLayouts

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 90 · prototype

```
void UDMXControlConsoleEditorModel::UnregisterEditorLayouts() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864737)

Комментарий исходника

```
Unregisters current Editor Layouts from delegates
```

<a id="sym-864762"></a>

## UDMXControlConsoleEditorModel::OnDMXLibraryChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 93 · prototype

```
void UDMXControlConsoleEditorModel::OnDMXLibraryChanged()
```

[Разбор связанной реализации](symbols-0865.md#sym-864738)

Комментарий исходника

```
Called when the DMX Library of the current Control Console has been changed
```

<a id="sym-864763"></a>

## UDMXControlConsoleEditorModel::OnFaderGroupAddedToData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 96 · prototype

```
void UDMXControlConsoleEditorModel::OnFaderGroupAddedToData(const UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864739)

Комментарий исходника

```
Called when a new Fader Group is added to the Control Console Data
```

<a id="sym-864764"></a>

## UDMXControlConsoleEditorModel::OnEnginePreExit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorModel.h, строка 99 · prototype

```
void UDMXControlConsoleEditorModel::OnEnginePreExit() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864740)

Комментарий исходника

```
Called before the engine is shut down
```

<a id="sym-864765"></a>

## UDMXControlConsoleEditorPlayMenuModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 15 · function

```
void UDMXControlConsoleEditorPlayMenuModel::Initialize(UDMXControlConsole * InControlConsole,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 15–85

```
17 Записывает в CommandList значение InCommandList
18 Записывает в ControlConsole значение InControlConsole
19 Записывает в ControlConsoleData значение ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr
20 Если (!ensureMsgf(CommandList.IsValid() || IsValid(ControlConsole) && IsValid(ControlConsoleData), TEXT("Cannot setup control console PlayMenuModel. Invalid data provided")))
22   Завершает вызов без значения
25 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().PlayDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::PlayDMX), FCanExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX), FIsActionChecked(), FIsActionButtonVisible::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX) )
33 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().PauseDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::PauseDMX), FCanExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX), FIsActionChecked(), FIsActionButtonVisible::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX) )
41 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().ResumeDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::PlayDMX), FCanExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX), FIsActionChecked(), FIsActionButtonVisible::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX) )
49 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().StopDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::StopPlayingDMX), FCanExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::CanStopPlayingDMX) )
55 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().TogglePlayPauseDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::TogglePlayPauseDMX) )
60 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().TogglePlayStopDMX, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::TogglePlayStopDMX) )
65 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().EditorStopKeepsLastValues, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode, EDMXControlConsoleStopDMXMode::DoNotSendValues), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode, EDMXControlConsoleStopDMXMode::DoNotSendValues) )
72 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().EditorStopSendsDefaultValues, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode, EDMXControlConsoleStopDMXMode::SendDefaultValues), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode, EDMXControlConsoleStopDMXMode::SendDefaultValues) )
79 Вызывает CommandList->MapAction( FDMXControlConsoleEditorCommands::Get().EditorStopSendsZeroValues, FExecuteAction::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode, EDMXControlConsoleStopDMXMode::SendZeroValues), FCanExecuteAction(), FIsActionChecked::CreateUObject(this, &UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode, EDMXControlConsoleStopDMXMode::SendZeroValues) )
```

<a id="sym-864766"></a>

## UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 87 · function

```
void UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu(UToolMenu & InMenu)
```

AST · строки 87–165

```
91 Объявляет — FToolMenuSection& PlaySection = InMenu.AddSection("PlayMenu");
94 Объявляет — FToolMenuEntry PlayMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXControlConsoleEditorCommands::Get().PlayDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PlayDMX"));
100 Записывает в PlayMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
101 Вызывает PlaySection.AddEntry(PlayMenuEntry)
104 Объявляет — FToolMenuEntry PauseMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXControlConsoleEditorCommands::Get().PauseDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PauseDMX"));
110 Записывает в PauseMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeft")
111 Вызывает PlaySection.AddEntry(PauseMenuEntry)
114 Объявляет — FToolMenuEntry ResumeMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXControlConsoleEditorCommands::Get().ResumeDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ResumeDMX"));
120 Записывает в ResumeMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
121 Вызывает PlaySection.AddEntry(ResumeMenuEntry)
124 Объявляет — FToolMenuEntry StopMenuEntry = FToolMenuEntry::InitToolBarButton( FDMXControlConsoleEditorCommands::Get().StopDMX, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.StopDMX"));
130 Записывает в StopMenuEntry.StyleNameOverride значение FName("Toolbar.BackplateCenterStop")
131 Вызывает PlaySection.AddEntry(StopMenuEntry)
134 Объявляет — const TWeakObjectPtr<UDMXControlConsoleEditorPlayMenuModel> WeakMenuModel = this;
135 Объявляет — FToolMenuEntry PlaybackSettingsComboEntry = FToolMenuEntry::InitComboButton( "PlaybackSettings", FToolUIActionChoice(), FOnGetContent::CreateLambda([WeakMenuModel] { const TSharedPtr<FUICommandList> ContextualCommandList = WeakMenuModel.IsValid() ? WeakMenuModel->GetCommandList() : nullptr; if (!ContextualCommandList.IsValid()) { return SNullWidget::NullWidget; } constexpr bool bShouldCloseWindowAfterMenuSelection = true; FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ContextualCommandList); MenuBuilder.BeginSection("ResetDMXModeSection"); { MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopSendsDefaultValues); MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopSendsZeroValues); MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopKeepsLastValues); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }), LOCTEXT("PlaybackSettingsLabel", "DMX Playback Settings"), LOCTEXT("PlaybackSettingsToolTip", "Change DMX Playback Settings"));
162 Записывает в PlaybackSettingsComboEntry.StyleNameOverride значение FName("Toolbar.BackplateRightCombo")
163 Вызывает PlaySection.AddEntry(PlaybackSettingsComboEntry)
```

<a id="sym-864767"></a>

## UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu::__anon0825d0980102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 139 · function

```
UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu::__anon0825d0980102
```

Лямбда AST · строки 139–158

```
138 Захват лямбды — [WeakMenuModel]
140 Объявляет — const TSharedPtr<FUICommandList> ContextualCommandList = WeakMenuModel.IsValid() ? WeakMenuModel->GetCommandList() : nullptr;
141 Если (!ContextualCommandList.IsValid())
143   Возвращает SNullWidget::NullWidget
146 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
147 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ContextualCommandList);
149 Вызывает MenuBuilder.BeginSection("ResetDMXModeSection")
151 Вызывает MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopSendsDefaultValues)
152 Вызывает MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopSendsZeroValues)
153 Вызывает MenuBuilder.AddMenuEntry(FDMXControlConsoleEditorCommands::Get().EditorStopKeepsLastValues)
155 Вызывает MenuBuilder.EndSection()
157 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-864768"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 167 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX() const
```

AST · строки 167–170

```
169 Возвращает !IsPlayingDMX() && !IsPausedDMX()
```

<a id="sym-864769"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 172 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX() const
```

AST · строки 172–175

```
174 Возвращает IsPausedDMX() && !IsPlayingDMX()
```

<a id="sym-864770"></a>

## UDMXControlConsoleEditorPlayMenuModel::PlayDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 177 · function

```
void UDMXControlConsoleEditorPlayMenuModel::PlayDMX()
```

AST · строки 177–183

```
179 Если (ControlConsoleData)
181   Вызывает ControlConsoleData->StartSendingDMX()
```

<a id="sym-864771"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 185 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX() const
```

Возвращает результат IsPlayingDMX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает IsPlayingDMX()
```

<a id="sym-864772"></a>

## UDMXControlConsoleEditorPlayMenuModel::PauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 190 · function

```
void UDMXControlConsoleEditorPlayMenuModel::PauseDMX()
```

AST · строки 190–196

```
192 Если (ControlConsoleData)
194   Вызывает ControlConsoleData->PauseSendingDMX()
```

<a id="sym-864773"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanStopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 198 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::CanStopPlayingDMX() const
```

AST · строки 198–201

```
200 Возвращает IsPlayingDMX() || IsPausedDMX()
```

<a id="sym-864774"></a>

## UDMXControlConsoleEditorPlayMenuModel::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 203 · function

```
void UDMXControlConsoleEditorPlayMenuModel::StopPlayingDMX()
```

AST · строки 203–209

```
205 Если (ControlConsoleData)
207   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-864775"></a>

## UDMXControlConsoleEditorPlayMenuModel::TogglePlayPauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 211 · function

```
void UDMXControlConsoleEditorPlayMenuModel::TogglePlayPauseDMX()
```

AST · строки 211–221

```
213 Если (IsPlayingDMX())
215   Вызывает PauseDMX()
217 Иначе
219   Вызывает PlayDMX()
```

<a id="sym-864776"></a>

## UDMXControlConsoleEditorPlayMenuModel::TogglePlayStopDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 223 · function

```
void UDMXControlConsoleEditorPlayMenuModel::TogglePlayStopDMX()
```

AST · строки 223–233

```
225 Если (IsPlayingDMX())
227   Вызывает StopPlayingDMX()
229 Иначе
231   Вызывает PlayDMX()
```

<a id="sym-864777"></a>

## UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 235 · function

```
void UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode(EDMXControlConsoleStopDMXMode StopDMXMode)
```

AST · строки 235–243

```
238 Если (ControlConsoleData)
240   Вызывает ControlConsoleData->MarkPackageDirty()
241   Вызывает ControlConsoleData->SetStopDMXMode(StopDMXMode)
```

<a id="sym-864778"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 245 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode(EDMXControlConsoleStopDMXMode TestStopDMXMode) const
```

AST · строки 245–248

```
247 Возвращает ControlConsoleData && ControlConsoleData->GetStopDMXMode() == TestStopDMXMode
```

<a id="sym-864779"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 250 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::IsPlayingDMX() const
```

AST · строки 250–253

```
252 Возвращает ControlConsoleData && ControlConsoleData->IsSendingDMX()
```

<a id="sym-864780"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsPausedDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.cpp, строка 255 · function

```
bool UDMXControlConsoleEditorPlayMenuModel::IsPausedDMX() const
```

AST · строки 255–258

```
257 Возвращает ControlConsoleData && ControlConsoleData->IsPausedDMX()
```

<a id="sym-864781"></a>

## UDMXControlConsoleEditorPlayMenuModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 25 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::Initialize(UDMXControlConsole * InControlConsole,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0865.md#sym-864765)

Комментарий исходника

```
Inits the PlayMenuModel from a control console and a command list. The PlayMenuModels actions are mapped to the specified command list
```

<a id="sym-864782"></a>

## UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 28 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::CreatePlayMenu(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-0865.md#sym-864766)

Комментарий исходника

```
Creates a play menu to the provided tool menu
```

<a id="sym-864783"></a>

## UDMXControlConsoleEditorPlayMenuModel::GetCommandList

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 31 · function

```
const TSharedPtr<FUICommandList> & UDMXControlConsoleEditorPlayMenuModel::GetCommandList() const
```

Границы Ctags · строки 31–31

```
31 Возвращает CommandList
```

<a id="sym-864784"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 34 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::CanPlayDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864768)

Комментарий исходника

```
Returns true if DMX can be played
```

<a id="sym-864785"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 37 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::CanResumeDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864769)

Комментарий исходника

```
Returns true if playing DMX can be resumed (requires the console to be paused and CanPlayDMX).
```

<a id="sym-864786"></a>

## UDMXControlConsoleEditorPlayMenuModel::PlayDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 40 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::PlayDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864770)

Комментарий исходника

```
Starts to play DMX
```

<a id="sym-864787"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 43 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::CanPauseDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864771)

Комментарий исходника

```
Returns true if playing DMX can be paused
```

<a id="sym-864788"></a>

## UDMXControlConsoleEditorPlayMenuModel::PauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 46 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::PauseDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864772)

Комментарий исходника

```
Pauses playing DMX. Current DMX values will still be sent at a lower rate.
```

<a id="sym-864789"></a>

## UDMXControlConsoleEditorPlayMenuModel::CanStopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 49 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::CanStopPlayingDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864773)

Комментарий исходника

```
Returns true if playing DMX can be stopped
```

<a id="sym-864790"></a>

## UDMXControlConsoleEditorPlayMenuModel::StopPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 52 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::StopPlayingDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864774)

Комментарий исходника

```
Stops playing DMX
```

<a id="sym-864791"></a>

## UDMXControlConsoleEditorPlayMenuModel::TogglePlayPauseDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 55 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::TogglePlayPauseDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864775)

Комментарий исходника

```
Toggles between playing and pausing DMX
```

<a id="sym-864792"></a>

## UDMXControlConsoleEditorPlayMenuModel::TogglePlayStopDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 58 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::TogglePlayStopDMX()
```

[Разбор связанной реализации](symbols-0865.md#sym-864776)

Комментарий исходника

```
Toggles between playing and stopping DMX
```

<a id="sym-864793"></a>

## UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 61 · prototype

```
void UDMXControlConsoleEditorPlayMenuModel::SetStopDMXMode(EDMXControlConsoleStopDMXMode StopDMXMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864777)

Комментарий исходника

```
Sets the stop mode for the asset being edited
```

<a id="sym-864794"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 64 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::IsUsingStopDMXMode(EDMXControlConsoleStopDMXMode TestStopMode) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864778)

Комментарий исходника

```
Returns true if the console uses the tested stop mode
```

<a id="sym-864795"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsPlayingDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 67 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::IsPlayingDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864779)

Комментарий исходника

```
Returns true if the console is playing DMX
```

<a id="sym-864796"></a>

## UDMXControlConsoleEditorPlayMenuModel::IsPausedDMX

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleEditorPlayMenuModel.h, строка 70 · prototype

```
bool UDMXControlConsoleEditorPlayMenuModel::IsPausedDMX() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864780)

Комментарий исходника

```
Returns true if the console is paused sending DMX
```

<a id="sym-864797"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::FDMXControlConsoleElementControllerModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 21 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::FDMXControlConsoleElementControllerModel(const TWeakObjectPtr<UDMXControlConsoleElementController> InWeakElementController,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 21–24

```
22 Инициализирует — : WeakElementController(InWeakElementController) , WeakEditorModel(InWeakEditorModel)
24 Пустое тело функции.
```

<a id="sym-864798"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 26 · function

```
UDMXControlConsoleElementController * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetElementController() const
```

Возвращает результат WeakElementController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает WeakElementController.Get()
```

<a id="sym-864799"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetFirstAvailableFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 31 · function

```
UDMXControlConsoleFaderBase * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetFirstAvailableFader() const
```

AST · строки 31–45

```
33 Если (!WeakElementController.IsValid() || WeakElementController->GetElements().IsEmpty())
35   Возвращает nullptr
38 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
39 Если (Faders.IsEmpty())
41   Возвращает nullptr
44 Возвращает Faders[0]
```

<a id="sym-864800"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 47 · function

```
UDMXControlConsoleFixturePatchMatrixCell * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement() const
```

AST · строки 47–68

```
49 Если (!WeakElementController.IsValid())
51   Возвращает nullptr
54 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>> Elements = WeakElementController->GetElements();
55 Если (Elements.IsEmpty())
57   Возвращает nullptr
60 Объявляет — const bool bHasOnlyMatrixCellElements = Algo::AllOf(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element && IsValid(Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject())); });
67 Возвращает bHasOnlyMatrixCellElements ? Cast<UDMXControlConsoleFixturePatchMatrixCell>(Elements[0].GetObject()) : nullptr
```

<a id="sym-864801"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement::__anon6bb197340102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 63 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement::__anon6bb197340102(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает Element && IsValid(Cast<UDMXControlConsoleFixturePatchMatrixCell>(Element.GetObject()))
```

<a id="sym-864802"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatchingAttributeElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 70 · function

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatchingAttributeElementControllers(bool bSameOwnerControllerOnly) const
```

AST · строки 70–133

```
72 Объявляет — TArray<UDMXControlConsoleElementController*> MatchingAttributeElementControllers;
74 Объявляет — const UDMXControlConsoleElementController* ThisController = GetElementController();
75 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = GetFirstAvailableFader();
77 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakEditorModel.IsValid() ? WeakEditorModel->GetControlConsoleLayouts() : nullptr;
78 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
79 Если (!ThisController || !FirstFader || !ActiveLayout)
81   Возвращает MatchingAttributeElementControllers
85 Объявляет — FName AttributeNameToSelect = *FirstFader->GetFaderName();
86 Если (const UDMXControlConsoleFixturePatchFunctionFader* FirstFunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(FirstFader))
88   Записывает в AttributeNameToSelect значение FirstFunctionFader->GetAttributeName().Name
91 Объявляет — const UDMXControlConsoleFaderGroupController& OwnerFaderGroupController = ThisController->GetOwnerFaderGroupControllerChecked();
92 Объявляет — const TArray<UDMXControlConsoleFaderGroupController*> FaderGroupControllers = ActiveLayout->GetAllFaderGroupControllers();
93 Перебор — for (UDMXControlConsoleFaderGroupController* FaderGroupController : FaderGroupControllers)
95   Если (!FaderGroupController)
97     Переходит к следующей итерации — continue;
100   Если (bSameOwnerControllerOnly && FaderGroupController != &OwnerFaderGroupController)
102     Переходит к следующей итерации — continue;
105   Объявляет — const TArray<UDMXControlConsoleElementController*> ElementControllers = FaderGroupController->GetAllElementControllers();
106   Перебор — for (UDMXControlConsoleElementController* ElementController : ElementControllers)
108     Если (!ElementController)
110       Переходит к следующей итерации — continue;
113     Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = ElementController->GetFaders();
114     Если (Faders.IsEmpty())
116       Переходит к следующей итерации — continue;
119     Объявляет — FName AttributeName = *Faders[0]->GetFaderName();
120     Если (const UDMXControlConsoleFixturePatchFunctionFader* FunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Faders[0]))
122       Записывает в AttributeName значение FunctionFader->GetAttributeName().Name
125     Если (AttributeName == AttributeNameToSelect)
127       Вызывает MatchingAttributeElementControllers.Add(ElementController)
132 Возвращает MatchingAttributeElementControllers
```

<a id="sym-864803"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 135 · function

```
FString UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeControllerName() const
```

AST · строки 135–154

```
137 Если (!WeakElementController.IsValid())
139   Возвращает FString()
142 Если (!HasSingleElement())
144   Возвращает WeakElementController->GetUserName()
147 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = GetFirstAvailableFader();
148 Если (!FirstFader)
150   Возвращает WeakElementController->GetUserName()
153 Возвращает FirstFader->GetFaderName()
```

<a id="sym-864804"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 156 · function

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeValue() const
```

AST · строки 156–175

```
158 Если (!WeakElementController.IsValid())
160   Возвращает 0.f
163 Если (!HasUniformDataType())
165   Возвращает WeakElementController->GetValue()
168 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = GetFirstAvailableFader();
169 Если (!FirstFader)
171   Возвращает WeakElementController->GetValue()
174 Возвращает static_cast<float>(FirstFader->GetValue())
```

<a id="sym-864805"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 177 · function

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMinValue() const
```

AST · строки 177–196

```
179 Если (!WeakElementController.IsValid())
181   Возвращает 0.f
184 Если (!HasUniformDataType())
186   Возвращает WeakElementController->GetMinValue()
189 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = GetFirstAvailableFader();
190 Если (!FirstFader)
192   Возвращает WeakElementController->GetMinValue()
195 Возвращает static_cast<float>(FirstFader->GetMinValue())
```

<a id="sym-864806"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 198 · function

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMaxValue() const
```

AST · строки 198–217

```
200 Если (!WeakElementController.IsValid())
202   Возвращает 0.f
205 Если (!HasUniformDataType())
207   Возвращает WeakElementController->GetMaxValue()
210 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = GetFirstAvailableFader();
211 Если (!FirstFader)
213   Возвращает WeakElementController->GetMaxValue()
216 Возвращает static_cast<float>(FirstFader->GetMaxValue())
```

<a id="sym-864807"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 219 · function

```
EDMXGDTFPhysicalUnit UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalUnit() const
```

AST · строки 219–233

```
221 Если (!HasUniformPhysicalUnit())
223   Возвращает EDMXGDTFPhysicalUnit::None
226 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FirstFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(GetFirstAvailableFader());
227 Если (!FirstFader)
229   Возвращает EDMXGDTFPhysicalUnit::None
232 Возвращает FirstFader->GetPhysicalUnit()
```

<a id="sym-864808"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 235 · function

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalValue() const
```

AST · строки 235–249

```
237 Если (!HasUniformPhysicalUnit())
239   Возвращает GetRelativeValue()
242 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FirstFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(GetFirstAvailableFader());
243 Если (!FirstFader)
245   Возвращает GetRelativeValue()
248 Возвращает FirstFader->GetPhysicalValue()
```

<a id="sym-864809"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalFrom

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 251 · function

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalFrom() const
```

AST · строки 251–265

```
253 Если (!HasUniformPhysicalUnit())
255   Возвращает GetRelativeValue()
258 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FirstFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(GetFirstAvailableFader());
259 Если (!FirstFader)
261   Возвращает GetRelativeValue()
264 Возвращает FirstFader->GetPhysicalFrom()
```

<a id="sym-864810"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalTo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 267 · function

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalTo() const
```

AST · строки 267–281

```
269 Если (!HasUniformPhysicalUnit())
271   Возвращает GetRelativeValue()
274 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FirstFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(GetFirstAvailableFader());
275 Если (!FirstFader)
277   Возвращает GetRelativeValue()
280 Возвращает FirstFader->GetPhysicalTo()
```

<a id="sym-864811"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasSingleElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 283 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasSingleElement() const
```

AST · строки 283–286

```
285 Возвращает WeakElementController.IsValid() && WeakElementController->GetElements().Num() == 1
```

<a id="sym-864812"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 288 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType() const
```

AST · строки 288–309

```
290 Если (!WeakElementController.IsValid() || WeakElementController->GetElements().IsEmpty())
292   Возвращает false
295 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
296 Если (Faders.IsEmpty())
298   Возвращает false
301 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = Faders[0];
302 Объявляет — const bool bHasUniformDataType = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { return Fader && Fader->GetDataType() == FirstFader->GetDataType(); });
308 Возвращает bHasUniformDataType
```

<a id="sym-864813"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType::__anon6bb197340202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 304 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType::__anon6bb197340202(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [FirstFader]
305 Возвращает Fader && Fader->GetDataType() == FirstFader->GetDataType()
```

<a id="sym-864814"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 311 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit() const
```

AST · строки 311–338

```
313 Если (!WeakElementController.IsValid() || WeakElementController->GetElements().IsEmpty())
315   Возвращает false
318 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
319 Если (Faders.IsEmpty())
321   Возвращает false
324 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FirstFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Faders[0]);
325 Если (!FirstFader)
327   Возвращает false
330 Объявляет — const bool bHasUniformPhysicalUnit = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { const UDMXControlConsoleFixturePatchFunctionFader* FunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Fader); return FunctionFader && FunctionFader->GetPhysicalUnit() == FirstFader->GetPhysicalUnit(); });
337 Возвращает bHasUniformPhysicalUnit
```

<a id="sym-864815"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit::__anon6bb197340302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 332 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit::__anon6bb197340302(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — [FirstFader]
333 Объявляет — const UDMXControlConsoleFixturePatchFunctionFader* FunctionFader = Cast<UDMXControlConsoleFixturePatchFunctionFader>(Fader);
334 Возвращает FunctionFader && FunctionFader->GetPhysicalUnit() == FirstFader->GetPhysicalUnit()
```

<a id="sym-864816"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 340 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue() const
```

AST · строки 340–367

```
342 Если (!WeakElementController.IsValid())
344   Возвращает false
347 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
348 Если (Faders.IsEmpty())
350   Возвращает false
353 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = Faders[0];
354 Если (!FirstFader)
356   Возвращает false
360 Объявляет — const bool bHasUniformValue = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { return Fader && Fader->GetValue() == FirstFader->GetValue(); });
366 Возвращает bHasUniformValue
```

<a id="sym-864817"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue::__anon6bb197340402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 362 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue::__anon6bb197340402(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [FirstFader]
363 Возвращает Fader && Fader->GetValue() == FirstFader->GetValue()
```

<a id="sym-864818"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 369 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue() const
```

AST · строки 369–396

```
371 Если (!WeakElementController.IsValid())
373   Возвращает false
376 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
377 Если (Faders.IsEmpty())
379   Возвращает false
382 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = Faders[0];
383 Если (!FirstFader)
385   Возвращает false
389 Объявляет — const bool bHasUniformMinValue = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { return Fader && Fader->GetMinValue() == FirstFader->GetMinValue(); });
395 Возвращает bHasUniformMinValue
```

<a id="sym-864819"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue::__anon6bb197340502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 391 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue::__anon6bb197340502(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — [FirstFader]
392 Возвращает Fader && Fader->GetMinValue() == FirstFader->GetMinValue()
```

<a id="sym-864820"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 398 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue() const
```

AST · строки 398–425

```
400 Если (!WeakElementController.IsValid())
402   Возвращает false
405 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakElementController->GetFaders();
406 Если (Faders.IsEmpty())
408   Возвращает false
411 Объявляет — const UDMXControlConsoleFaderBase* FirstFader = Faders[0];
412 Если (!FirstFader)
414   Возвращает false
418 Объявляет — const bool bHasUniformMaxValue = Algo::AllOf(Faders, [FirstFader](const UDMXControlConsoleFaderBase* Fader) { return Fader && Fader->GetMaxValue() == FirstFader->GetMaxValue(); });
424 Возвращает bHasUniformMaxValue
```

<a id="sym-864821"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue::__anon6bb197340602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 420 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue::__anon6bb197340602(const UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [FirstFader]
421 Возвращает Fader && Fader->GetMaxValue() == FirstFader->GetMaxValue()
```

<a id="sym-864822"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 427 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders() const
```

AST · строки 427–439

```
429 Если (!WeakElementController.IsValid())
431   Возвращает false
434 Объявляет — const TArray<TScriptInterface<IDMXControlConsoleFaderGroupElement>>& Elements = WeakElementController->GetElements();
435 Возвращает Algo::AllOf(Elements, [](const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element) { return Element && IsValid(Cast<UDMXControlConsoleRawFader>(Element.GetObject())); })
```

<a id="sym-864823"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders::__anon6bb197340702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 436 · function

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders::__anon6bb197340702(const TScriptInterface<IDMXControlConsoleFaderGroupElement>& Element)
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — []
437 Возвращает Element && IsValid(Cast<UDMXControlConsoleRawFader>(Element.GetObject()))
```

<a id="sym-864824"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.cpp, строка 441 · function

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::IsLocked() const
```

AST · строки 441–444

```
443 Возвращает WeakElementController.IsValid() && WeakElementController->IsLocked()
```

<a id="sym-864825"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::FDMXControlConsoleElementControllerModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 24 · prototype

```
UE::DMX::Private::FDMXControlConsoleElementControllerModel::FDMXControlConsoleElementControllerModel(const TWeakObjectPtr<UDMXControlConsoleElementController> InWeakElementController,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864797)

Комментарий исходника

```
Constructor
```

<a id="sym-864826"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 27 · prototype

```
UDMXControlConsoleElementController * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetElementController() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864798)

Комментарий исходника

```
Gets the Element Controller this model is based on
```

<a id="sym-864827"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetFirstAvailableFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 30 · prototype

```
UDMXControlConsoleFaderBase * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetFirstAvailableFader() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864799)

Комментарий исходника

```
Gets the first available Fader in the Element Controller, if valid
```

<a id="sym-864828"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 33 · prototype

```
UDMXControlConsoleFixturePatchMatrixCell * UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatrixCellElement() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864800)

Комментарий исходника

```
Gets the first Matrix Cell Element in the Controller, if valid
```

<a id="sym-864829"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatchingAttributeElementControllers

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 36 · prototype

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetMatchingAttributeElementControllers(bool bSameOwnerControllerOnly=false) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864802)

Комментарий исходника

```
Gets all Element Controllers in the active layout matching this Element Controller's attribute (or name, if attribute is not valid)
```

<a id="sym-864830"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 39 · prototype

```
FString UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeControllerName() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864803)

Комментарий исходника

```
Gets the name of the Element Controller, relative to the contained Elements
```

<a id="sym-864831"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 42 · prototype

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864804)

Комментарий исходника

```
Gets the value of the Element Controller, relative to the contained Elements
```

<a id="sym-864832"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 45 · prototype

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMinValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864805)

Комментарий исходника

```
Gets the min value of the Element Controller, relative to the contained Elements
```

<a id="sym-864833"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 48 · prototype

```
float UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetRelativeMaxValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864806)

Комментарий исходника

```
Gets the max value of the Element Controller, relative to the contained Elements
```

<a id="sym-864834"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalUnit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 51 · prototype

```
EDMXGDTFPhysicalUnit UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalUnit() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864807)

Комментарий исходника

```
Gets the physical unit of the Element Controller, relative to the contained Elements
```

<a id="sym-864835"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 54 · prototype

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864808)

Комментарий исходника

```
Gets the physical value of the Element Controller, relative to the contained Elements
```

<a id="sym-864836"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalFrom

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 57 · prototype

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalFrom() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864809)

Комментарий исходника

```
Gets the physical from value of the Element Controller, relative to the contained Elements
```

<a id="sym-864837"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalTo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 60 · prototype

```
double UE::DMX::Private::FDMXControlConsoleElementControllerModel::GetPhysicalTo() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864810)

Комментарий исходника

```
Gets the physical to value of the Element Controller, relative to the contained Elements
```

<a id="sym-864838"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasSingleElement

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 63 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasSingleElement() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864811)

Комментарий исходника

```
True if the Controller has just one Element
```

<a id="sym-864839"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 66 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformDataType() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864812)

Комментарий исходника

```
True if the Controller has Elements with the same data type
```

<a id="sym-864840"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 69 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformPhysicalUnit() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864814)

Комментарий исходника

```
True if the Controller has Elements with the same physical unit
```

<a id="sym-864841"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 72 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864816)

Комментарий исходника

```
True if the Controller has Elements with the same value
```

<a id="sym-864842"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 75 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMinValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864818)

Комментарий исходника

```
True if the Controller has Elements with the same min value
```

<a id="sym-864843"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 78 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasUniformMaxValue() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864820)

Комментарий исходника

```
True if the Controller has Elements with the same max value
```

<a id="sym-864844"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 81 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::HasOnlyRawFaders() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864822)

Комментарий исходника

```
True if all Elements in the controller are raw faders
```

<a id="sym-864845"></a>

## UE::DMX::Private::FDMXControlConsoleElementControllerModel::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleElementControllerModel.h, строка 84 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleElementControllerModel::IsLocked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864824)

Комментарий исходника

```
True if all the Elements in the Controller are locked
```

<a id="sym-864846"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::FDMXControlConsoleFaderGroupControllerModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 15 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::FDMXControlConsoleFaderGroupControllerModel(const TWeakObjectPtr<UDMXControlConsoleFaderGroupController> InWeakFaderGroupController,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 15–18

```
16 Инициализирует — : WeakFaderGroupController(InWeakFaderGroupController) , WeakEditorModel(InWeakEditorModel)
18 Пустое тело функции.
```

<a id="sym-864847"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 20 · function

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFaderGroupController() const
```

Возвращает результат WeakFaderGroupController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает WeakFaderGroupController.Get()
```

<a id="sym-864848"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFirstAvailableFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 25 · function

```
UDMXControlConsoleFaderGroup * UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFirstAvailableFaderGroup() const
```

AST · строки 25–39

```
27 Если (!WeakFaderGroupController.IsValid() || WeakFaderGroupController->GetFaderGroups().IsEmpty())
29   Возвращает nullptr
32 Объявляет — const TArray<TWeakObjectPtr<UDMXControlConsoleFaderGroup>>& FaderGroups = WeakFaderGroupController->GetFaderGroups();
33 Если (FaderGroups.IsEmpty())
35   Возвращает nullptr
38 Возвращает FaderGroups[0].Get()
```

<a id="sym-864849"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 41 · function

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly() const
```

AST · строки 41–59

```
43 Объявляет — TArray<UDMXControlConsoleElementController*> MatchingFilterElementControllers;
44 Если (WeakFaderGroupController.IsValid())
46   Объявляет — const TArray<UDMXControlConsoleElementController*>& ElementControllers = WeakFaderGroupController->GetElementControllers();
47   Вызывает Algo::TransformIf(ElementControllers, MatchingFilterElementControllers, [](const UDMXControlConsoleElementController* ElementController) { return ElementController && ElementController->IsMatchingFilter(); }, [](UDMXControlConsoleElementController* ElementController) { return ElementController; })
58 Возвращает MatchingFilterElementControllers
```

<a id="sym-864850"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly::__anonf2912af90102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 49 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly::__anonf2912af90102(const UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает ElementController && ElementController->IsMatchingFilter()
```

<a id="sym-864851"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly::__anonf2912af90202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 53 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly::__anonf2912af90202(UDMXControlConsoleElementController* ElementController)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает ElementController
```

<a id="sym-864852"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetRelativeControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 61 · function

```
FString UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetRelativeControllerName() const
```

AST · строки 61–80

```
63 Если (!WeakFaderGroupController.IsValid())
65   Возвращает FString()
68 Если (!HasSingleFaderGroup())
70   Возвращает WeakFaderGroupController->GetUserName()
73 Объявляет — const UDMXControlConsoleFaderGroup* FirstFaderGroup = GetFirstAvailableFaderGroup();
74 Если (!FirstFaderGroup)
76   Возвращает WeakFaderGroupController->GetUserName()
79 Возвращает FirstFaderGroup->GetFaderGroupName()
```

<a id="sym-864853"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::HasSingleFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 82 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::HasSingleFaderGroup() const
```

AST · строки 82–85

```
84 Возвращает WeakFaderGroupController.IsValid() && WeakFaderGroupController->GetFaderGroups().Num() == 1
```

<a id="sym-864854"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 87 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupController() const
```

AST · строки 87–108

```
89 Если (!WeakFaderGroupController.IsValid() || !WeakEditorModel.IsValid())
91   Возвращает false
94 Объявляет — const UDMXControlConsoleData* ControlConsoleData = WeakEditorModel->GetControlConsoleData();
95 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakEditorModel->GetControlConsoleLayouts();
96 Если (!ControlConsoleData || !ControlConsoleLayouts)
98   Возвращает false
102 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
103 Возвращает IsValid(ActiveLayout) && ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked() && ActiveLayout->GetLayoutMode() != EDMXControlConsoleLayoutMode::Vertical && ControlConsoleData->FilterString.IsEmpty()
```

<a id="sym-864855"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupControllerOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 110 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupControllerOnNewRow() const
```

AST · строки 110–145

```
112 Если (!WeakFaderGroupController.IsValid() || !WeakEditorModel.IsValid())
114   Возвращает false
117 Объявляет — const UDMXControlConsoleData* ControlConsoleData = WeakEditorModel->GetControlConsoleData();
118 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = WeakEditorModel->GetControlConsoleLayouts();
119 Если (!ControlConsoleData || !ControlConsoleLayouts)
121   Возвращает false
125 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts->GetActiveLayout();
126 Если (!ActiveLayout)
128   Возвращает false
131 Объявляет — bool bCanAdd = ActiveLayout != &ControlConsoleLayouts->GetDefaultLayoutChecked() && ActiveLayout->GetLayoutMode() != EDMXControlConsoleLayoutMode::Horizontal && ControlConsoleData->FilterString.IsEmpty();
137 Если (ActiveLayout->GetLayoutMode() == EDMXControlConsoleLayoutMode::Grid)
139   Обновляет bCanAdd операцией &= с WeakFaderGroupController->IsActive() && ActiveLayout->GetFaderGroupControllerColumnIndex(WeakFaderGroupController.Get()) == 0
144 Возвращает bCanAdd
```

<a id="sym-864856"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 147 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddElementController() const
```

AST · строки 147–162

```
150 Объявляет — bool bCanAdd = WeakFaderGroupController.IsValid() && !WeakFaderGroupController->HasFixturePatch() && HasSingleFaderGroup();
155 Объявляет — const UDMXControlConsoleData* ControlConsoleData = WeakEditorModel.IsValid() ? WeakEditorModel->GetControlConsoleData() : nullptr;
156 Если (ControlConsoleData)
158   Обновляет bCanAdd операцией &= с ControlConsoleData->FilterString.IsEmpty()
161 Возвращает bCanAdd
```

<a id="sym-864857"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.cpp, строка 164 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::IsLocked() const
```

AST · строки 164–167

```
166 Возвращает WeakFaderGroupController.IsValid() && WeakFaderGroupController->IsLocked()
```

<a id="sym-864858"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::FDMXControlConsoleFaderGroupControllerModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 23 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::FDMXControlConsoleFaderGroupControllerModel(const TWeakObjectPtr<UDMXControlConsoleFaderGroupController> InWeakFaderGroupController,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864846)

Комментарий исходника

```
Constructor
```

<a id="sym-864859"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 26 · prototype

```
UDMXControlConsoleFaderGroupController * UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFaderGroupController() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864847)

Комментарий исходника

```
Gets the Fader Group Controller this model is based on
```

<a id="sym-864860"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFirstAvailableFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 29 · prototype

```
UDMXControlConsoleFaderGroup * UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetFirstAvailableFaderGroup() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864848)

Комментарий исходника

```
Gets the first available Fader Group in the Fader Group Controller, if valid
```

<a id="sym-864861"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 32 · prototype

```
TArray<UDMXControlConsoleElementController * > UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetMatchingFilterElementControllersOnly() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864849)

Комментарий исходника

```
Gets an array with only Element Controllers that match the current filter
```

<a id="sym-864862"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetRelativeControllerName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 35 · prototype

```
FString UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::GetRelativeControllerName() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864852)

Комментарий исходника

```
Gets the name of the Fader Group Controller, relative to the contained Fader Groups
```

<a id="sym-864863"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::HasSingleFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 38 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::HasSingleFaderGroup() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864853)

Комментарий исходника

```
True if the Controller has just one Fader Group
```

<a id="sym-864864"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 41 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupController() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864854)

Комментарий исходника

```
True if a new Fader Group Controller can be added next to this
```

<a id="sym-864865"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupControllerOnNewRow

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 44 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddFaderGroupControllerOnNewRow() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864855)

Комментарий исходника

```
True if a new Fader Group Controller can be added on next row
```

<a id="sym-864866"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddElementController

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 47 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::CanAddElementController() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864856)

Комментарий исходника

```
True if a new Element Controller can be added
```

<a id="sym-864867"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::IsLocked

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFaderGroupControllerModel.h, строка 50 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupControllerModel::IsLocked() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864857)

Комментарий исходника

```
True if all the Fader Groups in the Controller are locked
```

<a id="sym-864868"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::FDMXControlConsoleFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.cpp, строка 11 · function

```
UE::DMX::Private::FDMXControlConsoleFilterModel::FDMXControlConsoleFilterModel(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel,const FString & InFilterLabel,const FString & InFilterString,const FLinearColor InFilterColor,bool bInIsUserFilter)
```

AST · строки 11–18

```
12 Инициализирует — : FilterLabel(InFilterLabel) , FilterString(InFilterString) , FilterColor(InFilterColor) , bIsUserFilter(bInIsUserFilter) , WeakEditorModel(InWeakEditorModel)
17 Пустое тело функции.
```

<a id="sym-864869"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::SetIsEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.cpp, строка 20 · function

```
void UE::DMX::Private::FDMXControlConsoleFilterModel::SetIsEnabled(bool bEnable)
```

AST · строки 20–25

```
22 Записывает в bIsEnabled значение bEnable
24 Вызывает OnEnableStateChanged.ExecuteIfBound(SharedThis(this))
```

<a id="sym-864870"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::RemoveFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.cpp, строка 27 · function

```
void UE::DMX::Private::FDMXControlConsoleFilterModel::RemoveFilter() const
```

AST · строки 27–34

```
29 Объявляет — UDMXControlConsoleEditorData* ControlConsoleEditorData = WeakEditorModel.IsValid() ? WeakEditorModel->GetControlConsoleEditorData() : nullptr;
30 Если (ControlConsoleEditorData)
32   Вызывает ControlConsoleEditorData->RemoveUserFilter(FilterLabel)
```

<a id="sym-864871"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::FDMXControlConsoleFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 21 · prototype

```
UE::DMX::Private::FDMXControlConsoleFilterModel::FDMXControlConsoleFilterModel(const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel,const FString & InFilterLabel,const FString & InFilterString,const FLinearColor InFilterColor,bool bInIsUserFilter=false)
```

[Разбор связанной реализации](symbols-0865.md#sym-864868)

Комментарий исходника

```
Constructor
```

<a id="sym-864872"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterLabel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 24 · function

```
FString UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterLabel() const
```

AST · строки 24–24

```
24 Возвращает FilterLabel
```

<a id="sym-864873"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterString

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 27 · function

```
FString UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterString() const
```

AST · строки 27–27

```
27 Возвращает FilterString
```

<a id="sym-864874"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterColor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 30 · function

```
FLinearColor UE::DMX::Private::FDMXControlConsoleFilterModel::GetFilterColor() const
```

AST · строки 30–30

```
30 Возвращает FilterColor
```

<a id="sym-864875"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::IsUserFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 33 · function

```
bool UE::DMX::Private::FDMXControlConsoleFilterModel::IsUserFilter() const
```

AST · строки 33–33

```
33 Возвращает bIsUserFilter
```

<a id="sym-864876"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::IsEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 36 · function

```
bool UE::DMX::Private::FDMXControlConsoleFilterModel::IsEnabled() const
```

AST · строки 36–36

```
36 Возвращает bIsEnabled
```

<a id="sym-864877"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::SetIsEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 39 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFilterModel::SetIsEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0865.md#sym-864869)

Комментарий исходника

```
Sets the enable state of the filter
```

<a id="sym-864878"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::RemoveFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 42 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFilterModel::RemoveFilter() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864870)

Комментарий исходника

```
Removes the filter described by this model from the control console editor data
```

<a id="sym-864879"></a>

## UE::DMX::Private::FDMXControlConsoleFilterModel::GetOnEnableStateChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFilterModel.h, строка 45 · function

```
FDMXControlConsoleFilterModelDelegate & UE::DMX::Private::FDMXControlConsoleFilterModel::GetOnEnableStateChanged()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnEnableStateChanged
```

<a id="sym-864880"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::FDMXControlConsoleFixturePatchListRowModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.cpp, строка 18 · function

```
UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::FDMXControlConsoleFixturePatchListRowModel(const TWeakObjectPtr<UDMXEntityFixturePatch> InWeakFixturePatch,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

AST · строки 18–21

```
19 Инициализирует — : WeakFixturePatch(InWeakFixturePatch) , WeakEditorModel(InWeakEditorModel)
21 Пустое тело функции.
```

<a id="sym-864881"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::IsRowEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.cpp, строка 23 · function

```
bool UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::IsRowEnabled() const
```

AST · строки 23–52

```
25 Объявляет — const UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
26 Если (!FixturePatch)
28   Возвращает true
31 Объявляет — const UDMXControlConsoleEditorModel* EditorModel = WeakEditorModel.Get();
32 Если (!EditorModel)
34   Возвращает true
37 Объявляет — const UDMXControlConsoleEditorLayouts* ControlConsoleLayouts = EditorModel->GetControlConsoleLayouts();
38 Объявляет — const UDMXControlConsoleEditorGlobalLayoutBase* ActiveLayout = ControlConsoleLayouts ? ControlConsoleLayouts->GetActiveLayout() : nullptr;
39 Если (!ActiveLayout)
41   Возвращает true
45 Если (ActiveLayout == &ControlConsoleLayouts->GetDefaultLayoutChecked())
47   Возвращает true
50 Объявляет — const UDMXControlConsoleFaderGroupController* FaderGroupController = ActiveLayout->FindFaderGroupControllerByFixturePatch(FixturePatch);
51 Возвращает !IsValid(FaderGroupController)
```

<a id="sym-864882"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::GetFaderGroupEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.cpp, строка 54 · function

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::GetFaderGroupEnabledState() const
```

AST · строки 54–77

```
56 Объявляет — const UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
57 Если (!FixturePatch)
60   Возвращает ECheckBoxState::Undetermined
63 Объявляет — const UDMXControlConsoleEditorModel* EditorModel = WeakEditorModel.Get();
64 Если (!EditorModel)
66   Возвращает ECheckBoxState::Undetermined
69 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
70 Если (ControlConsoleData)
72   Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = ControlConsoleData->FindFaderGroupByFixturePatch(FixturePatch);
73   Возвращает FaderGroup && FaderGroup->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
76 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-864883"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::SetFaderGroupEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.cpp, строка 79 · function

```
void UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::SetFaderGroupEnabled(bool bEnable)
```

AST · строки 79–109

```
81 Объявляет — const UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
82 Если (!FixturePatch)
84   Завершает вызов без значения
87 Объявляет — const UDMXControlConsoleEditorModel* EditorModel = WeakEditorModel.Get();
88 Если (!EditorModel)
90   Завершает вызов без значения
93 Объявляет — const UDMXControlConsoleData* ControlConsoleData = EditorModel->GetControlConsoleData();
94 Если (!ControlConsoleData)
96   Завершает вызов без значения
99 Если (UDMXControlConsoleFaderGroup* FaderGroup = ControlConsoleData->FindFaderGroupByFixturePatch(FixturePatch))
101   Объявляет — const FText TransactionText = bEnable ? LOCTEXT("EnableFaderGroupTransaction", "Enable Fader Group") : LOCTEXT("DisableFaderGroupTransaction", "Disable Fader Group");
104   Объявляет — const FScopedTransaction SetFaderGroupEnabledTransaction(TransactionText);
106   Вызывает FaderGroup->Modify()
107   Вызывает FaderGroup->SetEnabled(bEnable)
```

<a id="sym-864884"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::FDMXControlConsoleFixturePatchListRowModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.h, строка 20 · prototype

```
UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::FDMXControlConsoleFixturePatchListRowModel(const TWeakObjectPtr<UDMXEntityFixturePatch> InWeakFixturePatch,const TWeakObjectPtr<UDMXControlConsoleEditorModel> InWeakEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864880)

<a id="sym-864885"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::IsRowEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.h, строка 23 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::IsRowEnabled() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864881)

Комментарий исходника

```
Returns true if the row widget is enabled
```

<a id="sym-864886"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::GetFaderGroupEnabledState

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.h, строка 26 · prototype

```
ECheckBoxState UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::GetFaderGroupEnabledState() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864882)

Комментарий исходника

```
Returns the fader group enable state. Checked means it is enabled.
```

<a id="sym-864887"></a>

## UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::SetFaderGroupEnabled

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/DMXControlConsoleFixturePatchListRowModel.h, строка 29 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFixturePatchListRowModel::SetFaderGroupEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0865.md#sym-864883)

Комментарий исходника

```
Sets if the fader group is enabled.
```

<a id="sym-864888"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 16 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel(UDMXControlConsoleFaderBase * InFader)
```

AST · строки 16–18

```
17 Инициализирует — : WeakFader(InFader)
18 Пустое тело функции.
```

<a id="sym-864889"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 20 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName(const TArray<FString> & Names) const
```

AST · строки 20–32

```
22 Если (UDMXControlConsoleFaderBase* Fader = WeakFader.Get())
24   Объявляет — const FString* NamePtr = Algo::FindByPredicate(Names, [Fader](const FString& Name) { return Fader->GetFaderName().Contains(Name); });
28   Возвращает NamePtr != nullptr
31 Возвращает false
```

<a id="sym-864890"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName::__anon0473a2030102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 25 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName::__anon0473a2030102(const FString& Name)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [Fader]
26 Возвращает Fader->GetFaderName().Contains(Name)
```

<a id="sym-864891"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 34 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter(const FGlobalFilter & GlobalFilter,ENameFilterMode NameFilterMode)
```

AST · строки 34–116

```
36 Если (GlobalFilter.String.IsEmpty())
38   Возвращает true
41 Объявляет — UDMXControlConsoleFaderBase* Fader = WeakFader.Get();
42 Если (!Fader)
44   Возвращает false
47 Объявляет — const UDMXEntityFixturePatch* FixturePatch = Fader->GetOwnerFaderGroupChecked().GetFixturePatch();
48 Объявляет — auto MatchesUniverseAndAddressLambda = [GlobalFilter, Fader, FixturePatch, this]() { // True if the fader's universe id matches one of the filtered universes
			const bool bMatchesUniverse = Algo::FindByPredicate(GlobalFilter.Universes, [Fader](int32 Universe)
				{
					return Universe == Fader->GetUniverseID();
				}) != nullptr;

			// Test fader's starting channel only if set if (GlobalFilter.AbsoluteAddress.IsSet()) { const bool bMatchesAddress = FixturePatch && GlobalFilter.AbsoluteAddress == FixturePatch->GetStartingChannel(); return bMatchesUniverse && bMatchesAddress; } return bMatchesUniverse; };
66 Объявляет — auto MatchesFixtureIDLambda = [FixturePatch, GlobalFilter, Fader, this]() { return Algo::FindByPredicate(GlobalFilter.FixtureIDs, [Fader, FixturePatch](int32 FixtureID) { int32 FixturePatchFixtureID = FixturePatch ? FixturePatch->GetFixtureID() : -1; return FixturePatchFixtureID == FixtureID; }) != nullptr; };
77 Объявляет — const FString& FaderGroupName = Fader->GetOwnerFaderGroupChecked().GetFaderGroupName();
78 Объявляет — auto MatchesFaderGroupNameLambda = [FaderGroupName, GlobalFilter]() { return Algo::FindByPredicate(GlobalFilter.Names, [FaderGroupName](const FString& Name) { return FaderGroupName.Contains(Name); }) != nullptr; };
87 Объявляет — auto MatchesFaderNameLambda = [GlobalFilter, NameFilterMode, Fader, this]() { if (NameFilterMode == ENameFilterMode::MatchFaderNames || NameFilterMode == ENameFilterMode::MatchFaderAndFaderGroupNames) { return MatchesAnyName(GlobalFilter.Names); } else { return true; } };
100 Объявляет — const bool bFaderGroupMatchesFilter = MatchesUniverseAndAddressLambda() || MatchesFixtureIDLambda() || MatchesFaderGroupNameLambda();
105 Выбор ветви — switch (NameFilterMode)
107   Ветка ENameFilterMode::MatchFaderGroupNames
108     Возвращает bFaderGroupMatchesFilter
109   Ветка ENameFilterMode::MatchFaderNames
110     Возвращает MatchesFaderNameLambda()
111   Ветка ENameFilterMode::MatchFaderAndFaderGroupNames
112     Возвращает MatchesFaderNameLambda() && bFaderGroupMatchesFilter
113   Ветка default
114     Возвращает true
```

<a id="sym-864892"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 49 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030202()
```

Лямбда AST · строки 49–64

```
48 Захват лямбды — [GlobalFilter, Fader, FixturePatch, this]
51 Объявляет — const bool bMatchesUniverse = Algo::FindByPredicate(GlobalFilter.Universes, [Fader](int32 Universe) { return Universe == Fader->GetUniverseID(); }) != nullptr;
57 Если (GlobalFilter.AbsoluteAddress.IsSet())
59   Объявляет — const bool bMatchesAddress = FixturePatch && GlobalFilter.AbsoluteAddress == FixturePatch->GetStartingChannel();
60   Возвращает bMatchesUniverse && bMatchesAddress
63 Возвращает bMatchesUniverse
```

<a id="sym-864893"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030202::__anon0473a2030302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 52 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030202::__anon0473a2030302(int32 Universe)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [Fader]
53 Возвращает Universe == Fader->GetUniverseID()
```

<a id="sym-864894"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 67 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030402()
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — [FixturePatch, GlobalFilter, Fader, this]
68 Возвращает Algo::FindByPredicate(GlobalFilter.FixtureIDs, [Fader, FixturePatch](int32 FixtureID) { int32 FixturePatchFixtureID = FixturePatch ? FixturePatch->GetFixtureID() : -1; return FixturePatchFixtureID == FixtureID; }) != nullptr
```

<a id="sym-864895"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030402::__anon0473a2030502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 70 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030402::__anon0473a2030502(int32 FixtureID)
```

Лямбда AST · строки 70–74

```
69 Захват лямбды — [Fader, FixturePatch]
71 Объявляет — int32 FixturePatchFixtureID = FixturePatch ? FixturePatch->GetFixtureID() : -1;
72 Возвращает FixturePatchFixtureID == FixtureID
```

<a id="sym-864896"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 79 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030602()
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — [FaderGroupName, GlobalFilter]
80 Возвращает Algo::FindByPredicate(GlobalFilter.Names, [FaderGroupName](const FString& Name) { return FaderGroupName.Contains(Name); }) != nullptr
```

<a id="sym-864897"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030602::__anon0473a2030702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 82 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030602::__anon0473a2030702(const FString& Name)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [FaderGroupName]
83 Возвращает FaderGroupName.Contains(Name)
```

<a id="sym-864898"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 88 · function

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter::__anon0473a2030802()
```

Лямбда AST · строки 88–97

```
87 Захват лямбды — [GlobalFilter, NameFilterMode, Fader, this]
89 Если (NameFilterMode == ENameFilterMode::MatchFaderNames || NameFilterMode == ENameFilterMode::MatchFaderAndFaderGroupNames)
91   Возвращает MatchesAnyName(GlobalFilter.Names)
93 Иначе
95   Возвращает true
```

<a id="sym-864899"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesFaderGroupFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 118 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesFaderGroupFilter(const FFaderGroupFilter & FaderGroupFilter)
```

AST · строки 118–123

```
120 Возвращает FaderGroupFilter.Names.IsEmpty() || MatchesAnyName(FaderGroupFilter.Names)
```

<a id="sym-864900"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::GetFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.cpp, строка 125 · function

```
UDMXControlConsoleFaderBase * UE::DMX::Private::FDMXControlConsoleFaderFilterModel::GetFader() const
```

Возвращает результат WeakFader.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает WeakFader.Get()
```

<a id="sym-864901"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 24 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-864902"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 25 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderFilterModel::FDMXControlConsoleFaderFilterModel(UDMXControlConsoleFaderBase * InFader)
```

[Разбор связанной реализации](symbols-0865.md#sym-864888)

<a id="sym-864903"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 28 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesAnyName(const TArray<FString> & Names) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864889)

Комментарий исходника

```
returns true if the fader name contains one of the names in the Names array
```

<a id="sym-864904"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 31 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesGlobalFilter(const FGlobalFilter & GlobalFilter,ENameFilterMode NameFilterMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864891)

Комментарий исходника

```
Returns true if the fader matches the global filter
```

<a id="sym-864905"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesFaderGroupFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 34 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderFilterModel::MatchesFaderGroupFilter(const FFaderGroupFilter & FaderGroupFilter)
```

[Разбор связанной реализации](symbols-0865.md#sym-864899)

Комментарий исходника

```
Returns true if the fader matches the fader group filter
```

<a id="sym-864906"></a>

## UE::DMX::Private::FDMXControlConsoleFaderFilterModel::GetFader

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderFilterModel.h, строка 37 · prototype

```
UDMXControlConsoleFaderBase * UE::DMX::Private::FDMXControlConsoleFaderFilterModel::GetFader() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864900)

Комментарий исходника

```
Gets the fader this model uses
```

<a id="sym-864907"></a>

## UE::DMX::Private::FFaderGroupFilter::Parse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 17 · function

```
void UE::DMX::Private::FFaderGroupFilter::Parse(const FString & InString)
```

AST · строки 17–23

```
19 Вызывает Reset()
21 Записывает в String значение InString.TrimStartAndEnd()
22 Записывает в Names значение ParseStringIntoArray(InString)
```

<a id="sym-864908"></a>

## UE::DMX::Private::FFaderGroupFilter::Reset

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 25 · function

```
void UE::DMX::Private::FFaderGroupFilter::Reset()
```

AST · строки 25–29

```
27 Вызывает String.Reset()
28 Вызывает Names.Reset()
```

<a id="sym-864909"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 31 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel(UDMXControlConsoleFaderGroup * InFaderGroup)
```

AST · строки 31–39

```
32 Инициализирует — : WeakFaderGroup(InFaderGroup)
34 Если (WeakFaderGroup.IsValid())
36   Вызывает SetFilter(WeakFaderGroup->FilterString)
37   Вызывает UpdateFaderModels()
```

<a id="sym-864910"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::GetFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 41 · function

```
UDMXControlConsoleFaderGroup * UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::GetFaderGroup() const
```

Возвращает результат WeakFaderGroup.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает WeakFaderGroup.Get()
```

<a id="sym-864911"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::SetFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 46 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::SetFilter(const FString & InString)
```

AST · строки 46–56

```
48 Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
49 Если (FaderGroup && FaderGroupFilter.String != InString)
51   Вызывает FaderGroupFilter.Parse(InString)
53   Вызывает FaderGroup->Modify()
54   Записывает в FaderGroup->FilterString значение FaderGroupFilter.String
```

<a id="sym-864912"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 58 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress(const FGlobalFilter & GlobalFilter) const
```

AST · строки 58–84

```
60 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
61 Если (!FaderGroup || GlobalFilter.Universes.IsEmpty())
63   Возвращает false
66 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
67 Если (!FixturePatch)
69   Возвращает false
72 Объявляет — const int32* MatchingUniversePtr = Algo::FindByPredicate(GlobalFilter.Universes, [FixturePatch](const int32 Universe) { return FixturePatch->GetUniverseID() == Universe; });
78 Если (GlobalFilter.AbsoluteAddress.IsSet())
80   Возвращает MatchingUniversePtr != nullptr && GlobalFilter.AbsoluteAddress == FixturePatch->GetStartingChannel()
83 Возвращает MatchingUniversePtr != nullptr
```

<a id="sym-864913"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress::__anonbadaf1f00102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 73 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress::__anonbadaf1f00102(const int32 Universe)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [FixturePatch]
74 Возвращает FixturePatch->GetUniverseID() == Universe
```

<a id="sym-864914"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 86 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

AST · строки 86–98

```
88 Если (const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get())
90   Объявляет — const FString* MatchingStringPtr = Algo::FindByPredicate(GlobalFilter.Names, [FaderGroup](const FString& Name) { return FaderGroup->GetFaderGroupName().Contains(Name); });
95   Возвращает MatchingStringPtr != nullptr
97 Возвращает false
```

<a id="sym-864915"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames::__anonbadaf1f00202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 91 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames::__anonbadaf1f00202(const FString& Name)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [FaderGroup]
92 Возвращает FaderGroup->GetFaderGroupName().Contains(Name)
```

<a id="sym-864916"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 100 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs(const FGlobalFilter & GlobalFilter) const
```

AST · строки 100–122

```
102 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
103 Если (!FaderGroup )
105   Возвращает false
108 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
109 Если (!FixturePatch)
111   Возвращает false
114 Объявляет — const int32 FixtureID = FixturePatch->GetFixtureID();
116 Объявляет — const int32* MatchingIDPtr = Algo::FindByPredicate(GlobalFilter.FixtureIDs, [FixtureID](const int32 InFixtureID) { return FixtureID == InFixtureID; });
121 Возвращает MatchingIDPtr != nullptr
```

<a id="sym-864917"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs::__anonbadaf1f00302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 117 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs::__anonbadaf1f00302(const int32 InFixtureID)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [FixtureID]
118 Возвращает FixtureID == InFixtureID
```

<a id="sym-864918"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 124 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

AST · строки 124–133

```
126 Объявляет — const TSharedRef<FDMXControlConsoleFaderFilterModel>* MatchingFaderModelPtr = Algo::FindByPredicate(FaderModels, [GlobalFilter](const TSharedRef<FDMXControlConsoleFaderFilterModel>& FaderModel) { return FaderModel->MatchesAnyName(GlobalFilter.Names); });
132 Возвращает MatchingFaderModelPtr != nullptr
```

<a id="sym-864919"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames::__anonbadaf1f00402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 128 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames::__anonbadaf1f00402(const TSharedRef<FDMXControlConsoleFaderFilterModel>& FaderModel)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [GlobalFilter]
129 Возвращает FaderModel->MatchesAnyName(GlobalFilter.Names)
```

<a id="sym-864920"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 135 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply(const FGlobalFilter & GlobalFilter,ENameFilterMode NameFilterMode)
```

AST · строки 135–217

```
137 Объявляет — UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
138 Если (!FaderGroup)
140   Завершает вызов без значения
144 Если (GlobalFilter.String.IsEmpty())
146   Вызывает FaderGroup->SetIsMatchingFilter(true)
147   Перебор — for (const TSharedRef<FDMXControlConsoleFaderFilterModel>& FaderModel : FaderModels)
149     Объявляет — UDMXControlConsoleFaderBase* Fader = FaderModel->GetFader();
150     Если (!Fader)
152       Переходит к следующей итерации — continue;
155     Объявляет — const bool bMatchesFaderGroupFilter = FaderModel->MatchesFaderGroupFilter(FaderGroupFilter);
156     Вызывает Fader->SetIsMatchingFilter(bMatchesFaderGroupFilter)
159   Завершает вызов без значения
163 Вызывает FaderGroup->SetIsMatchingFilter(false)
164 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = FaderGroup->GetAllFaders();
165 Перебор — for (UDMXControlConsoleFaderBase* Fader : Faders)
167   Вызывает Fader->SetIsMatchingFilter(false)
171 Объявляет — const bool bRequiresMatchingFaderGroupName = NameFilterMode == ENameFilterMode::MatchFaderGroupNames || NameFilterMode == ENameFilterMode::MatchFaderAndFaderGroupNames;
172 Если (bRequiresMatchingFaderGroupName)
174   Если (!IsMatchingGlobalFilterUniverseAndAddress(GlobalFilter) && !IsMatchingGlobalFilterNames(GlobalFilter) && !IsMatchingGlobalFilterFixtureIDs(GlobalFilter))
178     Завершает вызов без значения
181   Вызывает FaderGroup->SetIsMatchingFilter(true)
184 Перебор — for (const TSharedRef<FDMXControlConsoleFaderFilterModel>& FaderModel : FaderModels)
186   Объявляет — UDMXControlConsoleFaderBase* Fader = FaderModel->GetFader();
187   Если (!Fader)
189     Переходит к следующей итерации — continue;
192   Объявляет — const bool bMatchesFilters = [NameFilterMode, GlobalFilter, FaderModel, this]() { if (NameFilterMode == ENameFilterMode::MatchFaderGroupNames) { // True if matches global filter and fader group filter return FaderModel->MatchesGlobalFilter(GlobalFilter, NameFilterMode) && FaderModel->MatchesFaderGroupFilter(FaderGroupFilter); } else { // True if matches global filter or fader group filter (or both) return FaderModel->MatchesGlobalFilter(GlobalFilter, NameFilterMode) || (FaderModel->MatchesFaderGroupFilter(FaderGroupFilter) && !FaderGroupFilter.Names.IsEmpty()); } }();
211   Если (bMatchesFilters)
213     Вызывает FaderGroup->SetIsMatchingFilter(true)
214     Вызывает Fader->SetIsMatchingFilter(true)
```

<a id="sym-864921"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply::__anonbadaf1f00502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 193 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply::__anonbadaf1f00502()
```

Лямбда AST · строки 193–209

```
192 Захват лямбды — [NameFilterMode, GlobalFilter, FaderModel, this]
194 Если (NameFilterMode == ENameFilterMode::MatchFaderGroupNames)
197   Возвращает FaderModel->MatchesGlobalFilter(GlobalFilter, NameFilterMode) && FaderModel->MatchesFaderGroupFilter(FaderGroupFilter)
201 Иначе
204   Возвращает FaderModel->MatchesGlobalFilter(GlobalFilter, NameFilterMode) || (FaderModel->MatchesFaderGroupFilter(FaderGroupFilter) && !FaderGroupFilter.Names.IsEmpty())
```

<a id="sym-864922"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 219 · function

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels()
```

AST · строки 219–228

```
221 Вызывает FaderModels.Reset()
223 Объявляет — const TArray<UDMXControlConsoleFaderBase*> Faders = WeakFaderGroup.IsValid() ? WeakFaderGroup->GetAllFaders() : TArray<UDMXControlConsoleFaderBase*>{};
224 Вызывает Algo::Transform(Faders, FaderModels, [](UDMXControlConsoleFaderBase* Fader) { return MakeShared<FDMXControlConsoleFaderFilterModel>(Fader); })
```

<a id="sym-864923"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels::__anonbadaf1f00602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 225 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels::__anonbadaf1f00602(UDMXControlConsoleFaderBase* Fader)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — []
226 Возвращает MakeShared<FDMXControlConsoleFaderFilterModel>(Fader)
```

<a id="sym-864924"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 230 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress(const FGlobalFilter & GlobalFilter) const
```

AST · строки 230–258

```
232 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
233 Если (!FaderGroup || GlobalFilter.Universes.IsEmpty())
235   Возвращает false
238 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
239 Если (!FixturePatch)
241   Возвращает false
244 Объявляет — const bool bMatchesFaderGroupUniverse = Algo::FindByPredicate(GlobalFilter.Universes, [FixturePatch](const int32 Universe) { return FixturePatch->GetUniverseID() == Universe; }) != nullptr;
251 Если (GlobalFilter.AbsoluteAddress.IsSet())
253   Объявляет — const bool bMatchesFaderGroupAbsoluteAddress = GlobalFilter.AbsoluteAddress == FixturePatch->GetStartingChannel();
254   Возвращает bMatchesFaderGroupUniverse && bMatchesFaderGroupAbsoluteAddress
257 Возвращает bMatchesFaderGroupUniverse
```

<a id="sym-864925"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress::__anonbadaf1f00702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 246 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress::__anonbadaf1f00702(const int32 Universe)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [FixturePatch]
247 Возвращает FixturePatch->GetUniverseID() == Universe
```

<a id="sym-864926"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 260 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

AST · строки 260–273

```
262 Если (const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get())
264   Объявляет — const bool bMatchesFaderGroupName = Algo::FindByPredicate(GlobalFilter.Names, [FaderGroup](const FString& Name) { return FaderGroup->GetFaderGroupName().Contains(Name); }) != nullptr;
269   Возвращает bMatchesFaderGroupName
272 Возвращает false
```

<a id="sym-864927"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames::__anonbadaf1f00802

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 266 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames::__anonbadaf1f00802(const FString& Name)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [FaderGroup]
267 Возвращает FaderGroup->GetFaderGroupName().Contains(Name)
```

<a id="sym-864928"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 275 · function

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs(const FGlobalFilter & GlobalFilter) const
```

AST · строки 275–298

```
277 Объявляет — const UDMXControlConsoleFaderGroup* FaderGroup = WeakFaderGroup.Get();
278 Если (!FaderGroup || GlobalFilter.FixtureIDs.IsEmpty())
280   Возвращает false
283 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FaderGroup->GetFixturePatch();
284 Если (!FixturePatch)
286   Возвращает false
289 Объявляет — const int32 FixtureID = FixturePatch->GetFixtureID();
291 Объявляет — const bool bMatchesFaderGroupFixtureIDs = Algo::FindByPredicate(GlobalFilter.FixtureIDs, [FixtureID](const int32 InFixtureID) { return FixtureID == InFixtureID; }) != nullptr;
297 Возвращает bMatchesFaderGroupFixtureIDs
```

<a id="sym-864929"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs::__anonbadaf1f00902

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.cpp, строка 293 · function

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs::__anonbadaf1f00902(const int32 InFixtureID)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [FixtureID]
294 Возвращает FixtureID == InFixtureID
```

<a id="sym-864930"></a>

## UE::DMX::Private::FFaderGroupFilter::Parse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 21 · prototype

```
void UE::DMX::Private::FFaderGroupFilter::Parse(const FString & InString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864907)

<a id="sym-864931"></a>

## UE::DMX::Private::FFaderGroupFilter::Reset

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 22 · prototype

```
void UE::DMX::Private::FFaderGroupFilter::Reset()
```

[Разбор связанной реализации](symbols-0865.md#sym-864908)

<a id="sym-864932"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 33 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-864933"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 34 · prototype

```
UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::FDMXControlConsoleFaderGroupFilterModel(UDMXControlConsoleFaderGroup * InFaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864909)

<a id="sym-864934"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::GetFaderGroup

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 37 · prototype

```
UDMXControlConsoleFaderGroup * UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::GetFaderGroup() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864910)

Комментарий исходника

```
Returns the fader group of this model
```

<a id="sym-864935"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::SetFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 40 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::SetFilter(const FString & InString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864911)

Комментарий исходника

```
Sets the fader group filter
```

<a id="sym-864936"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 43 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterUniverseAndAddress(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864912)

Комментарий исходника

```
Returns true if this group matches the global filter universes and address
```

<a id="sym-864937"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 46 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864914)

Комментарий исходника

```
Returns true if this group matches the global filter names  (e.g. "MovingHead")
```

<a id="sym-864938"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 49 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::MatchesGlobalFilterFixtureIDs(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864916)

Комментарий исходника

```
Returns true if this group matches the global filter fixture ids
```

<a id="sym-864939"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 52 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::HasFadersMatchingGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864918)

Комментарий исходника

```
Returns true if this group has faders that match the global filter names (e.g. "R, G, Blue")
```

<a id="sym-864940"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 55 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::Apply(const FGlobalFilter & GlobalFilter,ENameFilterMode NameFilterMode)
```

[Разбор связанной реализации](symbols-0865.md#sym-864920)

Комментарий исходника

```
Applies the filters
```

<a id="sym-864941"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 58 · prototype

```
void UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::UpdateFaderModels()
```

[Разбор связанной реализации](symbols-0865.md#sym-864922)

Комментарий исходника

```
Updates the array of fader models
```

<a id="sym-864942"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 62 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterUniverseAndAddress(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864924)

Комментарий исходника

```
Returns true if this group matches one of the universes and the absolute address in the global filter
```

<a id="sym-864943"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 65 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterNames(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864926)

Комментарий исходника

```
Returns true if this group matches one of the names in the global filter
```

<a id="sym-864944"></a>

## UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleFaderGroupFilterModel.h, строка 68 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleFaderGroupFilterModel::IsMatchingGlobalFilterFixtureIDs(const FGlobalFilter & GlobalFilter) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864928)

Комментарий исходника

```
Returns true if this group matches one of the fixture ids in the global filter
```

<a id="sym-864945"></a>

## UE::DMX::Private::ParseStringIntoArray

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 22 · function

```
TArray<FString> UE::DMX::Private::ParseStringIntoArray(const FString & InString)
```

AST · строки 22–49

```
24 Объявляет — constexpr int32 NumDelimiters = 4;
25 Объявляет — static const TCHAR* AttributeNameParamDelimiters[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(";") };
33 Объявляет — TArray<FString> Substrings;
34 Объявляет — constexpr bool bCullEmpty = false;
35 Вызывает InString.ParseIntoArray(Substrings, AttributeNameParamDelimiters, NumDelimiters, bCullEmpty)
38 Объявляет — TArray<FString> Result;
39 Перебор — for (FString& Substring : Substrings)
41   Вызывает Substring.TrimStartAndEndInline()
42   Если (!Substring.IsEmpty())
44     Вызывает Result.Add(Substring)
48 Возвращает Result
```

<a id="sym-864946"></a>

## UE::DMX::Private::FGlobalFilter::Parse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 51 · function

```
void UE::DMX::Private::FGlobalFilter::Parse(const FString & InString)
```

AST · строки 51–93

```
53 Вызывает Reset()
55 Записывает в String значение InString.TrimStartAndEnd()
58 Объявляет — const FRegexPattern UniversePattern(TEXT("(universe|uni\\s*[0-9, -]*)"));
59 Объявляет — FRegexMatcher UniverseRegex(UniversePattern, String);
60 Объявляет — FString UniverseSubstring;
61 Если (UniverseRegex.FindNext())
63   Записывает в UniverseSubstring значение UniverseRegex.GetCaptureGroup(1)
64   Вызывает Universes.Append(FDMXEditorUtils::ParseUniverses(UniverseSubstring))
67 Объявляет — const FRegexPattern UniverseWithAddressPattern(TEXT("(\\d+\\.)*"));
68 Объявляет — FRegexMatcher UniverseWithAddressRegex(UniverseWithAddressPattern, String);
69 Объявляет — FString UniverseWithAddressSubstring;
70 Если (UniverseWithAddressRegex.FindNext())
72   Записывает в UniverseWithAddressSubstring значение UniverseWithAddressRegex.GetCaptureGroup(0)
73   Вызывает Universes.Append(FDMXEditorUtils::ParseUniverses(UniverseWithAddressSubstring))
77 Объявляет — const FString StringWithoutUniverses = String.Replace(*UniverseSubstring, TEXT(""));
78 Объявляет — int32 Address = -1;
79 Если (FDMXEditorUtils::ParseAddress(StringWithoutUniverses, Address))
81   Записывает в AbsoluteAddress значение Address
85 Объявляет — const FString AddressAsString = FString::FromInt(Address);
86 Объявляет — const FString StringWithoutUniversesWithAddress = StringWithoutUniverses.Replace(*UniverseWithAddressSubstring, TEXT(""));
87 Объявляет — const FString StringWithoutUniversesAndAddress = StringWithoutUniversesWithAddress.Replace(*AddressAsString, TEXT(""));
89 Записывает в FixtureIDs значение FDMXEditorUtils::ParseFixtureIDs(StringWithoutUniversesAndAddress)
92 Записывает в Names значение ParseStringIntoArray(StringWithoutUniversesAndAddress)
```

<a id="sym-864947"></a>

## UE::DMX::Private::FGlobalFilter::Reset

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 95 · function

```
void UE::DMX::Private::FGlobalFilter::Reset()
```

AST · строки 95–102

```
97 Вызывает String.Reset()
98 Вызывает Universes.Reset()
99 Вызывает FixtureIDs.Reset()
100 Вызывает AbsoluteAddress.Reset()
101 Вызывает Names.Reset()
```

<a id="sym-864948"></a>

## UE::DMX::Private::FGlobalFilter::GetUniverse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 104 · function

```
TOptional<int32> UE::DMX::Private::FGlobalFilter::GetUniverse() const
```

AST · строки 104–111

```
106 Если (AbsoluteAddress.IsSet())
108   Возвращает AbsoluteAddress.GetValue() / DMX_UNIVERSE_SIZE
110 Возвращает TOptional<int32>()
```

<a id="sym-864949"></a>

## UE::DMX::Private::FGlobalFilter::GetChannel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 113 · function

```
TOptional<int32> UE::DMX::Private::FGlobalFilter::GetChannel() const
```

AST · строки 113–120

```
115 Если (AbsoluteAddress.IsSet())
117   Возвращает AbsoluteAddress.GetValue() % DMX_UNIVERSE_SIZE
119 Возвращает TOptional<int32>()
```

<a id="sym-864950"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::FDMXControlConsoleGlobalFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 122 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::FDMXControlConsoleGlobalFilterModel(UDMXControlConsoleEditorModel * InEditorModel)
```

AST · строки 122–125

```
123 Инициализирует — : EditorModel(InEditorModel)
124 Пустое тело функции.
```

<a id="sym-864951"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 127 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::Initialize()
```

Передаёт управление InitializeInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает InitializeInternal()
```

<a id="sym-864952"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 132 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetGlobalFilter(const FString & NewFilter)
```

AST · строки 132–147

```
134 Объявляет — UDMXControlConsoleData* ControlConsoleData = WeakControlConsoleData.Get();
135 Если (ControlConsoleData)
137   Вызывает GlobalFilter.Parse(NewFilter)
138   Вызывает UpdateNameFilterMode()
140   Вызывает ApplyFilter()
142   Вызывает ControlConsoleData->Modify()
143   Записывает в ControlConsoleData->FilterString значение NewFilter
145   Вызывает OnFilterChanged.Broadcast()
```

<a id="sym-864953"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 149 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter(UDMXControlConsoleFaderGroup * FaderGroup,const FString & InString)
```

AST · строки 149–163

```
151 Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>* FaderGroupModelPtr = Algo::FindBy(FaderGroupModels, FaderGroup, [](const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model) { return Model->GetFaderGroup(); });
156 Если (FaderGroupModelPtr)
158   Вызывает (*FaderGroupModelPtr)->SetFilter(InString)
159   Вызывает (*FaderGroupModelPtr)->Apply(GlobalFilter, NameFilterMode)
161   Вызывает OnFilterChanged.Broadcast()
```

<a id="sym-864954"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter::__anon0c0a2d520102

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 153 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter::__anon0c0a2d520102(const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает Model->GetFaderGroup()
```

<a id="sym-864955"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 165 · function

```
bool UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 165–189

```
167 Объявляет — const TArray<UClass*> MatchingClasses = { UDMXControlConsoleData::StaticClass(), UDMXControlConsoleFaderGroup::StaticClass(), UDMXControlConsoleFaderBase::StaticClass() };
169 Объявляет — const bool bMatchesContext = Algo::AnyOf(TransactionObjectContexts, [MatchingClasses](const TPair<UObject*, FTransactionObjectEvent>& Pair) { bool bMatchesClasses = false; const UObject* Object = Pair.Key; if (IsValid(Object)) { const UClass* ObjectClass = Object->GetClass(); if (IsValid(ObjectClass)) { bMatchesClasses = Algo::AnyOf(MatchingClasses, [ObjectClass](UClass* InClass) { return ObjectClass->IsChildOf(InClass); }); } } return bMatchesClasses; });
188 Возвращает bMatchesContext
```

<a id="sym-864956"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext::__anon0c0a2d520202

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 170 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext::__anon0c0a2d520202(const TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 170–186

```
169 Захват лямбды — [MatchingClasses]
171 Объявляет — bool bMatchesClasses = false;
172 Объявляет — const UObject* Object = Pair.Key;
173 Если (IsValid(Object))
175   Объявляет — const UClass* ObjectClass = Object->GetClass();
176   Если (IsValid(ObjectClass))
178     Записывает в bMatchesClasses значение Algo::AnyOf(MatchingClasses, [ObjectClass](UClass* InClass) { return ObjectClass->IsChildOf(InClass); })
185 Возвращает bMatchesClasses
```

<a id="sym-864957"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext::__anon0c0a2d520202::__anon0c0a2d520302

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 179 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext::__anon0c0a2d520202::__anon0c0a2d520302(UClass* InClass)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [ObjectClass]
180 Возвращает ObjectClass->IsChildOf(InClass)
```

<a id="sym-864958"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 191 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostUndo(bool bSuccess)
```

AST · строки 191–199

```
193 Если (WeakControlConsoleData.IsValid())
195   Вызывает UpdateFaderGroupModels()
196   Вызывает UpdateNameFilterMode()
197   Вызывает ApplyFilter()
```

<a id="sym-864959"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 201 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostRedo(bool bSuccess)
```

AST · строки 201–209

```
203 Если (WeakControlConsoleData.IsValid())
205   Вызывает UpdateFaderGroupModels()
206   Вызывает UpdateNameFilterMode()
207   Вызывает ApplyFilter()
```

<a id="sym-864960"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateNameFilterMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 211 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateNameFilterMode()
```

AST · строки 211–242

```
213 Объявляет — bool bGroupMatchesGlobalFilterNames = false;
214 Объявляет — bool bHasFadersMatchingGlobalFilterNames = false;
215 Перебор — for (const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& FaderGroupModel : FaderGroupModels)
217   Обновляет bGroupMatchesGlobalFilterNames операцией |= с FaderGroupModel->MatchesGlobalFilterUniverseAndAddress(GlobalFilter) || FaderGroupModel->MatchesGlobalFilterNames(GlobalFilter) || FaderGroupModel->MatchesGlobalFilterFixtureIDs(GlobalFilter)
222   Обновляет bHasFadersMatchingGlobalFilterNames операцией |= с FaderGroupModel->HasFadersMatchingGlobalFilterNames(GlobalFilter)
224   Если (bGroupMatchesGlobalFilterNames && bHasFadersMatchingGlobalFilterNames)
226     Выходит из ближайшего цикла или switch — break;
230 Если (bGroupMatchesGlobalFilterNames && bHasFadersMatchingGlobalFilterNames)
232   Записывает в NameFilterMode значение ENameFilterMode::MatchFaderAndFaderGroupNames
234 Иначе
234   Если (bHasFadersMatchingGlobalFilterNames)
236     Записывает в NameFilterMode значение ENameFilterMode::MatchFaderNames
238   Иначе
240     Записывает в NameFilterMode значение ENameFilterMode::MatchFaderGroupNames
```

<a id="sym-864961"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::InitializeInternal

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 244 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::InitializeInternal()
```

AST · строки 244–255

```
246 Вызывает UpdateControlConsoleData()
248 Если (WeakControlConsoleData.IsValid())
250   Вызывает UpdateFaderGroupModels()
252   Вызывает GlobalFilter.Parse(WeakControlConsoleData->FilterString)
253   Вызывает ApplyFilter()
```

<a id="sym-864962"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 257 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels()
```

AST · строки 257–278

```
259 Вызывает Algo::ForEach(FaderGroupModels, [this](const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model) { if (UDMXControlConsoleFaderGroup* FaderGroup = Model->GetFaderGroup()) { FaderGroup->GetOnElementAdded().RemoveAll(this); FaderGroup->GetOnElementRemoved().RemoveAll(this); FaderGroup->GetOnFixturePatchChanged().RemoveAll(this); } })
268 Вызывает FaderGroupModels.Reset()
270 Объявляет — const TArray<UDMXControlConsoleFaderGroup*> FaderGroups = WeakControlConsoleData.IsValid() ? WeakControlConsoleData->GetAllFaderGroups() : TArray<UDMXControlConsoleFaderGroup*>{};
271 Вызывает Algo::Transform(FaderGroups, FaderGroupModels, [this](UDMXControlConsoleFaderGroup* FaderGroup) { FaderGroup->GetOnElementAdded().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged); FaderGroup->GetOnElementRemoved().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged); FaderGroup->GetOnFixturePatchChanged().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged); return MakeShared<FDMXControlConsoleFaderGroupFilterModel>(FaderGroup); })
```

<a id="sym-864963"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels::__anon0c0a2d520402

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 260 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels::__anon0c0a2d520402(const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model)
```

Лямбда AST · строки 260–267

```
259 Захват лямбды — [this]
261 Если (UDMXControlConsoleFaderGroup* FaderGroup = Model->GetFaderGroup())
263   Вызывает FaderGroup->GetOnElementAdded().RemoveAll(this)
264   Вызывает FaderGroup->GetOnElementRemoved().RemoveAll(this)
265   Вызывает FaderGroup->GetOnFixturePatchChanged().RemoveAll(this)
```

<a id="sym-864964"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels::__anon0c0a2d520502

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 272 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels::__anon0c0a2d520502(UDMXControlConsoleFaderGroup* FaderGroup)
```

Лямбда AST · строки 272–277

```
271 Захват лямбды — [this]
273 Вызывает FaderGroup->GetOnElementAdded().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged)
274 Вызывает FaderGroup->GetOnElementRemoved().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged)
275 Вызывает FaderGroup->GetOnFixturePatchChanged().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged)
276 Возвращает MakeShared<FDMXControlConsoleFaderGroupFilterModel>(FaderGroup)
```

<a id="sym-864965"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 280 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateControlConsoleData()
```

AST · строки 280–296

```
282 Объявляет — UDMXControlConsoleData* ControlConsoleData = WeakControlConsoleData.Get();
283 Если (ControlConsoleData)
285   Вызывает WeakControlConsoleData->GetOnFaderGroupAdded().RemoveAll(this)
286   Вызывает WeakControlConsoleData->GetOnFaderGroupRemoved().RemoveAll(this)
289 Записывает в ControlConsoleData значение EditorModel.IsValid() ? EditorModel->GetControlConsoleData() : nullptr
290 Записывает в WeakControlConsoleData значение ControlConsoleData
291 Если (ControlConsoleData)
293   Вызывает WeakControlConsoleData->GetOnFaderGroupAdded().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged)
294   Вызывает WeakControlConsoleData->GetOnFaderGroupRemoved().AddSP(AsShared(), &FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged)
```

<a id="sym-864966"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::ApplyFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 298 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::ApplyFilter()
```

AST · строки 298–305

```
300 Объявляет — TArray<UDMXControlConsoleFaderBase*> MatchingFaders;
301 Перебор — for (const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& FaderGroupModel : FaderGroupModels)
303   Вызывает FaderGroupModel->Apply(GlobalFilter, NameFilterMode)
```

<a id="sym-864967"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 307 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged(const UDMXControlConsoleFaderGroup * FaderGroup)
```

AST · строки 307–315

```
309 Если (FaderGroup && WeakControlConsoleData.IsValid())
311   Вызывает UpdateFaderGroupModels()
312   Вызывает UpdateNameFilterMode()
313   Вызывает ApplyFilter()
```

<a id="sym-864968"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 317 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged(IDMXControlConsoleFaderGroupElement * Element)
```

AST · строки 317–334

```
319 Если (Element)
321   Объявляет — const UDMXControlConsoleFaderGroup& FaderGroup = Element->GetOwnerFaderGroupChecked();
322   Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>* FaderGroupModelPtr = Algo::FindBy(FaderGroupModels, &FaderGroup, [](const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model) { return Model->GetFaderGroup(); });
327   Если (FaderGroupModelPtr)
329     Вызывает FaderGroupModelPtr->Get().UpdateFaderModels()
330     Вызывает UpdateNameFilterMode()
331     Вызывает FaderGroupModelPtr->Get().Apply(GlobalFilter, NameFilterMode)
```

<a id="sym-864969"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged::__anon0c0a2d520602

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 324 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged::__anon0c0a2d520602(const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — []
325 Возвращает Model->GetFaderGroup()
```

<a id="sym-864970"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 336 · function

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged(UDMXControlConsoleFaderGroup * FaderGroup,UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 336–352

```
338 Если (FaderGroup)
340   Объявляет — const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>* FaderGroupModelPtr = Algo::FindBy(FaderGroupModels, FaderGroup, [](const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model) { return Model->GetFaderGroup(); });
345   Если (FaderGroupModelPtr)
347     Вызывает FaderGroupModelPtr->Get().UpdateFaderModels()
348     Вызывает UpdateNameFilterMode()
349     Вызывает FaderGroupModelPtr->Get().Apply(GlobalFilter, NameFilterMode)
```

<a id="sym-864971"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged::__anon0c0a2d520702

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.cpp, строка 342 · function

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged::__anon0c0a2d520702(const TSharedRef<FDMXControlConsoleFaderGroupFilterModel>& Model)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — []
343 Возвращает Model->GetFaderGroup()
```

<a id="sym-864972"></a>

## UE::DMX::Private::ParseStringIntoArray

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 24 · prototype

```
TArray<FString> UE::DMX::Private::ParseStringIntoArray(const FString & InString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864945)

Комментарий исходника

```
Utility to parse a filter string into an array
```

<a id="sym-864973"></a>

## UE::DMX::Private::FGlobalFilter::Parse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 38 · prototype

```
void UE::DMX::Private::FGlobalFilter::Parse(const FString & InString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864946)

<a id="sym-864974"></a>

## UE::DMX::Private::FGlobalFilter::Reset

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 39 · prototype

```
void UE::DMX::Private::FGlobalFilter::Reset()
```

[Разбор связанной реализации](symbols-0865.md#sym-864947)

<a id="sym-864975"></a>

## UE::DMX::Private::FGlobalFilter::GetUniverse

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 41 · prototype

```
TOptional<int32> UE::DMX::Private::FGlobalFilter::GetUniverse() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864948)

<a id="sym-864976"></a>

## UE::DMX::Private::FGlobalFilter::GetChannel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 42 · prototype

```
TOptional<int32> UE::DMX::Private::FGlobalFilter::GetChannel() const
```

[Разбор связанной реализации](symbols-0865.md#sym-864949)

<a id="sym-864977"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::FDMXControlConsoleGlobalFilterModel

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 64 · prototype

```
UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::FDMXControlConsoleGlobalFilterModel(UDMXControlConsoleEditorModel * InEditorModel)
```

[Разбор связанной реализации](symbols-0865.md#sym-864950)

Комментарий исходника

```
Constructor
```

<a id="sym-864978"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::Initialize

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 67 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::Initialize()
```

[Разбор связанной реализации](symbols-0865.md#sym-864951)

Комментарий исходника

```
Initializes the model
```

<a id="sym-864979"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetGlobalFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 70 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetGlobalFilter(const FString & FilterString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864952)

Комментарий исходника

```
Sets a filter that is applied to the model
```

<a id="sym-864980"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 73 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::SetFaderGroupFilter(UDMXControlConsoleFaderGroup * FaderGroup,const FString & FilterString)
```

[Разбор связанной реализации](symbols-0865.md#sym-864953)

Комментарий исходника

```
Sets a filter to the specified fader group
```

<a id="sym-864981"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 80 · prototype

```
bool UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0865.md#sym-864955)

Комментарий исходника

```
~ Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-864982"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostUndo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 81 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0865.md#sym-864958)

<a id="sym-864983"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostRedo

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 82 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0865.md#sym-864959)

<a id="sym-864984"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateNameFilterMode

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 87 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateNameFilterMode()
```

[Разбор связанной реализации](symbols-0865.md#sym-864960)

Комментарий исходника

```
Updates the name filter mode to use
```

<a id="sym-864985"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::InitializeInternal

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 90 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::InitializeInternal()
```

[Разбор связанной реализации](symbols-0865.md#sym-864961)

Комментарий исходника

```
Initializes the model from the current editor control console
```

<a id="sym-864986"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 93 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateFaderGroupModels()
```

[Разбор связанной реализации](symbols-0865.md#sym-864962)

Комментарий исходника

```
Updates the array of fader group models
```

<a id="sym-864987"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateControlConsoleData

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 96 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::UpdateControlConsoleData()
```

[Разбор связанной реализации](symbols-0865.md#sym-864965)

Комментарий исходника

```
Updates the Control Console Data reference
```

<a id="sym-864988"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::ApplyFilter

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 99 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::ApplyFilter()
```

[Разбор связанной реализации](symbols-0865.md#sym-864966)

Комментарий исходника

```
Applies filter
```

<a id="sym-864989"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 102 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnEditorConsoleDataChanged(const UDMXControlConsoleFaderGroup * FaderGroup)
```

[Разбор связанной реализации](symbols-0865.md#sym-864967)

Комментарий исходника

```
Called when the Control Console Data have been changed by adding/removing Fader Groups
```

<a id="sym-864990"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 105 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupElementsChanged(IDMXControlConsoleFaderGroupElement * Element)
```

[Разбор связанной реализации](symbols-0865.md#sym-864968)

Комментарий исходника

```
Called when a Fader Group has been changed by adding/removing Elements
```

<a id="sym-864991"></a>

## UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Models/Filter/DMXControlConsoleGlobalFilterModel.h, строка 108 · prototype

```
void UE::DMX::Private::FDMXControlConsoleGlobalFilterModel::OnFaderGroupFixturePatchChanged(UDMXControlConsoleFaderGroup * FaderGroup,UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0865.md#sym-864970)

Комментарий исходника

```
Called when a Fader Group fixture patch has changed
```

<a id="sym-864992"></a>

## FDMXControlConsoleEditorStyle::FDMXControlConsoleEditorStyle

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.cpp, строка 18 · function

```
FDMXControlConsoleEditorStyle::FDMXControlConsoleEditorStyle()
```

AST · строки 18–121

```
19 Инициализирует — : FSlateStyleSet("DMXControlConsoleEditorStyle")
21 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
22 Объявляет — const FVector2D Icon51x30(51.f, 30.f);
23 Объявляет — const FVector2D Icon51x31(51.f, 31.f);
24 Объявляет — const FVector2D Icon40x40(40.f, 40.f);
26 Объявляет — const FSlateColor SelectorColor = FAppStyle::GetSlateColor("SelectorColor");
28 Объявляет — const TCHAR* DMXControlConsolePluginName = TEXT("DMXControlConsole");
29 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(DMXControlConsolePluginName);
30 Если (ensureMsgf(Plugin.IsValid(), TEXT("Cannot find Plugin 'DMXControlConsole' hence cannot set the DMXControlConsoleEditorStyle root directory.")))
32   Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Content/Slate"))
34 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
38 Вызывает Set("DMXControlConsole.WhiteBrush", new FSlateColorBrush(FLinearColor(1.f, 1.f, 1.f, 1.f)))
39 Вызывает Set("DMXControlConsole.BlackBrush", new FSlateColorBrush(FLinearColor(0.f, 0.f, 0.f, 1.f)))
40 Вызывает Set("DMXControlConsole.DefaultBrush", new FSlateColorBrush(FLinearColor(.0075f, .0075f, .0075f, 1.f)))
41 Вызывает Set("DMXControlConsole.Rounded.WhiteBrush", new FSlateRoundedBoxBrush(FLinearColor(1.f, 1.f, 1.f, 1.f), 4.f))
42 Вызывает Set("DMXControlConsole.Rounded.WhiteBrush_Tansparent", new FSlateRoundedBoxBrush(FLinearColor(1.f, 1.f, 1.f, 0.3f), 4.f))
43 Вызывает Set("DMXControlConsole.Rounded.BlackBrush", new FSlateRoundedBoxBrush(FLinearColor(0.f, 0.f, 0.f, 1.f), 4.f))
44 Вызывает Set("DMXControlConsole.Rounded.DefaultBrush", new FSlateRoundedBoxBrush(FLinearColor(.03f, .03f, .03f, 1.f), 4.f))
49 Вызывает Set("DMXControlConsole.TabIcon", new IMAGE_BRUSH_SVG("DMXControlConsole_16", Icon16x16))
50 Вызывает Set("DMXControlConsole.DMXLibrary", new IMAGE_BRUSH_SVG("DMXLibrary_16", Icon16x16))
51 Вызывает Set("DMXControlConsole.CueStack", new EDITOR_IMAGE_BRUSH("Icons/hiererchy_16x", Icon16x16))
52 Вызывает Set("DMXControlConsole.StoreCue", new EDITOR_IMAGE_BRUSH("Icons/ReturnToLayersList", Icon16x16))
53 Вызывает Set("DMXControlConsole.ResetToDefault", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Reset", Icon16x16))
54 Вызывает Set("DMXControlConsole.ResetToZero", new EDITOR_IMAGE_BRUSH("UMG/Slider", Icon16x16))
55 Вызывает Set("DMXControlConsole.Clear", new EDITOR_IMAGE_BRUSH("Icons/GeneralTools/Erase_40x", Icon16x16))
56 Вызывает Set("DMXControlConsole.Group", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/GroupActors", Icon16x16))
57 Вызывает Set("DMXControlConsole.Ungroup", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/DataLayers", Icon16x16))
58 Вызывает Set("DMXControlConsole.ControlMode", new EDITOR_IMAGE_BRUSH_SVG("Starship/MainToolbar/select", Icon16x16))
59 Вызывает Set("DMXControlConsole.Fader.Mute", new CORE_IMAGE_BRUSH("Common/SmallCheckBox", Icon16x16))
60 Вызывает Set("DMXControlConsole.Fader.Unmute", new CORE_IMAGE_BRUSH("Common/SmallCheckBox_Checked", Icon16x16))
65 Вызывает Set("DMXControlConsole.Rounded.FaderGroupTag", new FSlateRoundedBoxBrush(FLinearColor(1.f, 1.f, 1.f, 1.f), 2.f))
67 Вызывает Set("DMXControlConsole.FaderGroup_Hovered", new FSlateColorBrush(FLinearColor(.05f, .05f, .05f, 1.f)))
68 Вызывает Set("DMXControlConsole.FaderGroup_Selected", new FSlateColorBrush(FLinearColor(.15f, .15f, .15f, 1.f)))
69 Вызывает Set("DMXControlConsole.FaderGroup_Highlighted", new FSlateColorBrush(FLinearColor(.2f, .2f, .2f, 1.f)))
70 Вызывает Set("DMXControlConsole.Rounded.FaderGroup_Selected", new FSlateRoundedBoxBrush(FLinearColor(.05f, .05f, .05f, 1.f), 4.f))
71 Вызывает Set("DMXControlConsole.Rounded.FaderGroup_Highlighted", new FSlateRoundedBoxBrush(FLinearColor(.06f, .06f, .06f, 1.f), 4.f))
72 Вызывает Set("DMXControlConsole.Rounded.FaderGroupBorder_Hovered", new FSlateRoundedBoxBrush(FLinearColor(1.f, 1.f, 1.f, 0.3f), 4.f))
73 Вызывает Set("DMXControlConsole.Rounded.FaderGroupBorder_Selected", new FSlateRoundedBoxBrush(FLinearColor(1.f, 1.f, 1.f, 1.f), 4.f))
75 Вызывает Set("DMXControlConsole.FaderGroupToolbar", FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateRoundedBoxBrush(FLinearColor(.01f, .01f, .01f, 1.f), 2.f)) .SetOddRowBackgroundBrush(FSlateRoundedBoxBrush(FLinearColor(.02f, .02f, .02f, 1.f), 2.f)) .SetEvenRowBackgroundHoveredBrush(FSlateRoundedBoxBrush(FLinearColor(.05f, .05f, .05f, 1.f), 2.f)) .SetOddRowBackgroundHoveredBrush(FSlateRoundedBoxBrush(FLinearColor(.06f, .06f, .06f, 1.f), 2.f)) .SetActiveBrush(FSlateRoundedBoxBrush(FLinearColor(.08f, .08f, .08f, 1.f), 2.f)) .SetActiveHoveredBrush(FSlateRoundedBoxBrush(FLinearColor(.09f, .09f, .09f, 1.f), 2.f)) .SetSelectorFocusedBrush(CORE_BORDER_BRUSH("Common/Selector", FMargin(4.f / 16.f), FLinearColor(1.f, 1.f, 1.f, .7f))) )
88 Объявляет — static const FLinearColor DefaultFaderBackColor = FLinearColor::FromSRGBColor(FColor::FromHex("191919"));
89 Объявляет — static const FLinearColor DefaultSingleFaderFillColor = FLinearColor::FromSRGBColor(FColor::FromHex("38a4fc"));
90 Объявляет — static const FLinearColor DefeaultFaderInactiveColor = FLinearColor::FromSRGBColor(FColor::FromHex("#8f8f8f"));
91 Объявляет — static const FLinearColor DefeaultFaderForeColor = FLinearColor::FromSRGBColor(FColor::FromHex("ffffff"));
93 Объявляет — static const FSpinBoxStyle SingleFaderSpinBoxStyle = FSpinBoxStyle() .SetBackgroundBrush(CORE_BOX_BRUSH("Common/Spinbox", FMargin(4.f / 16.f), DefaultFaderBackColor)) .SetHoveredBackgroundBrush(CORE_BOX_BRUSH("Common/Spinbox", FMargin(4.f / 16.f), DefaultFaderBackColor)) .SetActiveFillBrush(CORE_BOX_BRUSH("Common/Spinbox_Fill", FMargin(4.f / 16.f), DefaultSingleFaderFillColor)) .SetInactiveFillBrush(CORE_BOX_BRUSH("Common/Spinbox_Fill", FMargin(4.f / 16.f), DefeaultFaderInactiveColor)) .SetForegroundColor(DefeaultFaderForeColor) .SetArrowsImage(FSlateNoResource());
101 Объявляет — static const FLinearColor DefaultMultiFaderFillColor = FLinearColor::FromSRGBColor(FColor::FromHex("025de6"));
102 Объявляет — static const FSpinBoxStyle MultiFaderSpinBoxStyle = FSpinBoxStyle(SingleFaderSpinBoxStyle) .SetActiveFillBrush(CORE_BOX_BRUSH("Common/Spinbox_Fill", FMargin(4.f / 16.f), DefaultMultiFaderFillColor));
105 Вызывает Set("DMXControlConsole.SingleFader", SingleFaderSpinBoxStyle)
106 Вызывает Set("DMXControlConsole.MultiFader", MultiFaderSpinBoxStyle)
108 Вызывает Set("DMXControlConsole.Fader", new FSlateColorBrush(FLinearColor(.2f, .2f, .2f, .2f)))
109 Вызывает Set("DMXControlConsole.Fader_Highlighted", new FSlateColorBrush(FLinearColor(.4f, .4f, .4f, .4f)))
110 Вызывает Set("DMXControlConsole.Rounded.Fader", new FSlateRoundedBoxBrush(FLinearColor(.015f, .015f, .015f, 1.f), 4.f))
111 Вызывает Set("DMXControlConsole.Rounded.Fader_Hovered", new FSlateRoundedBoxBrush(FLinearColor(.1f, .1f, .1f, 1.f), 4.f))
112 Вызывает Set("DMXControlConsole.Rounded.Fader_Selected", new FSlateRoundedBoxBrush(FLinearColor(.12f, .12f, .12f, 1.f), 4.f))
113 Вызывает Set("DMXControlConsole.Rounded.Fader_Highlighted", new FSlateRoundedBoxBrush(FLinearColor(.14f, .14f, .14f, 1.f), 4.f))
115 Вызывает Set("DMXControlConsole.Rounded.SpinBoxBorder", new FSlateRoundedBoxBrush(FLinearColor(.03f, .03f, .03f, 1.f), 4.f))
116 Вызывает Set("DMXControlConsole.Rounded.SpinBoxBorder_SingleHovered", new FSlateRoundedBoxBrush(DefaultSingleFaderFillColor, 4.f))
117 Вызывает Set("DMXControlConsole.Rounded.SpinBoxBorder_MultiHovered", new FSlateRoundedBoxBrush(DefaultMultiFaderFillColor, 4.f))
120 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-864993"></a>

## FDMXControlConsoleEditorStyle::~FDMXControlConsoleEditorStyle

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.cpp, строка 123 · function

```
FDMXControlConsoleEditorStyle::~FDMXControlConsoleEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-864994"></a>

## FDMXControlConsoleEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.cpp, строка 128 · function

```
const FDMXControlConsoleEditorStyle & FDMXControlConsoleEditorStyle::Get()
```

Границы Ctags · строки 128–132

```
130 Объявляет — static const FDMXControlConsoleEditorStyle Inst;
131 Возвращает Inst
```

<a id="sym-864995"></a>

## FDMXControlConsoleEditorStyle::FDMXControlConsoleEditorStyle

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.h, строка 15 · prototype

```
FDMXControlConsoleEditorStyle::FDMXControlConsoleEditorStyle()
```

[Разбор связанной реализации](symbols-0865.md#sym-864992)

Комментарий исходника

```
Constructor
```

<a id="sym-864996"></a>

## FDMXControlConsoleEditorStyle::~FDMXControlConsoleEditorStyle

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.h, строка 18 · prototype

```
FDMXControlConsoleEditorStyle::~FDMXControlConsoleEditorStyle()
```

[Разбор связанной реализации](symbols-0865.md#sym-864993)

Комментарий исходника

```
Desonstructor
```

<a id="sym-864997"></a>

## FDMXControlConsoleEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Style/DMXControlConsoleEditorStyle.h, строка 21 · prototype

```
const FDMXControlConsoleEditorStyle & FDMXControlConsoleEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0865.md#sym-864994)

Комментарий исходника

```
Returns the style instance
```

<a id="sym-864998"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::FDMXControlConsoleEditorToolkit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 52 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolkit::FDMXControlConsoleEditorToolkit()
```

AST · строки 52–55

```
53 Инициализирует — : ControlConsole(nullptr) , AnalyticsProvider("ControlConsoleEditor")
55 Пустое тело функции.
```

<a id="sym-864999"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::~FDMXControlConsoleEditorToolkit

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 57 · function

```
UE::DMX::Private::FDMXControlConsoleEditorToolkit::~FDMXControlConsoleEditorToolkit()
```

AST · строки 57–64

```
59 Объявляет — UDMXControlConsoleData* ControlConsoleData = ControlConsole ? ControlConsole->GetControlConsoleData() : nullptr;
60 Если (ControlConsoleData && ControlConsoleData->IsSendingDMX() && bStopSendingDMXOnDestruct)
62   Вызывает ControlConsoleData->StopSendingDMX()
```

<a id="sym-865000"></a>

## UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitControlConsoleEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/Private/Toolkits/DMXControlConsoleEditorToolkit.cpp, строка 66 · function

```
void UE::DMX::Private::FDMXControlConsoleEditorToolkit::InitControlConsoleEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDMXControlConsole * InControlConsole)
```

AST · строки 66–88

```
68 Вызывает checkf(InControlConsole, TEXT("Invalid control console, can't initialize toolkit correctly."))
70 Записывает в ControlConsole значение InControlConsole
72 Записывает в EditorModel значение NewObject<UDMXControlConsoleEditorModel>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
73 Вызывает EditorModel->Initialize(ControlConsole)
75 Записывает в PlayMenuModel значение NewObject<UDMXControlConsoleEditorPlayMenuModel>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
76 Вызывает PlayMenuModel->Initialize(ControlConsole, GetToolkitCommands())
78 Записывает в CueStackModel значение MakeShared<FDMXControlConsoleCueStackModel>(ControlConsole)
80 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
81 Если (DMXEditorSettings)
83   Записывает в DMXEditorSettings->LastOpenedControlConsolePath значение ControlConsole->GetPathName()
84   Вызывает DMXEditorSettings->SaveConfig()
87 Вызывает InitializeInternal(Mode, InitToolkitHost, FGuid::NewGuid())
```

