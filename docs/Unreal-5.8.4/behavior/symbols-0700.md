# Записи 699001–700000

[По модулям](README.md) · [Предыдущий том](symbols-0699.md) · [Следующий том](symbols-0701.md)

<a id="sym-699001"></a>

## IMusicMapSource::CreateFrameBasedMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 59 · function

```
void IMusicMapSource::CreateFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

AST · строки 59–59

```
59 Завершает вызов без значения
```

<a id="sym-699002"></a>

## IMusicMapSource::GatherMarkers

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 62 · function

```
FMarkerProviderResults IMusicMapSource::GatherMarkers(const UFrameBasedMusicMap * Map) const
```

Возвращает результат FMarkerProviderResults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FMarkerProviderResults()
```

<a id="sym-699003"></a>

## IMusicMapSource::GetSongLengthSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 65 · function

```
float IMusicMapSource::GetSongLengthSeconds() const
```

AST · строки 65–65

```
65 Возвращает 0.0f
```

<a id="sym-699004"></a>

## IMusicalAsset::PrepareToPlay

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicalAsset.h, строка 61 · prototype

```
UE_API TScriptInterface<IMusicHandle> IMusicalAsset::PrepareToPlay(UObject * PlaybackContext,UAudioComponent * OnComponent=nullptr,float FromSeconds=0.0f,bool BecomeAuthoritativeClock=false,const FGameplayTag RegisterAsTaggedClock=FGameplayTag (),bool IsAudition=false)
```

[Разбор связанной реализации](symbols-0699.md#sym-698812)

<a id="sym-699005"></a>

## IMusicalAsset::Play

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicalAsset.h, строка 69 · prototype

```
UE_API TScriptInterface<IMusicHandle> IMusicalAsset::Play(UObject * PlaybackContext,UAudioComponent * OnComponent=nullptr,float FromSeconds=0.0f,bool BecomeAuthoritativeClock=false,const FGameplayTag RegisterAsTaggedClock=FGameplayTag (),bool IsAudition=false)
```

[Разбор связанной реализации](symbols-0699.md#sym-698813)

<a id="sym-699006"></a>

## IMusicalAsset::PrepareToPlay_Internal

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicalAsset.h, строка 77 · prototype

```
TScriptInterface<IMusicHandle> IMusicalAsset::PrepareToPlay_Internal(UObject * PlaybackContext,UAudioComponent * OnComponent=nullptr,float FromSeconds=0.0f,bool IsAudition=false)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699007"></a>

## IMusicalAsset::Play_Internal

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicalAsset.h, строка 82 · prototype

```
TScriptInterface<IMusicHandle> IMusicalAsset::Play_Internal(UObject * PlaybackContext,UAudioComponent * OnComponent=nullptr,float FromSeconds=0.0f,bool IsAudition=false)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699008"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeHeader

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.cpp, строка 9 · function

```
void FFrameBasedTimeSignatureCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 9–59

```
11 Записывает в MyPropertyHandle значение PropertyHandle.ToSharedPtr()
12 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SFrameBasedTimeSignatureInput) .Value_Lambda([this]() -> FFrameBasedTimeSignature { if (!MyPropertyHandle.IsValid()) { return FFrameBasedTimeSignature(); } int16 Numerator; int16 Denominator; TSharedPtr<IPropertyHandle> NumHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Numerator)); TSharedPtr<IPropertyHandle> DenomHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Denominator)); check(NumHandle); check(DenomHandle); if (NumHandle->GetValue(Numerator) == FPropertyAccess::Fail) { return FFrameBasedTimeSignature(); } if (DenomHandle->GetValue(Denominator) == FPropertyAccess::Fail) { return FFrameBasedTimeSignature(); } return FFrameBasedTimeSignature(Numerator, Denominator); }) .OnValueCommitted_Lambda([this](const FFrameBasedTimeSignature& NewValue, ETextCommit::Type) { if (!MyPropertyHandle.IsValid()) { return; } TSharedPtr<IPropertyHandle> NumHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Numerator)); TSharedPtr<IPropertyHandle> DenomHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Denominator)); check(NumHandle); check(DenomHandle); NumHandle->SetValue(NewValue.Numerator); DenomHandle->SetValue(NewValue.Denominator); }) ]
```

<a id="sym-699009"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeHeader::__anon35d348e10102

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.cpp, строка 21 · function

```
FFrameBasedTimeSignature FFrameBasedTimeSignatureCustomization::CustomizeHeader::__anon35d348e10102()
```

Лямбда AST · строки 21–43

```
20 Захват лямбды — [this]
22 Если (!MyPropertyHandle.IsValid())
24   Возвращает FFrameBasedTimeSignature()
26 Объявляет — int16 Numerator;
27 Объявляет — int16 Denominator;
28 Объявляет — TSharedPtr<IPropertyHandle> NumHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Numerator));
29 Объявляет — TSharedPtr<IPropertyHandle> DenomHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Denominator));
30 Вызывает check(NumHandle)
31 Вызывает check(DenomHandle)
32 Если (NumHandle->GetValue(Numerator) == FPropertyAccess::Fail)
34   Возвращает FFrameBasedTimeSignature()
37 Если (DenomHandle->GetValue(Denominator) == FPropertyAccess::Fail)
39   Возвращает FFrameBasedTimeSignature()
42 Возвращает FFrameBasedTimeSignature(Numerator, Denominator)
```

<a id="sym-699010"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeHeader::__anon35d348e10202

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.cpp, строка 45 · function

```
FFrameBasedTimeSignatureCustomization::CustomizeHeader::__anon35d348e10202(const FFrameBasedTimeSignature& NewValue, ETextCommit::Type)
```

Лямбда AST · строки 45–57

```
44 Захват лямбды — [this]
46 Если (!MyPropertyHandle.IsValid())
48   Завершает вызов без значения
51 Объявляет — TSharedPtr<IPropertyHandle> NumHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Numerator));
52 Объявляет — TSharedPtr<IPropertyHandle> DenomHandle = MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FFrameBasedTimeSignature, Denominator));
53 Вызывает check(NumHandle)
54 Вызывает check(DenomHandle)
55 Вызывает NumHandle->SetValue(NewValue.Numerator)
56 Вызывает DenomHandle->SetValue(NewValue.Denominator)
```

<a id="sym-699011"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeChildren

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.cpp, строка 61 · function

```
void FFrameBasedTimeSignatureCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-699012"></a>

## FFrameBasedTimeSignatureCustomization::MakeInstance

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FFrameBasedTimeSignatureCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFrameBasedTimeSignatureCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FFrameBasedTimeSignatureCustomization)
```

<a id="sym-699013"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeHeader

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.h, строка 17 · prototype

```
void FFrameBasedTimeSignatureCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0700.md#sym-699008)

<a id="sym-699014"></a>

## FFrameBasedTimeSignatureCustomization::CustomizeChildren

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Customization/FrameBasedTimeSignatureCustomization.h, строка 19 · prototype

```
void FFrameBasedTimeSignatureCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0700.md#sym-699011)

<a id="sym-699015"></a>

## FMusicEnvironmentEditorModule::StartupModule

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/MusicEnvironmentEditorModule.cpp, строка 13 · function

```
void FMusicEnvironmentEditorModule::StartupModule()
```

AST · строки 13–18

```
16 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("FrameBasedTimeSignature", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFrameBasedTimeSignatureCustomization::MakeInstance))
```

<a id="sym-699016"></a>

## FMusicEnvironmentEditorModule::ShutdownModule

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/MusicEnvironmentEditorModule.cpp, строка 20 · function

```
void FMusicEnvironmentEditorModule::ShutdownModule()
```

AST · строки 20–24

```
22 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("FrameBasedTimeSignature")
```

<a id="sym-699017"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/MusicEnvironmentEditorModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FMusicEnvironmentEditorModule,MusicEnvironmentEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-699018"></a>

## SFrameBasedTimeSignatureInput::Construct

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 12 · function

```
void SFrameBasedTimeSignatureInput::Construct(const FArguments & InArgs)
```

AST · строки 12–30

```
14 Записывает в ValueAttribute значение InArgs._Value
15 Записывает в MaxNumerator значение InArgs._MaxNumerator
16 Записывает в MaxDenominator значение InArgs._MaxDenominator
17 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
18 Операция — ChildSlot [ SNew(SEditableTextBox) .Font(InArgs._Font) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .Text(this, &SFrameBasedTimeSignatureInput::GetValueAsText) .RevertTextOnEscape(true) .OnTextCommitted(this, &SFrameBasedTimeSignatureInput::TextBox_OnTextCommitted) .OnVerifyTextChanged(this, &SFrameBasedTimeSignatureInput::TextBox_VerifyTextChanged) .IsEnabled(InArgs._IsEnabled) ]
```

<a id="sym-699019"></a>

## SFrameBasedTimeSignatureInput::GetValue

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 32 · function

```
FFrameBasedTimeSignature SFrameBasedTimeSignatureInput::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ValueAttribute.Get()
```

<a id="sym-699020"></a>

## SFrameBasedTimeSignatureInput::SetValue

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 37 · function

```
void SFrameBasedTimeSignatureInput::SetValue(const FFrameBasedTimeSignature & Value)
```

AST · строки 37–41

```
39 Вызывает ValueAttribute.Set(Value)
40 Вызывает OnValueCommitted.ExecuteIfBound(Value, ETextCommit::Default)
```

<a id="sym-699021"></a>

## SFrameBasedTimeSignatureInput::GetValueAsString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 44 · function

```
FString SFrameBasedTimeSignatureInput::GetValueAsString() const
```

AST · строки 44–48

```
46 Объявляет — FFrameBasedTimeSignature CurrentValue = ValueAttribute.Get();
47 Возвращает FString::Printf(TEXT("%d/%d"), CurrentValue.Numerator, CurrentValue.Denominator)
```

<a id="sym-699022"></a>

## SFrameBasedTimeSignatureInput::GetValueAsText

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 50 · function

```
FText SFrameBasedTimeSignatureInput::GetValueAsText() const
```

AST · строки 50–53

```
52 Возвращает FText::FromString(GetValueAsString())
```

<a id="sym-699023"></a>

## SFrameBasedTimeSignatureInput::ParseValueFromString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 55 · function

```
TOptional<FFrameBasedTimeSignature> SFrameBasedTimeSignatureInput::ParseValueFromString(const FString & InString)
```

AST · строки 55–68

```
57 Объявляет — TOptional<FFrameBasedTimeSignature> OutTimeSig;
58 Объявляет — FRegexPattern TimeSigPattern(TEXT("^(\\d+)\\/(\\d+)$"));
59 Объявляет — FRegexMatcher TimeSigMatcher(TimeSigPattern, InString.Replace(TEXT(" "), TEXT("")));
60 Если (TimeSigMatcher.FindNext())
62   Записывает в OutTimeSig значение FFrameBasedTimeSignature( FCString::Atoi(*TimeSigMatcher.GetCaptureGroup(1)), FCString::Atoi(*TimeSigMatcher.GetCaptureGroup(2)))
67 Возвращает OutTimeSig
```

<a id="sym-699024"></a>

## SFrameBasedTimeSignatureInput::TextBox_OnTextCommitted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 70 · function

```
void SFrameBasedTimeSignatureInput::TextBox_OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 70–82

```
72 Объявляет — TOptional<FFrameBasedTimeSignature> NewValue = ParseValueFromString(NewText.ToString());
73 Если (NewValue.IsSet())
75   Если (!ValueAttribute.IsBound())
77     Вызывает ValueAttribute.Set(NewValue.GetValue())
80   Вызывает OnValueCommitted.ExecuteIfBound(NewValue.GetValue(), CommitInfo)
```

<a id="sym-699025"></a>

## SFrameBasedTimeSignatureInput::TextBox_VerifyTextChanged

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Private/Widgets/Input/SFrameBasedTimeSignatureInput.cpp, строка 84 · function

```
bool SFrameBasedTimeSignatureInput::TextBox_VerifyTextChanged(const FText & NewText,FText & OutErrorMessage) const
```

AST · строки 84–106

```
86 Объявляет — TOptional<FFrameBasedTimeSignature> NewValue = ParseValueFromString(NewText.ToString());
87 Если (NewValue.IsSet())
89   Объявляет — int32 MaxNum = FMath::Max(1, MaxNumerator.IsSet() ? MaxNumerator.Get() : MAX_int32);
90   Если (NewValue->Numerator <= 0 || NewValue->Numerator > MaxNum)
92     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InputError_Numerator", "Time signature numerator must be from 1 to {0}"), MaxNum)
93     Возвращает false
96   Объявляет — int32 MaxDen = FMath::Max(1, MaxDenominator.IsSet() ? MaxDenominator.Get() : MAX_int32);
97   Если (NewValue->Denominator <= 0 || NewValue->Denominator > MaxDen)
99     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InputError_Denominator", "Time signature denominator must be from 1 to {0}"), MaxNum)
100     Возвращает false
102   Возвращает true
104 Записывает в OutErrorMessage значение LOCTEXT("InputError_TimeSignature", "Time signature must be in the form '4/4', '7/8', etc.")
105 Возвращает false
```

<a id="sym-699026"></a>

## SFrameBasedTimeSignatureInput::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 16 · prototype

```
SFrameBasedTimeSignatureInput::DECLARE_DELEGATE_TwoParams(FOnValueCommitted,const FFrameBasedTimeSignature &,ETextCommit::Type)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueCommitted,const FFrameBasedTimeSignature &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-699027"></a>

## SFrameBasedTimeSignatureInput::SLATE_BEGIN_ARGS

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 18 · function

```
SFrameBasedTimeSignatureInput::SLATE_BEGIN_ARGS(SFrameBasedTimeSignatureInput)
```

AST · строки 18–25

```
19 Инициализирует — : _Value(FFrameBasedTimeSignature()) , _MaxNumerator(DefaultMaxNumerator) , _MaxDenominator(DefaultMaxDenominator) , _IsEnabled(true) , _OnValueCommitted() , _Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalFont")))
25 Пустое тело функции.
```

<a id="sym-699028"></a>

## SFrameBasedTimeSignatureInput::SLATE_ATTRIBUTE

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 27 · prototype

```
SFrameBasedTimeSignatureInput::SLATE_ATTRIBUTE(FFrameBasedTimeSignature,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-699029"></a>

## SFrameBasedTimeSignatureInput::GetValue

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 43 · prototype

```
UE_API FFrameBasedTimeSignature SFrameBasedTimeSignatureInput::GetValue() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699019)

<a id="sym-699030"></a>

## SFrameBasedTimeSignatureInput::SetValue

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 45 · prototype

```
UE_API void SFrameBasedTimeSignatureInput::SetValue(const FFrameBasedTimeSignature & Value)
```

[Разбор связанной реализации](symbols-0700.md#sym-699020)

<a id="sym-699031"></a>

## SFrameBasedTimeSignatureInput::GetValueAsString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 60 · prototype

```
UE_API FString SFrameBasedTimeSignatureInput::GetValueAsString() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699021)

<a id="sym-699032"></a>

## SFrameBasedTimeSignatureInput::GetValueAsText

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 61 · prototype

```
UE_API FText SFrameBasedTimeSignatureInput::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699022)

<a id="sym-699033"></a>

## SFrameBasedTimeSignatureInput::ParseValueFromString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 63 · prototype

```
UE_API TOptional<FFrameBasedTimeSignature> SFrameBasedTimeSignatureInput::ParseValueFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0700.md#sym-699023)

<a id="sym-699034"></a>

## SFrameBasedTimeSignatureInput::TextBox_OnTextCommitted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 65 · prototype

```
UE_API void SFrameBasedTimeSignatureInput::TextBox_OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0700.md#sym-699024)

<a id="sym-699035"></a>

## SFrameBasedTimeSignatureInput::TextBox_VerifyTextChanged

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/Public/Widgets/Input/SFrameBasedTimeSignatureInput.h, строка 67 · prototype

```
UE_API bool SFrameBasedTimeSignatureInput::TextBox_VerifyTextChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699025)

<a id="sym-699036"></a>

## MusicEnvironmentTests::BPMToMidiTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 10 · function

```
int32 MusicEnvironmentTests::BPMToMidiTempo(float Bpm)
```

AST · строки 10–13

```
12 Возвращает Bpm == 0.0 ? 0 : static_cast<int32>(60000000.0 / Bpm)
```

<a id="sym-699037"></a>

## MusicEnvironmentTests::TicksToMs

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 15 · function

```
double MusicEnvironmentTests::TicksToMs(float Bpm,int32 DeltaTicks)
```

AST · строки 15–18

```
17 Возвращает static_cast<double>(DeltaTicks) * static_cast<double>(BPMToMidiTempo(Bpm)) / (static_cast<double>(MusicalTime::TicksPerQuarterNote) * 1000.0)
```

<a id="sym-699038"></a>

## MusicEnvironmentTests::TicksToSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 20 · function

```
double MusicEnvironmentTests::TicksToSeconds(float Bpm,int32 DeltaTicks)
```

AST · строки 20–23

```
22 Возвращает TicksToMs(Bpm, DeltaTicks) / 1000.0
```

<a id="sym-699039"></a>

## MusicEnvironmentTests::BarsToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 25 · function

```
int32 MusicEnvironmentTests::BarsToTick(const FFrameBasedTimeSignature & TimeSig,int32 DeltaBars)
```

AST · строки 25–30

```
27 Объявляет — int32 TicksPerBeat = MusicalTime::TicksPerQuarterNote * 4 / TimeSig.Denominator;
28 Объявляет — int32 TicksPerBar = TicksPerBeat * TimeSig.Numerator;
29 Возвращает DeltaBars * TicksPerBar
```

<a id="sym-699040"></a>

## MusicEnvironmentTests::FScopeContext::FScopeContext

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 39 · function

```
MusicEnvironmentTests::FScopeContext::FScopeContext(FAutomationTestBase & InTest,const FString & Context)
```

AST · строки 39–43

```
40 Инициализирует — : Test(InTest)
42 Вызывает Test.PushContext(Context)
```

<a id="sym-699041"></a>

## MusicEnvironmentTests::FScopeContext::~FScopeContext

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 45 · function

```
MusicEnvironmentTests::FScopeContext::~FScopeContext()
```

Передаёт управление Test.PopContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Test.PopContext()
```

<a id="sym-699042"></a>

## MusicEnvironmentTests::FScopeContext::FScopeContext

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 50 · prototype

```
MusicEnvironmentTests::FScopeContext::FScopeContext(const FScopeContext & Other)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-699043"></a>

## MusicEnvironmentTests::FScopeContext::FScopeContext

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 51 · prototype

```
MusicEnvironmentTests::FScopeContext::FScopeContext(FScopeContext && Other)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-699044"></a>

## MusicEnvironmentTests::FScopeContext::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 52 · prototype

```
FScopeContext & MusicEnvironmentTests::FScopeContext::operator =(const FScopeContext & Other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-699045"></a>

## MusicEnvironmentTests::FScopeContext::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 53 · prototype

```
FScopeContext MusicEnvironmentTests::FScopeContext::operator =(FScopeContext Other)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-699046"></a>

## MusicEnvironmentTests::TestMusicMapIsEmpty

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 58 · function

```
bool MusicEnvironmentTests::TestMusicMapIsEmpty(UFrameBasedMusicMap * MusicMap)
```

AST · строки 58–66

```
60 Объявляет — FScopeContext ScopeContext(*this, TEXT("Test Music Map Is Empty"));
61 Объявляет — bool Result = true;
62 Обновляет Result операцией &= с TestEqual(TEXT("MusicMap->FrameResolution"), MusicMap->FrameResolution, FFrameRate(0, 0))
63 Обновляет Result операцией &= с TestTrue(TEXT("MusicMap->TempoMap.IsEmpty()"), MusicMap->TempoMap.IsEmpty())
64 Обновляет Result операцией &= с TestTrue(TEXT("MusicMap->BarMap.IsEmpty()"), MusicMap->BarMap.IsEmpty())
65 Возвращает Result
```

<a id="sym-699047"></a>

## MusicEnvironmentTests::TestMusicMapInitialized

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 68 · function

```
bool MusicEnvironmentTests::TestMusicMapInitialized(UFrameBasedMusicMap * MusicMap,const FFrameRate & FrameResolution,float TempoBpm,const FFrameBasedTimeSignature & TimeSig)
```

AST · строки 68–93

```
70 Объявляет — FScopeContext ScopeContext(*this, TEXT("Test Music Map Initialized"));
71 Объявляет — bool Result = true;
72 Обновляет Result операцией &= с TestEqual(TEXT("MusicMap->FrameResolution"), MusicMap->FrameResolution, FrameResolution)
74 Если (TestEqual(TEXT("MusicMap->TempoMap.Num()"), MusicMap->TempoMap.Num(), 1))
76   Обновляет Result операцией &= с TestFrameBasedTempoPoint(TEXT("MusicMap->TempoMap[0]"), MusicMap->TempoMap[0], 0.0f, 0, TempoBpm)
78 Иначе
80   Записывает в Result значение false
83 Если (TestEqual(TEXT("MusicMap->BarMap.Num()"), MusicMap->BarMap.Num(), 1))
85   Обновляет Result операцией &= с TestFrameBasedTimeSignaturePoint(TEXT("MusicMap->BarMap[0]"), MusicMap->BarMap[0], 0.0, 0, 0, TimeSig)
87 Иначе
89   Записывает в Result значение false
92 Возвращает Result
```

<a id="sym-699048"></a>

## MusicEnvironmentTests::TestFrameBasedTempoPoint

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 95 · function

```
bool MusicEnvironmentTests::TestFrameBasedTempoPoint(const FString & What,const FFrameBasedTempoPoint & Point,float ExpectedMs,int32 ExpectedTick,float ExpectedTempoBpm)
```

AST · строки 95–110

```
97 Объявляет — bool Result = true;
98 Объявляет — auto ExactlyWhat = [&What](const FString& PropertyName) { return FString::Format(TEXT("{0}.{1}"), { What, PropertyName }); };
103 Объявляет — int32 MicrosecondsPerQuarterNote = BPMToMidiTempo(ExpectedTempoBpm);
105 Обновляет Result операцией &= с TestEqual(ExactlyWhat("OnMs"), Point.OnMs, ExpectedMs, 0.01f)
106 Обновляет Result операцией &= с TestEqual(ExactlyWhat("OnTick"), Point.OnTick, ExpectedTick)
107 Обновляет Result операцией &= с TestEqual(ExactlyWhat("MicrosecondsPerQuarterNote"), Point.MicrosecondsPerQuarterNote, MicrosecondsPerQuarterNote)
109 Возвращает Result
```

<a id="sym-699049"></a>

## MusicEnvironmentTests::TestFrameBasedTempoPoint::__anon664ac2230202

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 99 · function

```
MusicEnvironmentTests::TestFrameBasedTempoPoint::__anon664ac2230202(const FString& PropertyName)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&What]
100 Возвращает FString::Format(TEXT("{0}.{1}"), { What, PropertyName })
```

<a id="sym-699050"></a>

## MusicEnvironmentTests::TestMusicMapTempoPoints

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/FrameBasedMusicMap.spec.cpp, строка 112 · function

```
bool MusicEnvironmentTests::TestMusicMapTempoPoints(const FString & What,const TArray<FFrameBasedTempoPoint> & ActualTempoPoints,const TArray<FFrameBasedTempoPoint> & ExpectedTempoPoints)
```

AST файла с фрагментами · строки 112–128

```
114 Если (TestEqual(FString::Format(TEXT("{0}.{1}"), {What, TEXT("Num()"})), ActualTempoPoints.Num(), ExpectedTempoPoints.Num())
116   Объявляет — bool Result = true;
117   Цикл — for (int32 Index = 0; Index < ActualTempoPoints.Num(); ++Index)
119     Объявляет — float Ms = ExpectedTempoPoints[Index].OnMs;
120     Объявляет — int32 Tick = ExpectedTempoPoints[Index].OnTick;
121     Объявляет — float Bpm = ExpectedTempoPoints[Index].Bpm();
122     Обновляет Result операцией &= с TestFrameBasedTempoPoint(FString::Format(TEXT("{0}[{1}]"), {What, Index}), ActualTempoPoints[Index], Ms, Tick, Bpm)
124   Возвращает Result
127 Возвращает false
```

<a id="sym-699051"></a>

## FMusicEnvironmentTestsModule::StartupModule

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/MusicEnvironmentTestsModule.cpp, строка 10 · function

```
void FMusicEnvironmentTestsModule::StartupModule()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-699052"></a>

## FMusicEnvironmentTestsModule::ShutdownModule

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/MusicEnvironmentTestsModule.cpp, строка 13 · function

```
void FMusicEnvironmentTestsModule::ShutdownModule()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-699053"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/Private/MusicEnvironmentTestsModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FMusicEnvironmentTestsModule,MusicEnvironmentTests)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-699054"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavCorridorQuads,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699055"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavCorridorEdges,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699056"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNavCorridorPath,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699057"></a>

## UE::NavCorridor::Private::FUVSegment::FUVSegment

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 43 · prototype

```
UE::NavCorridor::Private::FUVSegment::FUVSegment()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699058"></a>

## UE::NavCorridor::Private::FUVSegment::FUVSegment

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 44 · function

```
UE::NavCorridor::Private::FUVSegment::FUVSegment(const FVector2D InStartUV,const FVector2D InEndUV)
```

AST · строки 44–44

```
44 Инициализирует — : StartUV(InStartUV), EndUV(InEndUV)
44 Пустое тело функции.
```

<a id="sym-699059"></a>

## UE::NavCorridor::Private::ApproxDistanceSegmentSegment

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 51 · function

```
FVector::FReal UE::NavCorridor::Private::ApproxDistanceSegmentSegment(const FVector StartA,const FVector EndA,const FVector StartB,const FVector EndB)
```

AST · строки 51–60

```
53 Объявляет — const FVector2D Seg(EndA - StartA);
54 Объявляет — const FVector Mid = (StartB + EndB) * 0.5;
55 Если (Seg.IsNearlyZero())
57   Возвращает FVector::DistSquared2D(Mid, StartA)
59 Возвращает FMath::Abs(UE::AI::SignedDistancePointLine2D(Mid, StartA, EndA))
```

<a id="sym-699060"></a>

## UE::NavCorridor::Private::AddUnique

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 63 · function

```
void UE::NavCorridor::Private::AddUnique(TArray<FVector::FReal> & Values,const FVector::FReal NewValue)
```

AST · строки 63–77

```
65 Операция — using FReal = FVector::FReal;
66 Объявляет — constexpr FReal Epsilon = 0.0001;
68 Перебор — for (const FReal Value : Values)
70   Если (FMath::IsNearlyEqual(Value, NewValue, Epsilon))
72     Завершает вызов без значения
76 Вызывает Values.Add(NewValue)
```

<a id="sym-699061"></a>

## UE::NavCorridor::Private::CalculateSegmentDirections

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 86 · function

```
void UE::NavCorridor::Private::CalculateSegmentDirections(const TConstArrayView<FNavPathPoint> Points,TArray<FVector> & OutSegmentDirs,TArray<FVector> & OutSegmentLefts)
```

AST · строки 86–97

```
88 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
90   Объявляет — const FNavPathPoint& CurrPt = Points[PointIndex];
91   Объявляет — const FNavPathPoint& NextPt = Points[PointIndex + 1];
92   Объявляет — const FVector Dir = NextPt.Location - CurrPt.Location;
93   Объявляет — const FVector Left = FVector::CrossProduct(Dir, FVector::UpVector);
94   Вызывает OutSegmentDirs.Add(Dir.GetSafeNormal2D())
95   Вызывает OutSegmentLefts.Add(Left.GetSafeNormal2D())
```

<a id="sym-699062"></a>

## UE::NavCorridor::Private::CalculateCorridorPortals

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 108 · function

```
void UE::NavCorridor::Private::CalculateCorridorPortals(const TConstArrayView<FNavPathPoint> Points,const TConstArrayView<int32> PinnedPointsIndices,const TArrayView<FVector> SegmentLefts,const FVector::FReal Width,TArray<FNavCorridorPortal> & OutPortals)
```

AST · строки 108–206

```
110 Операция — using FReal = FVector::FReal;
111 Объявляет — TArray<FVector> PointMiterDirs;
113 Вызывает PointMiterDirs.Reserve(Points.Num())
114 Вызывает OutPortals.Reserve(Points.Num())
116 Объявляет — const FReal HalfWidth = Width * 0.5;
119 Вызывает PointMiterDirs.Add(SegmentLefts[0])
121 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < SegmentLefts.Num() - 1; SegmentIndex++)
123   Объявляет — const FVector CurrLeft = SegmentLefts[SegmentIndex];
124   Объявляет — const FVector NextLeft = SegmentLefts[SegmentIndex + 1];
126   Объявляет — FVector MiterDir = 0.5 * (CurrLeft + NextLeft);
127   Объявляет — const FReal MidSquared = FVector::DotProduct(MiterDir, MiterDir);
128   Если (MidSquared > UE_KINDA_SMALL_NUMBER)
131     Объявляет — constexpr FReal MaxScale = 20.0;
132     Объявляет — const FReal Scale = FMath::Min(1.0 / MidSquared, MaxScale);
133     Обновляет MiterDir операцией *= с Scale
136   Вызывает PointMiterDirs.Add(MiterDir)
139 Вызывает PointMiterDirs.Add(SegmentLefts.Last())
141 Вызывает check(PointMiterDirs.Num() == Points.Num())
144 Объявляет — TArray<FReal> PortalLeftU;
145 Объявляет — TArray<FReal> PortalRightU;
146 Вызывает PortalLeftU.Init(0.0, Points.Num())
147 Вызывает PortalRightU.Init(1.0, Points.Num())
149 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
151   Объявляет — const FVector CurrLoc = Points[PointIndex].Location;
152   Объявляет — const FVector CurrMiterLeft = PointMiterDirs[PointIndex];
153   Объявляет — const FVector NextLoc = Points[PointIndex + 1].Location;
154   Объявляет — const FVector NextMiterLeft = PointMiterDirs[PointIndex + 1];
156   Объявляет — const FVector CurrBase = CurrLoc + CurrMiterLeft * HalfWidth;
157   Объявляет — const FVector CurrDelta = CurrMiterLeft * -Width;
158   Объявляет — const FVector NextBase = NextLoc + NextMiterLeft * HalfWidth;
159   Объявляет — const FVector NextDelta = NextMiterLeft * -Width;
171   Объявляет — FReal CurrT = 0.0, NextT = 0.0;
172   Объявляет — const bool bIntersects = UE::AI::IntersectLineLine2D(CurrBase, CurrBase + CurrDelta, NextBase, NextBase + NextDelta, CurrT, NextT);
173   Если (bIntersects && ((CurrT > 0.0 && CurrT < 1.0) || (NextT > 0.0 && NextT < 1.0)))
175     Если (CurrT < 0.5)
177       Записывает в PortalLeftU[PointIndex] значение FMath::Max(PortalLeftU[PointIndex], CurrT)
178       Записывает в PortalLeftU[PointIndex + 1] значение FMath::Max(PortalLeftU[PointIndex + 1], NextT)
180     Иначе
182       Записывает в PortalRightU[PointIndex] значение FMath::Min(PortalRightU[PointIndex], CurrT)
183       Записывает в PortalRightU[PointIndex + 1] значение FMath::Min(PortalRightU[PointIndex + 1], NextT)
189 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num(); PointIndex++)
191   Объявляет — const FVector Loc = Points[PointIndex].Location;
192   Объявляет — const FVector MiterLeft = PointMiterDirs[PointIndex];
193   Объявляет — const FVector Base = Loc + MiterLeft * HalfWidth;
194   Объявляет — const FVector Delta = MiterLeft * -Width;
195   Если (PortalLeftU[PointIndex] > PortalRightU[PointIndex])
197     Записывает в PortalLeftU[PointIndex] значение PortalRightU[PointIndex] = (PortalLeftU[PointIndex] + PortalRightU[PointIndex]) * 0.5
200   Объявляет — FNavCorridorPortal& Portal = OutPortals.AddDefaulted_GetRef();
201   Записывает в Portal.Left значение Base + Delta * PortalLeftU[PointIndex]
202   Записывает в Portal.Right значение Base + Delta * PortalRightU[PointIndex]
203   Записывает в Portal.Location значение Loc
204   Записывает в Portal.bIsPinnedLocation значение PinnedPointsIndices.Contains(PointIndex)
```

<a id="sym-699063"></a>

## UE::NavCorridor::Private::ClipEdgesToSector

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 218 · function

```
void UE::NavCorridor::Private::ClipEdgesToSector(const UObject * PathQuerier,const FVector SegStart,const FVector SegForward,const FVector SegLeft,TConstArrayView<FVector> Quad,TConstArrayView<FVector> Edges,TArray<FUVSegment> & OutLeftSegments,TArray<FUVSegment> & OutRightSegments)
```

AST · строки 218–322

```
221 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_ClipEdgesToSector)
223 Операция — using FReal = FVector2D::FReal;
225 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); EdgeIndex += 2)
227   Объявляет — const FVector EdgeStart = Edges[EdgeIndex];
228   Объявляет — const FVector EdgeEnd = Edges[EdgeIndex + 1];
231   Объявляет — FReal TMin = 0.0f, TMax = 1.0f;
232   Объявляет — int32 SegMin = INDEX_NONE, SegMax = INDEX_NONE;
234   Если (UE::AI::IntersectSegmentPoly2D(EdgeStart, EdgeEnd, Quad, TMin, TMax, SegMin, SegMax))
236     Объявляет — const FVector StartPos = FMath::Lerp(EdgeStart, EdgeEnd, TMin);
237     Объявляет — const FVector EndPos = FMath::Lerp(EdgeStart, EdgeEnd, TMax);
240     Если (FVector::Dist(StartPos, EndPos) < UE_KINDA_SMALL_NUMBER)
242       Переходит к следующей итерации — continue;
246     Объявляет — const FReal StartDist = FVector::DotProduct(SegLeft, StartPos - SegStart);
247     Объявляет — const FReal EndDist = FVector::DotProduct(SegLeft, EndPos - SegStart);
249     Объявляет — const FReal DistOnLeft = FMath::Max(StartDist, EndDist);
250     Объявляет — const FReal DistOnRight = FMath::Max(-StartDist, -EndDist);
252     Объявляет — static constexpr FReal ParallelEps = 1.0;
254     Объявляет — bool bIsLeft = false;
256     Если (DistOnLeft < ParallelEps && DistOnRight < ParallelEps)
259       Объявляет — const FVector EdgeDir = EndPos - StartPos;
260       Записывает в bIsLeft значение FVector::DotProduct(SegForward, EdgeDir) < 0.0
262     Иначе
265       Записывает в bIsLeft значение DistOnLeft > DistOnRight
270     Объявляет — const FVector2D StartUV = UE::AI::InvBilinear2DClamped(StartPos, Quad[0], Quad[1], Quad[2], Quad[3]);
271     Объявляет — const FVector2D EndUV = UE::AI::InvBilinear2DClamped(EndPos, Quad[0], Quad[1], Quad[2], Quad[3]);
273     Объявляет — bool bAdded = false;
276     Объявляет — const FReal DeltaV = EndUV.Y - StartUV.Y;
277     Если (bIsLeft)
279       Если (DeltaV < -UE_KINDA_SMALL_NUMBER)
281         Вызывает OutLeftSegments.Emplace(EndUV, StartUV)
282         Записывает в bAdded значение true
285     Иначе
287       Если (DeltaV > UE_KINDA_SMALL_NUMBER)
289         Вызывает OutRightSegments.Emplace(StartUV, EndUV)
290         Записывает в bAdded значение true
294     Ветка препроцессора — #if ENABLE_VISUAL_LOG
295       Если (UE::NavCorridor::Private::bEnableNavCorridorVLog)
297         Объявляет — const FVector Dir = EndPos - StartPos;
298         Объявляет — const FVector Left = FVector::CrossProduct(Dir, FVector::UpVector).GetSafeNormal();
299         Объявляет — const FVector Mid = (StartPos + EndPos) * 0.5f;
301         Если (bIsLeft)
303           Объявляет — const FVector Offset(0,0, 15);
304           Объявляет — const FVector Offset2(0,0, 17);
305           Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorEdges, Log, StartPos + Offset, EndPos + Offset2, FColor::Blue, 2, TEXT_EMPTY)
306           Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorEdges, Log, Mid + Offset, Mid + Left * 10.0f + Offset, bAdded ? FColor::Blue : FColor::Red, 1, TEXT_EMPTY)
308         Иначе
310           Объявляет — const FVector Offset(0,0, 15);
311           Объявляет — const FVector Offset2(0,0, 17);
312           Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorEdges, Log, StartPos + Offset, EndPos + Offset2, FColor::Green, 2, TEXT_EMPTY)
313           Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorEdges, Log, Mid + Offset, Mid + Left * 10.0f + Offset, bAdded ? FColor::Green : FColor::Red, 1, TEXT_EMPTY)
320 Вызывает Algo::Sort(OutLeftSegments, [](const FUVSegment& A, const FUVSegment& B) { return A.StartUV.Y < B.StartUV.Y; })
321 Вызывает Algo::Sort(OutRightSegments, [](const FUVSegment& A, const FUVSegment& B) { return A.StartUV.Y < B.StartUV.Y; })
```

<a id="sym-699064"></a>

## UE::NavCorridor::Private::ClipEdgesToSector::__anon4ff939dd0102

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 320 · function

```
UE::NavCorridor::Private::ClipEdgesToSector::__anon4ff939dd0102(const FUVSegment& A, const FUVSegment& B)
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — []
320 Возвращает A.StartUV.Y < B.StartUV.Y
```

<a id="sym-699065"></a>

## UE::NavCorridor::Private::ClipEdgesToSector::__anon4ff939dd0202

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 321 · function

```
UE::NavCorridor::Private::ClipEdgesToSector::__anon4ff939dd0202(const FUVSegment& A, const FUVSegment& B)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — []
321 Возвращает A.StartUV.Y < B.StartUV.Y
```

<a id="sym-699066"></a>

## UE::NavCorridor::Private::AddTaperSegments

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 340 · function

```
void UE::NavCorridor::Private::AddTaperSegments(TArray<FUVSegment> & Segments,const FVector::FReal EdgeU,const FVector::FReal SlopeOffsetV)
```

AST · строки 340–418

```
342 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_AddTaperSegments)
344 Операция — using FReal = FVector::FReal;
346 Объявляет — TArray<FUVSegment> SlopeSegments;
347 Вызывает SlopeSegments.Reserve(Segments.Num())
349 Объявляет — const FReal MinSlope = 1.0 / SlopeOffsetV;
352 Объявляет — TArray<bool> StartConnected;
353 Объявляет — TArray<bool> EndConnected;
354 Вызывает StartConnected.Init(false, Segments.Num())
355 Вызывает EndConnected.Init(false, Segments.Num())
357 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num() - 1; SegmentIndex++)
359   Объявляет — const FUVSegment& CurrSegment = Segments[SegmentIndex];
361   Цикл — for (int32 NextSegmentIndex = SegmentIndex + 1; NextSegmentIndex < Segments.Num(); NextSegmentIndex++)
363     Объявляет — const FUVSegment& NextSegment = Segments[NextSegmentIndex];
364     Если (CurrSegment.EndUV.Equals(NextSegment.StartUV))
366       Записывает в EndConnected[SegmentIndex] значение true
367       Записывает в StartConnected[NextSegmentIndex] значение true
370     Если (CurrSegment.EndUV.Y < NextSegment.StartUV.Y)
372       Выходит из ближайшего цикла или switch — break;
378 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); SegmentIndex++)
380   Объявляет — FUVSegment& CurrSegment = Segments[SegmentIndex];
382   Объявляет — const FVector2D SegDelta = CurrSegment.EndUV - CurrSegment.StartUV;
383   Объявляет — const FReal Slope = SegDelta.Y > UE_KINDA_SMALL_NUMBER ? (SegDelta.X / SegDelta.Y) : MAX_dbl;
385   Объявляет — FReal StartDistance = FMath::Abs(EdgeU - CurrSegment.StartUV.X);
386   Объявляет — FReal EndDistance = FMath::Abs(EdgeU - CurrSegment.EndUV.X);
389   Если (FMath::Abs(Slope) >= MinSlope)
391     Если (StartDistance > EndDistance)
394       Записывает в CurrSegment.EndUV значение FVector2D(EdgeU, CurrSegment.StartUV.Y + StartDistance * SlopeOffsetV)
396     Иначе
398       Записывает в CurrSegment.StartUV значение FVector2D(EdgeU, CurrSegment.EndUV.Y - EndDistance * SlopeOffsetV)
400     Записывает в StartDistance значение FMath::Abs(EdgeU - CurrSegment.StartUV.X)
401     Записывает в EndDistance значение FMath::Abs(EdgeU - CurrSegment.EndUV.X)
405   Если (!StartConnected[SegmentIndex] && StartDistance > UE_KINDA_SMALL_NUMBER)
407     Вызывает SlopeSegments.Emplace(FVector2D(EdgeU, CurrSegment.StartUV.Y - StartDistance * SlopeOffsetV), CurrSegment.StartUV)
409   Если (!EndConnected[SegmentIndex] && EndDistance > UE_KINDA_SMALL_NUMBER)
411     Вызывает SlopeSegments.Emplace(CurrSegment.EndUV, FVector2D(EdgeU, CurrSegment.EndUV.Y + EndDistance * SlopeOffsetV))
415 Вызывает Segments.Append(SlopeSegments)
417 Вызывает Algo::Sort(Segments, [](const FUVSegment& A, const FUVSegment& B) { return A.StartUV.Y < B.StartUV.Y; })
```

<a id="sym-699067"></a>

## UE::NavCorridor::Private::AddTaperSegments::__anon4ff939dd0302

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 417 · function

```
UE::NavCorridor::Private::AddTaperSegments::__anon4ff939dd0302(const FUVSegment& A, const FUVSegment& B)
```

Лямбда AST · строки 417–417

```
417 Захват лямбды — []
417 Возвращает A.StartUV.Y < B.StartUV.Y
```

<a id="sym-699068"></a>

## UE::NavCorridor::Private::SampleSegmentsHeight

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 437 · function

```
FVector::FReal UE::NavCorridor::Private::SampleSegmentsHeight(FSampleSegmentsIterator & Iter,const FVector::FReal SampleAtV,const FVector::FReal EdgeU,const TConstArrayView<FUVSegment> Segments,const TConstArrayView<FVector> Quad,int32 & OutSegmentIndex)
```

AST · строки 437–506

```
439 Операция — using FReal = FVector::FReal;
441 Записывает в OutSegmentIndex значение INDEX_NONE
442 Объявляет — FReal BestU = EdgeU;
443 Объявляет — FReal BestDist = 0.0;
445 Цикл — for (int32 SegmentIndex = Iter.LowSegmentIndex ; SegmentIndex < Segments.Num(); SegmentIndex++)
447   Объявляет — const FUVSegment& Segment = Segments[SegmentIndex];
449   Если (SampleAtV < (Segment.StartUV.Y - UE_KINDA_SMALL_NUMBER))
451     Возвращает BestU
455   Цикл с условием — while ((Iter.LowSegmentIndex <= SegmentIndex) && (SampleAtV > (Segments[Iter.LowSegmentIndex].EndUV.Y + UE_KINDA_SMALL_NUMBER)))
457     Операция — Iter.LowSegmentIndex++
460   Если (SampleAtV > (Segment.EndUV.Y + UE_KINDA_SMALL_NUMBER))
462     Переходит к следующей итерации — continue;
465   Объявляет — FReal U = EdgeU;
466   Если (SampleAtV < (Segment.StartUV.Y + UE_KINDA_SMALL_NUMBER))
469     Записывает в U значение Segment.StartUV.X
471   Иначе
471     Если (SampleAtV > (Segment.EndUV.Y - UE_KINDA_SMALL_NUMBER))
474       Записывает в U значение Segment.EndUV.X
476     Иначе
479       Объявляет — const FReal DeltaV = Segment.EndUV.Y - Segment.StartUV.Y;
480       Если (DeltaV < UE_KINDA_SMALL_NUMBER)
482         Записывает в U значение Segment.StartUV.X
484       Иначе
486         Объявляет — const FReal T = (SampleAtV - Segment.StartUV.Y) / DeltaV;
487         Объявляет — const FVector StartPos = UE::AI::Bilinear(Segment.StartUV, Quad[0], Quad[1], Quad[2], Quad[3]);
488         Объявляет — const FVector EndPos = UE::AI::Bilinear(Segment.EndUV, Quad[0], Quad[1], Quad[2], Quad[3]);
489         Объявляет — const FVector HitPos = FMath::Lerp(StartPos, EndPos, T);
490         Объявляет — const FVector2D HitUV = UE::AI::InvBilinear2DClamped(HitPos, Quad[0], Quad[1], Quad[2], Quad[3]);
491         Записывает в U значение HitUV.X
496   Объявляет — const FReal Dist = FMath::Abs(U - EdgeU);
497   Если (Dist > BestDist)
499     Записывает в BestDist значение Dist
500     Записывает в BestU значение U
501     Записывает в OutSegmentIndex значение SegmentIndex
505 Возвращает BestU
```

<a id="sym-699069"></a>

## UE::NavCorridor::Private::CalculateHullPolyline

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 515 · function

```
void UE::NavCorridor::Private::CalculateHullPolyline(const TConstArrayView<FUVSegment> Segments,const FVector::FReal EdgeU,const TConstArrayView<FVector> Quad,TArray<FVector2D> & OutUVPoints)
```

AST · строки 515–615

```
517 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_CalculateHull)
519 Операция — using FReal = FVector::FReal;
522 Если (Segments.IsEmpty())
524   Вызывает OutUVPoints.Add(FVector2D(EdgeU, 0.0))
525   Вызывает OutUVPoints.Add(FVector2D(EdgeU, 1.0))
526   Завершает вызов без значения
530 Объявляет — TArray<FReal> SampleLocations;
531 Вызывает SampleLocations.Add(0.0)
532 Вызывает SampleLocations.Add(1.0)
534 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); SegmentIndex++)
536   Объявляет — const FUVSegment& CurrSegment = Segments[SegmentIndex];
539   Если (CurrSegment.StartUV.Y > 0.0 && CurrSegment.StartUV.Y < 1.0)
541     Вызывает AddUnique(SampleLocations, CurrSegment.StartUV.Y)
543   Если (CurrSegment.EndUV.Y > 0.0 && CurrSegment.EndUV.Y < 1.0)
545     Вызывает AddUnique(SampleLocations, CurrSegment.EndUV.Y)
549   Цикл — for (int32 NextSegmentIndex = SegmentIndex + 1; NextSegmentIndex < Segments.Num(); NextSegmentIndex++)
551     Объявляет — const FUVSegment& NextSegment = Segments[NextSegmentIndex];
554     Если (NextSegment.StartUV.Y >= CurrSegment.EndUV.Y)
556       Выходит из ближайшего цикла или switch — break;
560     Если (CurrSegment.EndUV.Equals(NextSegment.StartUV))
562       Переходит к следующей итерации — continue;
566     Если (FMath::Max(CurrSegment.StartUV.Y, NextSegment.StartUV.Y) < FMath::Min(CurrSegment.StartUV.Y, NextSegment.StartUV.Y))
570       Объявляет — const FVector CurrentStartPos = UE::AI::Bilinear(CurrSegment.StartUV, Quad[0], Quad[1], Quad[2], Quad[3]);
571       Объявляет — const FVector CurrentEndPos = UE::AI::Bilinear(CurrSegment.EndUV, Quad[0], Quad[1], Quad[2], Quad[3]);
572       Объявляет — const FVector NextStartPos = UE::AI::Bilinear(NextSegment.StartUV, Quad[0], Quad[1], Quad[2], Quad[3]);
573       Объявляет — const FVector NextEndPos = UE::AI::Bilinear(NextSegment.EndUV, Quad[0], Quad[1], Quad[2], Quad[3]);
575       Объявляет — FReal CurrentT = 0.0, NextT = 0.0;
576       Если (UE::AI::IntersectLineLine2D(CurrentStartPos, CurrentEndPos, NextStartPos, NextEndPos, CurrentT, NextT))
578         Объявляет — const FVector IntersectionPos = FMath::Lerp(CurrentStartPos, CurrentEndPos, CurrentT);
579         Объявляет — const FVector2D IntersectionUV = UE::AI::InvBilinear2DClamped(IntersectionPos, Quad[0], Quad[1], Quad[2], Quad[3]);
580         Если (IntersectionUV.Y > 0.0 && IntersectionUV.Y < 1.0)
582           Вызывает AddUnique(SampleLocations, IntersectionUV.Y)
589 Вызывает Algo::Sort(SampleLocations, [](const FReal A, const FReal B) { return A < B; })
592 Объявляет — int32 LastSegmentIndex = INDEX_NONE;
593 Объявляет — int32 LastLastSegmentIndex = INDEX_NONE;
594 Объявляет — FSampleSegmentsIterator SampleIter;
596 Перебор — for (const FReal V : SampleLocations)
598   Объявляет — int32 SegmentIndex = INDEX_NONE;
599   Объявляет — const FReal SampledU = SampleSegmentsHeight(SampleIter, V, EdgeU, Segments, Quad, SegmentIndex);
600   Объявляет — const FVector2D UV(SampledU, V);
604   Если (OutUVPoints.Num() >= 2 && LastSegmentIndex == SegmentIndex && LastLastSegmentIndex == SegmentIndex)
606     Записывает в OutUVPoints.Last() значение UV
608   Иначе
610     Вызывает OutUVPoints.Add(UV)
611     Записывает в LastLastSegmentIndex значение LastSegmentIndex
612     Записывает в LastSegmentIndex значение SegmentIndex
```

<a id="sym-699070"></a>

## UE::NavCorridor::Private::CalculateHullPolyline::__anon4ff939dd0402

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 589 · function

```
UE::NavCorridor::Private::CalculateHullPolyline::__anon4ff939dd0402(const FReal A, const FReal B)
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — []
589 Возвращает A < B
```

<a id="sym-699071"></a>

## UE::NavCorridor::Private::InterpolatePolyline

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 634 · function

```
FVector UE::NavCorridor::Private::InterpolatePolyline(FInterpolateIterator & InOutIter,const FVector::FReal SampleAtV,const TConstArrayView<FVector2D> UVPoints,TConstArrayView<FVector> Quad)
```

AST · строки 634–672

```
636 Операция — using FReal = FVector::FReal;
638 Если (UVPoints.IsEmpty())
640   Возвращает FVector::Zero()
643 Если (SampleAtV <= UVPoints[0].Y)
645   Записывает в InOutIter.LastIndex значение 1
646   Возвращает UE::AI::Bilinear(FVector2D(UVPoints[0].X, SampleAtV), Quad[0], Quad[1], Quad[2], Quad[3])
649 Цикл — for (int32 Index = InOutIter.LastIndex; Index < UVPoints.Num(); Index++)
651   Объявляет — const FVector2D& Prev = UVPoints[Index - 1];
652   Объявляет — const FVector2D& Curr = UVPoints[Index];
653   Если (SampleAtV <= Curr.Y)
655     Записывает в InOutIter.LastIndex значение Index
657     Объявляет — const FReal Range = Curr.Y - Prev.Y;
658     Объявляет — const FReal Diff = SampleAtV - Prev.Y;
659     Объявляет — const FReal T = Range > UE_KINDA_SMALL_NUMBER ? (Diff /Range) : 0.0;
662     Объявляет — const FVector VA = UE::AI::Bilinear(Prev, Quad[0], Quad[1], Quad[2], Quad[3]);
663     Объявляет — const FVector VB = UE::AI::Bilinear(Curr, Quad[0], Quad[1], Quad[2], Quad[3]);
665     Возвращает FMath::Lerp(VA, VB, T)
669 Записывает в InOutIter.LastIndex значение UVPoints.Num()
671 Возвращает UE::AI::Bilinear(FVector2D(UVPoints.Last().X, SampleAtV), Quad[0], Quad[1], Quad[2], Quad[3])
```

<a id="sym-699072"></a>

## UE::NavCorridor::Private::DivideHullsIntoPortals

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 686 · function

```
void UE::NavCorridor::Private::DivideHullsIntoPortals(const TConstArrayView<FVector2D> LeftUVPoints,const TConstArrayView<FVector2D> RightUVPoints,const TConstArrayView<FVector> Quad,const FNavCorridorPortal & PathSegmentStartPortal,const FNavCorridorPortal & PathSegmentEndPortal,const int32 PathPointBaseIndex,TArray<FNavCorridorPortal> & OutPortals)
```

AST · строки 686–767

```
690 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_DivideHullsIntoPortals)
692 Операция — using FReal = FVector::FReal;
694 Если (LeftUVPoints.IsEmpty() || RightUVPoints.IsEmpty())
696   Завершает вызов без значения
700 Объявляет — TArray<FReal> SampleLocation;
701 Вызывает SampleLocation.Add(0.0)
702 Вызывает SampleLocation.Add(1.0)
704 Перебор — for (const FVector2D& Point : LeftUVPoints)
706   Если (Point.Y > 0.0 && Point.Y < 1.0)
708     Вызывает AddUnique(SampleLocation, Point.Y)
711 Перебор — for (const FVector2D& Point : RightUVPoints)
713   Если (Point.Y > 0.0 && Point.Y < 1.0)
715     Вызывает AddUnique(SampleLocation, Point.Y)
719 Вызывает Algo::Sort(SampleLocation, [](const FReal A, const FReal B) { return A < B; })
722 Объявляет — const bool bAddStartPortal = OutPortals.IsEmpty();
724 Объявляет — FInterpolateIterator LeftIter;
725 Объявляет — FInterpolateIterator RightIter;
728 Если (OutPortals.Num() > 0)
730   Объявляет — FNavCorridorPortal& PrevPortal = OutPortals.Last();
732   Объявляет — const FVector NewLeftPos = InterpolatePolyline(LeftIter, 0.0, LeftUVPoints, Quad);
733   Объявляет — const FVector NewRightPos = InterpolatePolyline(RightIter, 0.0, RightUVPoints, Quad);
735   Объявляет — const FReal LeftU = UE::AI::ProjectPointOnSegment2D(PrevPortal.Left, NewLeftPos, NewRightPos);
736   Объявляет — const FReal RightU = UE::AI::ProjectPointOnSegment2D(PrevPortal.Right, NewLeftPos, NewRightPos);
738   Записывает в PrevPortal.Left значение FMath::Lerp(NewLeftPos, NewRightPos, FMath::Max(0.0, LeftU))
739   Записывает в PrevPortal.Right значение FMath::Lerp(NewLeftPos, NewRightPos, FMath::Min(RightU, 1.0))
743 Цикл — for (int32 DivIndex = bAddStartPortal ? 0 : 1; DivIndex < SampleLocation.Num(); DivIndex++)
745   Объявляет — const FReal V = SampleLocation[DivIndex];
747   Объявляет — const FVector LeftPos = InterpolatePolyline(LeftIter, V, LeftUVPoints, Quad);
748   Объявляет — const FVector RightPos = InterpolatePolyline(RightIter, V, RightUVPoints, Quad);
750   Объявляет — FNavCorridorPortal& Portal = OutPortals.AddDefaulted_GetRef();
751   Записывает в Portal.Left значение LeftPos
752   Записывает в Portal.Right значение RightPos
753   Записывает в Portal.Location значение FMath::Lerp(PathSegmentStartPortal.Location, PathSegmentEndPortal.Location, V)
754   Записывает в Portal.PathPointIndex значение (int16)PathPointBaseIndex
757 Если (bAddStartPortal)
759   Объявляет — FNavCorridorPortal& FirstPortal = OutPortals[0];
760   Записывает в FirstPortal.bIsPathCorner значение true
761   Записывает в FirstPortal.bIsPinnedLocation значение PathSegmentStartPortal.bIsPinnedLocation
764 Объявляет — FNavCorridorPortal& LastPortal = OutPortals.Last();
765 Записывает в LastPortal.bIsPathCorner значение true
766 Записывает в LastPortal.bIsPinnedLocation значение PathSegmentEndPortal.bIsPinnedLocation
```

<a id="sym-699073"></a>

## UE::NavCorridor::Private::DivideHullsIntoPortals::__anon4ff939dd0502

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 719 · function

```
UE::NavCorridor::Private::DivideHullsIntoPortals::__anon4ff939dd0502(const FReal A, const FReal B)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — []
719 Возвращает A < B
```

<a id="sym-699074"></a>

## UE::NavCorridor::Private::SimplifyFlipPortals

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 786 · function

```
void UE::NavCorridor::Private::SimplifyFlipPortals(TArray<FNavCorridorPortal> & Portals,const FVector::FReal StraightThreshold)
```

AST · строки 786–858

```
788 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_SimplifyFlipPortals)
790 Операция — using FReal = FVector::FReal;
792 Объявляет — const FReal SmallDistanceThreshold = StraightThreshold * 0.5;
794 Цикл — for (int32 Index = 1; Index < Portals.Num() - 2; Index++)
796   Объявляет — const FNavCorridorPortal& Portal0 = Portals[Index - 1];
797   Объявляет — const FNavCorridorPortal& Portal1 = Portals[Index];
798   Объявляет — const FNavCorridorPortal& Portal2 = Portals[Index + 1];
799   Объявляет — const FNavCorridorPortal& Portal3 = Portals[Index + 2];
802   Если (Portal2.bIsPinnedLocation)
804     Переходит к следующей итерации — continue;
808   Объявляет — const FReal ApproxPortalDistance = ApproxDistanceSegmentSegment(Portal1.Left, Portal1.Right, Portal2.Left, Portal2.Right);
809   Если (ApproxPortalDistance < SmallDistanceThreshold)
812     Объявляет — const FReal LeftDist1 = UE::AI::SignedDistancePointLine2D(Portal1.Left, Portal0.Left, Portal2.Left);
813     Объявляет — const FReal LeftDist2 = UE::AI::SignedDistancePointLine2D(Portal2.Left, Portal1.Left, Portal3.Left);
814     Объявляет — const FReal RightDist1 = -UE::AI::SignedDistancePointLine2D(Portal1.Right, Portal0.Right, Portal2.Right);
815     Объявляет — const FReal RightDist2 = -UE::AI::SignedDistancePointLine2D(Portal2.Right, Portal1.Right, Portal3.Right);
817     Объявляет — const bool bLeftConvex1 = LeftDist1 < ConvexEpsilon;
818     Объявляет — const bool bLeftConvex2 = LeftDist2 < ConvexEpsilon;
820     Объявляет — const bool bRightConvex1 = RightDist1 < ConvexEpsilon;
821     Объявляет — const bool bRightConvex2 = RightDist2 < ConvexEpsilon;
823     Объявляет — const bool bLeftStraight1 = LeftDist1 > -StraightThreshold;
824     Объявляет — const bool bLeftStraight2 = LeftDist2 > -StraightThreshold;
826     Объявляет — const bool bRightStraight1 = RightDist1 > -StraightThreshold;
827     Объявляет — const bool bRightStraight2 = RightDist2 > -StraightThreshold;
829     Объявляет — bool bCanRemoveLeft = (bLeftConvex1 && bLeftStraight1) && (bRightConvex2 && bRightStraight2);
830     Объявляет — bool bCanRemoveRight = (bLeftConvex2 && bLeftStraight2) && (bRightConvex1 && bRightStraight1);
832     Если (bCanRemoveLeft && bCanRemoveRight)
834       Если ((LeftDist1 + RightDist2) < (LeftDist2 + RightDist1))
836         Записывает в bCanRemoveRight значение false
838       Иначе
840         Записывает в bCanRemoveLeft значение false
844     Если (bCanRemoveLeft)
846       Записывает в Portals[Index].Left значение Portals[Index + 1].Left
847       Обновляет Portals[Index].bIsPathCorner операцией |= с Portals[Index + 1].bIsPathCorner
848       Вызывает Portals.RemoveAt(Index+1)
850     Иначе
850       Если (bCanRemoveRight)
852         Записывает в Portals[Index].Right значение Portals[Index + 1].Right
853         Обновляет Portals[Index].bIsPathCorner операцией |= с Portals[Index + 1].bIsPathCorner
854         Вызывает Portals.RemoveAt(Index+1)
```

<a id="sym-699075"></a>

## UE::NavCorridor::Private::SimplifyConvexPortals

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 877 · function

```
void UE::NavCorridor::Private::SimplifyConvexPortals(TArray<FNavCorridorPortal> & Portals,const FVector::FReal StraightThreshold,const FVector::FReal SmallSectorThreshold,const FVector::FReal LargeSectorThreshold)
```

AST · строки 877–935

```
879 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_SimplifyConvexPortals)
881 Операция — using FReal = FVector::FReal;
883 Цикл — for (int32 Index = 1; Index < Portals.Num() - 1; Index++)
885   Объявляет — FNavCorridorPortal& Portal0 = Portals[Index - 1];
886   Объявляет — const FNavCorridorPortal& Portal1 = Portals[Index];
887   Объявляет — FNavCorridorPortal& Portal2 = Portals[Index + 1];
890   Если (Portal1.bIsPinnedLocation)
892     Переходит к следующей итерации — continue;
895   Объявляет — const FReal ApproxPortalDistance02 = ApproxDistanceSegmentSegment(Portal0.Left, Portal0.Right, Portal2.Left, Portal2.Right);
896   Если (ApproxPortalDistance02 > LargeSectorThreshold)
898     Переходит к следующей итерации — continue;
902   Объявляет — const FReal LeftDist = UE::AI::SignedDistancePointLine2D(Portal1.Left, Portal0.Left, Portal2.Left);
903   Объявляет — const FReal RightDist = -UE::AI::SignedDistancePointLine2D(Portal1.Right, Portal0.Right, Portal2.Right);
905   Объявляет — const bool bLeftInBounds = LeftDist > -StraightThreshold;
906   Объявляет — const bool bRightInBounds = RightDist > -StraightThreshold;
908   Объявляет — const bool bLeftConvex = LeftDist < ConvexEpsilon;
909   Объявляет — const bool bRightConvex = RightDist < ConvexEpsilon;
911   Если (bLeftConvex && bRightConvex)
913     Если ((ApproxPortalDistance02 < SmallSectorThreshold) || (bLeftInBounds && bRightInBounds))
916       Если (Portal1.bIsPathCorner)
918         Объявляет — const FReal ApproxPortalDistance01 = ApproxDistanceSegmentSegment(Portal0.Left, Portal0.Right, Portal1.Left, Portal1.Right);
919         Объявляет — const FReal ApproxPortalDistance12 = ApproxDistanceSegmentSegment(Portal1.Left, Portal1.Right, Portal2.Left, Portal2.Right);
920         Если (ApproxPortalDistance01 < ApproxPortalDistance12)
922           Обновляет Portal0.bIsPathCorner операцией |= с Portal1.bIsPathCorner
924         Иначе
926           Обновляет Portal2.bIsPathCorner операцией |= с Portal1.bIsPathCorner
930       Вызывает Portals.RemoveAt(Index)
931       Операция — Index--
```

<a id="sym-699076"></a>

## UE::NavCorridor::Private::SimplifyConcavePortals

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 953 · function

```
void UE::NavCorridor::Private::SimplifyConcavePortals(TArray<FNavCorridorPortal> & Portals,const FVector::FReal StraightThreshold,const FVector::FReal LargeSectorThreshold)
```

AST · строки 953–1055

```
955 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_SimplifyConcavePortals)
957 Операция — using FReal = FVector::FReal;
959 Объявляет — const FReal ConcaveStraightThreshold = StraightThreshold * 0.5;
961 Цикл — for (int32 Index = 1; Index < Portals.Num() - 1; Index++)
963   Объявляет — FNavCorridorPortal& Portal0 = Portals[Index - 1];
964   Объявляет — FNavCorridorPortal& Portal1 = Portals[Index];
965   Объявляет — FNavCorridorPortal& Portal2 = Portals[Index + 1];
968   Если (Portal1.bIsPinnedLocation)
970     Переходит к следующей итерации — continue;
973   Объявляет — const FReal ApproxPortalDistance02 = ApproxDistanceSegmentSegment(Portal0.Left, Portal0.Right, Portal2.Left, Portal2.Right);
974   Если (ApproxPortalDistance02 > LargeSectorThreshold)
976     Переходит к следующей итерации — continue;
979   Объявляет — const FReal LeftDist = UE::AI::SignedDistancePointLine2D(Portal1.Left, Portal0.Left, Portal2.Left);
980   Объявляет — const FReal RightDist = -UE::AI::SignedDistancePointLine2D(Portal1.Right, Portal0.Right, Portal2.Right);
982   Объявляет — const bool bLeftConvex = LeftDist < ConvexEpsilon;
983   Объявляет — const bool bRightConvex = RightDist < ConvexEpsilon;
988   Если (bLeftConvex || bRightConvex)
990     Объявляет — const bool bCanFlattenLeft = !bLeftConvex && bRightConvex && LeftDist < ConcaveStraightThreshold && RightDist > -StraightThreshold;
991     Объявляет — const bool bCanFlattenRight = !bRightConvex && bLeftConvex && RightDist < ConcaveStraightThreshold && LeftDist > -StraightThreshold;
993     Если (bCanFlattenLeft || bCanFlattenRight)
995       Если (bCanFlattenLeft)
998         Объявляет — FReal Temp = 0.0, T0 = 0.0, T2 = 0.0;
999         Объявляет — const FVector Dir = Portal2.Left - Portal0.Left;
1000         Вызывает UE::AI::IntersectLineLine2D(Portal1.Left, Portal1.Left + Dir, Portal0.Left, Portal0.Right, Temp, T0)
1001         Вызывает UE::AI::IntersectLineLine2D(Portal1.Left, Portal1.Left + Dir, Portal2.Left, Portal2.Right, Temp, T2)
1003         Если (bUseSimplifyConcavePortalsFix && (T0 < 0 || T2 < 0 || T0 > 1 || T2 > 1))
1006           Переходит к следующей итерации — continue;
1009         Объявляет — const FVector AdjustedLeft0 = FMath::Lerp(Portal0.Left, Portal0.Right, T0);
1010         Объявляет — const FVector AdjustedLeft2 = FMath::Lerp(Portal2.Left, Portal2.Right, T2);
1012         Записывает в Portal0.Left значение AdjustedLeft0
1013         Записывает в Portal2.Left значение AdjustedLeft2
1015       Иначе
1018         Объявляет — FReal Temp = 0.0, T0 = 0.0, T2 = 0.0;
1019         Объявляет — const FVector Dir = Portal2.Right - Portal0.Right;
1020         Вызывает UE::AI::IntersectLineLine2D(Portal1.Right, Portal1.Right + Dir, Portal0.Left, Portal0.Right, Temp, T0)
1021         Вызывает UE::AI::IntersectLineLine2D(Portal1.Right, Portal1.Right + Dir, Portal2.Left, Portal2.Right, Temp, T2)
1023         Если (bUseSimplifyConcavePortalsFix && (T0 < 0 || T2 < 0 || T0 > 1 || T2 > 1))
1026           Переходит к следующей итерации — continue;
1029         Объявляет — const FVector AdjustedRight0 = FMath::Lerp(Portal0.Left, Portal0.Right, T0);
1030         Объявляет — const FVector AdjustedRight2 = FMath::Lerp(Portal2.Left, Portal2.Right, T2);
1032         Записывает в Portal0.Right значение AdjustedRight0
1033         Записывает в Portal2.Right значение AdjustedRight2
1037       Если (Portal1.bIsPathCorner)
1039         Объявляет — const FReal ApproxPortalDistance01 = ApproxDistanceSegmentSegment(Portal0.Left, Portal0.Right, Portal1.Left, Portal1.Right);
1040         Объявляет — const FReal ApproxPortalDistance12 = ApproxDistanceSegmentSegment(Portal1.Left, Portal1.Right, Portal2.Left, Portal2.Right);
1041         Если (ApproxPortalDistance01 < ApproxPortalDistance12)
1043           Обновляет Portal0.bIsPathCorner операцией |= с Portal1.bIsPathCorner
1045         Иначе
1047           Обновляет Portal2.bIsPathCorner операцией |= с Portal1.bIsPathCorner
1051       Вызывает Portals.RemoveAt(Index)
```

<a id="sym-699077"></a>

## UE::NavCorridor::Private::InterpolateInBetweenLocations

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1064 · function

```
void UE::NavCorridor::Private::InterpolateInBetweenLocations(TArrayView<FNavCorridorPortal> Portals,const int32 StartIndex,const int32 EndIndex)
```

AST · строки 1064–1080

```
1066 Операция — using FReal = FVector::FReal;
1068 Объявляет — const FVector PrevLocation = Portals[StartIndex].Location;
1069 Объявляет — const FVector CurrLocation = Portals[EndIndex].Location;
1071 Цикл — for (int32 MidIndex = StartIndex + 1; MidIndex < EndIndex; MidIndex++)
1073   Объявляет — FNavCorridorPortal& MidPortal = Portals[MidIndex];
1074   Объявляет — FReal SegT, MidPortalT;
1075   Если (UE::AI::IntersectLineLine2D(PrevLocation, CurrLocation, MidPortal.Left, MidPortal.Right, SegT, MidPortalT))
1077     Записывает в MidPortal.Location значение FMath::Lerp(MidPortal.Left, MidPortal.Right, FMath::Clamp(MidPortalT, 0.0f, 1.0f))
```

<a id="sym-699078"></a>

## UE::NavCorridor::Private::GetPortalLeftRightWithOffset

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1090 · function

```
void UE::NavCorridor::Private::GetPortalLeftRightWithOffset(const FNavCorridorPortal & Portal,const float OffsetWidth,FVector & OutOffsettedLeft,FVector & OutOffsettedRight)
```

AST · строки 1090–1117

```
1092 Операция — using FReal = FVector::FReal;
1094 Если (OffsetWidth <= UE_KINDA_SMALL_NUMBER)
1096   Записывает в OutOffsettedLeft значение Portal.Left
1097   Записывает в OutOffsettedRight значение Portal.Right
1098   Завершает вызов без значения
1101 Объявляет — const FVector PortalDirection = Portal.Right - Portal.Left;
1102 Объявляет — const FReal PortalWidthSquared = PortalDirection.SizeSquared2D();
1103 Объявляет — const FReal TwoOffsetSquared = (2.0f * OffsetWidth) * (2.0f * OffsetWidth);
1104 Если (PortalWidthSquared < TwoOffsetSquared)
1106   Объявляет — const FVector Middle = Portal.Left + 0.5 * PortalDirection;
1107   Записывает в OutOffsettedLeft значение Middle
1108   Записывает в OutOffsettedRight значение Middle
1110 Иначе
1112   Объявляет — const FReal PortalWidth = FMath::Sqrt(PortalWidthSquared);
1113   Объявляет — const FVector Offset = (PortalDirection / PortalWidth) * OffsetWidth;
1114   Записывает в OutOffsettedLeft значение Portal.Left + Offset
1115   Записывает в OutOffsettedRight значение Portal.Right - Offset
```

<a id="sym-699079"></a>

## UE::NavCorridor::Private::StringPull

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1127 · function

```
void UE::NavCorridor::Private::StringPull(TArrayView<FNavCorridorPortal> Portals,const int32 StartIndex,const int32 EndIndex,const float OffsetFromBoundaries)
```

AST · строки 1127–1212

```
1129 Вызывает check(Portals.IsValidIndex(StartIndex))
1130 Вызывает check(Portals.IsValidIndex(EndIndex))
1131 Вызывает check(StartIndex <= EndIndex)
1133 Объявляет — FVector PortalApex = Portals[StartIndex].Location;
1134 Объявляет — FVector PortalLeft;
1135 Объявляет — FVector PortalRight;
1136 Вызывает GetPortalLeftRightWithOffset(Portals[StartIndex], OffsetFromBoundaries, PortalLeft, PortalRight)
1138 Объявляет — int32 ApexIndex = StartIndex;
1139 Объявляет — int32 LeftIndex = StartIndex;
1140 Объявляет — int32 RightIndex = StartIndex;
1142 Цикл — for (int32 Index = StartIndex + 1; Index <= EndIndex; Index++)
1144   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[Index];
1145   Объявляет — FVector Left;
1146   Объявляет — FVector Right;
1147   Если (Index == EndIndex || CurrPortal.bIsPinnedLocation)
1149     Записывает в Left значение CurrPortal.Location
1150     Записывает в Right значение CurrPortal.Location
1152   Иначе
1154     Вызывает GetPortalLeftRightWithOffset(Portals[Index], OffsetFromBoundaries, Left, Right)
1157   Если (UE::AI::TriArea2D(PortalApex, PortalRight, Right) >= 0.0)
1159     Если (PortalApex.Equals(PortalRight) || UE::AI::TriArea2D(PortalApex, PortalLeft, Right) < 0.0)
1162       Записывает в PortalRight значение Right
1163       Записывает в RightIndex значение Index
1165     Иначе
1168       Записывает в Portals[LeftIndex].Location значение PortalLeft
1169       Записывает в Portals[LeftIndex].bIsPathCorner значение true
1170       Вызывает InterpolateInBetweenLocations(Portals, ApexIndex, LeftIndex)
1172       Записывает в PortalApex значение PortalLeft
1173       Записывает в ApexIndex значение LeftIndex
1175       Записывает в PortalLeft значение PortalApex
1176       Записывает в PortalRight значение PortalApex
1177       Записывает в LeftIndex значение ApexIndex
1178       Записывает в RightIndex значение ApexIndex
1180       Записывает в Index значение ApexIndex
1181       Переходит к следующей итерации — continue;
1184   Если (UE::AI::TriArea2D(PortalApex, PortalLeft, Left) <= 0.0)
1186     Если (PortalApex.Equals(PortalLeft) || UE::AI::TriArea2D(PortalApex, PortalRight, Left) > 0.0)
1189       Записывает в PortalLeft значение Left
1190       Записывает в LeftIndex значение Index
1192     Иначе
1195       Записывает в Portals[RightIndex].Location значение PortalRight
1196       Записывает в Portals[RightIndex].bIsPathCorner значение true
1197       Вызывает InterpolateInBetweenLocations(Portals, ApexIndex, RightIndex)
1199       Записывает в PortalApex значение PortalRight
1200       Записывает в ApexIndex значение RightIndex
1202       Записывает в PortalLeft значение PortalApex
1203       Записывает в PortalRight значение PortalApex
1204       Записывает в LeftIndex значение ApexIndex
1205       Записывает в RightIndex значение ApexIndex
1207       Записывает в Index значение ApexIndex
1208       Переходит к следующей итерации — continue;
```

<a id="sym-699080"></a>

## UE::NavCorridor::Private::ProjectLocationOnPortal

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1215 · function

```
void UE::NavCorridor::Private::ProjectLocationOnPortal(FNavCorridorPortal & InOutPortal)
```

AST · строки 1215–1219

```
1217 Объявляет — const double LocationU = UE::AI::ProjectPointOnSegment2D(InOutPortal.Location, InOutPortal.Left, InOutPortal.Right);
1218 Записывает в InOutPortal.Location значение FMath::Lerp(InOutPortal.Left, InOutPortal.Right, LocationU)
```

<a id="sym-699081"></a>

## UE::NavCorridor::Private::FindForwardVisibility

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1228 · function

```
FVector2D UE::NavCorridor::Private::FindForwardVisibility(TArrayView<FNavCorridorPortal> Portals,const int32 StartIndex,const int32 EndIndex)
```

AST · строки 1228–1265

```
1230 Операция — using FReal = FVector::FReal;
1232 Объявляет — const FVector Apex = Portals[StartIndex].Location;
1233 Объявляет — FVector Left = Portals[StartIndex].Left;
1234 Объявляет — FVector Right = Portals[StartIndex].Right;
1235 Цикл — for (int32 Index = StartIndex + 1; Index <= EndIndex; Index++)
1237   Объявляет — FNavCorridorPortal& CurrPortal = Portals[Index];
1238   Если (UE::AI::TriArea2D(Apex, Right, CurrPortal.Right) >= 0.0)
1240     Записывает в Right значение CurrPortal.Right
1243   Если (UE::AI::TriArea2D(Apex, Left, CurrPortal.Left) <= 0.0)
1245     Записывает в Left значение CurrPortal.Left
1249 Объявляет — const FNavCorridorPortal& EndPortal = Portals[EndIndex];
1251 Объявляет — FVector2D Result(0.0, 1.0);
1252 Объявляет — FReal TA, TB;
1254 Если (UE::AI::IntersectLineLine2D(EndPortal.Left, EndPortal.Right, Apex, Left, TA, TB))
1256   Записывает в Result.X значение FMath::Clamp(TA, 0.0, 1.0)
1259 Если (UE::AI::IntersectLineLine2D(EndPortal.Left, EndPortal.Right, Apex, Right, TA, TB))
1261   Записывает в Result.Y значение FMath::Clamp(TA, 0.0, 1.0)
1264 Возвращает Result
```

<a id="sym-699082"></a>

## UE::NavCorridor::Private::FindBackwardVisibility

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1274 · function

```
FVector2D UE::NavCorridor::Private::FindBackwardVisibility(TArrayView<FNavCorridorPortal> Portals,const int32 StartIndex,const int32 EndIndex)
```

AST · строки 1274–1312

```
1276 Операция — using FReal = FVector::FReal;
1279 Объявляет — const FVector Apex = Portals[EndIndex].Location;
1280 Объявляет — FVector Left = Portals[EndIndex].Left;
1281 Объявляет — FVector Right = Portals[EndIndex].Right;
1282 Цикл — for (int32 Index = EndIndex - 1; Index >= StartIndex; Index--)
1284   Объявляет — FNavCorridorPortal& CurrPortal = Portals[Index];
1285   Если (UE::AI::TriArea2D(Apex, Right, CurrPortal.Right) <= 0.0)
1287     Записывает в Right значение CurrPortal.Right
1290   Если (UE::AI::TriArea2D(Apex, Left, CurrPortal.Left) >= 0.0)
1292     Записывает в Left значение CurrPortal.Left
1296 Объявляет — const FNavCorridorPortal& StartPortal = Portals[StartIndex];
1298 Объявляет — FVector2D Result(0.0, 1.0);
1299 Объявляет — FReal TA, TB;
1301 Если (UE::AI::IntersectLineLine2D(StartPortal.Left, StartPortal.Right, Apex, Left, TA, TB))
1303   Записывает в Result.X значение FMath::Clamp(TA, 0.0, 1.0)
1306 Если (UE::AI::IntersectLineLine2D(StartPortal.Left, StartPortal.Right, Apex, Right, TA, TB))
1308   Записывает в Result.Y значение FMath::Clamp(TA, 0.0, 1.0)
1311 Возвращает Result
```

<a id="sym-699083"></a>

## UE::NavCorridor::Private::FindNextCorner

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1320 · function

```
int32 UE::NavCorridor::Private::FindNextCorner(TArrayView<FNavCorridorPortal> Portals,const int32 StartIndex)
```

AST · строки 1320–1330

```
1322 Цикл — for (int32 Index = StartIndex + 1; Index < Portals.Num(); Index++)
1324   Если (Portals[Index].bIsPathCorner)
1326     Возвращает Index
1329 Возвращает INDEX_NONE
```

<a id="sym-699084"></a>

## FNavCorridorParams::ToString

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1339 · function

```
FString FNavCorridorParams::ToString() const
```

AST · строки 1339–1352

```
1341 Возвращает FString::Printf(TEXT("Width: %.1f, PathOffsetFromBoundaries: %.1f, ObstacleTaperAngle: %.1f, SmallSectorThreshold %.1f, " "LargeSectorThreshold: %.1f, SimplifyEdgeThreshold: %.1f, bSimplifyFlipPortals: %i, bSimplifyConvexPortals: %i, bSimplifyConcavePortals: %i"), Width, PathOffsetFromBoundaries, ObstacleTaperAngle, SmallSectorThreshold, LargeSectorThreshold, SimplifyEdgeThreshold, bSimplifyFlipPortals, bSimplifyConvexPortals, bSimplifyConcavePortals)
```

<a id="sym-699085"></a>

## FNavCorridor::Reset

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1360 · function

```
void FNavCorridor::Reset()
```

Передаёт управление Portals.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1360–1363

```
1362 Вызывает Portals.Reset()
```

<a id="sym-699086"></a>

## FNavCorridor::BuildFromPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1365 · function

```
void FNavCorridor::BuildFromPath(const FNavigationPath & Path,FSharedConstNavQueryFilter NavQueryFilter,const FNavCorridorParams & Params)
```

AST · строки 1365–1374

```
1367 Если (Path.GetPathPoints().Num() < 2)
1369   Вызывает Reset()
1370   Завершает вызов без значения
1373 Вызывает BuildFromPathPoints(Path, Path.GetPathPoints(), 0, NavQueryFilter, Params)
```

<a id="sym-699087"></a>

## FNavCorridor::BuildFromPathPoints

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1376 · function

```
void FNavCorridor::BuildFromPathPoints(const FNavigationPath & Path,TConstArrayView<FNavPathPoint> PathPoints,const int32 PathPointBaseIndex,FSharedConstNavQueryFilter NavQueryFilter,const FNavCorridorParams & Params)
```

AST с фрагментами · строки 1376–1551

```
1379 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_BuildFromPath)
1381 Если (PathPoints.Num() < 2)
1383   Вызывает Reset()
1384   Завершает вызов без значения
1387 Объявляет — const ANavigationData* NavData = Path.GetNavigationDataUsed();
1388 Вызывает check(NavData)
1390 Операция — using FReal = FVector::FReal;
1392 Вызывает Reset()
1395 Объявляет — TArray<FVector> SegmentDirs;
1396 Объявляет — TArray<FVector> SegmentLefts;
1397 Объявляет — TArray<FNavCorridorPortal> InitialPortals;
1399 Вызывает SegmentDirs.Reserve(PathPoints.Num() - 1)
1400 Вызывает SegmentLefts.Reserve(PathPoints.Num() - 1)
1401 Вызывает InitialPortals.Reserve(PathPoints.Num())
1403 Вызывает UE::NavCorridor::Private::CalculateSegmentDirections(PathPoints, SegmentDirs, SegmentLefts)
1404 Вызывает UE::NavCorridor::Private::CalculateCorridorPortals(PathPoints, Params.PinnedPointsIndices, SegmentLefts, Params.Width, InitialPortals)
1406 Объявляет — const FReal TaperLength = FMath::Tan(FMath::DegreesToRadians(Params.ObstacleTaperAngle)) * Params.Width;
1408 Вызывает check(InitialPortals.Num() == PathPoints.Num())
1410 Объявляет — TArray<FVector> Edges;
1411 Вызывает Edges.Reserve(20)
1413 Объявляет — const UObject* PathQuerier = Path.GetQuerier();
1414 Цикл — for (int32 PortalIndex = 0; PortalIndex < InitialPortals.Num() - 1; PortalIndex++)
1416   Объявляет — FNavCorridorPortal& CurrPortal = InitialPortals[PortalIndex];
1417   Объявляет — FNavCorridorPortal& NextPortal = InitialPortals[PortalIndex + 1];
1421   Объявляет — TArray<FVector, TInlineAllocator<4>> Quad;
1422   Вызывает Quad.Add(CurrPortal.Left)
1423   Вызывает Quad.Add(CurrPortal.Right)
1424   Вызывает Quad.Add(NextPortal.Right)
1425   Вызывает Quad.Add(NextPortal.Left)
1429   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(NavCorridor_FindOverlappingEdges)
1431   Вызывает Edges.Reset()
1432   Вызывает NavData->GetPathSegmentBoundaryEdges(Path, PathPoints[PortalIndex], PathPoints[PortalIndex+1], Quad, Edges, 0.1f, NavQueryFilter)
1434   Ветка препроцессора — #if ENABLE_VISUAL_LOG
1435     Если (UE::NavCorridor::Private::bEnableNavCorridorVLog)
1437       Объявляет — const FColor RandomColor = FLinearColor::MakeFromHSV8(FRandomStream(PortalIndex).FRandRange(0, 255.0), 196, 196).ToFColor(false).WithAlpha(128);
1438       Вызывает UE_VLOG_CONVEXPOLY(PathQuerier, LogNavCorridorQuads, Log, TArray<FVector>(Quad), RandomColor, TEXT_EMPTY)
1439       Цикл — for (int32 Index = 0; Index < Edges.Num(); Index += 2)
1441         Объявляет — const FVector PolyOffset(0, 0, 15);
1442         Вызывает UE_VLOG_ARROW(PathQuerier, LogNavCorridorEdges, Log, Edges[Index] + PolyOffset, Edges[Index + 1] + PolyOffset, FColor::Black, TEXT_EMPTY)
1451   Объявляет — TArray<UE::NavCorridor::Private::FUVSegment> LeftUVSegments;
1452   Объявляет — TArray<UE::NavCorridor::Private::FUVSegment> RightUVSegments;
1454   Объявляет — const FVector SegBasePos = PathPoints[PortalIndex].Location;
1455   Объявляет — const FVector SegLeft = SegmentLefts[PortalIndex];
1456   Объявляет — const FVector SegDir = SegmentDirs[PortalIndex];
1458   Вызывает UE::NavCorridor::Private::ClipEdgesToSector(PathQuerier, SegBasePos, SegDir, SegLeft, Quad, Edges, LeftUVSegments, RightUVSegments)
1461   Объявляет — TArray<FVector2d> LeftUVPoints;
1462   Объявляет — TArray<FVector2d> RightUVPoints;
1464   Объявляет — const FReal LeftSideDistance = FVector::Distance(CurrPortal.Left, NextPortal.Left);
1465   Объявляет — const FReal RightSideDistance = FVector::Distance(CurrPortal.Right, NextPortal.Right);
1466   Объявляет — const FReal LeftSlopeOffsetV = LeftSideDistance > UE_KINDA_SMALL_NUMBER ? (TaperLength / LeftSideDistance) : 0.0;
1467   Объявляет — const FReal RightSlopeOffsetV = RightSideDistance > UE_KINDA_SMALL_NUMBER ? (TaperLength / RightSideDistance) : 0.0;
1469   Вызывает UE::NavCorridor::Private::AddTaperSegments(LeftUVSegments, 0.0, LeftSlopeOffsetV)
1470   Вызывает UE::NavCorridor::Private::AddTaperSegments(RightUVSegments, 1.0, RightSlopeOffsetV)
1473   Вызывает UE::NavCorridor::Private::CalculateHullPolyline(LeftUVSegments, 0.0, Quad, LeftUVPoints)
1474   Вызывает UE::NavCorridor::Private::CalculateHullPolyline(RightUVSegments, 1.0, Quad, RightUVPoints)
1477   Вызывает UE::NavCorridor::Private::DivideHullsIntoPortals(LeftUVPoints, RightUVPoints, Quad, CurrPortal, NextPortal, PathPointBaseIndex + PortalIndex, Portals)
1481 Если (Params.bSimplifyFlipPortals)
1483   Вызывает UE::NavCorridor::Private::SimplifyFlipPortals(Portals, Params.SimplifyEdgeThreshold)
1485 Если (Params.bSimplifyConvexPortals)
1487   Вызывает UE::NavCorridor::Private::SimplifyConvexPortals(Portals, Params.SimplifyEdgeThreshold, Params.SmallSectorThreshold, Params.LargeSectorThreshold)
1489 Если (Params.bSimplifyConcavePortals)
1491   Вызывает UE::NavCorridor::Private::SimplifyConcavePortals(Portals, Params.SimplifyEdgeThreshold, Params.LargeSectorThreshold)
1494 Если (Portals.Num() > 1)
1497   Вызывает UE::NavCorridor::Private::ProjectLocationOnPortal(Portals[0])
1498   Вызывает UE::NavCorridor::Private::ProjectLocationOnPortal(Portals.Last())
1501   Если (Portals.Num() > 2)
1504     Вызывает UE::NavCorridor::Private::StringPull(Portals, 0, Portals.Num() - 1, Params.PathOffsetFromBoundaries)
1508 Ветка препроцессора — #if ENABLE_VISUAL_LOG
1509   Если (UE::NavCorridor::Private::bEnableNavCorridorVLog)
1511     Если (const INavAgentInterface* PathQuerierNavAgent = Cast<const INavAgentInterface>(PathQuerier))
1513       Вызывает UE_VLOG_LOCATION(PathQuerier, LogNavCorridorPath, Log, PathQuerierNavAgent->GetNavAgentLocation(), 20.f, FColor::Green, TEXT_EMPTY)
1517     Цикл — for (int32 PointIndex = 0; PointIndex < PathPoints.Num(); PointIndex++)
1519       Если ((PointIndex + 1) < PathPoints.Num())
1521         Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorPath, Log, PathPoints[PointIndex].Location, PathPoints[PointIndex + 1].Location, FColor(64, 64, 64), 2, TEXT_EMPTY)
1524       Вызывает UE_VLOG_LOCATION(PathQuerier, LogNavCorridorPath, Log, PathPoints[PointIndex].Location, 20.f, FColor::White, TEXT("%d-%d%s"), PointIndex, FNavMeshNodeFlags(PathPoints[PointIndex].Flags).AreaFlags, Params.PinnedPointsIndices.Contains(PointIndex) ? TEXT(" Pinned") : TEXT_EMPTY)
1527     Объявляет — const FVector Offset(0.f, 0.f, 10.f);
1528     Цикл — for (int32 PortalIndex = 0; PortalIndex < Portals.Num(); PortalIndex++)
1530       Объявляет — const FNavCorridorPortal& Portal = Portals[PortalIndex];
1533       Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorPath, Log, Offset + Portal.Left, Offset + Portal.Right, Portal.bIsPathCorner ? FColor::Red : FColor::Orange, Portal.bIsPathCorner ? 2 : 1, TEXT_EMPTY)
1535       Если ((PortalIndex + 1) < Portals.Num())
1538         Объявляет — const FNavCorridorPortal& NextPortal = Portals[PortalIndex + 1];
1539         Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorPath, Log, Offset + Portal.Left, Offset + NextPortal.Left, FColor::Orange, 2, TEXT_EMPTY)
1540         Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorPath, Log, Offset + Portal.Right, Offset + NextPortal.Right, FColor::Orange, 2, TEXT_EMPTY)
1543         Вызывает UE_VLOG_SEGMENT_THICK(PathQuerier, LogNavCorridorPath, Log, Offset + Portal.Location, Offset + NextPortal.Location, FColor(255, 128, 128), 2, TEXT_EMPTY)
1546       Вызывает UE_VLOG_LOCATION(PathQuerier, LogNavCorridorPath, Log, Offset + Portal.Location, 5.f, Portal.bIsPinnedLocation ? FColor(75, 75, 75) : FColor::White, TEXT("%d%s"), PortalIndex, Portal.bIsPinnedLocation ? TEXT(" (Pinned)" : TEXT_EMPTY)
```

<a id="sym-699088"></a>

## FNavCorridor::OffsetPathLocationsFromWalls

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1553 · function

```
void FNavCorridor::OffsetPathLocationsFromWalls(const float Offset,bool bOffsetFirst,bool bOffsetLast)
```

AST · строки 1553–1638

```
1555 Операция — using FReal = FVector::FReal;
1557 Объявляет — int32 PrevCornerIndex = INDEX_NONE;
1559 Цикл — for (int32 PortalIndex = 0; PortalIndex < Portals.Num(); PortalIndex++)
1561   Объявляет — FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1562   Если (CurrPortal.bIsPathCorner)
1564     Объявляет — bool bCanOffset = true;
1565     Если (PortalIndex == 0)
1567       Записывает в bCanOffset значение bOffsetFirst
1569     Иначе
1569       Если (PortalIndex == (Portals.Num() - 1))
1571         Записывает в bCanOffset значение bOffsetLast
1574     Если (bCanOffset)
1589       Объявляет — const FReal PortalWidth = FVector::Distance(CurrPortal.Left, CurrPortal.Right);
1590       Если (PortalWidth > UE_KINDA_SMALL_NUMBER)
1592         Объявляет — FReal LeftVis = 0.0;
1593         Объявляет — FReal RightVis = 1.0;
1596         Если (PrevCornerIndex != INDEX_NONE)
1598           Объявляет — const FVector2D ForwardVis = UE::NavCorridor::Private::FindForwardVisibility(Portals, PrevCornerIndex, PortalIndex);
1599           Записывает в LeftVis значение FMath::Max(LeftVis, ForwardVis.X)
1600           Записывает в RightVis значение FMath::Min(RightVis, ForwardVis.Y)
1603         Объявляет — const int32 NextCornerIndex = UE::NavCorridor::Private::FindNextCorner(Portals, PortalIndex);
1604         Если (NextCornerIndex != INDEX_NONE)
1606           Объявляет — const FVector2D BackwardVis = UE::NavCorridor::Private::FindBackwardVisibility(Portals, PortalIndex, NextCornerIndex);
1607           Записывает в LeftVis значение FMath::Max(LeftVis, BackwardVis.X)
1608           Записывает в RightVis значение FMath::Min(RightVis, BackwardVis.Y)
1611         Объявляет — const FReal OffsetU = Offset / PortalWidth;
1614         Объявляет — FReal LocationU = UE::AI::ProjectPointOnSegment2D(CurrPortal.Location, CurrPortal.Left, CurrPortal.Right);
1615         Если (LocationU < 0.5)
1617           Обновляет LocationU операцией += с OffsetU
1619         Иначе
1621           Обновляет LocationU операцией -= с OffsetU
1623         Записывает в LocationU значение FMath::Clamp(LocationU, LeftVis, RightVis)
1625         Записывает в CurrPortal.Location значение FMath::Lerp(CurrPortal.Left, CurrPortal.Right, LocationU)
1630     Если (PrevCornerIndex != INDEX_NONE)
1632       Вызывает UE::NavCorridor::Private::InterpolateInBetweenLocations(Portals, PrevCornerIndex, PortalIndex)
1635     Записывает в PrevCornerIndex значение PortalIndex
```

<a id="sym-699089"></a>

## FNavCorridor::FindNearestLocationOnPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1640 · function

```
FNavCorridorLocation FNavCorridor::FindNearestLocationOnPath(const FVector Location) const
```

AST · строки 1640–1680

```
1642 Операция — using FReal = FVector::FReal;
1644 Если (Portals.Num() < 2)
1646   Возвращает FNavCorridorLocation()
1649 Объявляет — FReal NearestDistanceSq = MAX_dbl;
1650 Объявляет — FNavCorridorLocation Result;
1652 Цикл — for (int32 PortalIndex = 0; PortalIndex < Portals.Num() - 1; PortalIndex++)
1654   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1655   Объявляет — const FNavCorridorPortal& NextPortal = Portals[PortalIndex + 1];
1661   Объявляет — const FVector2D UV = UE::AI::InvBilinear2DClamped(Location, CurrPortal.Left, CurrPortal.Right, NextPortal.Right, NextPortal.Left);
1662   Объявляет — FVector NearestSectionLocation = UE::AI::Bilinear(UV, CurrPortal.Left, CurrPortal.Right, NextPortal.Right, NextPortal.Left);
1663   Объявляет — const FReal SectionDistanceSq = FVector::DistSquared2D(Location, NearestSectionLocation);
1665   Если (SectionDistanceSq < NearestDistanceSq)
1667     Записывает в NearestDistanceSq значение SectionDistanceSq
1668     Записывает в Result.T значение static_cast<float>(UV.Y)
1669     Записывает в Result.Location значение FMath::Lerp(CurrPortal.Location, NextPortal.Location, Result.T)
1670     Записывает в Result.PortalIndex значение PortalIndex
1672     Если (NearestDistanceSq < UE_KINDA_SMALL_NUMBER)
1674       Выходит из ближайшего цикла или switch — break;
1679 Возвращает Result
```

<a id="sym-699090"></a>

## FNavCorridor::AdvancePathLocation

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1682 · function

```
FNavCorridorLocation FNavCorridor::AdvancePathLocation(const FNavCorridorLocation & PathLocation,const FVector::FReal AdvanceDistance) const
```

AST · строки 1682–1724

```
1684 Операция — using FReal = FVector::FReal;
1686 Если (Portals.Num() < 2 || !PathLocation.IsValid() || AdvanceDistance <= 0.0f)
1688   Возвращает PathLocation
1691 Объявляет — FVector CurrentLocation = PathLocation.Location;
1692 Объявляет — FReal DistanceSoFar = 0.0;
1694 Объявляет — FNavCorridorLocation Result;
1696 Цикл — for (int32 PortalIndex = PathLocation.PortalIndex + 1; PortalIndex < Portals.Num(); PortalIndex++)
1698   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1699   Объявляет — const FReal SectionLength = FVector::Distance(CurrentLocation, CurrPortal.Location);
1700   Если ((DistanceSoFar + SectionLength) > AdvanceDistance)
1702     Записывает в Result.T значение FloatCastChecked<float>((AdvanceDistance - DistanceSoFar) / SectionLength, /* Precision */ 1./256.)
1703     Записывает в Result.Location значение FMath::Lerp(CurrentLocation, CurrPortal.Location, Result.T)
1704     Записывает в Result.PortalIndex значение PortalIndex - 1
1705     Выходит из ближайшего цикла или switch — break;
1707   Обновляет DistanceSoFar операцией += с SectionLength
1708   Записывает в CurrentLocation значение CurrPortal.Location
1711 Если (!Result.IsValid())
1714   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[Portals.Num() - 2];
1715   Объявляет — const FNavCorridorPortal& NextPortal = Portals[Portals.Num() - 1];
1716   Объявляет — const FReal SectionLength = FVector::Distance(NextPortal.Location, CurrPortal.Location);
1717   Объявляет — const FReal LeftoverDistance = AdvanceDistance - DistanceSoFar;
1718   Записывает в Result.PortalIndex значение Portals.Num() - 2
1719   Записывает в Result.T значение static_cast<float>(1. + (LeftoverDistance / SectionLength))
1720   Записывает в Result.Location значение FMath::Lerp(CurrPortal.Location, NextPortal.Location, Result.T)
1723 Возвращает Result
```

<a id="sym-699091"></a>

## FNavCorridor::GetDistanceToEndOfPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1726 · function

```
double FNavCorridor::GetDistanceToEndOfPath(const FNavCorridorLocation & PathLocation) const
```

AST · строки 1726–1747

```
1728 Операция — using FReal = FVector::FReal;
1730 Если (Portals.Num() < 2 || !PathLocation.IsValid())
1732   Возвращает 0.0
1735 Объявляет — FVector CurrentLocation = PathLocation.Location;
1736 Объявляет — FReal DistanceSoFar = 0.0;
1738 Цикл — for (int32 PortalIndex = PathLocation.PortalIndex + 1; PortalIndex < Portals.Num(); PortalIndex++)
1740   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1741   Объявляет — const FReal SectionLength = FVector::Distance(CurrentLocation, CurrPortal.Location);
1742   Обновляет DistanceSoFar операцией += с SectionLength
1743   Записывает в CurrentLocation значение CurrPortal.Location
1746 Возвращает DistanceSoFar
```

<a id="sym-699092"></a>

## FNavCorridor::GetPathDirection

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1749 · function

```
FVector FNavCorridor::GetPathDirection(const FNavCorridorLocation & PathLocation) const
```

AST · строки 1749–1759

```
1751 Операция — using FReal = FVector::FReal;
1753 Если (Portals.Num() < 2 || !PathLocation.IsValid())
1755   Возвращает FVector::ForwardVector
1758 Возвращает (Portals[PathLocation.PortalIndex + 1].Location - Portals[PathLocation.PortalIndex].Location).GetSafeNormal2D()
```

<a id="sym-699093"></a>

## FNavCorridor::ConstrainVisibility

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1761 · function

```
FVector FNavCorridor::ConstrainVisibility(const FNavCorridorLocation & PathLocation,const FVector Source,const FVector Target,const float ForceLookAheadDistance) const
```

AST · строки 1761–1835

```
1763 Операция — using FReal = FVector::FReal;
1765 Если (Portals.Num() < 2 || !PathLocation.IsValid())
1767   Возвращает Source
1770 Объявляет — const FReal SearchDistanceSq = ForceLookAheadDistance > UE_KINDA_SMALL_NUMBER ? FMath::Square(ForceLookAheadDistance) : FVector::DistSquared2D(Source, Target);
1773 Объявляет — bool bLeftDone = false;
1774 Объявляет — bool bRightDone = false;
1775 Объявляет — const FNavCorridorPortal& StartPortal = Portals[PathLocation.PortalIndex + 1];
1776 Объявляет — FVector ResultLeft = StartPortal.Left;
1777 Объявляет — FVector ResultRight = StartPortal.Right;
1778 Объявляет — FReal ResultLeftDistSq = FVector::DistSquared2D(Source, StartPortal.Left);
1779 Объявляет — FReal ResultRightDistSq = FVector::DistSquared2D(Source, StartPortal.Right);
1781 Цикл — for (int32 PortalIndex = PathLocation.PortalIndex + 2; PortalIndex < Portals.Num(); PortalIndex++)
1783   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1785   Объявляет — const FReal LeftDistSq = FVector::DistSquared2D(Source, CurrPortal.Left);
1786   Объявляет — const FReal RightDistSq = FVector::DistSquared2D(Source, CurrPortal.Right);
1788   Обновляет bLeftDone операцией |= с LeftDistSq > SearchDistanceSq
1789   Обновляет bRightDone операцией |= с RightDistSq > SearchDistanceSq
1791   Если (!bLeftDone && UE::AI::TriArea2D(Source, ResultLeft, CurrPortal.Left) <= 0.0)
1793     Записывает в ResultLeft значение CurrPortal.Left
1794     Записывает в ResultLeftDistSq значение LeftDistSq
1797   Если (!bRightDone && UE::AI::TriArea2D(Source, ResultRight, CurrPortal.Right) >= 0.0)
1799     Записывает в ResultRight значение CurrPortal.Right
1800     Записывает в ResultRightDistSq значение RightDistSq
1803   Если (bLeftDone && bRightDone)
1805     Выходит из ближайшего цикла или switch — break;
1810 Если (UE::AI::TriArea2D(Source, ResultLeft, ResultRight) > 0.0)
1812   Если (ResultLeftDistSq < ResultRightDistSq)
1814     Записывает в ResultRight значение ResultLeft
1816   Иначе
1818     Записывает в ResultLeft значение ResultRight
1822 Объявляет — FVector Result = Target;
1824 Если (ResultLeftDistSq < SearchDistanceSq && UE::AI::TriArea2D(Source, ResultLeft, Result) > 0.0f)
1826   Записывает в Result значение ResultLeft
1829 Если (ResultRightDistSq < SearchDistanceSq && UE::AI::TriArea2D(Source, ResultRight, Result) < 0.0f)
1831   Записывает в Result значение ResultRight
1834 Возвращает Result
```

<a id="sym-699094"></a>

## FNavCorridor::HitTest

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridor.cpp, строка 1837 · function

```
bool FNavCorridor::HitTest(const FVector SegmentStart,const FVector SegmentEnd,double & HitT)
```

AST · строки 1837–1871

```
1839 Операция — using FReal = FVector::FReal;
1841 Записывает в HitT значение 1.0
1842 Объявляет — bool bHit = false;
1844 Цикл — for (int32 PortalIndex = 0; PortalIndex < Portals.Num() - 1; PortalIndex++)
1846   Объявляет — const FNavCorridorPortal& CurrPortal = Portals[PortalIndex];
1847   Объявляет — const FNavCorridorPortal& NextPortal = Portals[PortalIndex + 1];
1849   Объявляет — FReal TA, TB;
1851   Если (UE::AI::IntersectLineLine2D(SegmentStart, SegmentEnd, CurrPortal.Left, NextPortal.Left, TA, TB))
1853     Если (TB >= 0.0 && TB <= 1.0 && TA > 0.0 && TA < HitT)
1855       Записывает в HitT значение TA
1856       Записывает в bHit значение true
1860   Если (UE::AI::IntersectLineLine2D(SegmentStart, SegmentEnd, CurrPortal.Right, NextPortal.Right, TA, TB))
1862     Если (TB >= 0.0 && TB <= 1.0 && TA > 0.0 && TA < HitT)
1864       Записывает в HitT значение TA
1865       Записывает в bHit значение true
1870 Возвращает bHit
```

<a id="sym-699095"></a>

## FNavCorridorModule::StartupModule

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorModule.cpp, строка 8 · function

```
void FNavCorridorModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-699096"></a>

## FNavCorridorModule::ShutdownModule

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorModule.cpp, строка 12 · function

```
void FNavCorridorModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-699097"></a>

## UNavCorridorTestingComponent::UNavCorridorTestingComponent

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 11 · function

```
UNavCorridorTestingComponent::UNavCorridorTestingComponent(const FObjectInitializer & ObjectInitialize)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInitialize)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в bTickInEditor значение true
```

<a id="sym-699098"></a>

## UNavCorridorTestingComponent::PostEditChangeProperty

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 19 · function

```
void UNavCorridorTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–29

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Если (bUpdateParametersFromWidth)
25   Вызывает CorridorParams.SetFromWidth(CorridorParams.Width)
28 Вызывает UpdateTests()
```

<a id="sym-699099"></a>

## UNavCorridorTestingComponent::PostLoad

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 31 · function

```
void UNavCorridorTestingComponent::PostLoad()
```

AST · строки 31–35

```
33 Вызывает Super::PostLoad()
34 Вызывает UpdateTests()
```

<a id="sym-699100"></a>

## UNavCorridorTestingComponent::OnRegister

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 38 · function

```
void UNavCorridorTestingComponent::OnRegister()
```

AST · строки 38–42

```
40 Вызывает Super::OnRegister()
41 Вызывает UpdateTests()
```

<a id="sym-699101"></a>

## UNavCorridorTestingComponent::OnUnregister

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 44 · function

```
void UNavCorridorTestingComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Super::OnUnregister()
```

<a id="sym-699102"></a>

## UNavCorridorTestingComponent::TickComponent

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 49 · function

```
void UNavCorridorTestingComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 49–73

```
51 Объявляет — bool bShouldUpdate = false;
53 Если (bFindCorridorToGoal && !Corridor.IsValid())
55   Записывает в bShouldUpdate значение true
58 Если (bFollowPathOnGoalCorridor && !NearestPathLocation.IsValid())
60   Записывает в bShouldUpdate значение true
63 Если (GoalActor != nullptr && FVector::DistSquared(GoalActor->GetActorLocation(), LastTargetLocation) > FMath::Square(10.0f))
65   Записывает в LastTargetLocation значение GoalActor->GetActorLocation()
66   Записывает в bShouldUpdate значение true
69 Если (bShouldUpdate)
71   Вызывает UpdateTests()
```

<a id="sym-699103"></a>

## UNavCorridorTestingComponent::CalcBounds

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 76 · function

```
FBoxSphereBounds UNavCorridorTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 76–94

```
78 Объявляет — const FVector ActorPosition = LocalToWorld.GetTranslation();
79 Объявляет — FBox NewBounds(ActorPosition, ActorPosition);
81 Если (Path)
83   Объявляет — const TArray<FNavPathPoint>& PathPoints = Path->GetPathPoints();
84   Перебор — for (const FNavPathPoint& Point : PathPoints)
86     Обновляет NewBounds операцией += с Point.Location
91 Записывает в NewBounds значение NewBounds.ExpandBy(CorridorParams.Width * 0.5)
93 Возвращает FBoxSphereBounds(NewBounds)
```

<a id="sym-699104"></a>

## UNavCorridorTestingComponent::UpdateNavData

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 96 · function

```
void UNavCorridorTestingComponent::UpdateNavData()
```

AST · строки 96–112

```
99 Если (NavData != nullptr)
101   Завершает вызов без значения
104 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
105 Если (NavSys == nullptr)
107   Завершает вызов без значения
110 Объявляет — const FVector ActorPosition = GetOwner()->GetActorLocation();
111 Записывает в NavData значение NavSys->GetNavDataForProps(NavAgentProps, ActorPosition)
```

<a id="sym-699105"></a>

## UNavCorridorTestingComponent::UpdateTests

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 114 · function

```
void UNavCorridorTestingComponent::UpdateTests()
```

AST · строки 114–181

```
116 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
118 Вызывает UpdateNavData()
120 Вызывает Corridor.Reset()
121 Записывает в Path значение nullptr
123 Если (NavData == nullptr || NavSys == nullptr)
125   Вызывает MarkRenderStateDirty()
126   Завершает вызов без значения
129 Объявляет — const FVector ActorLocation = GetOwner()->GetActorLocation();
130 Объявляет — const FVector GoalLocation = GoalActor ? GoalActor->GetActorLocation() : ActorLocation;
132 Если (bFindCorridorToGoal)
134   Объявляет — double StartTime = 0, EndTime = 0;
136   Записывает в StartTime значение FPlatformTime::Seconds()
138   Объявляет — const FPathFindingQuery PathQuery(this, *NavData, ActorLocation, GoalLocation, UNavigationQueryFilter::GetQueryFilter(*NavData, this, FilterClass));
139   Объявляет — const FSharedConstNavQueryFilter NavQueryFilter = PathQuery.QueryFilter ? PathQuery.QueryFilter : NavData->GetDefaultQueryFilter();
140   Объявляет — FPathFindingResult PathResult = NavSys->FindPathSync(NavAgentProps, PathQuery);
142   Записывает в Path значение PathResult.Path
144   Записывает в EndTime значение FPlatformTime::Seconds()
146   Записывает в PathfindingTimeUs значение FloatCastChecked<float>((EndTime - StartTime) * 1000000.0, UE::LWC::DefaultFloatPrecision)
148   Записывает в StartTime значение FPlatformTime::Seconds()
150   Если (PathResult.IsSuccessful())
152     Вызывает PathResult.Path->RemoveOverlappingPoints(FNavCorridor::OverlappingPointTolerance)
153     Вызывает Corridor.BuildFromPath(*Path, NavQueryFilter, CorridorParams)
154     Вызывает Corridor.OffsetPathLocationsFromWalls(PathOffset)
157   Записывает в EndTime значение FPlatformTime::Seconds()
158   Записывает в CorridorTimeUs значение FloatCastChecked<float>((EndTime - StartTime) * 1000000.0, UE::LWC::DefaultFloatPrecision)
161 Если (bFollowPathOnGoalCorridor)
163   Объявляет — const UNavCorridorTestingComponent* GoalComp = this;
164   Если (const UNavCorridorTestingComponent* Comp = GoalActor->FindComponentByClass<UNavCorridorTestingComponent>())
166     Записывает в GoalComp значение Comp
169   Вызывает NearestPathLocation.Reset()
170   Вызывает LookAheadPathLocation.Reset()
172   Если (GoalComp->Corridor.IsValid())
174     Записывает в NearestPathLocation значение GoalComp->Corridor.FindNearestLocationOnPath(ActorLocation)
175     Записывает в LookAheadPathLocation значение GoalComp->Corridor.AdvancePathLocation(NearestPathLocation, FollowLookAheadDistance)
176     Записывает в ClampedLookAheadLocation значение GoalComp->Corridor.ConstrainVisibility(NearestPathLocation, ActorLocation, LookAheadPathLocation.Location)
180 Вызывает MarkRenderStateDirty()
```

<a id="sym-699106"></a>

## UNavCorridorTestingComponent::CreateDebugSceneProxy

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 185 · function

```
FDebugRenderSceneProxy * UNavCorridorTestingComponent::CreateDebugSceneProxy()
```

AST · строки 185–286

```
187 Операция — class FNavCorridorDebugRenderSceneProxy : public FDebugRenderSceneProxy { public: FNavCorridorDebugRenderSceneProxy(const UPrimitiveComponent* InComponent) : FDebugRenderSceneProxy(InComponent) { } virtual SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; Result.bDrawRelevance = IsShown(View); Result.bDynamicRelevance = true; // ideally the TranslucencyRelevance should be filled out by the material, here we do it conservative Result.bSeparateTranslucency = Result.bNormalTranslucency = IsShown(View) && GIsEditor; return Result; } }
212 Объявляет — FNavCorridorDebugRenderSceneProxy* DebugProxy = new FNavCorridorDebugRenderSceneProxy(this);
213 Вызывает check(DebugProxy)
215 Объявляет — const FVector ActorPosition = GetOwner()->GetActorLocation();
217 Вызывает DebugProxy->Spheres.Add(FDebugRenderSceneProxy::FSphere(50.0f, ActorPosition, FColor::Green))
220 Если (Path)
222   Объявляет — const TArray<FNavPathPoint>& PathPoints = Path->GetPathPoints();
223   Цикл — for (int32 PointIndex = 0; PointIndex < PathPoints.Num(); PointIndex++)
225     Объявляет — const FNavPathPoint& PathPoint = PathPoints[PointIndex];
227     Если ((PointIndex + 1) < PathPoints.Num())
229       Объявляет — const FNavPathPoint& NextPathPoint = PathPoints[PointIndex + 1];
230       Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(PathPoint.Location, NextPathPoint.Location, FColor(64,64,64), 2.f))
233     Вызывает DebugProxy->Texts.Add(FDebugRenderSceneProxy::FText3d(FString::Printf(TEXT("%d-%d"), PointIndex, FNavMeshNodeFlags(Path->GetPathPoints()[PointIndex].Flags).AreaFlags), PathPoint.Location, FColor::White))
238 Если (Corridor.IsValid())
240   Объявляет — const FVector Offset(0,0,10);
242   Цикл — for (int32 PortalIndex = 0; PortalIndex < Corridor.Portals.Num(); PortalIndex++)
244     Объявляет — const FNavCorridorPortal& Portal = Corridor.Portals[PortalIndex];
247     Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(Offset + Portal.Left, Offset + Portal.Right, Portal.bIsPathCorner ? FColor::Red : FColor::Orange, Portal.bIsPathCorner ? 2.0f : 1.f))
249     Если ((PortalIndex + 1) < Corridor.Portals.Num())
252       Объявляет — const FNavCorridorPortal& NextPortal = Corridor.Portals[PortalIndex+1];
253       Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(Offset + Portal.Left, Offset + NextPortal.Left, FColor::Orange, 2.f))
254       Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(Offset + Portal.Right, Offset + NextPortal.Right, FColor::Orange, 2.f))
257       Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine(Offset + Portal.Location, Offset + NextPortal.Location, FColor(255,128,128), 2.f))
262 Если (NearestPathLocation.IsValid())
264   Объявляет — const FVector Offset(0,0,5);
267   Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( ActorPosition + Offset, NearestPathLocation.Location + Offset, FColor::Red, 1.0f))
268   Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( NearestPathLocation.Location, NearestPathLocation.Location + Offset, FColor::Red, 2.0f))
270   Если (LookAheadPathLocation.IsValid())
272     Объявляет — const FVector Offset2(0,0,15);
275     Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( NearestPathLocation.Location + Offset2, LookAheadPathLocation.Location + Offset2, FColor::Blue, 2.0f))
276     Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( LookAheadPathLocation.Location, LookAheadPathLocation.Location + Offset2, FColor::Blue, 2.0f))
279     Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( ClampedLookAheadLocation, ClampedLookAheadLocation + Offset2, FColor::Magenta, 1.0f))
280     Вызывает DebugProxy->Lines.Add(FDebugRenderSceneProxy::FDebugLine( ActorPosition + Offset2, ClampedLookAheadLocation + Offset2, FColor::Magenta, 2.0f))
285 Возвращает DebugProxy
```

<a id="sym-699107"></a>

## UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::FNavCorridorDebugRenderSceneProxy

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 190 · function

```
UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::FNavCorridorDebugRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 190–193

```
191 Инициализирует — : FDebugRenderSceneProxy(InComponent)
192 Пустое тело функции.
```

<a id="sym-699108"></a>

## UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::GetTypeHash

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 195 · function

```
SIZE_T UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::GetTypeHash() const
```

AST · строки 195–199

```
197 Объявляет — static size_t UniquePointer;
198 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-699109"></a>

## UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::GetViewRelevance

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 201 · function

```
FPrimitiveViewRelevance UNavCorridorTestingComponent::CreateDebugSceneProxy::FNavCorridorDebugRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 201–209

```
203 Объявляет — FPrimitiveViewRelevance Result;
204 Записывает в Result.bDrawRelevance значение IsShown(View)
205 Записывает в Result.bDynamicRelevance значение true
207 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View) && GIsEditor
208 Возвращает Result
```

<a id="sym-699110"></a>

## ANavCorridorTestingActor::ANavCorridorTestingActor

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 289 · function

```
ANavCorridorTestingActor::ANavCorridorTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 289–296

```
290 Инициализирует — : Super(ObjectInitializer)
292 Записывает в DebugComp значение CreateDefaultSubobject<UNavCorridorTestingComponent>(TEXT("NavCorridorTestingComponent"))
293 Записывает в RootComponent значение DebugComp
295 Вызывает SetCanBeDamaged(false)
```

<a id="sym-699111"></a>

## ANavCorridorTestingActor::PostEditMove

Plugins/Runtime/NavCorridor/Source/NavCorridor/Private/NavCorridorTestingComponent.cpp, строка 299 · function

```
void ANavCorridorTestingActor::PostEditMove(bool bFinished)
```

AST · строки 299–305

```
301 Если (DebugComp)
303   Вызывает DebugComp->UpdateTests()
```

<a id="sym-699112"></a>

## FNavCorridorParams::SetFromWidth

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 20 · function

```
void FNavCorridorParams::SetFromWidth(const float InWidth)
```

AST · строки 20–26

```
22 Записывает в Width значение InWidth
23 Записывает в SmallSectorThreshold значение Width * 0.3f
24 Записывает в LargeSectorThreshold значение Width
25 Записывает в SimplifyEdgeThreshold значение Width * 0.1f
```

<a id="sym-699113"></a>

## FNavCorridorParams::ToString

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 68 · prototype

```
UE_API FString FNavCorridorParams::ToString() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699084)

Комментарий исходника

```
Returns a string of the corridor parameters.
```

<a id="sym-699114"></a>

## FNavCorridorLocation::IsValid

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 100 · function

```
bool FNavCorridorLocation::IsValid() const
```

Результат определяет оператор != для левого операнда PortalIndex и правого операнда INDEX_NONE.

AST · строки 100–100

```
100 Возвращает PortalIndex != INDEX_NONE
```

<a id="sym-699115"></a>

## FNavCorridorLocation::Reset

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 102 · function

```
void FNavCorridorLocation::Reset()
```

AST · строки 102–105

```
104 Записывает в *this значение FNavCorridorLocation()
```

<a id="sym-699116"></a>

## FNavCorridor::IsValid

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 124 · function

```
bool FNavCorridor::IsValid() const
```

AST · строки 124–124

```
124 Возвращает Portals.Num() > 1
```

<a id="sym-699117"></a>

## FNavCorridor::Reset

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 127 · prototype

```
UE_API void FNavCorridor::Reset()
```

[Разбор связанной реализации](symbols-0700.md#sym-699085)

Комментарий исходника

```
Resets and empties the corridor.
```

<a id="sym-699118"></a>

## FNavCorridor::BuildFromPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 130 · prototype

```
UE_API void FNavCorridor::BuildFromPath(const FNavigationPath & Path,FSharedConstNavQueryFilter NavQueryFilter,const FNavCorridorParams & Params)
```

[Разбор связанной реализации](symbols-0700.md#sym-699086)

Комментарий исходника

```
Builds the corridor from a given Path.
```

<a id="sym-699119"></a>

## FNavCorridor::BuildFromPathPoints

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 133 · prototype

```
UE_API void FNavCorridor::BuildFromPathPoints(const FNavigationPath & Path,TConstArrayView<FNavPathPoint> PathPoints,const int32 PathPointBaseIndex,FSharedConstNavQueryFilter NavQueryFilter,const FNavCorridorParams & Params)
```

[Разбор связанной реализации](symbols-0700.md#sym-699087)

Комментарий исходника

```
Builds the corridor from a given array of Path points
```

<a id="sym-699120"></a>

## FNavCorridor::OffsetPathLocationsFromWalls

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 136 · prototype

```
UE_API void FNavCorridor::OffsetPathLocationsFromWalls(const float Offset,bool bOffsetFirst=false,bool bOffsetLast=false)
```

[Разбор связанной реализации](symbols-0700.md#sym-699088)

Комментарий исходника

```
Offsets the path locations away from walls.
```

<a id="sym-699121"></a>

## FNavCorridor::FindNearestLocationOnPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 139 · prototype

```
UE_API FNavCorridorLocation FNavCorridor::FindNearestLocationOnPath(const FVector Location) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699089)

Комментарий исходника

```
Finds nearest location on path going through the corridor.
```

<a id="sym-699122"></a>

## FNavCorridor::AdvancePathLocation

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 142 · prototype

```
UE_API FNavCorridorLocation FNavCorridor::AdvancePathLocation(const FNavCorridorLocation & PathLocation,const FVector::FReal AdvanceDistance) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699090)

Комментарий исходника

```
Advances path location along the path that goes through the corridor.
```

<a id="sym-699123"></a>

## FNavCorridor::GetDistanceToEndOfPath

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 145 · prototype

```
UE_API FVector::FReal FNavCorridor::GetDistanceToEndOfPath(const FNavCorridorLocation & PathLocation) const
```

Комментарий исходника

```
@return distance to the end of the path starting from the given the path location.
```

<a id="sym-699124"></a>

## FNavCorridor::GetPathDirection

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 148 · prototype

```
UE_API FVector FNavCorridor::GetPathDirection(const FNavCorridorLocation & PathLocation) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699092)

Комментарий исходника

```
@return direction of the path at given path location.
```

<a id="sym-699125"></a>

## FNavCorridor::ConstrainVisibility

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 151 · prototype

```
UE_API FVector FNavCorridor::ConstrainVisibility(const FNavCorridorLocation & PathLocation,const FVector Source,const FVector Target,const float ForceLookAheadDistance=0.0f) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699093)

Комментарий исходника

```
@return target vector that is visible from Source.
```

<a id="sym-699126"></a>

## FNavCorridor::HitTest

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridor.h, строка 154 · prototype

```
UE_API bool FNavCorridor::HitTest(const FVector SegmentStart,const FVector SegmentEnd,double & HitT)
```

[Разбор связанной реализации](symbols-0700.md#sym-699094)

Комментарий исходника

```
@return true if the segment hits the corridor boundary.
```

<a id="sym-699127"></a>

## FNavCorridorModule::StartupModule

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorModule.h, строка 11 · prototype

```
void FNavCorridorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0700.md#sym-699095)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-699128"></a>

## FNavCorridorModule::ShutdownModule

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorModule.h, строка 12 · prototype

```
void FNavCorridorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0700.md#sym-699096)

<a id="sym-699129"></a>

## UNavCorridorTestingComponent::UNavCorridorTestingComponent

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 24 · prototype

```
UE_API UNavCorridorTestingComponent::UNavCorridorTestingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699097)

<a id="sym-699130"></a>

## UNavCorridorTestingComponent::PostEditChangeProperty

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 27 · prototype

```
UE_API void UNavCorridorTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0700.md#sym-699098)

<a id="sym-699131"></a>

## UNavCorridorTestingComponent::PostLoad

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 28 · prototype

```
UE_API void UNavCorridorTestingComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0700.md#sym-699099)

<a id="sym-699132"></a>

## UNavCorridorTestingComponent::OnRegister

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 31 · prototype

```
UE_API void UNavCorridorTestingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0700.md#sym-699100)

<a id="sym-699133"></a>

## UNavCorridorTestingComponent::OnUnregister

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 32 · prototype

```
UE_API void UNavCorridorTestingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0700.md#sym-699101)

<a id="sym-699134"></a>

## UNavCorridorTestingComponent::TickComponent

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 33 · prototype

```
UE_API void UNavCorridorTestingComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0700.md#sym-699102)

<a id="sym-699135"></a>

## UNavCorridorTestingComponent::CalcBounds

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 35 · prototype

```
UE_API FBoxSphereBounds UNavCorridorTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699103)

<a id="sym-699136"></a>

## UNavCorridorTestingComponent::CreateDebugSceneProxy

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 38 · prototype

```
UE_API FDebugRenderSceneProxy * UNavCorridorTestingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0700.md#sym-699106)

<a id="sym-699137"></a>

## UNavCorridorTestingComponent::UpdateTests

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 41 · prototype

```
UE_API void UNavCorridorTestingComponent::UpdateTests()
```

[Разбор связанной реализации](symbols-0700.md#sym-699105)

<a id="sym-699138"></a>

## UNavCorridorTestingComponent::UpdateNavData

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 44 · prototype

```
UE_API void UNavCorridorTestingComponent::UpdateNavData()
```

[Разбор связанной реализации](symbols-0700.md#sym-699104)

<a id="sym-699139"></a>

## ANavCorridorTestingActor::ANavCorridorTestingActor

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 101 · prototype

```
UE_API ANavCorridorTestingActor::ANavCorridorTestingActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699110)

<a id="sym-699140"></a>

## ANavCorridorTestingActor::PostEditMove

Plugins/Runtime/NavCorridor/Source/NavCorridor/Public/NavCorridorTestingComponent.h, строка 104 · prototype

```
UE_API void ANavCorridorTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0700.md#sym-699111)

<a id="sym-699141"></a>

## UNetworkPredictionComponent::UNetworkPredictionComponent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 10 · function

```
UNetworkPredictionComponent::UNetworkPredictionComponent()
```

AST · строки 10–14

```
12 Вызывает SetIsReplicatedByDefault(true)
13 Вызывает ServerRPCParamBitWriter.SetAllowResize(true)
```

<a id="sym-699142"></a>

## UNetworkPredictionComponent::InitializeComponent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 16 · function

```
void UNetworkPredictionComponent::InitializeComponent()
```

AST · строки 16–34

```
18 Вызывает Super::InitializeComponent()
20 Объявляет — UWorld* World = GetWorld();
21 Объявляет — UNetworkPredictionWorldManager* NetworkPredictionWorldManager = GetWorld()->GetSubsystem<UNetworkPredictionWorldManager>();
22 Если (NetworkPredictionWorldManager)
25   Вызывает ReplicationProxy_ServerRPC.Init(&NetworkPredictionProxy, EReplicationProxyTarget::ServerRPC)
26   Вызывает ReplicationProxy_Autonomous.Init(&NetworkPredictionProxy, EReplicationProxyTarget::AutonomousProxy)
27   Вызывает ReplicationProxy_Simulated.Init(&NetworkPredictionProxy, EReplicationProxyTarget::SimulatedProxy)
28   Вызывает ReplicationProxy_Replay.Init(&NetworkPredictionProxy, EReplicationProxyTarget::Replay)
30   Вызывает InitializeNetworkPredictionProxy()
32   Вызывает CheckOwnerRoleChange()
```

<a id="sym-699143"></a>

## UNetworkPredictionComponent::EndPlay

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 36 · function

```
void UNetworkPredictionComponent::EndPlay(const EEndPlayReason::Type Reason)
```

AST · строки 36–40

```
38 Вызывает Super::EndPlay(Reason)
39 Вызывает NetworkPredictionProxy.EndPlay()
```

<a id="sym-699144"></a>

## UNetworkPredictionComponent::PreReplication

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 42 · function

```
void UNetworkPredictionComponent::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

AST · строки 42–53

```
45 Вызывает Super::PreReplication(ChangedPropertyTracker)
47 Вызывает CheckOwnerRoleChange()
50 Вызывает ReplicationProxy_Autonomous.OnPreReplication()
51 Вызывает ReplicationProxy_Simulated.OnPreReplication()
52 Вызывает ReplicationProxy_Replay.OnPreReplication()
```

<a id="sym-699145"></a>

## UNetworkPredictionComponent::PreNetReceive

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 55 · function

```
void UNetworkPredictionComponent::PreNetReceive()
```

AST · строки 55–60

```
58 Вызывает Super::PreNetReceive()
59 Вызывает CheckOwnerRoleChange()
```

<a id="sym-699146"></a>

## UNetworkPredictionComponent::GetLifetimeReplicatedProps

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 62 · function

```
void UNetworkPredictionComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 62–70

```
64 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
66 Вызывает DOREPLIFETIME( UNetworkPredictionComponent, NetworkPredictionProxy)
67 Вызывает DOREPLIFETIME_CONDITION( UNetworkPredictionComponent, ReplicationProxy_Autonomous, COND_AutonomousOnly)
68 Вызывает DOREPLIFETIME_CONDITION( UNetworkPredictionComponent, ReplicationProxy_Simulated, COND_SimulatedOnlyNoReplay)
69 Вызывает DOREPLIFETIME_CONDITION( UNetworkPredictionComponent, ReplicationProxy_Replay, COND_ReplayOnly)
```

<a id="sym-699147"></a>

## UNetworkPredictionComponent::InitializeForNetworkRole

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 72 · function

```
void UNetworkPredictionComponent::InitializeForNetworkRole(ENetRole Role,const bool bHasNetConnection)
```

Передаёт управление NetworkPredictionProxy.InitForNetworkRole с аргументами Role, bHasNetConnection. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает NetworkPredictionProxy.InitForNetworkRole(Role, bHasNetConnection)
```

<a id="sym-699148"></a>

## UNetworkPredictionComponent::CheckOwnerRoleChange

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 77 · function

```
bool UNetworkPredictionComponent::CheckOwnerRoleChange()
```

AST · строки 77–94

```
79 Объявляет — AActor* OwnerActor = GetOwner();
80 Объявляет — const ENetRole CurrentRole = OwnerActor->GetLocalRole();
81 Объявляет — const bool bHasNetConnection = OwnerActor->GetNetConnection() != nullptr;
83 Если (CurrentRole != NetworkPredictionProxy.GetCachedNetRole() || bHasNetConnection != NetworkPredictionProxy.GetCachedHasNetConnection())
85   Записывает в ReplicationProxy_Autonomous.OwnerActor значение OwnerActor
86   Записывает в ReplicationProxy_Simulated.OwnerActor значение OwnerActor
87   Записывает в ReplicationProxy_Replay.OwnerActor значение OwnerActor
89   Вызывает InitializeForNetworkRole(CurrentRole, bHasNetConnection)
90   Возвращает true
93 Возвращает false
```

<a id="sym-699149"></a>

## UNetworkPredictionComponent::ServerReceiveClientInput_Validate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 96 · function

```
bool UNetworkPredictionComponent::ServerReceiveClientInput_Validate(const FServerReplicationRPCParameter & ProxyParameter)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–99

```
98 Возвращает true
```

<a id="sym-699150"></a>

## UNetworkPredictionComponent::ServerReceiveClientInput_Implementation

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 101 · function

```
void UNetworkPredictionComponent::ServerReceiveClientInput_Implementation(const FServerReplicationRPCParameter & ProxyParameter)
```

AST · строки 101–143

```
104 Объявляет — FServerReplicationRPCParameter& MutableProxyParameter = const_cast<FServerReplicationRPCParameter&>(ProxyParameter);
106 Объявляет — const int32 NumIncomingBits = MutableProxyParameter.DataBits.Num();
107 Если (NumIncomingBits > FServerReplicationRPCParameter::MaxNumBits)
110   Вызывает UE_LOGF(LogNetworkPrediction, Error, "ServerReceiveClientInput (%ls): Dropping move due to NumBits (%d) exceeding allowable limit (%d). See FServerReplicationRPCParameter::MaxNumBits.", *GetNameSafe(GetOwner()), NumIncomingBits, FServerReplicationRPCParameter::MaxNumBits)
111   Завершает вызов без значения
115 Вызывает ServerRPCParamBitReader.SetData((uint8*)MutableProxyParameter.DataBits.GetData(), NumIncomingBits)
117 Объявляет — AActor* OwnerActor = GetOwner();
118 Объявляет — UNetConnection* NetConnection = OwnerActor->GetNetConnection();
120 Если (UIrisObjectReferencePackageMap* PackageMap = FServerReplicationRPCParameter::GetIrisPackageMapToReadReferences(NetConnection, MutableProxyParameter.PackageMapExports))
122   Записывает в ServerRPCParamBitReader.PackageMap значение PackageMap
124 Иначе
126   Записывает в ServerRPCParamBitReader.PackageMap значение MutableProxyParameter.GetPackageMap()
129 Если (ServerRPCParamBitReader.PackageMap == nullptr)
131   Вызывает UE_LOGF(LogNetworkPrediction, Error, "ServerReceiveClientInput (%ls): Failed to find PackageMap for data serialization!", *GetNameSafe(GetOwner()))
132   Завершает вызов без значения
136 Объявляет — bool bOutSuccess = true;
137 Вызывает ReplicationProxy_ServerRPC.NetSerialize(ServerRPCParamBitReader, ServerRPCParamBitReader.PackageMap, bOutSuccess)
139 Если (!bOutSuccess)
141   Вызывает UE_LOGF(LogNetworkPrediction, Error, "ServerReceiveClientInput (%ls): NetSerialize failed!", *GetNameSafe(GetOwner()))
```

<a id="sym-699151"></a>

## UNetworkPredictionComponent::CallServerRPC

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionComponent.cpp, строка 145 · function

```
void UNetworkPredictionComponent::CallServerRPC()
```

AST · строки 145–198

```
147 Объявляет — AActor* OwnerActor = GetOwner();
152 Объявляет — FScopedBandwidthLimitBypass BandwidthBypass(OwnerActor);
155 Объявляет — FBitWriterMark BitWriterReset;
156 Вызывает BitWriterReset.Pop(ServerRPCParamBitWriter)
159 Объявляет — static FServerReplicationRPCParameter ProxyParameter;
160 Вызывает ProxyParameter.SetReplicationProxy(ReplicationProxy_ServerRPC)
162 Объявляет — UNetConnection* NetConnection = OwnerActor->GetNetConnection();
164 Если (UPackageMap* PackageMap = FServerReplicationRPCParameter::GetIrisPackageMapToCaptureReferences(NetConnection, ProxyParameter.PackageMapExports))
166   Записывает в ServerRPCParamBitWriter.PackageMap значение PackageMap
168 Иначе
171   Записывает в ServerRPCParamBitWriter.PackageMap значение NetConnection ? ToRawPtr(NetConnection->PackageMap) : nullptr
174 Если (ServerRPCParamBitWriter.PackageMap == nullptr)
176   Вызывает UE_LOGF(LogNetworkPrediction, Error, "CallServerRPC: Failed to find a NetConnection/PackageMap for data serialization!")
177   Завершает вызов без значения
181 Вызывает ProxyParameter.NetTokensPendingExport.Reset()
182 Объявляет — UE::Net::FNetTokenExportScope NetTokenExportScope(ServerRPCParamBitWriter, NetConnection->GetDriver()->GetNetTokenStore(), ProxyParameter.NetTokensPendingExport, "CallServerRPC");
184 Объявляет — bool bSerializeSuccess = true;
185 Если (!ProxyParameter.SerializeToProxy(ServerRPCParamBitWriter, ServerRPCParamBitWriter.PackageMap, bSerializeSuccess))
187   Завершает вызов без значения
191 Вызывает ProxyParameter.DataBits.SetNumUninitialized(ServerRPCParamBitWriter.GetNumBits())
193 Вызывает check(ProxyParameter.DataBits.Num() >= ServerRPCParamBitWriter.GetNumBits())
194 Вызывает FMemory::Memcpy(ProxyParameter.DataBits.GetData(), ServerRPCParamBitWriter.GetData(), ServerRPCParamBitWriter.GetNumBytes())
197 Вызывает ServerReceiveClientInput(ProxyParameter)
```

<a id="sym-699152"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionCues.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogNetworkPredictionCues)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-699153"></a>

## FGlobalCueTypeTable::GetRegistedTypeInfo

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionCues.cpp, строка 9 · function

```
FGlobalCueTypeTable::FRegisteredCueTypeInfo & FGlobalCueTypeTable::GetRegistedTypeInfo()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FGlobalCueTypeTable::FRegisteredCueTypeInfo PendingCueTypes;
12 Возвращает PendingCueTypes
```

<a id="sym-699154"></a>

## NetworkPredictionDebug::DrawDebugOutline

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 13 · function

```
void NetworkPredictionDebug::DrawDebugOutline(FTransform Transform,FBox BoundingBox,FColor DrawColor,float LifetimeSeconds)
```

AST · строки 13–26

```
15 Объявляет — static constexpr float Thickness = 2.f;
17 Вызывает npCheck(UNetworkPredictionWorldManager::ActiveInstance != nullptr)
18 Объявляет — UWorld* World = UNetworkPredictionWorldManager::ActiveInstance->GetWorld();
20 Объявляет — FVector ActorOrigin;
21 Объявляет — FVector ActorExtent;
22 Вызывает BoundingBox.GetCenterAndExtents(ActorOrigin, ActorExtent)
23 Обновляет ActorExtent операцией *= с Transform.GetScale3D()
25 Вызывает DrawDebugBox(World, Transform.GetLocation(), ActorExtent, Transform.GetRotation(), DrawColor, false, LifetimeSeconds, 0, Thickness)
```

<a id="sym-699155"></a>

## NetworkPredictionDebug::DrawDebugText3D

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 28 · function

```
void NetworkPredictionDebug::DrawDebugText3D(const TCHAR * Str,FTransform Transform,FColor DrawColor,float Lifetime)
```

AST · строки 28–34

```
30 Вызывает npCheck(UNetworkPredictionWorldManager::ActiveInstance != nullptr)
31 Объявляет — UWorld* World = UNetworkPredictionWorldManager::ActiveInstance->GetWorld();
33 Вызывает DrawDebugString(World, Transform.GetLocation(), Str, nullptr, DrawColor, Lifetime, false)
```

<a id="sym-699156"></a>

## NetworkPredictionDebug::FindObjectNetGUID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 36 · function

```
FNetworkGUID NetworkPredictionDebug::FindObjectNetGUID(UObject * Obj)
```

AST · строки 36–54

```
38 Объявляет — FNetworkGUID NetGUID;
39 Если (UWorld* World = Obj->GetWorld())
41   Если (UNetDriver* NetDriver = World->GetNetDriver())
43     Если (UNetConnection* NetConnection = NetDriver->ServerConnection)
45       Записывает в NetGUID значение NetConnection->PackageMap->GetNetGUIDFromObject(Obj)
47     Иначе
47       Если (NetDriver->ClientConnections.Num() > 0)
49         Записывает в NetGUID значение NetDriver->ClientConnections[0]->PackageMap->GetNetGUIDFromObject(Obj)
53 Возвращает NetGUID
```

<a id="sym-699157"></a>

## NetworkPredictionDebug::FindReplicatedObjectOnPIEServer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 56 · function

```
UObject * NetworkPredictionDebug::FindReplicatedObjectOnPIEServer(UObject * ClientObject)
```

AST · строки 56–89

```
58 Если (ClientObject == nullptr)
60   Возвращает nullptr
63 Объявляет — UObject* ServerObject = nullptr;
65 Ветка препроцессора — #if WITH_EDITOR
66   Объявляет — FNetworkGUID NetGUID = FindObjectNetGUID(ClientObject);
67   Если (NetGUID.IsValid())
70     Цикл — for (TObjectIterator<UWorld> It; It; ++It)
72       Если (It->WorldType == EWorldType::PIE && It->GetNetMode() != NM_Client)
74         Если (UNetDriver* ServerNetDriver = It->GetNetDriver())
76           Если (ServerNetDriver->ClientConnections.Num() > 0)
78             Объявляет — UPackageMap* ServerPackageMap = ServerNetDriver->ClientConnections[0]->PackageMap;
79             Записывает в ServerObject значение ServerPackageMap->GetObjectFromNetGUID(NetGUID, true)
80             Выходит из ближайшего цикла или switch — break;
88 Возвращает ServerObject
```

<a id="sym-699158"></a>

## __anondb042cda0102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 99 · function

```
__anondb042cda0102(const TArray< FString >& Args, UWorld* World)
```

Лямбда AST · строки 99–140

```
98 Захват лямбды — []
100 Объявляет — static FDelegateHandle BoundHandle;
101 Объявляет — static TWeakObjectPtr<UWorld> ServerWorld;
103 Если (BoundHandle.IsValid())
105   Вызывает FWorldDelegates::OnWorldTickStart.Remove(BoundHandle)
106   Вызывает BoundHandle.Reset()
107   Завершает вызов без значения
110 Записывает в BoundHandle значение FWorldDelegates::OnWorldTickStart.AddLambda([&](UWorld* InWorld, ELevelTick InLevelTick, float InDeltaSeconds) { if (InWorld->GetNetMode() == NM_DedicatedServer) { ServerWorld = InWorld; return; } if (InWorld->GetNetMode() != NM_Client || !ServerWorld.IsValid()) { return; } for (TActorIterator<AActor> It(ServerWorld.Get()); It; ++It) { if (UPrimitiveComponent* PrimitiveComponent = It->FindComponentByClass<UPrimitiveComponent>()) { AActor* Actor = PrimitiveComponent->GetOwner(); FBox LocalSpaceBox = Actor->CalculateComponentsBoundingBoxInLocalSpace(); const float Thickness = 2.f; FVector ActorOrigin; FVector ActorExtent; LocalSpaceBox.GetCenterAndExtents(ActorOrigin, ActorExtent); ActorExtent *= Actor->GetActorScale3D(); DrawDebugBox(InWorld, Actor->GetActorLocation(), ActorExtent, Actor->GetActorQuat(), FColor::Purple, false, -1.f, 0, Thickness); } } })
```

<a id="sym-699159"></a>

## __anondb042cda0102::__anondb042cda0202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionDebug.cpp, строка 111 · function

```
__anondb042cda0102::__anondb042cda0202(UWorld* InWorld, ELevelTick InLevelTick, float InDeltaSeconds)
```

Лямбда AST · строки 111–139

```
110 Захват лямбды — [&]
112 Если (InWorld->GetNetMode() == NM_DedicatedServer)
114   Записывает в ServerWorld значение InWorld
115   Завершает вызов без значения
118 Если (InWorld->GetNetMode() != NM_Client || !ServerWorld.IsValid())
120   Завершает вызов без значения
123 Цикл — for (TActorIterator<AActor> It(ServerWorld.Get()); It; ++It)
125   Если (UPrimitiveComponent* PrimitiveComponent = It->FindComponentByClass<UPrimitiveComponent>())
127     Объявляет — AActor* Actor = PrimitiveComponent->GetOwner();
129     Объявляет — FBox LocalSpaceBox = Actor->CalculateComponentsBoundingBoxInLocalSpace();
130     Объявляет — const float Thickness = 2.f;
132     Объявляет — FVector ActorOrigin;
133     Объявляет — FVector ActorExtent;
134     Вызывает LocalSpaceBox.GetCenterAndExtents(ActorOrigin, ActorExtent)
135     Обновляет ActorExtent операцией *= с Actor->GetActorScale3D()
136     Вызывает DrawDebugBox(InWorld, Actor->GetActorLocation(), ActorExtent, Actor->GetActorQuat(), FColor::Purple, false, -1.f, 0, Thickness)
```

<a id="sym-699160"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionGenericKinematicActor.cpp, строка 6 · prototype

```
NP_MODEL_REGISTER(FGenericKinematicActorDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-699161"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogNetworkPrediction)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-699162"></a>

## FNetworkPredictionModelDefRegistry::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModelDefRegistry.cpp, строка 4 · function

```
FNetworkPredictionModelDefRegistry & FNetworkPredictionModelDefRegistry::Get()
```

Границы Ctags · строки 4–9

```
6 Объявляет — static FNetworkPredictionModelDefRegistry Singleton;
8 Возвращает Singleton
```

<a id="sym-699163"></a>

## FNetworkPredictionModelDefRegistry::FinalizeTypes

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModelDefRegistry.cpp, строка 11 · function

```
void FNetworkPredictionModelDefRegistry::FinalizeTypes()
```

AST · строки 11–37

```
13 Если (bFinalized)
15   Завершает вызов без значения
18 Записывает в bFinalized значение true
19 Вызывает ModelDefList.Sort([](const FTypeInfo& LHS, const FTypeInfo& RHS) -> bool { if (LHS.SortPriority == RHS.SortPriority) { UE_LOGF(LogNetworkPrediction, Log, "ModelDefs %ls and %ls have same sort priority. Using lexical sort as backup", LHS.Name, RHS.Name); int32 StrCmpResult = FCString::Strcmp(LHS.Name, RHS.Name); npEnsureMsgf(StrCmpResult != 0, TEXT("Duplicate ModelDefs appear to have been registered.")); return StrCmpResult > 0; } return LHS.SortPriority < RHS.SortPriority; })
32 Объявляет — int32 Count = 1;
33 Перебор — for (FTypeInfo& TypeInfo : ModelDefList)
35   Записывает в *TypeInfo.IDPtr значение Count++
```

<a id="sym-699164"></a>

## FNetworkPredictionModelDefRegistry::FinalizeTypes::__anonb820468c0102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModelDefRegistry.cpp, строка 20 · function

```
bool FNetworkPredictionModelDefRegistry::FinalizeTypes::__anonb820468c0102(const FTypeInfo& LHS, const FTypeInfo& RHS)
```

Лямбда AST · строки 20–30

```
19 Захват лямбды — []
21 Если (LHS.SortPriority == RHS.SortPriority)
23   Вызывает UE_LOGF(LogNetworkPrediction, Log, "ModelDefs %ls and %ls have same sort priority. Using lexical sort as backup", LHS.Name, RHS.Name)
24   Объявляет — int32 StrCmpResult = FCString::Strcmp(LHS.Name, RHS.Name);
25   Вызывает npEnsureMsgf(StrCmpResult != 0, TEXT("Duplicate ModelDefs appear to have been registered."))
26   Возвращает StrCmpResult > 0
29 Возвращает LHS.SortPriority < RHS.SortPriority
```

<a id="sym-699165"></a>

## FNetworkPredictionModule::StartupModule

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 22 · prototype

```
void FNetworkPredictionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0700.md#sym-699169)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-699166"></a>

## FNetworkPredictionModule::ShutdownModule

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 23 · prototype

```
void FNetworkPredictionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0700.md#sym-699174)

<a id="sym-699167"></a>

## FNetworkPredictionModule::OnModulesChanged

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 25 · prototype

```
void FNetworkPredictionModule::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-0700.md#sym-699175)

<a id="sym-699168"></a>

## FNetworkPredictionModule::FinalizeNetworkPredictionTypes

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 26 · prototype

```
void FNetworkPredictionModule::FinalizeNetworkPredictionTypes()
```

[Разбор связанной реализации](symbols-0700.md#sym-699176)

<a id="sym-699169"></a>

## FNetworkPredictionModule::StartupModule

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 33 · function

```
void FNetworkPredictionModule::StartupModule()
```

AST · строки 33–83

```
36 Вызывает UE::Trace::ToggleChannel(TEXT("NetworkPredictionChannel"), false)
38 Объявляет — FString EnabledChannels;
39 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-trace="), EnabledChannels, false)
40 Вызывает UE::String::ParseTokens(EnabledChannels, TEXT(","), [](FStringView Token) { if (Token.Compare(TEXT("NetworkPrediction"), ESearchCase::IgnoreCase)==0 || Token.Compare(TEXT("NP"), ESearchCase::IgnoreCase)==0) { UE::Trace::ToggleChannel(TEXT("NetworkPredictionChannel"), true); } })
47 Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FNetworkPredictionModule::OnModulesChanged)
50 Если (GIsRunning)
52   Вызывает FinalizeNetworkPredictionTypes()
54 Иначе
56   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { this->FinalizeNetworkPredictionTypes(); })
62 Записывает в this->WorldPreInitHandle значение FWorldDelegates::OnPreWorldInitialization.AddLambda([this](UWorld* World, const UWorld::InitializationValues IVS) { UE_NP_TRACE_WORLD_PREINIT(); })
67 Ветка препроцессора — #if WITH_EDITOR
68   Записывает в PieHandle значение FEditorDelegates::PreBeginPIE.AddLambda([](const bool bBegan) { UE_NP_TRACE_PIE_START(); })
73   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
74   Если (SettingsModule != nullptr)
76     Вызывает SettingsModule->RegisterSettings("Project", "Project", "Network Prediction", LOCTEXT("NetworkPredictionSettingsName", "Network Prediction"), LOCTEXT("NetworkPredictionSettingsDescription", "Settings for the Network Prediction runtime module."), GetMutableDefault<UNetworkPredictionSettingsObject>() )
```

<a id="sym-699170"></a>

## FNetworkPredictionModule::StartupModule::__anond4b8bdf90102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 40 · function

```
FNetworkPredictionModule::StartupModule::__anond4b8bdf90102(FStringView Token)
```

Лямбда AST · строки 40–45

```
40 Захват лямбды — []
41 Если (Token.Compare(TEXT("NetworkPrediction"), ESearchCase::IgnoreCase)==0 || Token.Compare(TEXT("NP"), ESearchCase::IgnoreCase)==0)
43   Вызывает UE::Trace::ToggleChannel(TEXT("NetworkPredictionChannel"), true)
```

<a id="sym-699171"></a>

## FNetworkPredictionModule::StartupModule::__anond4b8bdf90202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 57 · function

```
FNetworkPredictionModule::StartupModule::__anond4b8bdf90202()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Вызывает this->FinalizeNetworkPredictionTypes()
```

<a id="sym-699172"></a>

## FNetworkPredictionModule::StartupModule::__anond4b8bdf90302

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 63 · function

```
FNetworkPredictionModule::StartupModule::__anond4b8bdf90302(UWorld* World, const UWorld::InitializationValues IVS)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Вызывает UE_NP_TRACE_WORLD_PREINIT()
```

<a id="sym-699173"></a>

## FNetworkPredictionModule::StartupModule::__anond4b8bdf90402

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 69 · function

```
FNetworkPredictionModule::StartupModule::__anond4b8bdf90402(const bool bBegan)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Вызывает UE_NP_TRACE_PIE_START()
```

<a id="sym-699174"></a>

## FNetworkPredictionModule::ShutdownModule

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 86 · function

```
void FNetworkPredictionModule::ShutdownModule()
```

AST · строки 86–108

```
88 Если (ModulesChangedHandle.IsValid())
90   Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
91   Вызывает ModulesChangedHandle.Reset()
94 Если (WorldPreInitHandle.IsValid())
96   Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(WorldPreInitHandle)
97   Вызывает WorldPreInitHandle.Reset()
100 Ветка препроцессора — #if WITH_EDITOR
101   Вызывает FEditorDelegates::PreBeginPIE.Remove(PieHandle)
103   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
105     Вызывает SettingsModule->UnregisterSettings("Project", "Project", "Network Prediction")
```

<a id="sym-699175"></a>

## FNetworkPredictionModule::OnModulesChanged

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 110 · function

```
void FNetworkPredictionModule::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 110–128

```
113 Если (GIsRunning == false)
115   Завершает вызов без значения
118 Выбор ветви — switch (ReasonForChange)
120   Ветка EModuleChangeReason::ModuleLoaded
121     Вызывает FinalizeNetworkPredictionTypes()
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EModuleChangeReason::ModuleUnloaded
125     Вызывает FinalizeNetworkPredictionTypes()
126     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-699176"></a>

## FNetworkPredictionModule::FinalizeNetworkPredictionTypes

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionModule.cpp, строка 130 · function

```
void FNetworkPredictionModule::FinalizeNetworkPredictionTypes()
```

AST · строки 130–134

```
132 Вызывает FGlobalCueTypeTable::Get().FinalizeCueTypes()
133 Вызывает FNetworkPredictionModelDefRegistry::Get().FinalizeTypes()
```

<a id="sym-699177"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FQuantizedData::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 36 · function

```
bool UE::Net::FNetworkPredictionProxyNetSerializer::FQuantizedData::IsEqual(const FQuantizedData & Other) const
```

AST · строки 36–40

```
38 Возвращает (SpawnID == Other.SpawnID && InstanceArchetype.TickingMode == Other.InstanceArchetype.TickingMode)
```

<a id="sym-699178"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 49 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699190)

<a id="sym-699179"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 50 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699191)

<a id="sym-699180"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 52 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699192)

<a id="sym-699181"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 53 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699193)

<a id="sym-699182"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 55 · prototype

```
bool UE::Net::FNetworkPredictionProxyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699194)

<a id="sym-699183"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Apply

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 58 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699195)

Комментарий исходника

```
Avoid overwriting some members in the target FNetworkPredictionProxy instance.
```

<a id="sym-699184"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 64 · prototype

```
UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0700.md#sym-699196)

<a id="sym-699185"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 67 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0700.md#sym-699197)

<a id="sym-699186"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::QuantizedTypeMeetRequirements

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 69 · prototype

```
bool UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::QuantizedTypeMeetRequirements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-699187"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::InitNetSerializer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 70 · prototype

```
void UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::InitNetSerializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-699188"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 73 · prototype

```
UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(NetworkPredictionProxyNetSerializerName,FNetworkPredictionProxyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-699189"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 79 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FNetworkPredictionProxyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-699190"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 82 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 82–91

```
85 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
87 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
89 Вызывает WritePackedInt32(Writer, Value.SpawnID)
90 Вызывает Writer->WriteBits((uint8)Value.InstanceArchetype.TickingMode, 8u)
```

<a id="sym-699191"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 93 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 93–104

```
96 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
98 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
100 Записывает в Target.SpawnID значение ReadPackedInt32(Reader)
102 Объявляет — const uint8 TickingModeAsByte = static_cast<uint8>(Reader->ReadBits(8u));
103 Записывает в Target.InstanceArchetype.TickingMode значение static_cast<ENetworkPredictionTickingPolicy>(TickingModeAsByte)
```

<a id="sym-699192"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 107 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 107–115

```
110 Объявляет — SourceType& Source = *reinterpret_cast<SourceType*>(Args.Source);
111 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
113 Записывает в Target.SpawnID значение Source.GetID()
114 Записывает в Target.InstanceArchetype.TickingMode значение Source.GetCachedArchetype().TickingMode
```

<a id="sym-699193"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 117 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 117–125

```
120 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
121 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
123 Записывает в Target.GetID() значение FNetworkPredictionID(Source.SpawnID, Target.GetID().GetTraceID())
124 Записывает в Target.GetCachedArchetype().TickingMode значение Source.InstanceArchetype.TickingMode
```

<a id="sym-699194"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 127 · function

```
bool UE::Net::FNetworkPredictionProxyNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 127–142

```
129 Если (Args.bStateIsQuantized)
131   Объявляет — const QuantizedType& QuantizedValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
132   Объявляет — const QuantizedType& QuantizedValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
133   Возвращает QuantizedValue0.IsEqual(QuantizedValue1)
135 Иначе
137   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
138   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
140   Возвращает Value0.Identical(&Value1, 0)
```

<a id="sym-699195"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::Apply

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 145 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::Apply(FNetSerializationContext & Context,const FNetApplyArgs & Args)
```

AST · строки 145–155

```
148 Объявляет — SourceType& Source = *reinterpret_cast<SourceType*>(Args.Source);
149 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
151 Объявляет — const int32 NewID = Source.GetID();
152 Записывает в Target.GetCachedArchetype().TickingMode значение Source.GetCachedArchetype().TickingMode
154 Вызывает Target.ConfigureAfterLoading(NewID)
```

<a id="sym-699196"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 158 · function

```
UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами NetworkPredictionProxyNetSerializerName. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 158–161

```
160 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(NetworkPredictionProxyNetSerializerName)
```

<a id="sym-699197"></a>

## UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 163 · function

```
void UE::Net::FNetworkPredictionProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами NetworkPredictionProxyNetSerializerName. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 163–166

```
165 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(NetworkPredictionProxyNetSerializerName)
```

<a id="sym-699198"></a>

## UE::Net::Private::CalculateRequiredWordCount

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 178 · function

```
uint32 UE::Net::Private::CalculateRequiredWordCount(uint32 NumBits)
```

AST · строки 178–178

```
178 Возвращает (NumBits + NumBitsPerDWORD - 1U) / NumBitsPerDWORD
```

<a id="sym-699199"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 222 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699212)

<a id="sym-699200"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 223 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699214)

<a id="sym-699201"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 225 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699215)

<a id="sym-699202"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 226 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699216)

<a id="sym-699203"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 228 · prototype

```
bool UE::Net::FServerReplicationRPCParameterNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699217)

<a id="sym-699204"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Validate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 229 · prototype

```
bool UE::Net::FServerReplicationRPCParameterNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699218)

<a id="sym-699205"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::CloneDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 231 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699219)

<a id="sym-699206"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 232 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699220)

<a id="sym-699207"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::CollectNetReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 234 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699221)

<a id="sym-699208"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 240 · prototype

```
UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0700.md#sym-699223)

<a id="sym-699209"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 243 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0700.md#sym-699224)

<a id="sym-699210"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 246 · prototype

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-0700.md#sym-699213)

<a id="sym-699211"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 251 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FServerReplicationRPCParameterNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-699212"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 257 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 257–279

```
260 Если (Context.IsInitializingDefaultState())
262   Завершает вызов без значения
265 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
267 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
270 Вызывает FIrisPackageMapExportsUtil::Serialize(Context, Value.QuantizedExports)
273 Объявляет — const uint32 NumDataBits = Value.NumDataBits;
274 Если (Writer->WriteBool(NumDataBits > 0))
276   Вызывает UE::Net::WritePackedUint32(Writer, NumDataBits)
277   Вызывает Writer->WriteBitStream(Value.DataBitsStorage.GetData(), 0, NumDataBits)
```

<a id="sym-699213"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 282 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicStateInternal(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 282–289

```
285 Вызывает FIrisPackageMapExportsUtil::FreeDynamicState(Context, Value.QuantizedExports)
287 Вызывает Value.DataBitsStorage.Free(Context)
288 Записывает в Value.NumDataBits значение 0
```

<a id="sym-699214"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 291 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 291–332

```
294 Если (Context.IsInitializingDefaultState())
296   Завершает вызов без значения
299 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
300 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
302 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
305 Вызывает FIrisPackageMapExportsUtil::Deserialize(Context, TargetValue.QuantizedExports)
307 Объявляет — const bool bHasDataBits = Reader->ReadBool();
308 Если (bHasDataBits)
310   Объявляет — const uint32 NumDataBits = UE::Net::ReadPackedUint32(Reader);
312   Объявляет — const uint32 MaxNumDataBits = Config->MaxQuantizedSizeBits;
313   Если (NumDataBits > MaxNumDataBits)
315     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
316     Вызывает UE_LOGF(LogNetworkPrediction, Error, "FServerReplicationRPCParameterNetSerializer::Deserialize: Invalidating RPC param due to NumBits (%u) exceeding allowable limit (%u).", NumDataBits, MaxNumDataBits)
317     Вызывает ensureMsgf(false, TEXT("Invalidating received FServerReplicationRPCParameterRPC due to NumBits exceeding allowable limit"))
318     Завершает вызов без значения
321   Объявляет — const uint32 RequiredWordCount = Private::CalculateRequiredWordCount(NumDataBits);
322   Вызывает TargetValue.DataBitsStorage.AdjustSize(Context, RequiredWordCount)
324   Вызывает Reader->ReadBitStream(TargetValue.DataBitsStorage.GetData(), NumDataBits)
325   Записывает в TargetValue.NumDataBits значение NumDataBits
327 Иначе
329   Вызывает TargetValue.DataBitsStorage.Free(Context)
330   Записывает в TargetValue.NumDataBits значение 0U
```

<a id="sym-699215"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 334 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 334–362

```
337 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
338 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
341 Вызывает FIrisPackageMapExportsUtil::Quantize(Context, SourceValue.PackageMapExports, MakeArrayView(SourceValue.NetTokensPendingExport), TargetValue.QuantizedExports)
343 Объявляет — uint32 NumDataBits = SourceValue.DataBits.Num();
345 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
346 Объявляет — const uint32 MaxNumDataBits = Config->MaxQuantizedSizeBits;
348 Если (NumDataBits > MaxNumDataBits)
351   Вызывает UE_LOGF(LogNetworkPrediction, Error, "FServerReplicationRPCParameterNetSerializer::Quantize: Invalidating RPC param due to NumBits (%u) exceeding allowable limit (%u). See FServerReplicationRPCParameterNetSerializerConfig::DefaultMaxQuantizedSizeBits.", NumDataBits, MaxNumDataBits)
352   Записывает в NumDataBits значение 0U
353   Вызывает ensureMsgf(false, TEXT("Invalidating RPC param due to NumBits exceeding allowable limit"))
356 Вызывает TargetValue.DataBitsStorage.AdjustSize(Context, Private::CalculateRequiredWordCount(NumDataBits))
357 Если (NumDataBits > 0)
359   Вызывает FMemory::Memcpy(TargetValue.DataBitsStorage.GetData(), SourceValue.DataBits.GetData(), (NumDataBits + 7U) / 8U)
361 Записывает в TargetValue.NumDataBits значение NumDataBits
```

<a id="sym-699216"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 364 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 364–376

```
367 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
368 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
371 Вызывает FIrisPackageMapExportsUtil::Dequantize(Context, Source.QuantizedExports, Target.PackageMapExports)
374 Вызывает Target.DataBits.SetNumUninitialized(Source.NumDataBits)
375 Вызывает Target.DataBits.SetRangeFromRange(0, Source.NumDataBits, Source.DataBitsStorage.GetData())
```

<a id="sym-699217"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 378 · function

```
bool UE::Net::FServerReplicationRPCParameterNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 378–410

```
380 Если (Args.bStateIsQuantized)
382   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
383   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
385   Если (Value0.NumDataBits != Value1.NumDataBits)
387     Возвращает false
391   Если (!FIrisPackageMapExportsUtil::IsEqual(Context, Value0.QuantizedExports, Value1.QuantizedExports))
393     Возвращает false
396   Объявляет — const uint32 RequiredWords = Private::CalculateRequiredWordCount(Value0.NumDataBits);
397   Если (RequiredWords > 0 && FMemory::Memcmp(Value0.DataBitsStorage.GetData(), Value1.DataBitsStorage.GetData(), sizeof(WordType) * RequiredWords) != 0)
399     Возвращает false
402 Иначе
404   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
405   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
406   Возвращает Value0.DataBits == Value1.DataBits
409 Возвращает true
```

<a id="sym-699218"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::Validate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 412 · function

```
bool UE::Net::FServerReplicationRPCParameterNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 412–430

```
414 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
415 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
417 Объявляет — const uint32 MaxNumDataBits = Config->MaxQuantizedSizeBits;
419 Если (SourceValue.NumDataBits > MaxNumDataBits)
421   Возвращает false
424 Если (!FIrisPackageMapExportsUtil::Validate(Context, SourceValue.QuantizedExports))
426   Возвращает false
429 Возвращает true
```

<a id="sym-699219"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::CloneDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 432 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 432–441

```
434 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
435 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
437 Вызывает FIrisPackageMapExportsUtil::CloneDynamicState(Context, TargetValue.QuantizedExports, SourceValue.QuantizedExports)
439 Вызывает TargetValue.DataBitsStorage.Clone(Context, SourceValue.DataBitsStorage)
440 Записывает в TargetValue.NumDataBits значение SourceValue.NumDataBits
```

<a id="sym-699220"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 443 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 443–447

```
445 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
446 Вызывает FreeDynamicStateInternal(Context, Value)
```

<a id="sym-699221"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::CollectNetReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 449 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 449–455

```
451 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
452 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<UE::Net::FNetReferenceCollector*>(Args.Collector);
454 Вызывает FIrisPackageMapExportsUtil::CollectNetReferences(Context, Value.QuantizedExports, Args.ChangeMaskInfo, Collector)
```

<a id="sym-699222"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 458 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ServerReplicationRPCParameter,FServerReplicationRPCParameterNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-699223"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 461 · function

```
UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_ServerReplicationRPCParameter. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 461–464

```
463 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ServerReplicationRPCParameter)
```

<a id="sym-699224"></a>

## UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 466 · function

```
void UE::Net::FServerReplicationRPCParameterNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_ServerReplicationRPCParameter. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 466–469

```
468 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ServerReplicationRPCParameter)
```

<a id="sym-699225"></a>

## UE::Net::FReplicationProxyNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 519 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699240)

<a id="sym-699226"></a>

## UE::Net::FReplicationProxyNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 520 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699241)

<a id="sym-699227"></a>

## UE::Net::FReplicationProxyNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 522 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699242)

<a id="sym-699228"></a>

## UE::Net::FReplicationProxyNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 523 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699243)

<a id="sym-699229"></a>

## UE::Net::FReplicationProxyNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 525 · prototype

```
bool UE::Net::FReplicationProxyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699244)

<a id="sym-699230"></a>

## UE::Net::FReplicationProxyNetSerializer::Apply

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 527 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs & Args)
```

[Разбор связанной реализации](symbols-0700.md#sym-699245)

<a id="sym-699231"></a>

## UE::Net::FReplicationProxyNetSerializer::CloneDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 529 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699246)

<a id="sym-699232"></a>

## UE::Net::FReplicationProxyNetSerializer::FreeDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 530 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699247)

<a id="sym-699233"></a>

## UE::Net::FReplicationProxyNetSerializer::CollectNetReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 532 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-0700.md#sym-699251)

<a id="sym-699234"></a>

## UE::Net::FReplicationProxyNetSerializer::FreeDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 537 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::FreeDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-0700.md#sym-699248)

<a id="sym-699235"></a>

## UE::Net::FReplicationProxyNetSerializer::GrowDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 538 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::GrowDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value,uint32 NewBitCount)
```

[Разбор связанной реализации](symbols-0700.md#sym-699249)

<a id="sym-699236"></a>

## UE::Net::FReplicationProxyNetSerializer::AdjustStorageSize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 539 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::AdjustStorageSize(FNetSerializationContext &,QuantizedType & Value,uint32 NewBitCount)
```

[Разбор связанной реализации](symbols-0700.md#sym-699250)

<a id="sym-699237"></a>

## UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 545 · prototype

```
UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-0700.md#sym-699253)

<a id="sym-699238"></a>

## UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 548 · prototype

```
void UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-0700.md#sym-699254)

<a id="sym-699239"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 555 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FReplicationProxyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-699240"></a>

## UE::Net::FReplicationProxyNetSerializer::Serialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 561 · function

```
void UE::Net::FReplicationProxyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 561–582

```
563 Если (Context.IsInitializingDefaultState())
565   Завершает вызов без значения
568 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
569 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
570 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
573 Вызывает FIrisPackageMapExportsUtil::Serialize(Context, Value.QuantizedExports)
576 Объявляет — const uint32 NumDataBits = Value.NumDataBits;
577 Если (Writer->WriteBool(NumDataBits > 0))
579   Вызывает UE::Net::WritePackedUint32(Writer, NumDataBits)
580   Вызывает Writer->WriteBitStream(Value.DataBitsStorage.GetData(), 0, NumDataBits)
```

<a id="sym-699241"></a>

## UE::Net::FReplicationProxyNetSerializer::Deserialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 584 · function

```
void UE::Net::FReplicationProxyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 584–625

```
587 Если (Context.IsInitializingDefaultState())
589   Завершает вызов без значения
592 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
593 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
594 Объявляет — const uint32 CurrentBitCount = Value.NumDataBits;
596 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
599 Вызывает FIrisPackageMapExportsUtil::Deserialize(Context, Value.QuantizedExports)
601 Объявляет — const bool bHasDataBits = Reader->ReadBool();
603 Если (bHasDataBits)
606   Объявляет — const uint32 NewBitCount = ReadPackedUint32(Reader);
608   Если (!ensureMsgf(NewBitCount <= Config->MaxQuantizedSizeBits, TEXT("FReplicationProxyNetSerializer::Deserialize data size of %u bits exceeds maximum of %u bits."), NewBitCount, Config->MaxQuantizedSizeBits))
612     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
613     Завершает вызов без значения
616   Вызывает AdjustStorageSize(Context, Value, NewBitCount)
618   Вызывает Reader->ReadBitStream(static_cast<uint32*>(Value.DataBitsStorage.GetData()), NewBitCount)
620 Иначе
622   Вызывает Value.DataBitsStorage.Free(Context)
623   Записывает в Value.NumDataBits значение 0U
```

<a id="sym-699242"></a>

## UE::Net::FReplicationProxyNetSerializer::Quantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 628 · function

```
void UE::Net::FReplicationProxyNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 628–690

```
630 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
631 Объявляет — SourceType& Source = *reinterpret_cast<SourceType*>(Args.Source);
632 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
634 Записывает в Value.CachedPendingFrame значение Source.GetCachedPendingFrame()
636 Объявляет — UIrisObjectReferencePackageMap* PackageMap = nullptr;
638 Если (const AActor* ReplicatingActor = Source.OwnerActor.Get())
640   Если (UEngineReplicationBridge* ReplicationBridge = UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(ReplicatingActor))
642     Записывает в PackageMap значение ReplicationBridge->GetObjectReferencePackageMap()
647 Объявляет — UE::Net::FIrisPackageMapExports PackageMapExports;
648 Объявляет — UE::Net::FNetTokenExportContext::FNetTokenExports NetTokensPendingExport;
650 Если (PackageMap)
652   Вызывает PackageMap->InitForWrite(&PackageMapExports)
656 Объявляет — FNetBitWriter Archive(PackageMap, FReplicationProxy::NumReservedBits);
657 Объявляет — FNetTokenExportScope NetTokenExportScope(Archive, Context.GetNetTokenStore(), NetTokensPendingExport);
659 Если (!Context.IsInitializingDefaultState())
661   Объявляет — bool bOutSuccess = true;
662   Вызывает Source.NetSerialize(Archive, PackageMap, bOutSuccess)
665 Объявляет — const uint64 BitCount = Archive.GetNumBits();
667 Если (!ensureMsgf(BitCount <= Config->MaxQuantizedSizeBits, TEXT("FReplicationProxyNetSerializer::Quantize: data size of %llu bits exceeds maximum of %u bits."), BitCount, Config->MaxQuantizedSizeBits))
671   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
672   Завершает вызов без значения
675 Если (!ensureMsgf(!Archive.IsError(), TEXT("FReplicationProxyNetSerializer::Quantize: NetBitWriter archive error in NetSerialize")))
677   Вызывает Context.SetError(GNetError_InternalError)
678   Завершает вызов без значения
682 Вызывает FIrisPackageMapExportsUtil::Quantize(Context, PackageMapExports, NetTokensPendingExport, Value.QuantizedExports)
685 Вызывает AdjustStorageSize(Context, Value, static_cast<uint32>(BitCount))
686 Если (BitCount > 0)
688   Вызывает FMemory::Memcpy(Value.DataBitsStorage.GetData(), Archive.GetData(), (BitCount + 7U) / 8U)
```

<a id="sym-699243"></a>

## UE::Net::FReplicationProxyNetSerializer::Dequantize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 692 · function

```
void UE::Net::FReplicationProxyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 692–703

```
694 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
695 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
698 Вызывает FIrisPackageMapExportsUtil::Dequantize(Context, Source.QuantizedExports, Target.PackageMapExports)
701 Вызывает Target.DataBits.SetNumUninitialized(Source.NumDataBits)
702 Вызывает Target.DataBits.SetRangeFromRange(0, Source.NumDataBits, Source.DataBitsStorage.GetData())
```

<a id="sym-699244"></a>

## UE::Net::FReplicationProxyNetSerializer::IsEqual

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 705 · function

```
bool UE::Net::FReplicationProxyNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 705–720

```
707 Если (Args.bStateIsQuantized)
709   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
710   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
712   Возвращает (Value0.CachedPendingFrame == Value1.CachedPendingFrame)
714 Иначе
716   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
717   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
718   Возвращает Value0.Identical(&Value1, 0)
```

<a id="sym-699245"></a>

## UE::Net::FReplicationProxyNetSerializer::Apply

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 722 · function

```
void UE::Net::FReplicationProxyNetSerializer::Apply(FNetSerializationContext & Context,const FNetApplyArgs & Args)
```

AST · строки 722–757

```
724 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
725 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
727 Объявляет — UIrisObjectReferencePackageMap* PackageMap = nullptr;
729 Если (const AActor* ReplicatingActor = Target.OwnerActor.Get())
731   Если (UEngineReplicationBridge* ReplicationBridge = UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(ReplicatingActor))
733     Записывает в PackageMap значение ReplicationBridge->GetObjectReferencePackageMap()
738 Объявляет — UE::Net::FNetTokenResolveContext ResolveContext;
739 Записывает в ResolveContext.RemoteNetTokenStoreState значение Context.GetRemoteNetTokenStoreState()
740 Записывает в ResolveContext.NetTokenStore значение Context.GetNetTokenStore()
742 Если (PackageMap)
744   Вызывает PackageMap->InitForRead(&Source.PackageMapExports, ResolveContext)
747 Объявляет — uint32 NumDataBits = Source.DataBits.Num();
749 Если (NumDataBits > 0)
753   Объявляет — FNetBitReader Archive(PackageMap, static_cast<uint8*>((void*)Source.DataBits.GetData()), NumDataBits);
754   Объявляет — bool bOutSuccess = true;
755   Вызывает Target.NetSerialize(Archive, PackageMap, bOutSuccess)
```

<a id="sym-699246"></a>

## UE::Net::FReplicationProxyNetSerializer::CloneDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 760 · function

```
void UE::Net::FReplicationProxyNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 760–770

```
762 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
763 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
765 Вызывает FIrisPackageMapExportsUtil::CloneDynamicState(Context, TargetValue.QuantizedExports, SourceValue.QuantizedExports)
766 Вызывает TargetValue.DataBitsStorage.Clone(Context, SourceValue.DataBitsStorage)
767 Записывает в TargetValue.NumDataBits значение SourceValue.NumDataBits
768 Записывает в TargetValue.ByteCapacity значение SourceValue.ByteCapacity
769 Записывает в TargetValue.CachedPendingFrame значение SourceValue.CachedPendingFrame
```

<a id="sym-699247"></a>

## UE::Net::FReplicationProxyNetSerializer::FreeDynamicState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 772 · function

```
void UE::Net::FReplicationProxyNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 772–775

```
774 Вызывает FreeDynamicStateInternal(Context, *reinterpret_cast<QuantizedType*>(Args.Source))
```

<a id="sym-699248"></a>

## UE::Net::FReplicationProxyNetSerializer::FreeDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 777 · function

```
void UE::Net::FReplicationProxyNetSerializer::FreeDynamicStateInternal(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 777–784

```
780 Вызывает FIrisPackageMapExportsUtil::FreeDynamicState(Context, Value.QuantizedExports)
782 Вызывает Value.DataBitsStorage.Free(Context)
783 Записывает в Value.NumDataBits значение 0
```

<a id="sym-699249"></a>

## UE::Net::FReplicationProxyNetSerializer::GrowDynamicStateInternal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 786 · function

```
void UE::Net::FReplicationProxyNetSerializer::GrowDynamicStateInternal(FNetSerializationContext & Context,QuantizedType & Value,uint32 NewBitCount)
```

AST · строки 786–801

```
788 Вызывает checkSlow(NewBitCount > Value.NumDataBits)
790 Объявляет — const uint32 ByteCount = Align((NewBitCount + 7U) / 8U, AllocationAlignment);
792 Объявляет — const uint32 RequiredWordCount = Private::CalculateRequiredWordCount(NewBitCount);
793 Вызывает Value.DataBitsStorage.AdjustSize(Context, RequiredWordCount)
796 Объявляет — const uint32 LastWordIndex = ByteCount / 4U - 1U;
797 Записывает в static_cast<uint32*>(Value.DataBitsStorage.GetData())[LastWordIndex] значение 0U
799 Записывает в Value.ByteCapacity значение ByteCount
800 Записывает в Value.NumDataBits значение NewBitCount
```

<a id="sym-699250"></a>

## UE::Net::FReplicationProxyNetSerializer::AdjustStorageSize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 804 · function

```
void UE::Net::FReplicationProxyNetSerializer::AdjustStorageSize(FNetSerializationContext & Context,QuantizedType & Value,uint32 NewBitCount)
```

AST · строки 804–825

```
806 Объявляет — const uint32 NewByteCapacity = Align((NewBitCount + 7U) / 8U, AllocationAlignment);
807 Если (NewByteCapacity == 0)
810   Вызывает FreeDynamicStateInternal(Context, Value)
812 Иначе
812   Если (NewByteCapacity > Value.ByteCapacity)
814     Вызывает GrowDynamicStateInternal(Context, Value, NewBitCount)
817   Иначе
819     Записывает в Value.NumDataBits значение NewBitCount
822     Объявляет — const uint32 LastWordIndex = NewByteCapacity / 4U - 1U;
823     Записывает в static_cast<uint32*>(Value.DataBitsStorage.GetData())[LastWordIndex] значение 0U
```

<a id="sym-699251"></a>

## UE::Net::FReplicationProxyNetSerializer::CollectNetReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 827 · function

```
void UE::Net::FReplicationProxyNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 827–834

```
829 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
830 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
831 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<UE::Net::FNetReferenceCollector*>(Args.Collector);
833 Вызывает FIrisPackageMapExportsUtil::CollectNetReferences(Context, Value.QuantizedExports, Args.ChangeMaskInfo, Collector)
```

<a id="sym-699252"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 837 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ReplicationProxy,FReplicationProxyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-699253"></a>

## UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 840 · function

```
UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_ReplicationProxy. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 840–843

```
842 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ReplicationProxy)
```

<a id="sym-699254"></a>

## UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionNetSerializers.cpp, строка 845 · function

```
void UE::Net::FReplicationProxyNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_ReplicationProxy. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 845–848

```
847 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_ReplicationProxy)
```

<a id="sym-699255"></a>

## ANetworkPredictionReplicatedManager::ANetworkPredictionReplicatedManager

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 14 · function

```
ANetworkPredictionReplicatedManager::ANetworkPredictionReplicatedManager()
```

AST · строки 14–21

```
16 Записывает в bReplicates значение true
17 Записывает в NetPriority значение 1000.f
19 Вызывает SetNetUpdateFrequency(0.125f)
20 Записывает в bAlwaysRelevant значение true
```

<a id="sym-699256"></a>

## ANetworkPredictionReplicatedManager::BeginPlay

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 23 · function

```
void ANetworkPredictionReplicatedManager::BeginPlay()
```

AST · строки 23–36

```
25 Вызывает Super::BeginPlay()
26 Если (GetLocalRole() == ROLE_Authority)
28   Вызывает OnAuthoritySpawnDelegate.Broadcast(this)
30 Иначе
32   Объявляет — UNetworkPredictionWorldManager* NetworkPredictionWorldManager = GetWorld()->GetSubsystem<UNetworkPredictionWorldManager>();
33   Вызывает npCheckSlow(NetworkPredictionWorldManager)
34   Записывает в NetworkPredictionWorldManager->ReplicatedManager значение this
```

<a id="sym-699257"></a>

## ANetworkPredictionReplicatedManager::GetLifetimeReplicatedProps

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 38 · function

```
void ANetworkPredictionReplicatedManager::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 38–46

```
40 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
42 Объявляет — FDoRepLifetimeParams SharedParams;
43 Записывает в SharedParams.bIsPushBased значение true
45 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(ANetworkPredictionReplicatedManager, SharedPackageMap, SharedParams)
```

<a id="sym-699258"></a>

## ANetworkPredictionReplicatedManager::OnAuthoritySpawn

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 48 · function

```
FDelegateHandle ANetworkPredictionReplicatedManager::OnAuthoritySpawn(const TFunction<void (ANetworkPredictionReplicatedManager *)> & Func)
```

AST · строки 48–57

```
50 Если (AuthorityInstance.IsValid())
52   Вызывает Func(AuthorityInstance.Get())
56 Возвращает OnAuthoritySpawnDelegate.AddLambda(Func)
```

<a id="sym-699259"></a>

## ANetworkPredictionReplicatedManager::GetIDForObject

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 59 · function

```
uint8 ANetworkPredictionReplicatedManager::GetIDForObject(UObject * Obj) const
```

AST · строки 59–74

```
62 Цикл — for (auto It = SharedPackageMap.Items.CreateConstIterator(); It; ++It)
64   Объявляет — const FSharedPackageMapItem& Item = *It;
65   Если (Item.SoftPtr.Get() == Obj)
67     Вызывает npCheckSlow(It.GetIndex() < TNumericLimits<uint8>::Max())
68     Возвращает (uint8)It.GetIndex()
72 Вызывает npEnsureMsgf(false, TEXT("Could not find Object %s in SharedPackageMap."), *GetNameSafe(Obj))
73 Возвращает 0
```

<a id="sym-699260"></a>

## ANetworkPredictionReplicatedManager::GetObjectForID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 76 · function

```
TSoftObjectPtr<UObject> ANetworkPredictionReplicatedManager::GetObjectForID(uint8 ID) const
```

AST · строки 76–84

```
78 Если (SharedPackageMap.Items.IsValidIndex(ID))
80   Возвращает SharedPackageMap.Items[ID].SoftPtr
83 Возвращает TSoftObjectPtr<UObject>()
```

<a id="sym-699261"></a>

## ANetworkPredictionReplicatedManager::AddObjectToSharedPackageMap

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicatedManager.cpp, строка 86 · function

```
uint8 ANetworkPredictionReplicatedManager::AddObjectToSharedPackageMap(TSoftObjectPtr<UObject> SoftPtr)
```

AST · строки 86–103

```
88 Если (SharedPackageMap.Items.Num()+1 >= TNumericLimits<uint8>::Max())
90   Вызывает UE_LOGF(LogTemp, Warning, "Mock SharedPackageMap has overflowed!")
91   Перебор — for (FSharedPackageMapItem& Item : SharedPackageMap.Items)
93     Вызывает UE_LOGF(LogTemp, Warning, "   %ls", *Item.SoftPtr.ToString())
95   Вызывает ensureMsgf(false, TEXT("SharedPackageMap overflowed"))
96   Возвращает 0
99 Вызывает SharedPackageMap.Items.Add(FSharedPackageMapItem{SoftPtr})
100 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(ANetworkPredictionReplicatedManager, SharedPackageMap, this)
102 Возвращает SharedPackageMap.Items.Num()-1
```

<a id="sym-699262"></a>

## FReplicationProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 18 · function

```
void FReplicationProxy::Init(FNetworkPredictionProxy * InNetSimProxy,EReplicationProxyTarget InReplicationTarget)
```

AST · строки 18–22

```
20 Записывает в NetSimProxy значение InNetSimProxy
21 Записывает в ReplicationTarget значение InReplicationTarget
```

<a id="sym-699263"></a>

## FReplicationProxy::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 24 · function

```
bool FReplicationProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 24–40

```
26 Если (NetSerializeFunc)
28   Объявляет — FNetSerializeParams P(Ar, Map);
29   Вызывает NetSerializeFunc(P)
30   Записывает в bOutSuccess значение !Ar.IsError()
31   Возвращает true
33 Иначе
35   Вызывает UE_LOGF(LogNetworkPrediction, Verbose, "NetSerializeFunc not set for FReplicationProxy %d. This may occur as replication begins if using Iris, but should subside once the object's net role is established.", EnumToUnderlyingType(ReplicationTarget))
38 Записывает в bOutSuccess значение false
39 Возвращает true
```

<a id="sym-699264"></a>

## FReplicationProxy::OnPreReplication

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 42 · function

```
void FReplicationProxy::OnPreReplication()
```

AST · строки 42–48

```
44 Если (NetSimProxy)
46   Записывает в CachedPendingFrame значение NetSimProxy->GetPendingFrame()
```

<a id="sym-699265"></a>

## FReplicationProxy::Identical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 50 · function

```
bool FReplicationProxy::Identical(const FReplicationProxy * Other,uint32 PortFlags) const
```

AST · строки 50–53

```
52 Возвращает (CachedPendingFrame == Other->CachedPendingFrame)
```

<a id="sym-699266"></a>

## FServerReplicationRPCParameter::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 58 · function

```
bool FServerReplicationRPCParameter::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 58–95

```
60 Записывает в CachedPackageMap значение Map
63 Объявляет — uint32 NumBits = DataBits.Num();
64 Вызывает Ar.SerializeIntPacked(NumBits)
66 Если (NumBits > FServerReplicationRPCParameter::MaxNumBits)
69   Вызывает UE_LOGF(LogNetworkPrediction, Error, "FServerReplicationRPCParameter::NetSerialize: Dropping incoming RPC param due to NumBits (%d) exceeding allowable limit (%d).", NumBits, FServerReplicationRPCParameter::MaxNumBits)
70   Записывает в bOutSuccess значение false
71   Возвращает true
74 Если (Ar.IsLoading())
76   Вызывает DataBits.Init(0, NumBits)
78 Иначе
78   Если (Ar.IsSaving() && NetTokensPendingExport.Num())
82     Если (UE::Net::FNetTokenExportContext* ExportContext = UE::Net::FNetTokenExportContext::GetNetTokenExportContext(Ar))
84       Вызывает ExportContext->AppendNetTokensPendingExport(NetTokensPendingExport)
89 Вызывает Ar.SerializeBits(DataBits.GetData(), NumBits)
91 Записывает в bOutSuccess значение !Ar.IsError()
92 Возвращает true
```

<a id="sym-699267"></a>

## FServerReplicationRPCParameter::SerializeToProxy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 97 · function

```
bool FServerReplicationRPCParameter::SerializeToProxy(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 97–105

```
99 Вызывает check (Ar.IsSaving())
100 Вызывает check (Proxy)
102 Вызывает Proxy->NetSerialize(Ar, Map, bOutSuccess)
104 Возвращает !Ar.IsError()
```

<a id="sym-699268"></a>

## FServerReplicationRPCParameter::GetIrisPackageMapToCaptureReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 108 · function

```
UIrisObjectReferencePackageMap * FServerReplicationRPCParameter::GetIrisPackageMapToCaptureReferences(UNetConnection * NetConnection,UE::Net::FIrisPackageMapExports & TargetPkgMapExports)
```

AST · строки 108–123

```
110 Объявляет — using namespace UE::Net;
112 Если (const UEngineReplicationBridge* Bridge = FReplicationSystemUtil::GetActorReplicationBridge(NetConnection))
114   Если (UIrisObjectReferencePackageMap* ObjectReferencePackageMap = Bridge->GetObjectReferencePackageMap())
116     Вызывает ObjectReferencePackageMap->InitForWrite(&TargetPkgMapExports)
118     Возвращает ObjectReferencePackageMap
122 Возвращает nullptr
```

<a id="sym-699269"></a>

## FServerReplicationRPCParameter::GetIrisPackageMapToReadReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 126 · function

```
UIrisObjectReferencePackageMap * FServerReplicationRPCParameter::GetIrisPackageMapToReadReferences(const UNetConnection * NetConnection,UE::Net::FIrisPackageMapExports & TargetPkgMapExports)
```

AST · строки 126–142

```
128 Объявляет — using namespace UE::Net;
130 Если (const UEngineReplicationBridge* Bridge = FReplicationSystemUtil::GetActorReplicationBridge(NetConnection))
132   Если (UIrisObjectReferencePackageMap* ObjectReferencePackageMap = Bridge->GetObjectReferencePackageMap())
134     Объявляет — const UReplicationSystem* ReplicationSystem = UE::Net::FReplicationSystemUtil::GetReplicationSystem(NetConnection->GetDriver());
135     Вызывает ObjectReferencePackageMap->InitForRead(&TargetPkgMapExports, ReplicationSystem->GetNetTokenResolveContext(NetConnection->GetConnectionHandle().GetParentConnectionId()))
137     Возвращает ObjectReferencePackageMap
141 Возвращает nullptr
```

<a id="sym-699270"></a>

## FScopedBandwidthLimitBypass::FScopedBandwidthLimitBypass

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 148 · function

```
FScopedBandwidthLimitBypass::FScopedBandwidthLimitBypass(AActor * OwnerActor)
```

AST · строки 148–158

```
150 Если (OwnerActor)
152   Записывает в CachedNetConnection значение OwnerActor->GetNetConnection()
153   Если (CachedNetConnection)
155     Записывает в RestoreBits значение CachedNetConnection->QueuedBits + CachedNetConnection->SendBuffer.GetNumBits()
```

<a id="sym-699271"></a>

## FScopedBandwidthLimitBypass::~FScopedBandwidthLimitBypass

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionReplicationProxy.cpp, строка 160 · function

```
FScopedBandwidthLimitBypass::~FScopedBandwidthLimitBypass()
```

AST · строки 160–166

```
162 Если (CachedNetConnection)
164   Записывает в CachedNetConnection->QueuedBits значение RestoreBits - CachedNetConnection->SendBuffer.GetNumBits()
```

<a id="sym-699272"></a>

## UNetworkPredictionSettingsObject::PostEditChangeProperty

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 15 · function

```
void UNetworkPredictionSettingsObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 15–26

```
17 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
19 Цикл — for (TObjectIterator<UNetworkPredictionWorldManager> It; It; ++It)
21   Если (!It->HasAnyFlags(RF_ClassDefaultObject))
23     Вызывает It->SyncNetworkPredictionSettings(this)
```

<a id="sym-699273"></a>

## UE_NETWORK_PREDICTION::DrawText

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 42 · function

```
FORCENOINLINE void UE_NETWORK_PREDICTION::DrawText(FDevMenuState & State,UCanvas * Canvas,const TCHAR * Str,float & X,float & Y,bool bEnabled=true)
```

AST · строки 42–61

```
44 Объявляет — float XL = 0.f;
45 Объявляет — float YL = 0.f;
47 Если (bEnabled)
49   Вызывает Canvas->SetDrawColor(FColor::White)
51 Иначе
53   Вызывает Canvas->SetDrawColor(FColor(150, 150, 150))
56 Вызывает Canvas->StrLen(GEngine->GetMediumFont(), Str, XL, YL)
57 Обновляет Y операцией += с Canvas->DrawText(GEngine->GetMediumFont(), Str, X, Y)
59 Записывает в State.LastMaxY значение Y
60 Записывает в State.LastMaxX значение FMath::Max<float>(State.LastMaxX, X + XL)
```

<a id="sym-699274"></a>

## UE_NETWORK_PREDICTION::DrawDevHUD

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 63 · function

```
FORCENOINLINE void UE_NETWORK_PREDICTION::DrawDevHUD(TMap<TWeakObjectPtr<UWorld>,FDevMenuState> & WorldHandlesMap,AHUD * HUD,UCanvas * Canvas)
```

AST · строки 63–114

```
65 Объявляет — FDevMenuState& State = WorldHandlesMap.FindOrAdd(HUD->GetWorld());
66 Если (!State.bIsActive)
68   Завершает вызов без значения
71 Объявляет — float YPos = Canvas->SizeY * 0.45f;
72 Объявляет — float XPos = 24.f;
73 Объявляет — float Pad = 4.f;
75 Объявляет — FCanvasTileItem TileItem(FVector2D(XPos-Pad, YPos-Pad), FVector2D(State.LastMaxX - XPos + (Pad*2.f), State.LastMaxY - YPos + (Pad*2.f)), FLinearColor(0.05f, 0.05f, 0.05f, 0.25f));
76 Вызывает Canvas->DrawItem(TileItem)
78 Записывает в State.LastMaxX значение 0.f
79 Записывает в State.LastMaxY значение 0.f
84 Если (State.ActiveHUD == INDEX_NONE)
86   Цикл — for (int32 idx=0; idx < State.DevHUDs.Num(); ++idx)
88     Объявляет — const FNetworkPredictionDevHUD& DevHUD = State.DevHUDs[idx];
89     Объявляет — const bool bEnabled = (!DevHUD.bRequireNotPIE || !GIsEditor) && (!DevHUD.bRequirePIE || GIsEditor);
91     Вызывает DrawText(State, Canvas, *FString::Printf(TEXT("[%d] %s"), idx+1, *DevHUD.HUDName), XPos, YPos, bEnabled)
94   Вызывает DrawText(State, Canvas, TEXT(" "), XPos, YPos)
95   Вызывает DrawText(State, Canvas, TEXT("[0] HIDE Dev HUD"), XPos, YPos)
97 Иначе
97   Если (State.DevHUDs.IsValidIndex(State.ActiveHUD))
99     Объявляет — const FNetworkPredictionDevHUD& DevHUD = State.DevHUDs[State.ActiveHUD];
100     Цикл — for (int32 idx=0; idx < DevHUD.Items.Num(); ++idx)
102       Объявляет — const FNetworkPredictionDevHUDItem& HUDItem = DevHUD.Items[idx];
103       Объявляет — const bool bEnabled = (!HUDItem.bRequireNotPIE || !GIsEditor) && (!HUDItem.bRequirePIE || GIsEditor);
104       Вызывает DrawText(State, Canvas, *FString::Printf(TEXT("[%d] %s"), idx+1, *HUDItem.DisplayName), XPos, YPos, bEnabled)
107     Вызывает DrawText(State, Canvas, TEXT(" "), XPos, YPos)
108     Вызывает DrawText(State, Canvas, TEXT("[0] Back"), XPos, YPos)
110   Иначе
112     Вызывает DrawText(State, Canvas, TEXT("???"), XPos, YPos)
```

<a id="sym-699275"></a>

## UE_NETWORK_PREDICTION::DevMenu

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 116 · function

```
FORCENOINLINE void UE_NETWORK_PREDICTION::DevMenu(const TArray<FString> & Args,UWorld * InWorld)
```

AST · строки 116–263

```
118 Объявляет — static TMap<TWeakObjectPtr<UWorld>, FDevMenuState> WorldHandlesMap;
120 Объявляет — FDevMenuState& State = WorldHandlesMap.FindOrAdd(InWorld);
122 Объявляет — int32 Choice = INDEX_NONE;
123 Если (Args.Num() > 0)
125   Вызывает LexFromString(Choice, *Args[0])
128 Если (Choice == 0)
130   Если (State.ActiveHUD == INDEX_NONE)
132     Записывает в State.bIsActive значение !State.bIsActive
134   Иначе
136     Записывает в State.ActiveHUD значение INDEX_NONE
138   Завершает вызов без значения
141 Если (State.DevHUDs.Num() <= 0)
143   Объявляет — const UNetworkPredictionSettingsObject* Settings = GetDefault<UNetworkPredictionSettingsObject>();
144   Вызывает check(Settings)
145   Записывает в State.DevHUDs значение Settings->DevHUDs
147   Объявляет — ALevelScriptActor* LevelScript = InWorld->GetLevelScriptActor();
148   Объявляет — FNetworkPredictionDevHUD& LevelScriptDevHUD = State.DevHUDs.InsertDefaulted_GetRef(0);
149   Записывает в LevelScriptDevHUD.HUDName значение TEXT("Level Script")
150   Если (LevelScript)
152     Цикл — for (TFieldIterator<UFunction> FunctionIt(LevelScript->GetClass(), EFieldIteratorFlags::ExcludeSuper); FunctionIt; ++FunctionIt)
154       Объявляет — UFunction* Func = *FunctionIt;
155       Если (Func->HasAnyFunctionFlags(EFunctionFlags::FUNC_UbergraphFunction | EFunctionFlags::FUNC_Event))
157         Переходит к следующей итерации — continue;
159       Если (!Func->HasAllFunctionFlags(EFunctionFlags::FUNC_BlueprintCallable))
161         Переходит к следующей итерации — continue;
164       Объявляет — FString CommandStr = FString::Printf(TEXT("ServerExec \"ce \\\"%s\\\""), *Func->GetName());
165       Цикл — for (TFieldIterator<FProperty> It(Func); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
167         Обновляет CommandStr операцией += с TEXT(" 0")
169       Обновляет CommandStr операцией += с TEXT("\"")
171       Объявляет — FNetworkPredictionDevHUDItem& Item = LevelScriptDevHUD.Items.AddDefaulted_GetRef();
173       Записывает в Item.DisplayName значение FunctionIt->GetName()
174       Записывает в Item.ExecCommand значение CommandStr
175       Записывает в Item.bAutoBack значение false
177       Если (LevelScriptDevHUD.Items.Num() == 9)
179         Выходит из ближайшего цикла или switch — break;
185 Если (!State.bIsActive)
187   Записывает в State.bIsActive значение true
189 Иначе
189   Если (State.ActiveHUD == INDEX_NONE)
191     Если (State.DevHUDs.IsValidIndex(Choice-1))
193       Если ((!State.DevHUDs[Choice-1].bRequirePIE || GIsEditor) && (!State.DevHUDs[Choice-1].bRequireNotPIE || !GIsEditor))
195         Записывает в State.ActiveHUD значение Choice-1
199   Иначе
201     Если (State.DevHUDs.IsValidIndex(State.ActiveHUD))
203       Объявляет — const FNetworkPredictionDevHUD& DevHUD = State.DevHUDs[State.ActiveHUD];
204       Если (DevHUD.Items.IsValidIndex(Choice-1))
206         Объявляет — const FNetworkPredictionDevHUDItem& Item = DevHUD.Items[Choice-1];
207         Если ((!Item.bRequirePIE || GIsEditor) && (!Item.bRequireNotPIE || !GIsEditor))
209           Если (ULocalPlayer* LocalPlayer = InWorld->GetFirstLocalPlayerFromController())
211             Вызывает LocalPlayer->Exec(InWorld, *Item.ExecCommand, *GLog)
212             Если (Item.bAutoBack)
214               Записывает в State.ActiveHUD значение INDEX_NONE
223 Объявляет — TWeakObjectPtr<UWorld> WeakWorld(InWorld);
224 Объявляет — bool bRegisteredInput = false;
225 Объявляет — auto BindInput = [&bRegisteredInput, WeakWorld]() { if (UWorld* World = WeakWorld.Get()) { if (ULocalPlayer* LocalPlayer = World->GetFirstLocalPlayerFromController()) { //LocalPlayer->Exec(InWorld, *FString::Printf(TEXT("setbind %d \"np2.DevMenu %d\n"), i, i), *GLog); LocalPlayer->Exec(World, TEXT("setbind one \"np2.DevMenu 1\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind two \"np2.DevMenu 2\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind three \"np2.DevMenu 3\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind four \"np2.DevMenu 4\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind five \"np2.DevMenu 5\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind six \"np2.DevMenu 6\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind seven \"np2.DevMenu 7\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind eight \"np2.DevMenu 8\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind nine \"np2.DevMenu 9\""), *GLog); LocalPlayer->Exec(World, TEXT("setbind zero \"np2.DevMenu 0\""), *GLog); bRegisteredInput = true; } } };
248 Если (!bRegisteredInput)
250   Вызывает BindInput()
253 Объявляет — static FDelegateHandle Handle;
254 Если (Handle.IsValid())
256   Завершает вызов без значения
259 Записывает в Handle значение AHUD::OnHUDPostRender.AddLambda([](AHUD* HUD, UCanvas* Canvas) { DrawDevHUD(WorldHandlesMap, HUD, Canvas); })
```

<a id="sym-699276"></a>

## UE_NETWORK_PREDICTION::DevMenu::__anon181bbba40102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 226 · function

```
UE_NETWORK_PREDICTION::DevMenu::__anon181bbba40102()
```

Лямбда AST · строки 226–246

```
225 Захват лямбды — [&bRegisteredInput, WeakWorld]
227 Если (UWorld* World = WeakWorld.Get())
229   Если (ULocalPlayer* LocalPlayer = World->GetFirstLocalPlayerFromController())
233     Вызывает LocalPlayer->Exec(World, TEXT("setbind one \"np2.DevMenu 1\""), *GLog)
234     Вызывает LocalPlayer->Exec(World, TEXT("setbind two \"np2.DevMenu 2\""), *GLog)
235     Вызывает LocalPlayer->Exec(World, TEXT("setbind three \"np2.DevMenu 3\""), *GLog)
236     Вызывает LocalPlayer->Exec(World, TEXT("setbind four \"np2.DevMenu 4\""), *GLog)
237     Вызывает LocalPlayer->Exec(World, TEXT("setbind five \"np2.DevMenu 5\""), *GLog)
238     Вызывает LocalPlayer->Exec(World, TEXT("setbind six \"np2.DevMenu 6\""), *GLog)
239     Вызывает LocalPlayer->Exec(World, TEXT("setbind seven \"np2.DevMenu 7\""), *GLog)
240     Вызывает LocalPlayer->Exec(World, TEXT("setbind eight \"np2.DevMenu 8\""), *GLog)
241     Вызывает LocalPlayer->Exec(World, TEXT("setbind nine \"np2.DevMenu 9\""), *GLog)
242     Вызывает LocalPlayer->Exec(World, TEXT("setbind zero \"np2.DevMenu 0\""), *GLog)
243     Записывает в bRegisteredInput значение true
```

<a id="sym-699277"></a>

## UE_NETWORK_PREDICTION::DevMenu::__anon181bbba40202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 260 · function

```
UE_NETWORK_PREDICTION::DevMenu::__anon181bbba40202(AHUD* HUD, UCanvas* Canvas)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Вызывает DrawDevHUD(WorldHandlesMap, HUD, Canvas)
```

<a id="sym-699278"></a>

## __anon181bbba40302

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionSettings.cpp, строка 268 · function

```
__anon181bbba40302(const TArray< FString >& Args, UWorld* InWorld)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — []
269 Вызывает UE_NETWORK_PREDICTION::DevMenu(Args, InWorld)
```

<a id="sym-699279"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 30 · function

```
NetworkPredictionChannel,"Traces network prediction system operations including simulation state, client/server reconciliation, rollback injection, input commands, sync state, auxiliary state, physics state, buffered input, fixed tick offsets, out-of-band state modifications, and system faults for debugging networked gameplay prediction." UE_TRACE_EVENT_BEGIN(NetworkPrediction,SimScope)
```

Границы Ctags · строки 30–156

```
150 Объявляет — const uint16 AttachmentSize = Builder.Len() * sizeof(FStringBuilderBase::ElementType);
152 Операция — UE_TRACE_LOG(NetworkPrediction, SimulationCreated, NetworkPredictionChannel) << SimulationCreated.SimulationID((int32)ID) << SimulationCreated.TraceID(ID.GetTraceID()) << SimulationCreated.DebugName(Builder.ToString(), Builder.Len())
```

<a id="sym-699280"></a>

## FNetworkPredictionTrace::TraceWorldFrameStart

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 158 · function

```
void FNetworkPredictionTrace::TraceWorldFrameStart(UGameInstance * GameInstance,float DeltaSeconds)
```

AST · строки 158–169

```
160 Если (!GameInstance || GameInstance->GetWorld()->GetNetMode() == NM_Standalone)
163   Завершает вызов без значения
166 Операция — UE_TRACE_LOG(NetworkPrediction, WorldFrameStart, NetworkPredictionChannel) << WorldFrameStart.EngineFrameNumber(GFrameNumber) << WorldFrameStart.DeltaSeconds(DeltaSeconds)
```

<a id="sym-699281"></a>

## FNetworkPredictionTrace::TraceSimulationConfig

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 171 · function

```
void FNetworkPredictionTrace::TraceSimulationConfig(int32 TraceID,ENetRole NetRole,bool bHasNetConnection,const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionInstanceConfig & Config,int32 ServiceMask)
```

AST · строки 171–181

```
173 Вызывает npEnsureMsgf(NetRole != ENetRole::ROLE_None && NetRole != ENetRole::ROLE_MAX, TEXT("Invalid NetRole %d"), NetRole)
175 Операция — UE_TRACE_LOG(NetworkPrediction, SimulationConfig, NetworkPredictionChannel) << SimulationConfig.TraceID(TraceID) << SimulationConfig.NetRole((uint8)NetRole) << SimulationConfig.bHasNetConnection((uint8)bHasNetConnection) << SimulationConfig.TickingPolicy((uint8)Archetype.TickingMode) << SimulationConfig.ServiceMask(ServiceMask)
```

<a id="sym-699282"></a>

## FNetworkPredictionTrace::TraceSimulationScope

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 183 · function

```
void FNetworkPredictionTrace::TraceSimulationScope(int32 TraceID)
```

AST · строки 183–187

```
185 Операция — UE_TRACE_LOG(NetworkPrediction, SimulationScope, NetworkPredictionChannel) << SimulationScope.TraceID(TraceID)
```

<a id="sym-699283"></a>

## FNetworkPredictionTrace::TraceSimState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 189 · function

```
void FNetworkPredictionTrace::TraceSimState(int32 TraceID)
```

AST · строки 189–193

```
191 Операция — UE_TRACE_LOG(NetworkPrediction, SimState, NetworkPredictionChannel) << SimState.TraceID(TraceID)
```

<a id="sym-699284"></a>

## FNetworkPredictionTrace::TraceTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 195 · function

```
void FNetworkPredictionTrace::TraceTick(int32 StartMS,int32 DeltaMS,int32 OutputFrame)
```

AST · строки 195–201

```
197 Операция — UE_TRACE_LOG(NetworkPrediction, Tick, NetworkPredictionChannel) << Tick.StartMS(StartMS) << Tick.DeltaMS(DeltaMS) << Tick.OutputFrame(OutputFrame)
```

<a id="sym-699285"></a>

## FNetworkPredictionTrace::TraceSimTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 203 · function

```
void FNetworkPredictionTrace::TraceSimTick(int32 TraceID)
```

AST · строки 203–207

```
205 Операция — UE_TRACE_LOG(NetworkPrediction, SimTick, NetworkPredictionChannel) << SimTick.TraceID(TraceID)
```

<a id="sym-699286"></a>

## FNetworkPredictionTrace::TraceUserState_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 209 · function

```
void FNetworkPredictionTrace::TraceUserState_Internal(ETraceUserState StateType,FAnsiStringBuilderBase & Builder)
```

AST · строки 209–232

```
211 Выбор ветви — switch(StateType)
213   Ветка ETraceUserState::Input
215     Операция — UE_TRACE_LOG(NetworkPrediction, InputCmd, NetworkPredictionChannel) << InputCmd.Value(Builder.GetData(), Builder.Len())
217     Выходит из ближайшего цикла или switch — break;
219   Ветка ETraceUserState::Sync
221     Операция — UE_TRACE_LOG(NetworkPrediction, SyncState, NetworkPredictionChannel) << SyncState.Value(Builder.GetData(), Builder.Len())
223     Выходит из ближайшего цикла или switch — break;
225   Ветка ETraceUserState::Aux
227     Операция — UE_TRACE_LOG(NetworkPrediction, AuxState, NetworkPredictionChannel) << AuxState.Value(Builder.GetData(), Builder.Len())
229     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-699287"></a>

## FNetworkPredictionTrace::TraceNetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 234 · function

```
void FNetworkPredictionTrace::TraceNetRecv(int32 Frame,int32 TimeMS)
```

AST · строки 234–239

```
236 Операция — UE_TRACE_LOG(NetworkPrediction, NetRecv, NetworkPredictionChannel) << NetRecv.Frame(Frame) << NetRecv.TimeMS(TimeMS)
```

<a id="sym-699288"></a>

## FNetworkPredictionTrace::TraceReconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 241 · function

```
void FNetworkPredictionTrace::TraceReconcile(const FAnsiStringView & StrView)
```

AST · строки 241–245

```
243 Операция — UE_TRACE_LOG(NetworkPrediction, Reconcile, NetworkPredictionChannel) << Reconcile.UserString(StrView.GetData(), StrView.Len())
```

<a id="sym-699289"></a>

## FNetworkPredictionTrace::TraceShouldReconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 247 · function

```
void FNetworkPredictionTrace::TraceShouldReconcile(int32 TraceID)
```

AST · строки 247–251

```
249 Операция — UE_TRACE_LOG(NetworkPrediction, ShouldReconcile, NetworkPredictionChannel) << ShouldReconcile.TraceID(TraceID)
```

<a id="sym-699290"></a>

## FNetworkPredictionTrace::TraceRollbackInject

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 253 · function

```
void FNetworkPredictionTrace::TraceRollbackInject(int32 TraceID)
```

AST · строки 253–257

```
255 Операция — UE_TRACE_LOG(NetworkPrediction, RollbackInject, NetworkPredictionChannel) << RollbackInject.TraceID(TraceID)
```

<a id="sym-699291"></a>

## FNetworkPredictionTrace::TracePIEStart

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 259 · function

```
void FNetworkPredictionTrace::TracePIEStart()
```

AST · строки 259–263

```
261 Операция — UE_TRACE_LOG(NetworkPrediction, PieBegin, NetworkPredictionChannel) << PieBegin.EngineFrameNumber(GFrameNumber)
```

<a id="sym-699292"></a>

## FNetworkPredictionTrace::TraceWorldPreInit

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 265 · function

```
void FNetworkPredictionTrace::TraceWorldPreInit()
```

AST · строки 265–272

```
267 Операция — UE_TRACE_LOG(NetworkPrediction, Version, NetworkPredictionChannel) << Version.Version((uint32)NetworkPredictionTraceInternal::NetworkPredictionTraceVersion)
270 Операция — UE_TRACE_LOG(NetworkPrediction, WorldPreInit, NetworkPredictionChannel) << WorldPreInit.EngineFrameNumber(GFrameNumber)
```

<a id="sym-699293"></a>

## FNetworkPredictionTrace::TracePushInputFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 274 · function

```
void FNetworkPredictionTrace::TracePushInputFrame(int32 Frame)
```

AST · строки 274–278

```
276 Операция — UE_TRACE_LOG(NetworkPrediction, PushInputFrame, NetworkPredictionChannel) << PushInputFrame.Frame(Frame)
```

<a id="sym-699294"></a>

## FNetworkPredictionTrace::TraceFixedTickOffset

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 280 · function

```
void FNetworkPredictionTrace::TraceFixedTickOffset(int32 Offset,bool bChanged)
```

AST · строки 280–285

```
282 Операция — UE_TRACE_LOG(NetworkPrediction, FixedTickOffset, NetworkPredictionChannel) << FixedTickOffset.Offset(Offset) << FixedTickOffset.Changed(bChanged)
```

<a id="sym-699295"></a>

## FNetworkPredictionTrace::TraceBufferedInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 287 · function

```
void FNetworkPredictionTrace::TraceBufferedInput(int32 NumBufferedFrames,bool bFault)
```

AST · строки 287–292

```
289 Операция — UE_TRACE_LOG(NetworkPrediction, BufferedInput, NetworkPredictionChannel) << BufferedInput.NumBufferedFrames(NumBufferedFrames) << BufferedInput.bFault(bFault)
```

<a id="sym-699296"></a>

## FNetworkPredictionTrace::TraceProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 294 · function

```
void FNetworkPredictionTrace::TraceProduceInput(int32 TraceID)
```

AST · строки 294–298

```
296 Операция — UE_TRACE_LOG(NetworkPrediction, ProduceInput, NetworkPredictionChannel) << ProduceInput.TraceID(TraceID)
```

<a id="sym-699297"></a>

## FNetworkPredictionTrace::TraceOOBStateMod

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 300 · function

```
void FNetworkPredictionTrace::TraceOOBStateMod(int32 TraceID,int32 Frame,const FAnsiStringView & StrView)
```

AST · строки 300–306

```
302 Операция — UE_TRACE_LOG(NetworkPrediction, OOBStateMod, NetworkPredictionChannel) << OOBStateMod.TraceID(TraceID) << OOBStateMod.Frame(Frame) << OOBStateMod.Source(StrView.GetData(), StrView.Len())
```

<a id="sym-699298"></a>

## FNetworkPredictionTrace::TraceSystemFault

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionTrace.cpp, строка 308 · function

```
void FNetworkPredictionTrace::TraceSystemFault(const TCHAR * Fmt,...)
```

AST · строки 308–321

```
310 Объявляет — TStringBuilder<512> Builder;
312 Объявляет — va_list Args;
313 Вызывает va_start(Args, Fmt)
314 Вызывает Builder.AppendV(Fmt, Args)
315 Вызывает va_end(Args)
317 Вызывает UE_LOGF(LogNetworkPrediction, Log, "SystemFault: %ls", Builder.ToString())
319 Операция — UE_TRACE_LOG(NetworkPrediction, SystemFault, NetworkPredictionChannel) << SystemFault.Message(Builder.GetData(), Builder.Len())
```

<a id="sym-699299"></a>

## UNetworkPredictionWorldManager::UNetworkPredictionWorldManager

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 22 · function

```
UNetworkPredictionWorldManager::UNetworkPredictionWorldManager()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-699300"></a>

## UNetworkPredictionWorldManager::Initialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 27 · function

```
void UNetworkPredictionWorldManager::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 27–40

```
29 Объявляет — UWorld* World = GetWorld();
30 Вызывает check(World)
32 Если (World->WorldType == EWorldType::PIE || World->WorldType == EWorldType::Game)
34   Записывает в PreTickDispatchHandle значение FWorldDelegates::OnWorldTickStart.AddUObject(this, &UNetworkPredictionWorldManager::OnWorldPreTick)
35   Записывает в PostTickDispatchHandle значение World->OnPostTickDispatch().AddUObject(this, &UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate)
36   Записывает в PreWorldActorTickHandle значение FWorldDelegates::OnWorldPreActorTick.AddUObject(this, &UNetworkPredictionWorldManager::BeginNewSimulationFrame)
38   Вызывает SyncNetworkPredictionSettings(GetDefault<UNetworkPredictionSettingsObject>())
```

<a id="sym-699301"></a>

## UNetworkPredictionWorldManager::Deinitialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 42 · function

```
void UNetworkPredictionWorldManager::Deinitialize()
```

AST · строки 42–59

```
44 Если (UWorld* World = GetWorld())
46   Если (PreTickDispatchHandle.IsValid())
48     Вызывает FWorldDelegates::OnWorldTickStart.Remove(PreTickDispatchHandle)
50   Если (PostTickDispatchHandle.IsValid())
52     Вызывает World->OnPostTickDispatch().Remove(PostTickDispatchHandle)
54   Если (PreWorldActorTickHandle.IsValid())
56     Вызывает FWorldDelegates::OnWorldPreActorTick.Remove(PreWorldActorTickHandle)
```

<a id="sym-699302"></a>

## UNetworkPredictionWorldManager::SyncNetworkPredictionSettings

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 61 · function

```
void UNetworkPredictionWorldManager::SyncNetworkPredictionSettings(const UNetworkPredictionSettingsObject * SettingsObj)
```

Выполняет присваивание this->Settings из SettingsObj->Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в this->Settings значение SettingsObj->Settings
```

<a id="sym-699303"></a>

## UNetworkPredictionWorldManager::OnWorldPreTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 70 · function

```
void UNetworkPredictionWorldManager::OnWorldPreTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

AST · строки 70–90

```
72 Если (InWorld != GetWorld())
74   Завершает вызов без значения
77 Вызывает UE_NP_TRACE_WORLD_FRAME_START(InWorld->GetGameInstance(), InDeltaSeconds)
80 Объявляет — const float FixedTickFrameRate = (GEngine && GEngine->bUseFixedFrameRate) ? GEngine->FixedFrameRate : Settings.FixedTickFrameRate;
82 Вызывает OnWorldPreTick_Internal(InDeltaSeconds, FixedTickFrameRate)
85 Если (!ReplicatedManager && InWorld->GetNetMode() != NM_Client)
87   Объявляет — UClass* ReplicatedManagerClass = GetDefault<UNetworkPredictionSettingsObject>()->Settings.ReplicatedManagerClassOverride.Get();
88   Записывает в ReplicatedManager значение ReplicatedManagerClass ? InWorld->SpawnActor<ANetworkPredictionReplicatedManager>(ReplicatedManagerClass) : InWorld->SpawnActor<ANetworkPredictionReplicatedManager>()
```

<a id="sym-699304"></a>

## UNetworkPredictionWorldManager::OnWorldPreTick_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 92 · function

```
void UNetworkPredictionWorldManager::OnWorldPreTick_Internal(float InDeltaSeconds,float InFixedFrameRate)
```

AST · строки 92–109

```
95 Записывает в FixedTickState.FixedStepRealTimeMS значение (1.f / InFixedFrameRate) * 1000.f
96 Записывает в FixedTickState.FixedStepMS значение (int32)FixedTickState.FixedStepRealTimeMS
101 Записывает в FixedTickState.FixedStepDilatedRealTimeMS значение FixedTickState.FixedStepRealTimeMS
103 Если (NetworkPredictionCVars::EnableTimeDilation->GetBool())
105   Записывает в FixedTickState.FixedStepDilatedRealTimeMS значение FixedTickState.FixedStepRealTimeMS * FixedTickState.SuggestedTimeDilation
108 Записывает в ActiveInstance значение this
```

<a id="sym-699305"></a>

## UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 111 · function

```
void UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate()
```

AST · строки 111–120

```
113 Объявляет — UWorld* World = GetWorld();
114 Если (World->GetNetMode() != NM_Client)
116   Завершает вызов без значения
119 Вызывает ReconcileSimulationsPostNetworkUpdate_Internal()
```

<a id="sym-699306"></a>

## UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 122 · function

```
void UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate_Internal()
```

AST · строки 122–242

```
124 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NP_RECONCILE)
125 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::Reconcile)
127 Записывает в ActiveInstance значение this
128 Записывает в bLockServices значение true
132 Объявляет — const bool OffsetChanged = (LastFixedTickOffset != FixedTickState.Offset);
133 Вызывает UE_NP_TRACE_FIXED_TICK_OFFSET(FixedTickState.Offset, OffsetChanged)
134 Записывает в LastFixedTickOffset значение FixedTickState.Offset
143 Если (FixedTickState.Interpolation.ToFrame != INDEX_NONE)
145   Перебор — for (TUniquePtr<IFixedInterpolateService>& Ptr : Services.FixedInterpolate.Array)
147     Вызывает Ptr->Reconcile(&FixedTickState)
151 Перебор — for (TUniquePtr<IIndependentInterpolateService>& Ptr : Services.IndependentInterpolate.Array)
153   Вызывает Ptr->Reconcile(&VariableTickState)
161 Объявляет — int32 RollbackFrame = INDEX_NONE;
162 Перебор — for (TUniquePtr<IFixedRollbackService>& Ptr : Services.FixedRollback.Array)
164   Объявляет — const int32 ReqFrame = Ptr->QueryRollback(&FixedTickState);
165   Если (ReqFrame != INDEX_NONE)
167     Записывает в RollbackFrame значение (RollbackFrame == INDEX_NONE ? ReqFrame : FMath::Min(RollbackFrame, ReqFrame))
171 Если (RollbackFrame != INDEX_NONE)
173   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NP_ROLLBACK)
174   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::Rollback)
176   Если (RollbackFrame < FixedTickState.PendingFrame)
180     Объявляет — const int32 EndFrame = FixedTickState.PendingFrame;
181     Объявляет — const int32 NumFrames = EndFrame - RollbackFrame;
182     Вызывает npEnsureSlow(NumFrames > 0)
184     Объявляет — bool bFirstStep = true;
187     Цикл — for (int32 Frame=RollbackFrame; Frame < EndFrame; ++Frame)
189       Записывает в FixedTickState.PendingFrame значение Frame
190       Объявляет — FNetSimTimeStep Step = FixedTickState.GetNextTimeStep();
191       Объявляет — FServiceTimeStep ServiceStep = FixedTickState.GetNextServiceTimeStep();
193       Объявляет — const int32 ServerInputFrame = Frame + FixedTickState.Offset;
194       Вызывает UE_NP_TRACE_PUSH_TICK(Step.TotalSimulationTime, FixedTickState.FixedStepMS, Step.Frame)
198       Перебор — for (TUniquePtr<IFixedRollbackService>& Ptr : Services.FixedRollback.Array)
200         Вызывает Ptr->PreStepRollback(Step, ServiceStep, FixedTickState.Offset, bFirstStep)
204       Перебор — for (TUniquePtr<IFixedRollbackService>& Ptr : Services.FixedRollback.Array)
206         Вызывает Ptr->StepRollback(Step, ServiceStep)
209       Записывает в bFirstStep значение false
212     Записывает в FixedTickState.PendingFrame значение EndFrame
215   Иначе
215     Если (RollbackFrame == FixedTickState.PendingFrame)
222       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "RollbackFrame %d EQUAL PendingFrame %d... Offset: %d", RollbackFrame, FixedTickState.PendingFrame, FixedTickState.Offset)
224     Иначе
224       Если (RollbackFrame > FixedTickState.PendingFrame)
227         Вызывает UE_LOGF(LogNetworkPrediction, Log, "RollbackFrame %d AHEAD of PendingFrame %d... Offset: %d", RollbackFrame, FixedTickState.PendingFrame, FixedTickState.Offset)
234 Перебор — for (TUniquePtr<IIndependentRollbackService>& Ptr : Services.IndependentRollback.Array)
236   Вызывает Ptr->Reconcile(&VariableTickState)
239 Записывает в bLockServices значение false
240 Вызывает DeferredServiceConfigDelegate.Broadcast(this)
241 Вызывает DeferredServiceConfigDelegate.Clear()
```

<a id="sym-699307"></a>

## UNetworkPredictionWorldManager::BeginNewSimulationFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 244 · function

```
void UNetworkPredictionWorldManager::BeginNewSimulationFrame(UWorld * InWorld,ELevelTick InLevelTick,float DeltaTimeSeconds)
```

AST · строки 244–252

```
246 Если (InWorld != GetWorld() || !InWorld->HasBegunPlay())
248   Завершает вызов без значения
251 Вызывает BeginNewSimulationFrame_Internal(DeltaTimeSeconds)
```

<a id="sym-699308"></a>

## UNetworkPredictionWorldManager::BeginNewSimulationFrame_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 254 · function

```
void UNetworkPredictionWorldManager::BeginNewSimulationFrame_Internal(float DeltaTimeSeconds)
```

AST · строки 254–553

```
256 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NP_TICK)
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::Tick)
259 Записывает в ActiveInstance значение this
260 Записывает в bLockServices значение true
262 Объявляет — const float fEngineFrameDeltaTimeMS = DeltaTimeSeconds * 1000.f;
267 Если (Services.FixedTick.Array.Num() > 0)
269   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NP_TICK_FIXED)
270   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::FixedTick)
272   Обновляет FixedTickState.UnspentTimeMS операцией += с fEngineFrameDeltaTimeMS
274   Цикл с условием — while ((FixedTickState.UnspentTimeMS + KINDA_SMALL_NUMBER) >= FixedTickState.FixedStepDilatedRealTimeMS)
276     Обновляет FixedTickState.UnspentTimeMS операцией -= с FixedTickState.FixedStepDilatedRealTimeMS
277     Если (FMath::IsNearlyZero(FixedTickState.UnspentTimeMS))
279       Записывает в FixedTickState.UnspentTimeMS значение 0.f
282     Объявляет — FNetSimTimeStep Step = FixedTickState.GetNextTimeStep();
283     Объявляет — FServiceTimeStep ServiceStep = FixedTickState.GetNextServiceTimeStep();
285     Объявляет — const int32 ServerInputFrame = FixedTickState.PendingFrame + FixedTickState.Offset;
287     Вызывает UE_NP_TRACE_PUSH_INPUT_FRAME(ServerInputFrame)
288     Перебор — for (TUniquePtr<IInputService>& Ptr : Services.FixedInputRemote.Array)
290       Вызывает Ptr->ProduceInput(FixedTickState.FixedStepMS)
293     Перебор — for (TUniquePtr<IInputService>& Ptr : Services.FixedInputLocal.Array)
295       Вызывает Ptr->ProduceInput(FixedTickState.FixedStepMS)
298     Вызывает UE_NP_TRACE_PUSH_TICK(Step.TotalSimulationTime, FixedTickState.FixedStepMS, Step.Frame)
303     Операция — FixedTickState.PendingFrame++
305     Перебор — for (TUniquePtr<ILocalTickService>& Ptr : Services.FixedTick.Array)
307       Вызывает Ptr->Tick(Step, ServiceStep)
310     Если (Settings.bEnableFixedTickSmoothing)
312       Перебор — for (TUniquePtr<IFixedSmoothingService>& Ptr : Services.FixedSmoothing.Array)
314         Вызывает Ptr->UpdateSmoothing(ServiceStep, &FixedTickState)
324 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::IndependentTick)
327 Объявляет — constexpr int32 MinStepMS = 1;
328 Объявляет — constexpr int32 MaxStepMS = 100;
330 Обновляет VariableTickState.UnspentTimeMS операцией += с fEngineFrameDeltaTimeMS
331 Объявляет — float fDeltaMS = FMath::FloorToFloat(VariableTickState.UnspentTimeMS);
332 Обновляет VariableTickState.UnspentTimeMS операцией -= с fDeltaMS
334 Объявляет — const int32 DeltaSimMS = FMath::Clamp((int32)fDeltaMS, MinStepMS, MaxStepMS);
336 Объявляет — FVariableTickState::FFrame& PendingFrameData = VariableTickState.Frames[VariableTickState.PendingFrame];
337 Записывает в PendingFrameData.DeltaMS значение DeltaSimMS
340 Вызывает UE_NP_TRACE_PUSH_INPUT_FRAME(VariableTickState.PendingFrame)
341 Перебор — for (TUniquePtr<IInputService>& Ptr : Services.IndependentLocalInput.Array)
343   Вызывает Ptr->ProduceInput(DeltaSimMS)
350 Объявляет — FNetSimTimeStep Step = VariableTickState.GetNextTimeStep(PendingFrameData);
351 Объявляет — FServiceTimeStep ServiceStep = VariableTickState.GetNextServiceTimeStep(PendingFrameData);
352 Вызывает UE_NP_TRACE_PUSH_TICK(Step.TotalSimulationTime, Step.StepMS, Step.Frame)
354 Перебор — for (TUniquePtr<ILocalTickService>& Ptr : Services.IndependentLocalTick.Array)
356   Вызывает Ptr->Tick(Step, ServiceStep)
362 Перебор — for (TUniquePtr<IRemoteIndependentTickService>& Ptr : Services.IndependentRemoteTick.Array)
364   Вызывает Ptr->Tick(DeltaTimeSeconds, &VariableTickState)
368 Объявляет — const int32 EndTotalSimTimeMS = PendingFrameData.TotalMS + PendingFrameData.DeltaMS;
369 Записывает в VariableTickState.Frames[++VariableTickState.PendingFrame].TotalMS значение EndTotalSimTimeMS
376 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::Interpolation)
378 Если (Services.FixedInterpolate.Array.Num() > 0)
380   Объявляет — const int32 LatestRecvFrame = FMath::Max(FixedTickState.Interpolation.LatestRecvFrameAP, FixedTickState.Interpolation.LatestRecvFrameSP);
381   Если (LatestRecvFrame != INDEX_NONE)
386     Объявляет — const int32 DesiredBufferedMS = Settings.FixedTickInterpolationBufferedMS;
388     Объявляет — float InterpolateRate = 1.f;
389     Если (FixedTickState.Interpolation.ToFrame == INDEX_NONE)
391       Объявляет — const int32 NumBufferedFrames = LatestRecvFrame;
392       Объявляет — const int32 BufferedMS = NumBufferedFrames * FixedTickState.FixedStepMS;
396       Если (BufferedMS < DesiredBufferedMS)
399         Записывает в InterpolateRate значение 0.f
401       Иначе
404         Объявляет — const int32 DesiredNumBufferedFrames = (DesiredBufferedMS / FixedTickState.FixedStepMS);
405         Записывает в FixedTickState.Interpolation.ToFrame значение LatestRecvFrame - DesiredNumBufferedFrames
407         Записывает в FixedTickState.Interpolation.PCT значение 0.f
408         Записывает в FixedTickState.Interpolation.AccumulatedTimeMS значение 0.f
411         Перебор — for (TUniquePtr<IFixedInterpolateService>& Ptr : Services.FixedInterpolate.Array)
413           Вызывает Ptr->Reconcile(&FixedTickState)
417     Иначе
419       Объявляет — const int32 NumBufferedFrames = LatestRecvFrame - FixedTickState.Interpolation.ToFrame;
420       Объявляет — const int32 BufferedMS = NumBufferedFrames * FixedTickState.FixedStepMS;
424       Если (NumBufferedFrames <= 0)
426         Записывает в InterpolateRate значение 0.f
430     Объявляет — int32 AdvanceFrames = 0;
431     Если (InterpolateRate > 0.f)
433       Объявляет — const float fScaledDeltaTimeMS = (InterpolateRate * fEngineFrameDeltaTimeMS);
435       Обновляет FixedTickState.Interpolation.AccumulatedTimeMS операцией += с fScaledDeltaTimeMS
436       Записывает в AdvanceFrames значение (int32)FixedTickState.Interpolation.AccumulatedTimeMS / FixedTickState.FixedStepRealTimeMS
437       Если (AdvanceFrames > 0)
439         Обновляет FixedTickState.Interpolation.ToFrame операцией += с AdvanceFrames
440         Обновляет FixedTickState.Interpolation.AccumulatedTimeMS операцией -= с (AdvanceFrames * FixedTickState.FixedStepRealTimeMS)
442       Объявляет — const float RawPCT = FixedTickState.Interpolation.AccumulatedTimeMS / (float)FixedTickState.FixedStepRealTimeMS;
443       Записывает в FixedTickState.Interpolation.PCT значение FMath::Clamp<float>(RawPCT, 0.f, 1.f)
444       Вызывает npEnsureMsgf(FixedTickState.Interpolation.PCT >= 0.f && FixedTickState.Interpolation.PCT <= 1.f, TEXT("Interpolation PCT out of range. %f"), FixedTickState.Interpolation.PCT)
446       Объявляет — const float PCTms = FixedTickState.Interpolation.PCT * (float)FixedTickState.FixedStepMS;
447       Записывает в FixedTickState.Interpolation.InterpolatedTimeMS значение ((FixedTickState.Interpolation.ToFrame-1) * FixedTickState.FixedStepMS) + (int32)PCTms
452       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::FinalizeFrame)
453       Перебор — for (TUniquePtr<IFixedInterpolateService>& Ptr : Services.FixedInterpolate.Array)
455         Вызывает Ptr->FinalizeFrame(DeltaTimeSeconds, &FixedTickState)
462 Если (Services.IndependentInterpolate.Array.Num() > 0)
464   Объявляет — const int32 DesiredBufferedMS = Settings.IndependentTickInterpolationBufferedMS;
465   Объявляет — const int32 MaxBufferedMS = Settings.IndependentTickInterpolationMaxBufferedMS;
467   Если (VariableTickState.Interpolation.LatestRecvTimeMS > DesiredBufferedMS)
469     Объявляет — float InterpolationRate = 1.f;
471     Объявляет — const int32 BufferedMS = VariableTickState.Interpolation.LatestRecvTimeMS - (int32)VariableTickState.Interpolation.fTimeMS;
472     Если (BufferedMS > MaxBufferedMS)
474       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Independent Interpolation fell behind. BufferedMS: %d", BufferedMS)
475       Записывает в VariableTickState.Interpolation.fTimeMS значение (float)(VariableTickState.Interpolation.LatestRecvTimeMS - DesiredBufferedMS)
477     Иначе
477       Если (BufferedMS <= 0)
479         Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Independent Interpolation starved: %d", BufferedMS)
480         Записывает в InterpolationRate значение 0.f
483     Если (InterpolationRate > 0.f)
485       Объявляет — const float fScaledDeltaTimeMS = (InterpolationRate * fEngineFrameDeltaTimeMS);
486       Обновляет VariableTickState.Interpolation.fTimeMS операцией += с fScaledDeltaTimeMS
490     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::FinalizeFrame)
491     Перебор — for (TUniquePtr<IIndependentInterpolateService>& Ptr : Services.IndependentInterpolate.Array)
493       Вызывает Ptr->FinalizeFrame(DeltaTimeSeconds, &VariableTickState)
505 Записывает в bLockServices значение false
506 Вызывает DeferredServiceConfigDelegate.Broadcast(this)
507 Вызывает DeferredServiceConfigDelegate.Clear()
513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::FinalizeFrame)
515 Объявляет — const int32 FixedTotalSimTimeMS = FixedTickState.GetTotalSimTimeMS();
516 Объявляет — const int32 FixedServerFrame = FixedTickState.PendingFrame + FixedTickState.Offset;
517 Перебор — for (TUniquePtr<IFinalizeService>& Ptr : Services.FixedFinalize.Array)
519   Вызывает Ptr->FinalizeFrame(DeltaTimeSeconds, FixedServerFrame, FixedTotalSimTimeMS, FixedTickState.FixedStepMS)
522 Если (Settings.bEnableFixedTickSmoothing)
524   Перебор — for (TUniquePtr<IFixedSmoothingService>& Ptr : Services.FixedSmoothing.Array)
526     Вызывает Ptr->FinalizeSmoothingFrame(&FixedTickState)
530 Объявляет — const int32 IndependentTotalSimTimeMS = VariableTickState.Frames[VariableTickState.PendingFrame].TotalMS;
531 Объявляет — const int32 IndependentFrame = VariableTickState.PendingFrame;
532 Перебор — for (TUniquePtr<IFinalizeService>& Ptr : Services.IndependentLocalFinalize.Array)
534   Вызывает Ptr->FinalizeFrame(DeltaTimeSeconds, IndependentFrame, IndependentTotalSimTimeMS, 0)
537 Перебор — for (TUniquePtr<IRemoteFinalizeService>& Ptr : Services.IndependentRemoteFinalize.Array)
539   Вызывает Ptr->FinalizeFrame(DeltaTimeSeconds)
547 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::CallServerRPC)
548 Перебор — for (TUniquePtr<IServerRPCService>& Ptr : Services.ServerRPC.Array)
550   Вызывает Ptr->CallServerRPC(DeltaTimeSeconds)
```

<a id="sym-699309"></a>

## UNetworkPredictionWorldManager::PreferredDefaultTickingPolicy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Private/NetworkPredictionWorldManager.cpp, строка 555 · function

```
ENetworkPredictionTickingPolicy UNetworkPredictionWorldManager::PreferredDefaultTickingPolicy() const
```

AST · строки 555–558

```
557 Возвращает Settings.PreferredTickingPolicy
```

<a id="sym-699310"></a>

## TNetSimLazyWriterFunc::TNetSimLazyWriterFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 12 · function

```
TNetSimLazyWriterFunc::TNetSimLazyWriterFunc(TBuffer & Buffer,int32 PendingFrame)
```

AST · строки 12–15

```
14 Записывает в GetFunc значение [&Buffer, PendingFrame]() { return Buffer.WriteAtFrame(PendingFrame); }
```

<a id="sym-699311"></a>

## TNetSimLazyWriterFunc::TNetSimLazyWriterFunc::__anon2604e1960102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 14 · function

```
TNetSimLazyWriterFunc::TNetSimLazyWriterFunc::__anon2604e1960102()
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — [&Buffer, PendingFrame]
14 Возвращает Buffer.WriteAtFrame(PendingFrame)
```

<a id="sym-699312"></a>

## TNetSimLazyWriterFunc::TNetSimLazyWriterFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 18 · function

```
TNetSimLazyWriterFunc::TNetSimLazyWriterFunc(void * Data)
```

AST · строки 18–21

```
20 Записывает в GetFunc значение [Data]() { return Data; }
```

<a id="sym-699313"></a>

## TNetSimLazyWriterFunc::TNetSimLazyWriterFunc::__anon2604e1960202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 20 · function

```
TNetSimLazyWriterFunc::TNetSimLazyWriterFunc::__anon2604e1960202()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [Data]
20 Возвращает Data
```

<a id="sym-699314"></a>

## TNetSimLazyWriterFunc::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 23 · function

```
ElementType * TNetSimLazyWriterFunc::Get() const
```

AST · строки 23–27

```
25 Вызывает check(GetFunc)
26 Возвращает (ElementType*)GetFunc()
```

<a id="sym-699315"></a>

## TNetSimLazyWriter::TNetSimLazyWriter

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 37 · function

```
TNetSimLazyWriter::TNetSimLazyWriter(const TLazyWriter & Parent)
```

AST · строки 37–38

```
38 Инициализирует — : GetFunc(Parent.GetFunc)
38 Пустое тело функции.
```

<a id="sym-699316"></a>

## TNetSimLazyWriter::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 40 · function

```
ElementType * TNetSimLazyWriter::Get() const
```

AST · строки 40–43

```
42 Возвращает (ElementType*)GetFunc()
```

<a id="sym-699317"></a>

## TNetworkSimAuxBuffer::TNetworkSimAuxBuffer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 52 · function

```
TNetworkSimAuxBuffer::TNetworkSimAuxBuffer(int32 Capacity)
```

Передаёт управление Init с аргументами Capacity. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Init(Capacity)
```

<a id="sym-699318"></a>

## TNetworkSimAuxBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 57 · function

```
ElementType * TNetworkSimAuxBuffer::operator [](int32 Frame)
```

AST · строки 57–60

```
59 Возвращает const_cast<ElementType*>(GetImpl(Frame))
```

<a id="sym-699319"></a>

## TNetworkSimAuxBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 62 · function

```
const ElementType * TNetworkSimAuxBuffer::operator [](int32 Frame) const
```

Возвращает результат GetImpl с аргументами Frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetImpl(Frame)
```

<a id="sym-699320"></a>

## TNetworkSimAuxBuffer::WriteAtFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 68 · function

```
ElementType * TNetworkSimAuxBuffer::WriteAtFrame(int32 Frame)
```

AST · строки 68–91

```
70 Объявляет — const int32 TailPos = FMath::Max(0, HeadPosition - Elements.Num() + 1);
71 Объявляет — int32 Pos = HeadPosition;
72 Тело цикла — do
74   Объявляет — TInternal& Data = Elements[Pos & IndexMask];
75   Если (Data.Frame <= Frame)
77     Записывает в HeadPosition значение Pos+1
78     Объявляет — TInternal& NewData = Elements[HeadPosition & IndexMask];
79     Записывает в NewData.Frame значение Frame
80     Записывает в NewData.Element значение Data.Element
81     Возвращает &NewData.Element
83   Операция — Pos--
72 Условие продолжения — (--Pos >= TailPos)
86 Записывает в HeadPosition значение 0
87 Объявляет — TInternal& NewData = Elements[0];
88 Записывает в NewData.Element значение ElementType()
89 Записывает в NewData.Frame значение Frame
90 Возвращает &NewData.Element
```

<a id="sym-699321"></a>

## TNetworkSimAuxBuffer::LazyWriter

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 93 · function

```
TNetSimLazyWriterFunc<ElementType> TNetworkSimAuxBuffer::LazyWriter(int32 Frame)
```

AST · строки 93–96

```
95 Возвращает TNetSimLazyWriterFunc<ElementType>(*this, Frame)
```

<a id="sym-699322"></a>

## TNetworkSimAuxBuffer::Resize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 99 · function

```
void TNetworkSimAuxBuffer::Resize(int32 NewSize)
```

AST · строки 99–112

```
101 Вызывает check(NewSize > 0)
102 Объявляет — TArray<TInternal> PrevElements = MoveTemp(Elements);
103 Объявляет — int32 PrevMask = IndexMask;
105 Вызывает Init(NewSize)
107 Объявляет — int32 StartCopyFrom = HeadPosition - FMath::Min(PrevElements.Num(), NewSize) + 1;
108 Цикл — for (int32 i=StartCopyFrom; i <= HeadPosition; ++i)
110   Записывает в Elements[i & IndexMask] значение PrevElements[i & PrevMask]
```

<a id="sym-699323"></a>

## TNetworkSimAuxBuffer::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 122 · function

```
void TNetworkSimAuxBuffer::Init(int32 NewSize)
```

AST · строки 122–127

```
124 Вызывает Elements.Reset()
125 Вызывает Elements.AddDefaulted(FMath::RoundUpToPowerOfTwo(NewSize))
126 Записывает в IndexMask значение Elements.Num() - 1
```

<a id="sym-699324"></a>

## TNetworkSimAuxBuffer::GetImpl

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 129 · function

```
const ElementType * TNetworkSimAuxBuffer::GetImpl(int32 Frame) const
```

AST · строки 129–143

```
131 Объявляет — const int32 TailPos = FMath::Max(0, HeadPosition - Elements.Num() + 1);
132 Объявляет — int32 Pos = HeadPosition;
133 Тело цикла — do
135   Объявляет — const TInternal& Data = Elements[Pos & IndexMask];
136   Если (Data.Frame <= Frame)
138     Возвращает &Data.Element
133 Условие продолжения — (--Pos >= TailPos)
142 Возвращает nullptr
```

<a id="sym-699325"></a>

## TNetworkPredictionBuffer::TNetworkPredictionBuffer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 159 · function

```
TNetworkPredictionBuffer::TNetworkPredictionBuffer(int32 Capacity=2)
```

AST · строки 159–163

```
161 Вызывает check(Capacity > 0)
162 Вызывает Init(Capacity)
```

<a id="sym-699326"></a>

## TNetworkPredictionBuffer::TNetworkPredictionBuffer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 165 · function

```
TNetworkPredictionBuffer::TNetworkPredictionBuffer(const TNetworkPredictionBuffer<ElementType,SingleElement> && Other)
```

AST · строки 165–169

```
166 Инициализирует — : IndexMask(Other.IndexMask) , Elements(MoveTemp(Other.Elements))
168 Пустое тело функции.
```

<a id="sym-699327"></a>

## TNetworkPredictionBuffer::operator =

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 171 · function

```
TNetworkPredictionBuffer<ElementType,SingleElement> & TNetworkPredictionBuffer::operator =(TNetworkPredictionBuffer<ElementType,SingleElement> && Other)
```

Границы Ctags · строки 171–176

```
173 Записывает в IndexMask значение Other.IndexMask
174 Записывает в Elements значение MoveTemp(Other.Elements)
175 Возвращает *this
```

<a id="sym-699328"></a>

## TNetworkPredictionBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 178 · function

```
ElementType & TNetworkPredictionBuffer::operator [](int32 Index)
```

Границы Ctags · строки 178–181

```
180 Возвращает Elements[Index & IndexMask]
```

<a id="sym-699329"></a>

## TNetworkPredictionBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 183 · function

```
const ElementType & TNetworkPredictionBuffer::operator [](int32 Index) const
```

Границы Ctags · строки 183–186

```
185 Возвращает Elements[Index & IndexMask]
```

<a id="sym-699330"></a>

## TNetworkPredictionBuffer::Capacity

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 188 · function

```
int32 TNetworkPredictionBuffer::Capacity() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Elements.Num()
```

<a id="sym-699331"></a>

## TNetworkPredictionBuffer::Resize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 194 · function

```
void TNetworkPredictionBuffer::Resize(int32 NewSize,int32 PrevHead)
```

AST · строки 194–207

```
196 Вызывает check(NewSize > 0)
197 Объявляет — TArray<ElementType> PrevElements = MoveTemp(Elements);
198 Объявляет — int32 PrevMask = IndexMask;
200 Вызывает Init(NewSize)
202 Объявляет — int32 StartCopyFrom = PrevHead - FMath::Min(PrevElements.Num(), NewSize) + 1;
203 Цикл — for (int32 i=StartCopyFrom; i <= PrevHead; ++i)
205   Записывает в Elements[i & IndexMask] значение PrevElements[i & PrevMask]
```

<a id="sym-699332"></a>

## TNetworkPredictionBuffer::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 211 · function

```
void TNetworkPredictionBuffer::Init(int32 NewSize)
```

AST · строки 211–216

```
213 Вызывает Elements.Reset()
214 Вызывает Elements.AddDefaulted(FMath::RoundUpToPowerOfTwo(NewSize))
215 Записывает в IndexMask значение Elements.Num() - 1
```

<a id="sym-699333"></a>

## TNetworkPredictionBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 228 · function

```
ElementType & TNetworkPredictionBuffer::operator [](int32 Index)
```

Границы Ctags · строки 228–228

```
228 Возвращает Element
```

<a id="sym-699334"></a>

## TNetworkPredictionBuffer::operator []

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 230 · function

```
const ElementType & TNetworkPredictionBuffer::operator [](int32 Index) const
```

Границы Ctags · строки 230–230

```
230 Возвращает Element
```

<a id="sym-699335"></a>

## TNetworkPredictionBuffer::Capacity

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 231 · function

```
int32 TNetworkPredictionBuffer::Capacity() const
```

AST · строки 231–231

```
231 Возвращает 1
```

<a id="sym-699336"></a>

## TNetworkPredictionBuffer::Resize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionBuffer.h, строка 232 · function

```
void TNetworkPredictionBuffer::Resize(int32 NewSize,int32 PrevHead)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-699337"></a>

## FindConsoleVarHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCVars.h, строка 13 · function

```
IConsoleVariable * FindConsoleVarHelper(const TCHAR * VarName)
```

AST · строки 13–16

```
15 Возвращает IConsoleManager::Get().FindConsoleVariable(VarName, false)
```

<a id="sym-699338"></a>

## FConditionalAutoConsoleRegister::FConditionalAutoConsoleRegister

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCVars.h, строка 27 · function

```
FConditionalAutoConsoleRegister::FConditionalAutoConsoleRegister(const TCHAR * VarName,int32 Value,const TCHAR * Help)
```

AST · строки 27–33

```
29 Если (!IConsoleManager::Get().FindConsoleVariable(VarName, false))
31   Вызывает IConsoleManager::Get().RegisterConsoleVariable(VarName, Value, Help, ECVF_Cheat)
```

<a id="sym-699339"></a>

## FConditionalAutoConsoleRegister::FConditionalAutoConsoleRegister

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCVars.h, строка 35 · function

```
FConditionalAutoConsoleRegister::FConditionalAutoConsoleRegister(const TCHAR * VarName,float Value,const TCHAR * Help)
```

AST · строки 35–41

```
37 Если (!IConsoleManager::Get().FindConsoleVariable(VarName, false))
39   Вызывает IConsoleManager::Get().RegisterConsoleVariable(VarName, Value, Help, ECVF_Cheat)
```

<a id="sym-699340"></a>

## UNetworkPredictionComponent::UNetworkPredictionComponent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 33 · prototype

```
UE_API UNetworkPredictionComponent::UNetworkPredictionComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699141)

<a id="sym-699341"></a>

## UNetworkPredictionComponent::InitializeComponent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 35 · prototype

```
UE_API void UNetworkPredictionComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699142)

<a id="sym-699342"></a>

## UNetworkPredictionComponent::PreReplication

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 36 · prototype

```
UE_API void UNetworkPredictionComponent::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-0700.md#sym-699144)

<a id="sym-699343"></a>

## UNetworkPredictionComponent::PreNetReceive

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 37 · prototype

```
UE_API void UNetworkPredictionComponent::PreNetReceive()
```

[Разбор связанной реализации](symbols-0700.md#sym-699145)

<a id="sym-699344"></a>

## UNetworkPredictionComponent::EndPlay

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 38 · prototype

```
UE_API void UNetworkPredictionComponent::EndPlay(const EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0700.md#sym-699143)

<a id="sym-699345"></a>

## UNetworkPredictionComponent::CallServerRPC

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 41 · prototype

```
UE_API void UNetworkPredictionComponent::CallServerRPC()
```

[Разбор связанной реализации](symbols-0700.md#sym-699151)

Комментарий исходника

```
Invoke the ServerRPC, called from UNetworkPredictionWorldManager via the TServerRPCService.
```

<a id="sym-699346"></a>

## UNetworkPredictionComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 46 · function

```
void UNetworkPredictionComponent::InitializeNetworkPredictionProxy()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает check(false)
```

<a id="sym-699347"></a>

## UNetworkPredictionComponent::InitializeForNetworkRole

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 49 · prototype

```
UE_API void UNetworkPredictionComponent::InitializeForNetworkRole(ENetRole Role,const bool bHasNetConnection)
```

[Разбор связанной реализации](symbols-0700.md#sym-699147)

Комментарий исходника

```
Finalizes initialization when NetworkRole changes. Does not need to be overridden.
```

<a id="sym-699348"></a>

## UNetworkPredictionComponent::CheckOwnerRoleChange

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 52 · prototype

```
UE_API bool UNetworkPredictionComponent::CheckOwnerRoleChange()
```

[Разбор связанной реализации](symbols-0700.md#sym-699148)

Комментарий исходника

```
Helper: Checks if the owner's role has changed and calls InitializeForNetworkRole if necessary.
```

<a id="sym-699349"></a>

## UNetworkPredictionComponent::ServerReceiveClientInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 56 · prototype

```
UE_API void UNetworkPredictionComponent::ServerReceiveClientInput(const FServerReplicationRPCParameter & ProxyParameter)
```

Явное объявление · строки 56–56

```
56 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveClientInput_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0700.md#sym-699150)

<a id="sym-699350"></a>

## UNetworkPredictionComponent::GetReplicationProxies

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionComponent.h, строка 86 · function

```
FReplicationProxySet UNetworkPredictionComponent::GetReplicationProxies()
```

AST · строки 86–89

```
88 Возвращает FReplicationProxySet{ &ReplicationProxy_ServerRPC, &ReplicationProxy_Autonomous, &ReplicationProxy_Simulated, &ReplicationProxy_Replay }
```

<a id="sym-699351"></a>

## TConditionalState::operator UnderlyingType*

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 11 · function

```
TConditionalState::operator UnderlyingType*()
```

Применяет унарный оператор & к State и возвращает результат.

Границы Ctags · строки 11–11

```
11 Возвращает &State
```

<a id="sym-699352"></a>

## TConditionalState::operator ->

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 13 · function

```
const UnderlyingType * TConditionalState::operator ->() const
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 13–13

```
13 Возвращает &State
```

<a id="sym-699353"></a>

## TConditionalState::operator ->

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 14 · function

```
UnderlyingType * TConditionalState::operator ->()
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 14–14

```
14 Возвращает &State
```

<a id="sym-699354"></a>

## TConditionalState::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 16 · function

```
UnderlyingType * TConditionalState::Get()
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 16–16

```
16 Возвращает &State
```

<a id="sym-699355"></a>

## TConditionalState::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 17 · function

```
const UnderlyingType * TConditionalState::Get() const
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 17–17

```
17 Возвращает &State
```

<a id="sym-699356"></a>

## TConditionalState::CopyTo

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 19 · function

```
void TConditionalState::CopyTo(UnderlyingType * Dest) const
```

AST · строки 19–23

```
21 Вызывает npCheckSlow(Dest)
22 Записывает в *Dest значение State
```

<a id="sym-699357"></a>

## TConditionalState::operator void*

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 34 · function

```
TConditionalState::operator void*() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 34–34

```
34 Возвращает nullptr
```

<a id="sym-699358"></a>

## TConditionalState::operator ->

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 36 · function

```
const void * TConditionalState::operator ->() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-699359"></a>

## TConditionalState::operator ->

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 37 · function

```
void * TConditionalState::operator ->()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-699360"></a>

## TConditionalState::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 39 · function

```
void * TConditionalState::Get()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–39

```
39 Возвращает nullptr
```

<a id="sym-699361"></a>

## TConditionalState::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 40 · function

```
const void * TConditionalState::Get() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-699362"></a>

## TConditionalState::CopyTo

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConditionalState.h, строка 42 · function

```
void TConditionalState::CopyTo(void * Dest) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-699363"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConfig.h, строка 18 · prototype

```
ENUM_CLASS_FLAGS(ENetworkPredictionTickingPolicy)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699364"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConfig.h, строка 38 · prototype

```
ENUM_CLASS_FLAGS(ENetworkLOD)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699365"></a>

## GetHighestNetworkLOD

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConfig.h, строка 40 · function

```
ENetworkLOD GetHighestNetworkLOD(ENetworkLOD Mask)
```

AST · строки 40–53

```
42 Если ((uint8)Mask >= (uint8)ENetworkLOD::ForwardPredict)
44   Возвращает ENetworkLOD::ForwardPredict
47 Если ((uint8)Mask >= (uint8)ENetworkLOD::SimExtrapolate)
49   Возвращает ENetworkLOD::SimExtrapolate
52 Возвращает ENetworkLOD::Interpolated
```

<a id="sym-699366"></a>

## FNetworkPredictionInstanceArchetype::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionConfig.h, строка 77 · function

```
void FNetworkPredictionInstanceArchetype::NetSerialize(FArchive & Ar)
```

AST · строки 77–80

```
79 Операция — Ar << TickingMode
```

<a id="sym-699367"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(ESimulationTickContext)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699368"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 46 · prototype

```
ENUM_CLASS_FLAGS(ENetSimCueInvoker)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699369"></a>

## GetSimTickMask

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 49 · function

```
ESimulationTickContext GetSimTickMask(const ENetSimCueInvoker Invoker,const bool bAllowResimulate)
```

AST · строки 49–55

```
51 Объявляет — ESimulationTickContext Mask = (ESimulationTickContext)Invoker;
52 Объявляет — ESimulationTickContext AutoMask = (bAllowResimulate && EnumHasAllFlags(Invoker, ENetSimCueInvoker::Predict)) ? ESimulationTickContext::Resimulate : ESimulationTickContext::None;
53 Объявляет — ESimulationTickContext SimMask = (bAllowResimulate && EnumHasAllFlags(Invoker, ENetSimCueInvoker::SimExtrapolate)) ? ESimulationTickContext::ResimExtrapolate : ESimulationTickContext::None;
54 Возвращает Mask | AutoMask | SimMask
```

<a id="sym-699370"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 67 · prototype

```
ENUM_CLASS_FLAGS(ENetSimCueReplicationTarget)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699371"></a>

## TNetSimCueTraits::SimTickMask

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 225 · function

```
ESimulationTickContext TNetSimCueTraits::SimTickMask()
```

AST · строки 225–225

```
225 Возвращает GetSimTickMask((ENetSimCueInvoker)InvokeMask, Resimulate)
```

<a id="sym-699372"></a>

## THasNetIdenticalHelper::GENERATE_MEMBER_FUNCTION_CHECK

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 252 · prototype

```
THasNetIdenticalHelper::GENERATE_MEMBER_FUNCTION_CHECK(NetIdentical,bool,const,const TCue &)
```

[Одноимённые определения макроса](macros.md#macro-578)

<a id="sym-699373"></a>

## TNetCueNetIdenticalHelper::CallNetIdenticalOrNot

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 260 · function

```
bool TNetCueNetIdenticalHelper::CallNetIdenticalOrNot(const TCue & Cue,const TCue & Other)
```

AST · строки 260–260

```
260 Вызывает ensure(false)
260 Возвращает false
```

<a id="sym-699374"></a>

## TNetCueNetIdenticalHelper::CallNetIdenticalOrNot

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 266 · function

```
bool TNetCueNetIdenticalHelper::CallNetIdenticalOrNot(const TCue & Cue,const TCue & Other)
```

Возвращает результат Cue.NetIdentical с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает Cue.NetIdentical(Other)
```

<a id="sym-699375"></a>

## TNetCueNetSerializeHelper::CallNetSerializeOrNot

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 273 · function

```
void TNetCueNetSerializeHelper::CallNetSerializeOrNot(TCue & Cue,FArchive & Ar)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает ensure(false)
```

<a id="sym-699376"></a>

## TNetCueNetSerializeHelper::CallNetSerializeOrNot

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCueTraits.h, строка 279 · function

```
void TNetCueNetSerializeHelper::CallNetSerializeOrNot(TCue & Cue,FArchive & Ar)
```

Передаёт управление Cue.NetSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 279–279

```
279 Вызывает Cue.NetSerialize(Ar)
```

<a id="sym-699377"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 38 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetworkPredictionCues,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-699378"></a>

## FNetSimCueWrapperBase::~FNetSimCueWrapperBase

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 55 · prototype

```
FNetSimCueWrapperBase::~FNetSimCueWrapperBase()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699379"></a>

## FNetSimCueWrapperBase::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 56 · prototype

```
void FNetSimCueWrapperBase::NetSerialize(FArchive & Ar)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699380"></a>

## FNetSimCueWrapperBase::NetIdentical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 57 · prototype

```
bool FNetSimCueWrapperBase::NetIdentical(const void * OtherCueData) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699381"></a>

## FNetSimCueWrapperBase::CueData

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 58 · prototype

```
void * FNetSimCueWrapperBase::CueData() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699382"></a>

## FNetSimCueWrapperBase::GetReplicationTarget

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 59 · prototype

```
ENetSimCueReplicationTarget FNetSimCueWrapperBase::GetReplicationTarget() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699383"></a>

## TNetSimCueWrapper::TNetSimCueWrapper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 65 · prototype

```
TNetSimCueWrapper::TNetSimCueWrapper()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699384"></a>

## TNetSimCueWrapper::TNetSimCueWrapper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 68 · function

```
TNetSimCueWrapper::TNetSimCueWrapper(ArgsType &&...Args)
```

AST · строки 68–69

```
69 Инициализирует — : Instance( MoveTempIfPossible(Forward<ArgsType>(Args))... )
69 Пустое тело функции.
```

<a id="sym-699385"></a>

## TNetSimCueWrapper::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 71 · function

```
void TNetSimCueWrapper::NetSerialize(FArchive & Ar)
```

AST · строки 71–74

```
73 Вызывает TNetCueNetSerializeHelper<TCue>::CallNetSerializeOrNot(Instance, Ar)
```

<a id="sym-699386"></a>

## TNetSimCueWrapper::NetIdentical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 76 · function

```
bool TNetSimCueWrapper::NetIdentical(const void * OtherCueData) const
```

AST · строки 76–79

```
78 Возвращает TNetCueNetIdenticalHelper<TCue>::CallNetIdenticalOrNot(Instance, *((const TCue*)OtherCueData))
```

<a id="sym-699387"></a>

## TNetSimCueWrapper::CueData

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 81 · function

```
void * TNetSimCueWrapper::CueData() const
```

AST · строки 81–84

```
83 Возвращает (void*)&Instance
```

<a id="sym-699388"></a>

## TNetSimCueWrapper::GetReplicationTarget

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 86 · function

```
ENetSimCueReplicationTarget TNetSimCueWrapper::GetReplicationTarget() const
```

AST · строки 86–89

```
88 Возвращает TNetSimCueTraits<TCue>::ReplicationTarget
```

<a id="sym-699389"></a>

## FNetSimCueCallbacks::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 101 · prototype

```
FNetSimCueCallbacks::DECLARE_MULTICAST_DELEGATE(FOnRollback)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRollback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-699390"></a>

## FGlobalCueTypeTable::RegisterCueType

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 131 · function

```
FORCENOINLINE void FGlobalCueTypeTable::RegisterCueType(const FString & TypeName)
```

AST · строки 131–149

```
133 Объявляет — FRegisteredCueTypeInfo& RegisteredTypes = GetRegistedTypeInfo();
134 Вызывает UE_LOGF(LogNetworkPredictionCues, Verbose, "RegisterCueType %ls @ 0x%llX. (NumPending: %d) ", *TypeName, &TCue::ID, RegisteredTypes.CueTypes.Num())
136 Записывает в RegisteredTypes.bDirty значение true
139 Объявляет — FTypeInfo TypeInfo = { &TCue::ID, [](){ return new TNetSimCueWrapper<TCue>();}, TypeName };
145 Вызывает RegisteredTypes.CueTypes.Emplace(TypeInfo)
147 Операция — static_assert(THasMemberFunction_NetSerialize<TCue>::Value || !TNetSimCueTypeRequirements<TCue>::RequiresNetSerialize, "TCue must implement void NetSerialize(FArchive&)");
148 Операция — static_assert(THasNetIdenticalHelper<TCue>::Value || !TNetSimCueTypeRequirements<TCue>::RequiresNetIdentical, "TCue must implement bool NetIdentical(const TCue&) const");
```

<a id="sym-699391"></a>

## FGlobalCueTypeTable::RegisterCueType::__anonaee9d7ac0102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 142 · function

```
FGlobalCueTypeTable::RegisterCueType::__anonaee9d7ac0102()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — []
142 Возвращает new TNetSimCueWrapper<TCue>()
```

<a id="sym-699392"></a>

## FGlobalCueTypeTable::UnregisterCueType

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 152 · function

```
void FGlobalCueTypeTable::UnregisterCueType()
```

AST · строки 152–177

```
154 Если (IsEngineExitRequested())
156   Завершает вызов без значения
159 Вызывает UE_LOGF(LogNetworkPredictionCues, Verbose, "UnregisterCueType 0x%llX.", &TCue::ID)
161 Объявляет — FRegisteredCueTypeInfo& RegisteredTypes = GetRegistedTypeInfo();
163 Цикл — for (int32 i=RegisteredTypes.CueTypes.Num()-1; i >= 0; --i)
165   Объявляет — FTypeInfo& TypeInfo = RegisteredTypes.CueTypes[i];
166   Если (TypeInfo.IDPtr == &TCue::ID)
168     Вызывает RegisteredTypes.CueTypes.RemoveAtSwap(i, EAllowShrinking::No)
169     Записывает в RegisteredTypes.bDirty значение true
170     Выходит из ближайшего цикла или switch — break;
175 Вызывает Singleton.TypeInfoMap.Reset()
176 Вызывает npEnsureMsgf(RegisteredTypes.bDirty, TEXT("Unmatch TCue type"))
```

<a id="sym-699393"></a>

## FGlobalCueTypeTable::IsRegisterationTypeInfoDirty

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 179 · function

```
bool FGlobalCueTypeTable::IsRegisterationTypeInfoDirty()
```

AST · строки 179–179

```
179 Возвращает GetRegistedTypeInfo().bDirty
```

<a id="sym-699394"></a>

## FGlobalCueTypeTable::RegisterDispatchTableCallback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 181 · function

```
FDelegateHandle FGlobalCueTypeTable::RegisterDispatchTableCallback(const TFunction<void ()> & RegisterFunc)
```

AST · строки 181–187

```
183 Объявляет — FRegisteredCueTypeInfo& RegisteredTypes = GetRegistedTypeInfo();
184 Записывает в RegisteredTypes.bDirty значение true
186 Возвращает RegisteredTypes.InitDispatchTablesDelegate.AddLambda( RegisterFunc )
```

<a id="sym-699395"></a>

## FGlobalCueTypeTable::UnregisterDispatchTableCallback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 189 · function

```
void FGlobalCueTypeTable::UnregisterDispatchTableCallback(FDelegateHandle Handle)
```

AST · строки 189–200

```
191 Если (IsEngineExitRequested())
193   Завершает вызов без значения
196 Объявляет — FRegisteredCueTypeInfo& RegisteredTypes = GetRegistedTypeInfo();
197 Записывает в RegisteredTypes.bDirty значение true
199 Вызывает RegisteredTypes.InitDispatchTablesDelegate.Remove(Handle)
```

<a id="sym-699396"></a>

## FGlobalCueTypeTable::FinalizeCueTypes

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 202 · function

```
void FGlobalCueTypeTable::FinalizeCueTypes()
```

AST · строки 202–224

```
204 Объявляет — FRegisteredCueTypeInfo& RegisteredTypes = GetRegistedTypeInfo();
205 Если (RegisteredTypes.bDirty)
207   Вызывает UE_LOGF(LogNetworkPredictionCues, Verbose, "FinalizeTypes: 0x%llX. %d Pending Types", &RegisteredTypes, RegisteredTypes.CueTypes.Num())
208   Записывает в RegisteredTypes.bDirty значение false
210   Вызывает RegisteredTypes.CueTypes.Sort([](const FTypeInfo& LHS, const FTypeInfo& RHS) { return LHS.TypeName < RHS.TypeName; })
211   Объявляет — int32 ID=0;
213   Перебор — for (FTypeInfo& TypeInfo: RegisteredTypes.CueTypes)
215     Вызывает check(TypeInfo.IDPtr != nullptr)
216     Записывает в *TypeInfo.IDPtr значение ++ID
217     Записывает в TypeInfoMap.Add(*TypeInfo.IDPtr) значение TypeInfo
219     Вызывает UE_LOGF(LogNetworkPredictionCues, Verbose, "    Cue %ls assigned ID: %d (0x%llX)", *TypeInfo.TypeName, *TypeInfo.IDPtr, TypeInfo.IDPtr)
222   Вызывает RegisteredTypes.InitDispatchTablesDelegate.Broadcast()
```

<a id="sym-699397"></a>

## FGlobalCueTypeTable::FinalizeCueTypes::__anonaee9d7ac0202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 210 · function

```
FGlobalCueTypeTable::FinalizeCueTypes::__anonaee9d7ac0202(const FTypeInfo& LHS, const FTypeInfo& RHS)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает LHS.TypeName < RHS.TypeName
```

<a id="sym-699398"></a>

## FGlobalCueTypeTable::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 230 · function

```
FGlobalCueTypeTable & FGlobalCueTypeTable::Get()
```

Границы Ctags · строки 230–233

```
232 Возвращает Singleton
```

<a id="sym-699399"></a>

## FGlobalCueTypeTable::Allocate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 235 · function

```
FNetSimCueWrapperBase * FGlobalCueTypeTable::Allocate(FNetSimCueTypeId ID)
```

AST · строки 235–238

```
237 Возвращает TypeInfoMap.FindChecked(ID).AllocateFunc()
```

<a id="sym-699400"></a>

## FGlobalCueTypeTable::GetTypeName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 240 · function

```
FString FGlobalCueTypeTable::GetTypeName(FNetSimCueTypeId ID) const
```

AST · строки 240–243

```
242 Возвращает TypeInfoMap.FindChecked(ID).TypeName
```

<a id="sym-699401"></a>

## FGlobalCueTypeTable::GetRegistedTypeInfo

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 262 · prototype

```
FRegisteredCueTypeInfo & FGlobalCueTypeTable::GetRegistedTypeInfo()
```

[Разбор связанной реализации](symbols-0700.md#sym-699153)

Комментарий исходника

```
The registered type info lives in its own inlined static function to avoid static variable initialization order conflicts
```

<a id="sym-699402"></a>

## FSavedCue::FSavedCue

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 275 · function

```
FSavedCue::FSavedCue(bool bInNetConfirmed)
```

AST · строки 275–275

```
275 Инициализирует — : bNetConfirmed(bInNetConfirmed)
275 Пустое тело функции.
```

<a id="sym-699403"></a>

## FSavedCue::FSavedCue

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 277 · prototype

```
FSavedCue::FSavedCue(const FSavedCue &)
```

Явное объявление · строки 277–277

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-699404"></a>

## FSavedCue::operator =

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 278 · prototype

```
FSavedCue & FSavedCue::operator =(const FSavedCue &)
```

Явное объявление · строки 278–278

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-699405"></a>

## FSavedCue::FSavedCue

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 280 · prototype

```
FSavedCue::FSavedCue(FSavedCue &&)
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699406"></a>

## FSavedCue::operator =

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 281 · prototype

```
FSavedCue & FSavedCue::operator =(FSavedCue &&)
```

Явное объявление · строки 281–281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-699407"></a>

## FSavedCue::FSavedCue

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 283 · function

```
FSavedCue::FSavedCue(const FNetSimCueTypeId & InId,const int32 & InFrame,const int32 & InTime,const bool & bInAllowRollback,const bool & bInNetConfirmed,const bool & bInResimulates,FNetSimCueWrapperBase * Cue)
```

AST · строки 283–287

```
284 Инициализирует — : ID(InId), Frame(InFrame), Time(InTime), CueInstance(Cue), bAllowRollback(bInAllowRollback), bNetConfirmed(bInNetConfirmed), bResimulates(bInResimulates), ReplicationTarget(Cue->GetReplicationTarget())
285 Пустое тело функции.
```

<a id="sym-699408"></a>

## FSavedCue::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 289 · function

```
void FSavedCue::NetSerialize(FArchive & Ar,const bool bSerializeFrameNumber)
```

AST · строки 289–324

```
291 Вызывает npCheckSlow(FGlobalCueTypeTable::IsRegisterationTypeInfoDirty() == false)
293 Если (Ar.IsSaving())
295   Вызывает check(CueInstance.IsValid())
296   Операция — Ar << ID
297   Вызывает CueInstance->NetSerialize(Ar)
299   Если (bSerializeFrameNumber)
301     Операция — Ar << Frame
303   Иначе
305     Операция — Ar << Time
308 Иначе
310   Операция — Ar << ID
311   Вызывает CueInstance.Reset(FGlobalCueTypeTable::Get().Allocate(ID))
312   Вызывает CueInstance->NetSerialize(Ar)
314   Если (bSerializeFrameNumber)
316     Операция — Ar << Frame
318   Иначе
320     Операция — Ar << Time
322   Записывает в ReplicationTarget значение CueInstance->GetReplicationTarget()
```

<a id="sym-699409"></a>

## FSavedCue::NetIdentical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 327 · function

```
bool FSavedCue::NetIdentical(FSavedCue & OtherCue) const
```

AST · строки 327–330

```
329 Возвращает (ID == OtherCue.ID) && CueInstance->NetIdentical(OtherCue.CueInstance->CueData())
```

<a id="sym-699410"></a>

## FSavedCue::NetIdentical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 334 · function

```
bool FSavedCue::NetIdentical(TCue & OtherCue) const
```

AST · строки 334–337

```
336 Возвращает (ID == TCue::ID) && CueInstance->NetIdentical(&OtherCue)
```

<a id="sym-699411"></a>

## FSavedCue::GetDebugName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 340 · function

```
FString FSavedCue::GetDebugName() const
```

AST с фрагментами · строки 340–343

```
342 Возвращает FString::Printf(TEXT("[%s 0x%" INT64_FMT "] @ (Frame %d/%dms)"), *FGlobalCueTypeTable::Get().GetTypeName(ID), (int64)this, Frame, Time)
```

<a id="sym-699412"></a>

## TCueDispatchTable::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 370 · function

```
TCueDispatchTable<TCueHandler> & TCueDispatchTable::Get()
```

Границы Ctags · строки 370–373

```
372 Возвращает Singleton
```

<a id="sym-699413"></a>

## TCueDispatchTable::RegisterType

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 377 · function

```
void TCueDispatchTable::RegisterType()
```

AST · строки 377–389

```
379 Вызывает check(TCue::ID != 0)
381 Объявляет — FCueTypeInfo& CueTypeInfo = CueTypeInfoMap.Add(TCue::ID);
384 Записывает в CueTypeInfo.Dispatch значение [](FNetSimCueWrapperBase* Cue, TCueHandler& Handler, const FNetSimCueSystemParamemters& SystemParameters) { // If you are finding compile errors here, you may be missing a ::HandleCue implementation for a specific cue type that your handler has registered with Handler.HandleCue( *static_cast<const TCue*>(Cue->CueData()), SystemParameters ); }
```

<a id="sym-699414"></a>

## TCueDispatchTable::RegisterType::__anonaee9d7ac0302

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 385 · function

```
TCueDispatchTable::RegisterType::__anonaee9d7ac0302(FNetSimCueWrapperBase* Cue, TCueHandler& Handler, const FNetSimCueSystemParamemters& SystemParameters)
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — []
387 Вызывает Handler.HandleCue( *static_cast<const TCue*>(Cue->CueData()), SystemParameters )
```

<a id="sym-699415"></a>

## TCueDispatchTable::Reset

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 391 · function

```
void TCueDispatchTable::Reset()
```

Передаёт управление CueTypeInfoMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает CueTypeInfoMap.Reset()
```

<a id="sym-699416"></a>

## TCueDispatchTable::Dispatch

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 396 · function

```
void TCueDispatchTable::Dispatch(FSavedCue & SavedCue,TCueHandler & Handler,const int32 & TimeSinceInvocation)
```

AST · строки 396–414

```
398 Вызывает npCheckSlow(FGlobalCueTypeTable::IsRegisterationTypeInfoDirty() == false)
400 Если (FCueTypeInfo* TypeInfo = CueTypeInfoMap.Find(SavedCue.ID))
402   Вызывает check(TypeInfo->Dispatch)
403   Вызывает TypeInfo->Dispatch(SavedCue.CueInstance.Get(), Handler, {TimeSinceInvocation, SavedCue.bAllowRollback ? &SavedCue.Callbacks : nullptr })
405 Иначе
408   Вызывает UE_LOGF(LogNetworkPredictionCues, Warning, "Could not Find NetCue %ls (ID: %d) in dispatch table (%d entries).", *FGlobalCueTypeTable::Get().GetTypeName(SavedCue.ID), SavedCue.ID, CueTypeInfoMap.Num())
409   Перебор — for (auto MapIt : CueTypeInfoMap)
411     Вызывает UE_LOGF(LogNetworkPredictionCues, Warning, "  Have: %d", MapIt.Key)
```

<a id="sym-699417"></a>

## FCueDispatcherTraitsBase::ReplicationWindowMS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 442 · function

```
int32 FCueDispatcherTraitsBase::ReplicationWindowMS()
```

AST · строки 442–442

```
442 Возвращает 200
```

<a id="sym-699418"></a>

## FCueDispatcherTraitsBase::ReplicationWindowFrames

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 443 · function

```
int32 FCueDispatcherTraitsBase::ReplicationWindowFrames()
```

AST · строки 443–443

```
443 Возвращает 16
```

<a id="sym-699419"></a>

## FNetSimCueDispatcher::~FNetSimCueDispatcher

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 450 · prototype

```
FNetSimCueDispatcher::~FNetSimCueDispatcher()
```

Явное объявление · строки 450–450

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699420"></a>

## FNetSimCueDispatcher::Invoke

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 462 · function

```
void FNetSimCueDispatcher::Invoke(ArgsType &&...Args)
```

AST · строки 462–532

```
464 Вызывает npCheckSlow(FGlobalCueTypeTable::IsRegisterationTypeInfoDirty() == false)
466 Если (EnsureValidContext())
468   Если (EnumHasAnyFlags(TNetSimCueTraits<T>::SimTickMask(), Context.TickContext))
470     Объявляет — constexpr bool bSupportsResimulate = TNetSimCueTraits<T>::Resimulate;
472     Объявляет — bool bAllowRollback = false;
473     Объявляет — bool bTransient = false;
474     Объявляет — bool bNetConfirmed = false;
475     Если (Context.TickContext == ESimulationTickContext::Authority)
478       Записывает в bAllowRollback значение false
479       Записывает в bTransient значение TNetSimCueTraits<T>::ReplicationTarget == ENetSimCueReplicationTarget::None
480       Записывает в bNetConfirmed значение true
482     Иначе
486       Записывает в bAllowRollback значение (TNetSimCueTraits<T>::ReplicationTarget == ENetSimCueReplicationTarget::All) || bSupportsResimulate
487       Записывает в bTransient значение !bAllowRollback
488       Записывает в bNetConfirmed значение !bAllowRollback
491     Вызывает npEnsure(!(bTransient && bAllowRollback))
492     Вызывает npEnsure(!(bNetConfirmed && bAllowRollback))
495     Если (Context.TickContext == ESimulationTickContext::Resimulate)
497       Вызывает npEnsure(RollbackFrame >= 0 && RollbackFrame <= Context.Frame)
502       Объявляет — T NewCue(MoveTempIfPossible(Forward<ArgsType>(Args))...);
504       Перебор — for (FSavedCue& ExistingCue : SavedCues)
506         Вызывает npEnsureSlow(ExistingCue.Frame != INDEX_NONE)
507         Если (RollbackFrame <= ExistingCue.Frame && ExistingCue.NetIdentical(NewCue))
510           Записывает в ExistingCue.bPendingResimulateRollback значение false
511           Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Resimulated Cue %ls matched existing cue. Suppressing Invocation. Time: %d", *GetDebugName(), *FGlobalCueTypeTable::Get().GetTypeName(T::ID), Context.CurrentSimTime)
512           Завершает вызов без значения
517       Объявляет — auto& SavedCue = GetBuffer(bTransient).Emplace_GetRef(T::ID, Context.Frame, Context.CurrentSimTime, bAllowRollback, bNetConfirmed, bSupportsResimulate, new TNetSimCueWrapper<T>(MoveTempIfPossible(NewCue)));
518       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Invoking Cue %ls during resimulate. Context: %d. Transient: %d. bAllowRollback: %d. bNetConfirmed: %d. Time: %d", *GetDebugName(), *SavedCue.GetDebugName(), int(Context.TickContext), bTransient, bAllowRollback, bNetConfirmed, Context.CurrentSimTime)
520     Иначе
523       Объявляет — auto& SavedCue = GetBuffer(bTransient).Emplace_GetRef(T::ID, Context.Frame, Context.CurrentSimTime, bAllowRollback, bNetConfirmed, bSupportsResimulate, new TNetSimCueWrapper<T>(Forward<ArgsType>(Args)...));
524       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Invoking Cue %ls. Context: %d. Transient: %d. bAllowRollback: %d. bNetConfirmed: %d. Time: %d", *GetDebugName(), *SavedCue.GetDebugName(), int(Context.TickContext), bTransient, bAllowRollback, bNetConfirmed, Context.CurrentSimTime)
527   Иначе
529     Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls .Suppressing Cue Invocation %ls. Mask: %d. TickContext: %d. Time: %d", *GetDebugName(), *FGlobalCueTypeTable::Get().GetTypeName(T::ID), int(TNetSimCueTraits<T>::SimTickMask()), (int32)Context.TickContext, Context.CurrentSimTime)
```

<a id="sym-699421"></a>

## FNetSimCueDispatcher::GetDebugName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 534 · prototype

```
FString FNetSimCueDispatcher::GetDebugName() const
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699422"></a>

## FNetSimCueDispatcher::EnsureValidContext

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 538 · function

```
bool FNetSimCueDispatcher::EnsureValidContext()
```

Возвращает результат npEnsure с аргументами Context.CurrentSimTime > 0 && Context.TickContext != ESimulationTickContext::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает npEnsure(Context.CurrentSimTime > 0 && Context.TickContext != ESimulationTickContext::None)
```

<a id="sym-699423"></a>

## FNetSimCueDispatcher::GetBuffer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 553 · function

```
TArray<FSavedCue> & FNetSimCueDispatcher::GetBuffer(const bool & bTransient)
```

Выбирает возвращаемое выражение по условию bTransient. При истинном условии вычисляется TransientCues, при ложном — SavedCues.

Границы Ctags · строки 553–553

```
553 Возвращает bTransient ? TransientCues : SavedCues
```

<a id="sym-699424"></a>

## FNetSimCueDispatcher::PushContext

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 561 · function

```
void FNetSimCueDispatcher::PushContext(const FContext & InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–561

```
561 Записывает в Context значение InContext
```

<a id="sym-699425"></a>

## FNetSimCueDispatcher::PopContext

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 562 · function

```
void FNetSimCueDispatcher::PopContext()
```

AST · строки 562–562

```
562 Записывает в Context значение FContext()
```

<a id="sym-699426"></a>

## FNetSimCueDispatcher::GetContext

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 563 · function

```
const FContext & FNetSimCueDispatcher::GetContext() const
```

Границы Ctags · строки 563–563

```
563 Возвращает Context
```

<a id="sym-699427"></a>

## TNetSimCueDispatcher::NetSendSavedCues

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 575 · function

```
void TNetSimCueDispatcher::NetSendSavedCues(FArchive & Ar,ENetSimCueReplicationTarget ReplicationMask,bool bSerializeFrameNumber)
```

AST · строки 575–600

```
577 Вызывает npCheckSlow(Ar.IsSaving())
581 Объявляет — FNetSimCueTypeId NumCues = 0;
582 Перебор — for (FSavedCue& SavedCue : SavedCues)
584   Если (EnumHasAnyFlags(SavedCue.ReplicationTarget, ReplicationMask))
586     Операция — NumCues++
590 Операция — Ar << NumCues
592 Перебор — for (FSavedCue& SavedCue : SavedCues)
594   Если (EnumHasAnyFlags(SavedCue.ReplicationTarget, ReplicationMask))
596     Вызывает SavedCue.NetSerialize(Ar, bSerializeFrameNumber)
```

<a id="sym-699428"></a>

## TNetSimCueDispatcher::NetRecvSavedCues

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 602 · function

```
void TNetSimCueDispatcher::NetRecvSavedCues(FArchive & Ar,const bool bSerializeFrameNumber,const int32 InLastRecvFrame,const int32 InLastRecvTime)
```

AST · строки 602–672

```
604 Вызывает npCheckSlow(Ar.IsLoading())
606 Объявляет — FNetSimCueTypeId NumCues;
607 Операция — Ar << NumCues
615 Объявляет — int32 StartingNum = SavedCues.Num();
617 Цикл — for (int32 CueIdx=0; CueIdx < NumCues; ++CueIdx)
619   Объявляет — FSavedCue SerializedCue(true);
620   Вызывает SerializedCue.NetSerialize(Ar, bSerializeFrameNumber)
624   Если (EnumHasAnyFlags(SerializedCue.ReplicationTarget, RecvReplicationMask) == false)
626     Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Discarding replicated NetSimCue %ls that is not intended for us. CueMask: %d. Our Mask: %d", *GetDebugName(), *SerializedCue.GetDebugName(), int(SerializedCue.ReplicationTarget), int(RecvReplicationMask))
627     Переходит к следующей итерации — continue;
632   Если (SerializedCue.Frame != INDEX_NONE)
634     Если (SerializedCue.Frame <= LastRecvFrame)
636       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Discarding replicated NetSimCue %ls because it is older (%d) than confirmed frame (%d). CueMask: %d. Our Mask: %d", *GetDebugName(), *SerializedCue.GetDebugName(), SerializedCue.Frame, LastRecvFrame, int(SerializedCue.ReplicationTarget), int(RecvReplicationMask))
637       Переходит к следующей итерации — continue;
640   Иначе
640     Если (SerializedCue.Time <= LastRecvMS)
642       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Discarding replicated NetSimCue %ls because it is older (%d) than confirmed TimeMS (%d). CueMask: %d. Our Mask: %d", *GetDebugName(), *SerializedCue.GetDebugName(), SerializedCue.Frame, LastRecvFrame, int(SerializedCue.ReplicationTarget), int(RecvReplicationMask))
643       Переходит к следующей итерации — continue;
649   Объявляет — bool bUniqueCue = true;
650   Цикл — for (int32 ExistingIdx=0; ExistingIdx < StartingNum; ++ExistingIdx)
652     Объявляет — FSavedCue& ExistingCue = SavedCues[ExistingIdx];
653     Если (SerializedCue.NetIdentical(ExistingCue))
656       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Discarding replicated NetSimCue %ls because we've already processed it. (Matched %ls)", *GetDebugName(), *SerializedCue.GetDebugName(), *ExistingCue.GetDebugName())
657       Записывает в bUniqueCue значение false
658       Записывает в ExistingCue.bNetConfirmed значение true
659       Выходит из ближайшего цикла или switch — break;
663   Если (bUniqueCue)
665     Объявляет — auto& SavedCue = SavedCues.Emplace_GetRef(MoveTemp(SerializedCue));
666     Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Received !NetIdentical Cue: %ls. (Num replicated cue sent this bunch: %d. LastRecvFrame: %d. Our Mask: %d).", *GetDebugName(), *SerializedCue.GetDebugName(), NumCues, LastRecvFrame, int(RecvReplicationMask))
670 Записывает в LastRecvFrame значение InLastRecvFrame
671 Записывает в LastRecvMS значение InLastRecvTime
```

<a id="sym-699429"></a>

## TNetSimCueDispatcher::DispatchCueRecord

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 676 · function

```
void TNetSimCueDispatcher::DispatchCueRecord(T & Handler,const int32 SimFrame,const int32 CurrentSimTime,const int32 FixedTimeStepMS)
```

AST · строки 676–801

```
678 Объявляет — auto CalcPrune = [](int32 Head, int32 Confirm, int32 Window) { return Confirm > 0 ? FMath::Min(Confirm, Head - Window) : Head - Window; };
680 Объявляет — const int32 SavedCuePruneTimeMS = CalcPrune(CurrentSimTime, LastRecvMS, TCueDispatcherTraits<ModelDef>::ReplicationWindowMS());
681 Объявляет — const int32 SavedCuePruneFrame = CalcPrune(SimFrame, LastRecvFrame, TCueDispatcherTraits<ModelDef>::ReplicationWindowFrames());
684 Объявляет — int32 SavedCuePruneIdx = INDEX_NONE;
691 Если (LastRecvFrame != INDEX_NONE)
694   Цикл — for (auto It = SavedCues.CreateIterator(); It; ++It)
696     Объявляет — FSavedCue& SavedCue = *It;
697     Вызывает npEnsureSlow(SavedCue.Frame != INDEX_NONE)
698     Если (!SavedCue.bNetConfirmed && SavedCue.Frame <= LastRecvFrame)
700       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Calling OnRollback for SavedCue NetSimCue %ls. Cue has not been matched but it <= LastRecvFrame %d.", *GetDebugName(), *SavedCue.GetDebugName(), LastRecvFrame)
701       Вызывает SavedCue.Callbacks.OnRollback.Broadcast()
702       Вызывает SavedCues.RemoveAt(It.GetIndex(), EAllowShrinking::No)
707 Если (RollbackFrame >= 0)
709   Цикл — for (auto It = SavedCues.CreateIterator(); It; ++It)
711     Объявляет — FSavedCue& SavedCue = *It;
712     Если (SavedCue.bPendingResimulateRollback)
715       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Calling OnRollback for SavedCue NetSimCue %ls. Cue was not matched during a resimulate.", *GetDebugName(), *SavedCue.GetDebugName())
716       Вызывает SavedCue.Callbacks.OnRollback.Broadcast()
717       Вызывает SavedCues.RemoveAt(It.GetIndex(), EAllowShrinking::No)
721   Записывает в RollbackFrame значение INDEX_NONE
728 Цикл — for (int32 SavedCueIdx = 0; SavedCueIdx < SavedCues.Num(); ++ SavedCueIdx)
730   Объявляет — FSavedCue& SavedCue = SavedCues[SavedCueIdx];
733   Объявляет — const bool bCueIsReadyForPrune = (SavedCue.Frame == INDEX_NONE) ? (SavedCue.Time <= SavedCuePruneTimeMS) : (SavedCue.Frame <= SavedCuePruneFrame);
734   Если (bCueIsReadyForPrune)
736     Записывает в SavedCuePruneIdx значение SavedCueIdx
739   Если (!SavedCue.bDispatched)
741     Объявляет — bool bDispatchedCue = false;
742     Объявляет — int32 TimeSinceInvocationMS = 0;
744     Если (SavedCue.Frame != INDEX_NONE)
747       Если (SavedCue.Frame <= SimFrame)
749         Объявляет — const int32 FramesSinceInvoke = SimFrame - SavedCue.Frame;
750         Записывает в TimeSinceInvocationMS значение FramesSinceInvoke * FixedTimeStepMS
751         Записывает в bDispatchedCue значение true
754     Иначе
757       Если (SavedCue.Time <= CurrentSimTime)
759         Записывает в TimeSinceInvocationMS значение CurrentSimTime - SavedCue.Time
760         Записывает в bDispatchedCue значение true
764     Если (bDispatchedCue)
766       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls Dispatching NetSimCue %ls {Frame: %d, Time: %d}", *GetDebugName(), *SavedCue.GetDebugName(), SavedCue.Frame, SavedCue.Time)
767       Записывает в SavedCue.bDispatched значение true
768       Вызывает TCueDispatchTable<T>::Get().Dispatch(SavedCue, Handler, TimeSinceInvocationMS)
770     Иначе
772       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls Withholding Cue %ls. %d/%d > %d/%d", *GetDebugName(), *SavedCue.GetDebugName(), SavedCue.Frame, SavedCue.Time, SimFrame, CurrentSimTime)
777 Перебор — for (FSavedCue& TransientCue : TransientCues)
779   Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "Dispatching transient NetSimCue %ls.", *TransientCue.GetDebugName())
780   Вызывает TCueDispatchTable<T>::Get().Dispatch(TransientCue, Handler, CurrentSimTime)
782 Вызывает TransientCues.Reset()
789 Если (SavedCuePruneIdx >= 0)
791   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
792     Цикл — for (int32 i=0; i <= SavedCuePruneIdx; ++i)
794       Вызывает UE_CLOGF(!SavedCues[i].bDispatched, LogNetworkPredictionCues, Warning, "Non-Dispatched Cue is about to be pruned! %ls. SavedCuePruneTimeMS: %d. SavedCuePruneFrame: %d", *SavedCues[i].GetDebugName(), SavedCuePruneTimeMS, SavedCuePruneFrame)
795       Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Pruning Cue %ls. Prune: (%d/%d). Invoked: (%d/%d). Current Time: %d.", *GetDebugName(), *SavedCues[i].GetDebugName(), SavedCuePruneFrame, SavedCuePruneTimeMS, SavedCues[i].Frame, SavedCues[i].Time, CurrentSimTime)
799   Вызывает SavedCues.RemoveAt(0, SavedCuePruneIdx+1, EAllowShrinking::No)
```

<a id="sym-699430"></a>

## TNetSimCueDispatcher::DispatchCueRecord::__anonaee9d7ac0402

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 678 · function

```
TNetSimCueDispatcher::DispatchCueRecord::__anonaee9d7ac0402(int32 Head, int32 Confirm, int32 Window)
```

Лямбда AST · строки 678–678

```
678 Захват лямбды — []
678 Возвращает Confirm > 0 ? FMath::Min(Confirm, Head - Window) : Head - Window
```

<a id="sym-699431"></a>

## TNetSimCueDispatcher::NotifyRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 804 · function

```
void TNetSimCueDispatcher::NotifyRollback(int32 InRollbackFrame)
```

AST · строки 804–827

```
807 Если (RollbackFrame <= 0)
809   Записывает в RollbackFrame значение InRollbackFrame
811 Иначе
814   Вызывает npEnsure(RollbackFrame <= InRollbackFrame)
818 Перебор — for (FSavedCue& SavedCue : SavedCues)
820   Вызывает npEnsureSlow(SavedCue.Frame != INDEX_NONE)
821   Если (SavedCue.bResimulates && SavedCue.Frame >= InRollbackFrame)
823     Записывает в SavedCue.bPendingResimulateRollback значение true
824     Вызывает UE_LOGF(LogNetworkPredictionCues, Log, "%ls. Marking %ls bPendingResimulateRollback. (RollbackFrame: %d/%d)", *GetDebugName(), *SavedCue.GetDebugName(), RollbackFrame, InRollbackFrame)
```

<a id="sym-699432"></a>

## TNetSimCueDispatcher::SetReceiveReplicationTarget

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 830 · function

```
void TNetSimCueDispatcher::SetReceiveReplicationTarget(ENetSimCueReplicationTarget InReplicationMask)
```

Выполняет присваивание RecvReplicationMask из InReplicationMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 830–833

```
832 Записывает в RecvReplicationMask значение InReplicationMask
```

<a id="sym-699433"></a>

## TNetSimCueDispatcher::GetDebugName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 836 · function

```
FString TNetSimCueDispatcher::GetDebugName() const
```

AST · строки 836–848

```
838 Объявляет — FString Str;
839 Если (Driver)
841   Объявляет — TStringBuilder<128> Builder;
842   Вызывает FNetworkPredictionDriver<ModelDef>::GetDebugString(Driver, Builder)
844   Записывает в Str значение FString(Builder.ToString())
847 Возвращает Str
```

<a id="sym-699434"></a>

## TNetSimCueTypeAutoRegisterHelper::TNetSimCueTypeAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 871 · function

```
TNetSimCueTypeAutoRegisterHelper::TNetSimCueTypeAutoRegisterHelper(const FString & Name)
```

AST · строки 871–874

```
873 Вызывает FGlobalCueTypeTable::RegisterCueType<TCue>(Name)
```

<a id="sym-699435"></a>

## TNetSimCueTypeAutoRegisterHelper::~TNetSimCueTypeAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 876 · function

```
TNetSimCueTypeAutoRegisterHelper::~TNetSimCueTypeAutoRegisterHelper()
```

AST · строки 876–879

```
878 Вызывает FGlobalCueTypeTable::UnregisterCueType<TCue>()
```

<a id="sym-699436"></a>

## TNetSimCueHandlerAutoRegisterHelper::TNetSimCueHandlerAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 891 · function

```
TNetSimCueHandlerAutoRegisterHelper::TNetSimCueHandlerAutoRegisterHelper()
```

AST · строки 891–898

```
893 Записывает в Handle значение FGlobalCueTypeTable::RegisterDispatchTableCallback([]() { TCueDispatchTable<THandler>::Get().Reset(); THandler::RegisterNetSimCueTypes( TCueDispatchTable<THandler>::Get() ); })
```

<a id="sym-699437"></a>

## TNetSimCueHandlerAutoRegisterHelper::TNetSimCueHandlerAutoRegisterHelper::__anonaee9d7ac0502

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 894 · function

```
TNetSimCueHandlerAutoRegisterHelper::TNetSimCueHandlerAutoRegisterHelper::__anonaee9d7ac0502()
```

Лямбда AST · строки 894–897

```
893 Захват лямбды — []
895 Вызывает TCueDispatchTable<THandler>::Get().Reset()
896 Вызывает THandler::RegisterNetSimCueTypes( TCueDispatchTable<THandler>::Get() )
```

<a id="sym-699438"></a>

## TNetSimCueHandlerAutoRegisterHelper::~TNetSimCueHandlerAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 900 · function

```
TNetSimCueHandlerAutoRegisterHelper::~TNetSimCueHandlerAutoRegisterHelper()
```

Передаёт управление FGlobalCueTypeTable::UnregisterDispatchTableCallback с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 900–903

```
902 Вызывает FGlobalCueTypeTable::UnregisterDispatchTableCallback(Handle)
```

<a id="sym-699439"></a>

## TNetSimCueSetHandlerAutoRegisterHelper::TNetSimCueSetHandlerAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 917 · function

```
TNetSimCueSetHandlerAutoRegisterHelper::TNetSimCueSetHandlerAutoRegisterHelper()
```

AST · строки 917–924

```
919 Записывает в Handle значение FGlobalCueTypeTable::RegisterDispatchTableCallback([]() { TCueDispatchTable<THandler>::Get().Reset(); TCueSet::RegisterNetSimCueTypes( TCueDispatchTable<THandler>::Get() ); })
```

<a id="sym-699440"></a>

## TNetSimCueSetHandlerAutoRegisterHelper::TNetSimCueSetHandlerAutoRegisterHelper::__anonaee9d7ac0602

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 920 · function

```
TNetSimCueSetHandlerAutoRegisterHelper::TNetSimCueSetHandlerAutoRegisterHelper::__anonaee9d7ac0602()
```

Лямбда AST · строки 920–923

```
919 Захват лямбды — []
921 Вызывает TCueDispatchTable<THandler>::Get().Reset()
922 Вызывает TCueSet::RegisterNetSimCueTypes( TCueDispatchTable<THandler>::Get() )
```

<a id="sym-699441"></a>

## TNetSimCueSetHandlerAutoRegisterHelper::~TNetSimCueSetHandlerAutoRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionCues.h, строка 926 · function

```
TNetSimCueSetHandlerAutoRegisterHelper::~TNetSimCueSetHandlerAutoRegisterHelper()
```

Передаёт управление FGlobalCueTypeTable::UnregisterDispatchTableCallback с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает FGlobalCueTypeTable::UnregisterDispatchTableCallback(Handle)
```

<a id="sym-699442"></a>

## NetworkPredictionDebug::DrawDebugOutline

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDebug.h, строка 11 · prototype

```
void NetworkPredictionDebug::DrawDebugOutline(FTransform Transform,FBox BoundingBox,FColor Color,float Lifetime)
```

[Разбор связанной реализации](symbols-0700.md#sym-699154)

<a id="sym-699443"></a>

## NetworkPredictionDebug::DrawDebugText3D

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDebug.h, строка 12 · prototype

```
void NetworkPredictionDebug::DrawDebugText3D(const TCHAR * Str,FTransform Transform,FColor,float Lifetime)
```

[Разбор связанной реализации](symbols-0700.md#sym-699155)

<a id="sym-699444"></a>

## NetworkPredictionDebug::FindReplicatedObjectOnPIEServer

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDebug.h, строка 13 · prototype

```
UObject * NetworkPredictionDebug::FindReplicatedObjectOnPIEServer(UObject * ClientObject)
```

[Разбор связанной реализации](symbols-0700.md#sym-699157)

<a id="sym-699445"></a>

## NetworkPredictionDebug::FindObjectNetGUID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDebug.h, строка 14 · prototype

```
FNetworkGUID NetworkPredictionDebug::FindObjectNetGUID(UObject * Obj)
```

[Разбор связанной реализации](symbols-0700.md#sym-699156)

<a id="sym-699446"></a>

## FNetworkPredictionDriverBase::HasNpState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 71 · function

```
bool FNetworkPredictionDriverBase::HasNpState()
```

AST · строки 71–71

```
71 Возвращает !std::is_void_v<InputType> || !std::is_void_v<SyncType> || !std::is_void_v<AuxType>
```

<a id="sym-699447"></a>

## FNetworkPredictionDriverBase::HasDriver

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 72 · function

```
bool FNetworkPredictionDriverBase::HasDriver()
```

AST · строки 72–72

```
72 Возвращает !std::is_void_v<DriverType>
```

<a id="sym-699448"></a>

## FNetworkPredictionDriverBase::HasSimulation

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 73 · function

```
bool FNetworkPredictionDriverBase::HasSimulation()
```

AST · строки 73–73

```
73 Возвращает !std::is_void_v<Simulation>
```

<a id="sym-699449"></a>

## FNetworkPredictionDriverBase::HasInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 74 · function

```
bool FNetworkPredictionDriverBase::HasInput()
```

AST · строки 74–74

```
74 Возвращает !std::is_void_v<InputType>
```

<a id="sym-699450"></a>

## FNetworkPredictionDriverBase::GetCapabilities

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 77 · function

```
FNetworkPredictionModelDefCapabilities FNetworkPredictionDriverBase::GetCapabilities()
```

AST · строки 77–90

```
79 Объявляет — FNetworkPredictionModelDefCapabilities Capabilities;
81 Если (HasSimulation() == false)
84   Записывает в Capabilities.FixedNetworkLODs.AP значение ENetworkLOD::Interpolated
85   Записывает в Capabilities.FixedNetworkLODs.SP значение ENetworkLOD::Interpolated
86   Записывает в Capabilities.IndependentNetworkLODs.AP значение ENetworkLOD::Interpolated
87   Записывает в Capabilities.IndependentNetworkLODs.SP значение ENetworkLOD::Interpolated
89 Возвращает Capabilities
```

<a id="sym-699451"></a>

## FNetworkPredictionDriverBase::GetDefaultArchetype

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 93 · function

```
bool FNetworkPredictionDriverBase::GetDefaultArchetype(FNetworkPredictionInstanceArchetype & Archetype,ENetworkPredictionTickingPolicy PreferredTickingPolicy)
```

AST · строки 93–109

```
95 Объявляет — static constexpr FNetworkPredictionModelDefCapabilities Capabilities = FNetworkPredictionDriver<ModelDef>::GetCapabilities();
98 Если (EnumHasAnyFlags(Capabilities.SupportedTickingPolicies, PreferredTickingPolicy))
100   Записывает в Archetype.TickingMode значение PreferredTickingPolicy
102 Иначе
105   Записывает в Archetype.TickingMode значение Capabilities.SupportedTickingPolicies
108 Возвращает true
```

<a id="sym-699452"></a>

## FNetworkPredictionDriverBase::GetConfig

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 112 · function

```
FNetworkPredictionInstanceConfig FNetworkPredictionDriverBase::GetConfig(const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionSettings & GlobalSettings,ENetRole Role,bool bHasNetConnection)
```

AST · строки 112–143

```
114 Объявляет — static constexpr FNetworkPredictionModelDefCapabilities Capabilities = FNetworkPredictionDriver<ModelDef>::GetCapabilities();
115 Объявляет — FNetworkPredictionInstanceConfig Config;
116 Выбор ветви — switch (Role)
118   Ветка ROLE_Authority
119     Записывает в Config.InputPolicy значение bHasNetConnection ? ENetworkPredictionLocalInputPolicy::Passive : ENetworkPredictionLocalInputPolicy::PollPerSimFrame
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ROLE_AutonomousProxy
122     Записывает в Config.InputPolicy значение ENetworkPredictionLocalInputPolicy::PollPerSimFrame
123     Записывает в Config.NetworkLOD значение Archetype.TickingMode == ENetworkPredictionTickingPolicy::Fixed ? GetHighestNetworkLOD(Capabilities.FixedNetworkLODs.AP) : GetHighestNetworkLOD(Capabilities.IndependentNetworkLODs.AP)
124     Выходит из ближайшего цикла или switch — break;
125   Ветка ROLE_SimulatedProxy
126     Записывает в Config.InputPolicy значение ENetworkPredictionLocalInputPolicy::Passive
129     Объявляет — const ENetworkLOD CapableLODs = (Archetype.TickingMode == ENetworkPredictionTickingPolicy::Fixed) ? Capabilities.FixedNetworkLODs.SP : Capabilities.IndependentNetworkLODs.SP;
130     Если (EnumHasAnyFlags(CapableLODs, GlobalSettings.SimulatedProxyNetworkLOD))
132       Записывает в Config.NetworkLOD значение GlobalSettings.SimulatedProxyNetworkLOD
134     Иначе
137       Записывает в Config.NetworkLOD значение GetHighestNetworkLOD(CapableLODs)
139     Выходит из ближайшего цикла или switch — break;
140 Операция — ;
142 Возвращает Config
```

<a id="sym-699453"></a>

## FNetworkPredictionDriverBase::GetDebugString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 149 · function

```
void FNetworkPredictionDriverBase::GetDebugString(AActor * Actor,FStringBuilderBase & Builder)
```

AST · строки 149–152

```
151 Вызывает Builder.Appendf(TEXT("%s %s"), ModelDef::GetName(), *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), Actor->GetLocalRole()))
```

<a id="sym-699454"></a>

## FNetworkPredictionDriverBase::GetDebugString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 154 · function

```
void FNetworkPredictionDriverBase::GetDebugString(UActorComponent * ActorComp,FStringBuilderBase & Builder)
```

AST · строки 154–157

```
156 Вызывает Builder.Appendf(TEXT("%s %s"), ModelDef::GetName(), *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), ActorComp->GetOwnerRole()))
```

<a id="sym-699455"></a>

## FNetworkPredictionDriverBase::GetDebugString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 159 · function

```
void FNetworkPredictionDriverBase::GetDebugString(void * NoDriver,FStringBuilderBase & Builder)
```

AST · строки 159–162

```
161 Вызывает Builder.Append(ModelDef::GetName())
```

<a id="sym-699456"></a>

## FNetworkPredictionDriverBase::GetDebugStringFull

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 164 · function

```
void FNetworkPredictionDriverBase::GetDebugStringFull(AActor * Actor,FStringBuilderBase & Builder)
```

AST · строки 164–167

```
166 Вызывает Builder.Appendf(TEXT("%s. Driver: %s. Role: %s."), ModelDef::GetName(), *Actor->GetPathName(), *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), Actor->GetLocalRole()))
```

<a id="sym-699457"></a>

## FNetworkPredictionDriverBase::GetDebugStringFull

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 169 · function

```
void FNetworkPredictionDriverBase::GetDebugStringFull(UActorComponent * ActorComp,FStringBuilderBase & Builder)
```

AST · строки 169–172

```
171 Вызывает Builder.Appendf(TEXT("%s. Driver: %s. Role: %s."), ModelDef::GetName(), *ActorComp->GetPathName(), *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), ActorComp->GetOwnerRole()))
```

<a id="sym-699458"></a>

## FNetworkPredictionDriverBase::GetDebugStringFull

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 174 · function

```
void FNetworkPredictionDriverBase::GetDebugStringFull(void * NoDriver,FStringBuilderBase & Builder)
```

AST · строки 174–177

```
176 Вызывает Builder.Append(ModelDef::GetName())
```

<a id="sym-699459"></a>

## FNetworkPredictionDriverBase::GetTraceString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 179 · function

```
void FNetworkPredictionDriverBase::GetTraceString(UActorComponent * ActorComp,FStringBuilderBase & Builder)
```

AST · строки 179–182

```
181 Вызывает Builder.Appendf(TEXT("%s: %s %s"), ModelDef::GetName(), *ActorComp->GetOwner()->GetName(), *ActorComp->GetName())
```

<a id="sym-699460"></a>

## FNetworkPredictionDriverBase::GetTraceString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 184 · function

```
void FNetworkPredictionDriverBase::GetTraceString(AActor * Actor,FStringBuilderBase & Builder)
```

AST · строки 184–187

```
186 Вызывает Builder.Appendf(TEXT("%s: %s."), ModelDef::GetName(), *Actor->GetName())
```

<a id="sym-699461"></a>

## FNetworkPredictionDriverBase::GetTraceString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 189 · function

```
void FNetworkPredictionDriverBase::GetTraceString(void * NoDriver,FStringBuilderBase & Builder)
```

AST · строки 189–192

```
191 Вызывает Builder.Append(ModelDef::GetName())
```

<a id="sym-699462"></a>

## FNetworkPredictionDriverBase::GetDebugWorldTransform

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 194 · function

```
FTransform FNetworkPredictionDriverBase::GetDebugWorldTransform(AActor * DriverActor)
```

Возвращает результат DriverActor->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает DriverActor->GetTransform()
```

<a id="sym-699463"></a>

## FNetworkPredictionDriverBase::GetDebugWorldTransform

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 199 · function

```
FTransform FNetworkPredictionDriverBase::GetDebugWorldTransform(UActorComponent * DriverComponent)
```

AST · строки 199–202

```
201 Возвращает GetDebugWorldTransform(DriverComponent->GetOwner())
```

<a id="sym-699464"></a>

## FNetworkPredictionDriverBase::GetDebugWorldTransform

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 204 · function

```
FTransform FNetworkPredictionDriverBase::GetDebugWorldTransform(void * NoDriver)
```

AST · строки 204–208

```
206 Вызывает npEnsure(false)
207 Возвращает FTransform::Identity
```

<a id="sym-699465"></a>

## FNetworkPredictionDriverBase::GetDebugBoundingBox

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 210 · function

```
FBox FNetworkPredictionDriverBase::GetDebugBoundingBox(AActor * DriverActor)
```

Возвращает результат DriverActor->CalculateComponentsBoundingBoxInLocalSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает DriverActor->CalculateComponentsBoundingBoxInLocalSpace()
```

<a id="sym-699466"></a>

## FNetworkPredictionDriverBase::GetDebugBoundingBox

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 215 · function

```
FBox FNetworkPredictionDriverBase::GetDebugBoundingBox(UActorComponent * DriverComponent)
```

AST · строки 215–218

```
217 Возвращает GetDebugBoundingBox(DriverComponent->GetOwner())
```

<a id="sym-699467"></a>

## FNetworkPredictionDriverBase::GetDebugBoundingBox

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 220 · function

```
FBox FNetworkPredictionDriverBase::GetDebugBoundingBox(void * NoDriver)
```

AST · строки 220–224

```
222 Вызывает npEnsure(false)
223 Возвращает FBox()
```

<a id="sym-699468"></a>

## FNetworkPredictionDriverBase::DrawDebugOutline

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 226 · function

```
void FNetworkPredictionDriverBase::DrawDebugOutline(DriverType * Driver,FColor Color,float Lifetime=0.f)
```

AST · строки 226–229

```
228 Вызывает NetworkPredictionDebug::DrawDebugOutline(GetDebugWorldTransform(Driver), GetDebugBoundingBox(Driver), Color, Lifetime)
```

<a id="sym-699469"></a>

## FNetworkPredictionDriverBase::DrawDebugText3D

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 231 · function

```
void FNetworkPredictionDriverBase::DrawDebugText3D(DriverType * Driver,const TCHAR * Str,FColor Color,float Lifetime=0.f,float ZOffset=50.f)
```

AST · строки 231–236

```
233 Объявляет — FTransform Transform = GetDebugWorldTransform(Driver);
234 Вызывает Transform.AddToTranslation(FVector(0.f, 0.f, ZOffset))
235 Вызывает NetworkPredictionDebug::DrawDebugText3D(Str, Transform , Color, Lifetime)
```

<a id="sym-699470"></a>

## FNetworkPredictionDriverBase::InitializeSimulationState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 247 · function

```
void FNetworkPredictionDriverBase::InitializeSimulationState(DriverType * Driver,FNetworkPredictionStateView * View)
```

AST · строки 247–251

```
249 Вызывает npCheckSlow(View)
250 Вызывает InitializeSimulationState(Driver, (SyncType*)View->PendingSyncState, (AuxType*)View->PendingAuxState)
```

<a id="sym-699471"></a>

## FNetworkPredictionDriverBase::InitializeSimulationState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 253 · function

```
void FNetworkPredictionDriverBase::InitializeSimulationState(DriverType * Driver,SyncType * Sync,AuxType * Aux)
```

Передаёт управление CallInitializeSimulationStateMemberFunc с аргументами Driver, Sync, Aux. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает CallInitializeSimulationStateMemberFunc(Driver, Sync, Aux)
```

<a id="sym-699472"></a>

## FNetworkPredictionDriverBase::CInitializeSimulationStateFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 261 · prototype

```
decltype(Driver->InitializeSimulationState (Sync,Aux)) FNetworkPredictionDriverBase::CInitializeSimulationStateFuncable::Requires(InDriverType * Driver,SyncType * Sync,AuxType * Aux)
```

Реализация для этой записи пока не установлена.

<a id="sym-699473"></a>

## FNetworkPredictionDriverBase::CallInitializeSimulationStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 267 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallInitializeSimulationStateMemberFunc(DriverType * Driver,SyncType * Sync,AuxType * Aux)
```

AST · строки 267–271

```
269 Вызывает npCheckSlow(Driver)
270 Вызывает Driver->InitializeSimulationState(Sync, Aux)
```

<a id="sym-699474"></a>

## FNetworkPredictionDriverBase::CallInitializeSimulationStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 274 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallInitializeSimulationStateMemberFunc(DriverType * Driver,SyncType * Sync,AuxType * Aux)
```

AST · строки 274–277

```
276 Вызывает npCheckf(!HasNpState(), TEXT("No InitializeSimulationState implementation found. Implement DriverType::ProduceInput or ModelDef::ProduceInput"))
```

<a id="sym-699475"></a>

## FNetworkPredictionDriverBase::ProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 287 · function

```
void FNetworkPredictionDriverBase::ProduceInput(DriverType * Driver,int32 DeltaTimeMS,InputType * InputCmd)
```

Передаёт управление CallProduceInputMemberFunc с аргументами Driver, DeltaTimeMS, InputCmd. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает CallProduceInputMemberFunc(Driver, DeltaTimeMS, InputCmd)
```

<a id="sym-699476"></a>

## FNetworkPredictionDriverBase::CProduceInputMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 295 · prototype

```
decltype(Driver->ProduceInput (TimeMS,InputCmd)) FNetworkPredictionDriverBase::CProduceInputMemberFuncable::Requires(InDriverType * Driver,int32 TimeMS,InputType * InputCmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-699477"></a>

## FNetworkPredictionDriverBase::CallProduceInputMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 301 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallProduceInputMemberFunc(DriverType * Driver,int32 DeltaTimeMS,InputType * InputCmd)
```

AST · строки 301–305

```
303 Вызывает npCheckSlow(Driver)
304 Вызывает Driver->ProduceInput(DeltaTimeMS, InputCmd)
```

<a id="sym-699478"></a>

## FNetworkPredictionDriverBase::CallProduceInputMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 308 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallProduceInputMemberFunc(DriverType * Driver,int32 DeltaTimeMS,InputType * InputCmd)
```

AST · строки 308–311

```
310 Вызывает npCheckf(false, TEXT("No ProduceInput implementation found. Implement DriverType::ProduceInput or ModelDef::ProduceInput"))
```

<a id="sym-699479"></a>

## FNetworkPredictionDriverBase::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 318 · function

```
void FNetworkPredictionDriverBase::FinalizeFrame(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

Передаёт управление CallFinalizeFrameMemberFunc с аргументами Driver, SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает CallFinalizeFrameMemberFunc(Driver, SyncState, AuxState)
```

<a id="sym-699480"></a>

## FNetworkPredictionDriverBase::CFinalizeFrameMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 326 · prototype

```
decltype(Driver->FinalizeFrame (S,A)) FNetworkPredictionDriverBase::CFinalizeFrameMemberFuncable::Requires(InDriverType * Driver,const SyncType * S,const AuxType * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-699481"></a>

## FNetworkPredictionDriverBase::CallFinalizeFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 332 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallFinalizeFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 332–336

```
334 Вызывает npCheckSlow(Driver)
335 Вызывает Driver->FinalizeFrame(SyncState, AuxState)
```

<a id="sym-699482"></a>

## FNetworkPredictionDriverBase::CallFinalizeFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 339 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallFinalizeFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 339–343

```
342 Вызывает npCheckf(!HasNpState(), TEXT("No FinalizeFrame implementation found. Implement DriverType::FinalizeFrame or ModelDef::FinalizeFrame"))
```

<a id="sym-699483"></a>

## FNetworkPredictionDriverBase::FinalizeSmoothingFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 350 · function

```
void FNetworkPredictionDriverBase::FinalizeSmoothingFrame(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

Передаёт управление CallFinalizeSmoothingFrameMemberFunc с аргументами Driver, SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает CallFinalizeSmoothingFrameMemberFunc(Driver, SyncState, AuxState)
```

<a id="sym-699484"></a>

## FNetworkPredictionDriverBase::CFinalizeSmoothingFrameMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 358 · prototype

```
decltype(Driver->FinalizeSmoothingFrame (S,A)) FNetworkPredictionDriverBase::CFinalizeSmoothingFrameMemberFuncable::Requires(InDriverType * Driver,const SyncType * S,const AuxType * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-699485"></a>

## FNetworkPredictionDriverBase::CallFinalizeSmoothingFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 364 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallFinalizeSmoothingFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 364–368

```
366 Вызывает npCheckSlow(Driver)
367 Вызывает Driver->FinalizeSmoothingFrame(SyncState, AuxState)
```

<a id="sym-699486"></a>

## FNetworkPredictionDriverBase::CallFinalizeSmoothingFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 371 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallFinalizeSmoothingFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 371–374

```
372 Пустое тело функции.
```

<a id="sym-699487"></a>

## FNetworkPredictionDriverBase::RestoreFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 385 · function

```
void FNetworkPredictionDriverBase::RestoreFrame(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 385–388

```
387 Вызывает FNetworkPredictionDriver<ModelDef>::CallRestoreFrameMemberFunc(Driver, SyncState, AuxState)
```

<a id="sym-699488"></a>

## FNetworkPredictionDriverBase::CRestoreFrameMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 393 · prototype

```
decltype(Driver->RestoreFrame (S,A)) FNetworkPredictionDriverBase::CRestoreFrameMemberFuncable::Requires(InDriverType * Driver,const SyncType * S,const AuxType * A)
```

Реализация для этой записи пока не установлена.

<a id="sym-699489"></a>

## FNetworkPredictionDriverBase::CallRestoreFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 399 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallRestoreFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 399–403

```
401 Вызывает npCheckSlow(Driver)
402 Вызывает Driver->RestoreFrame(SyncState, AuxState)
```

<a id="sym-699490"></a>

## FNetworkPredictionDriverBase::CallRestoreFrameMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 406 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallRestoreFrameMemberFunc(DriverType * Driver,const SyncType * SyncState,const AuxType * AuxState)
```

AST · строки 406–412

```
407 Пустое тело функции.
```

<a id="sym-699491"></a>

## FNetworkPredictionDriverBase::CallServerRPC

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 421 · function

```
void FNetworkPredictionDriverBase::CallServerRPC(DriverType * Driver)
```

Передаёт управление CallServerRPCMemberFunc с аргументами Driver. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает CallServerRPCMemberFunc(Driver)
```

<a id="sym-699492"></a>

## FNetworkPredictionDriverBase::CCallServerRPCMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 429 · prototype

```
decltype(Driver->CallServerRPC ()) FNetworkPredictionDriverBase::CCallServerRPCMemberFuncable::Requires(InDriverType * Driver)
```

Реализация для этой записи пока не установлена.

<a id="sym-699493"></a>

## FNetworkPredictionDriverBase::CallServerRPCMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 435 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallServerRPCMemberFunc(DriverType * Driver)
```

AST · строки 435–439

```
437 Вызывает npCheckSlow(Driver)
438 Вызывает Driver->CallServerRPC()
```

<a id="sym-699494"></a>

## FNetworkPredictionDriverBase::CallServerRPCMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 442 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallServerRPCMemberFunc(DriverType * Driver)
```

AST · строки 442–445

```
444 Вызывает npCheckf(false, TEXT("No CallServerRPC implementation found. Implement DriverType::CallServerRPC or ModelDef::CallServerRPC"))
```

<a id="sym-699495"></a>

## FNetworkPredictionDriverBase::DispatchCues

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 454 · function

```
void FNetworkPredictionDriverBase::DispatchCues(TNetSimCueDispatcher<ModelDef> * CueDispatcher,InDriverType * Driver,int32 SimFrame,int32 SimTimeMS,const int32 FixedStepMS)
```

AST · строки 454–458

```
456 Вызывает npCheckSlow(Driver)
457 Вызывает CueDispatcher-> template DispatchCueRecord<InDriverType>(*Driver, SimFrame, SimTimeMS, FixedStepMS)
```

<a id="sym-699496"></a>

## FNetworkPredictionDriverBase::DispatchCues

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 460 · function

```
void FNetworkPredictionDriverBase::DispatchCues(TNetSimCueDispatcher<ModelDef> * CueDispatcher,void * Driver,int32 SimFrame,int32 SimTimeMS,const int32 FixedStepMS)
```

AST · строки 460–462

```
461 Пустое тело функции.
```

<a id="sym-699497"></a>

## FNetworkPredictionDriverBase::ShouldReconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 471 · function

```
bool FNetworkPredictionDriverBase::ShouldReconcile(DriverType * Driver,const TSyncAuxPair<StateTypes> & Predicted,const TSyncAuxPair<StateTypes> & Authority)
```

AST · строки 471–475

```
473 Возвращает CallShouldReconcileSyncStateMemberFunc(Driver, Predicted.Sync, Authority.Sync) || CallShouldReconcileAuxStateMemberFunc(Driver, Predicted.Aux, Authority.Aux)
```

<a id="sym-699498"></a>

## FNetworkPredictionDriverBase::CShouldReconcileSyncStateMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 480 · prototype

```
decltype(Driver->ShouldReconcile (Predicted,Authority)) FNetworkPredictionDriverBase::CShouldReconcileSyncStateMemberFuncable::Requires(InDriverType * Driver,const SyncType * Predicted,const SyncType * Authority)
```

Реализация для этой записи пока не установлена.

<a id="sym-699499"></a>

## FNetworkPredictionDriverBase::CShouldReconcileAuxStateMemberFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 488 · prototype

```
decltype(Driver->ShouldReconcile (Predicted,Authority)) FNetworkPredictionDriverBase::CShouldReconcileAuxStateMemberFuncable::Requires(InDriverType * Driver,const AuxType * Predicted,const AuxType * Authority)
```

Реализация для этой записи пока не установлена.

<a id="sym-699500"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 499 · function

```
TEnableIf<HasFunc,bool>::Type FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc(DriverType * Driver,const SyncType * Predicted,const SyncType * Authority)
```

AST · строки 499–503

```
501 Вызывает npCheckSlow(Driver)
502 Возвращает Driver->ShouldReconcile(Predicted, Authority)
```

<a id="sym-699501"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 506 · function

```
TEnableIf<!HasFunc,bool>::Type FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc(DriverType * Driver,const SyncType * Predicted,const SyncType * Authority)
```

Возвращает результат Predicted->ShouldReconcile с аргументами *Authority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–510

```
509 Возвращает Predicted->ShouldReconcile(*Authority)
```

<a id="sym-699502"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 512 · function

```
bool FNetworkPredictionDriverBase::CallShouldReconcileSyncStateMemberFunc(DriverType * Driver,const void * Predicted,const void * Authority)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 512–515

```
514 Возвращает false
```

<a id="sym-699503"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 519 · function

```
TEnableIf<HasFunc,bool>::Type FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc(DriverType * Driver,const AuxType * Predicted,const AuxType * Authority)
```

AST · строки 519–523

```
521 Вызывает npCheckSlow(Driver)
522 Возвращает Driver->ShouldReconcile(Predicted, Authority)
```

<a id="sym-699504"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 526 · function

```
TEnableIf<!HasFunc,bool>::Type FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc(DriverType * Driver,const AuxType * Predicted,const AuxType * Authority)
```

Возвращает результат Predicted->ShouldReconcile с аргументами *Authority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–530

```
529 Возвращает Predicted->ShouldReconcile(*Authority)
```

<a id="sym-699505"></a>

## FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 532 · function

```
bool FNetworkPredictionDriverBase::CallShouldReconcileAuxStateMemberFunc(DriverType * Driver,const void * Predicted,const void * Authority)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 532–535

```
534 Возвращает false
```

<a id="sym-699506"></a>

## FNetworkPredictionDriverBase::Interpolate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 542 · function

```
void FNetworkPredictionDriverBase::Interpolate(const TSyncAuxPair<StateTypes> & From,const TSyncAuxPair<StateTypes> & To,const float PCT,SyncType * SyncOut,AuxType * AuxOut)
```

AST · строки 542–546

```
544 Вызывает InterpolateState(From.Sync, To.Sync, PCT, SyncOut)
545 Вызывает InterpolateState(From.Aux, To.Aux, PCT, AuxOut)
```

<a id="sym-699507"></a>

## FNetworkPredictionDriverBase::InterpolateState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 549 · function

```
void FNetworkPredictionDriverBase::InterpolateState(const StateType * From,const StateType * To,const float PCT,StateType * Out)
```

Передаёт управление Out->Interpolate с аргументами From, To, PCT. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает Out->Interpolate(From, To, PCT)
```

<a id="sym-699508"></a>

## FNetworkPredictionDriverBase::InterpolateState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 554 · function

```
void FNetworkPredictionDriverBase::InterpolateState(const void * From,const void * To,const float PCT,void * Out)
```

AST · строки 554–556

```
555 Пустое тело функции.
```

<a id="sym-699509"></a>

## FNetworkPredictionDriverBase::SetHiddenForInterpolation

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 564 · function

```
void FNetworkPredictionDriverBase::SetHiddenForInterpolation(DriverType * Driver,bool bHide)
```

Передаёт управление CallSetHiddenForInterpolation с аргументами Driver, bHide. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает CallSetHiddenForInterpolation(Driver, bHide)
```

<a id="sym-699510"></a>

## FNetworkPredictionDriverBase::CSetHiddenForInterpolationFuncable::Requires

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 572 · prototype

```
decltype(Driver->SetHiddenForInterpolation (bHidden)) FNetworkPredictionDriverBase::CSetHiddenForInterpolationFuncable::Requires(InDriverType * Driver,bool bHidden)
```

Реализация для этой записи пока не установлена.

<a id="sym-699511"></a>

## FNetworkPredictionDriverBase::CallSetHiddenForInterpolation

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 578 · function

```
TEnableIf<HasFunc>::Type FNetworkPredictionDriverBase::CallSetHiddenForInterpolation(DriverType * Driver,bool bHide)
```

AST · строки 578–582

```
580 Вызывает npCheckSlow(Driver)
581 Вызывает Driver->SetHiddenForInterpolation(bHide)
```

<a id="sym-699512"></a>

## FNetworkPredictionDriverBase::CallSetHiddenForInterpolation

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 585 · function

```
TEnableIf<!HasFunc>::Type FNetworkPredictionDriverBase::CallSetHiddenForInterpolation(DriverType * Driver,bool bHide)
```

Передаёт управление CallSetHiddenForInterpolationFallback с аргументами Driver, bHide. Сам вызов записан как отдельная инструкция.

AST · строки 585–588

```
587 Вызывает CallSetHiddenForInterpolationFallback(Driver, bHide)
```

<a id="sym-699513"></a>

## FNetworkPredictionDriverBase::CallSetHiddenForInterpolationFallback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 590 · function

```
void FNetworkPredictionDriverBase::CallSetHiddenForInterpolationFallback(AActor * Driver,bool bHide)
```

Передаёт управление Driver->SetActorHiddenInGame с аргументами bHide. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает Driver->SetActorHiddenInGame(bHide)
```

<a id="sym-699514"></a>

## FNetworkPredictionDriverBase::CallSetHiddenForInterpolationFallback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 595 · function

```
void FNetworkPredictionDriverBase::CallSetHiddenForInterpolationFallback(UActorComponent * Driver,bool bHide)
```

AST · строки 595–598

```
597 Вызывает Driver->GetOwner()->SetActorHiddenInGame(bHide)
```

<a id="sym-699515"></a>

## FNetworkPredictionDriverBase::LogUserStates

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 615 · function

```
void FNetworkPredictionDriverBase::LogUserStates(const TNetworkPredictionState<StateTypes> & UserStates,FOutputDevice & Ar=* GLog)
```

AST · строки 615–627

```
617 Объявляет — TAnsiStringBuilder<512> Builder;
619 Операция — Builder << '\n'
620 Вызывает ToString((InputType*)UserStates.Cmd, Builder)
621 Операция — Builder << '\n'
622 Вызывает ToString((SyncType*)UserStates.Sync, Builder)
623 Операция — Builder << '\n'
624 Вызывает ToString((AuxType*)UserStates.Aux, Builder)
626 Вызывает Ar.Log(StringCast<TCHAR>(Builder.ToString()).Get())
```

<a id="sym-699516"></a>

## FNetworkPredictionDriverBase::LogUserState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 630 · function

```
void FNetworkPredictionDriverBase::LogUserState(const StateType * State,FOutputDevice & Ar=* GLog)
```

AST · строки 630–638

```
632 Объявляет — TAnsiStringBuilder<256> Builder;
634 Операция — Builder << '\n'
635 Вызывает ToString(State, Builder)
637 Вызывает Ar.Log(StringCast<TCHAR>(Builder.ToString()).Get())
```

<a id="sym-699517"></a>

## FNetworkPredictionDriverBase::TraceUserStateString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 641 · function

```
void FNetworkPredictionDriverBase::TraceUserStateString(const StateType * State,FAnsiStringBuilderBase & Builder)
```

Передаёт управление ToString с аргументами State, Builder. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает ToString(State, Builder)
```

<a id="sym-699518"></a>

## FNetworkPredictionDriverBase::ToString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 649 · function

```
void FNetworkPredictionDriverBase::ToString(const StateType * State,FAnsiStringBuilderBase & Builder)
```

Передаёт управление State->ToString с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает State->ToString(Builder)
```

<a id="sym-699519"></a>

## FNetworkPredictionDriverBase::ToString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 654 · function

```
void FNetworkPredictionDriverBase::ToString(const void * State,FAnsiStringBuilderBase & Builder)
```

AST · строки 654–654

```
654 Пустое тело функции.
```

<a id="sym-699520"></a>

## FNetworkPredictionDriverBase::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 662 · function

```
void FNetworkPredictionDriverBase::NetSerialize(TConditionalState<StateType> & State,const FNetSerializeParams & P)
```

Передаёт управление State->NetSerialize с аргументами P. Сам вызов записан как отдельная инструкция.

AST · строки 662–665

```
664 Вызывает State->NetSerialize(P)
```

<a id="sym-699521"></a>

## FNetworkPredictionDriverBase::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionDriver.h, строка 667 · function

```
void FNetworkPredictionDriverBase::NetSerialize(TConditionalState<void> & State,const FNetSerializeParams & P)
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-699522"></a>

## FGenericKinematicActorDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionGenericKinematicActor.h, строка 17 · prototype

```
FGenericKinematicActorDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-699523"></a>

## FGenericKinematicActorDef::GetName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionGenericKinematicActor.h, строка 21 · function

```
const TCHAR * FGenericKinematicActorDef::GetName()
```

Возвращает результат TEXT с аргументами "Generic Kinematic Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("Generic Kinematic Actor")
```

<a id="sym-699524"></a>

## FGenericKinematicActorDef::GetSortPriority

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionGenericKinematicActor.h, строка 22 · function

```
int32 FGenericKinematicActorDef::GetSortPriority()
```

AST · строки 22–22

```
22 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers
```

<a id="sym-699525"></a>

## FNetworkPredictionDriver::InitializeSimulationState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionGenericKinematicActor.h, строка 28 · function

```
void FNetworkPredictionDriver::InitializeSimulationState(AActor * ActorDriver,FGenericKinematicActorSyncState * Sync,void * Aux)
```

AST · строки 28–33

```
30 Объявляет — const FTransform& Transform = ActorDriver->GetActorTransform();
31 Записывает в Sync->Location значение Transform.GetLocation()
32 Записывает в Sync->Rotation значение Transform.GetRotation()
```

<a id="sym-699526"></a>

## FNetworkPredictionID::FNetworkPredictionID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 10 · prototype

```
FNetworkPredictionID::FNetworkPredictionID()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699527"></a>

## FNetworkPredictionID::FNetworkPredictionID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 11 · function

```
FNetworkPredictionID::FNetworkPredictionID(int32 InSpawnID)
```

AST · строки 11–15

```
11 Инициализирует — : SpawnID(InSpawnID)
13 Объявляет — static int32 TraceIDCount=1;
14 Записывает в TraceID значение ++TraceIDCount
```

<a id="sym-699528"></a>

## FNetworkPredictionID::FNetworkPredictionID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 17 · function

```
FNetworkPredictionID::FNetworkPredictionID(int32 InSpawnID,int32 InTraceID)
```

AST · строки 17–17

```
17 Инициализирует — : SpawnID(InSpawnID), TraceID(InTraceID)
17 Пустое тело функции.
```

<a id="sym-699529"></a>

## FNetworkPredictionID::GetTraceID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 19 · function

```
int32 FNetworkPredictionID::GetTraceID() const
```

AST · строки 19–19

```
19 Возвращает TraceID
```

<a id="sym-699530"></a>

## FNetworkPredictionID::IsValid

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 21 · function

```
bool FNetworkPredictionID::IsValid() const
```

Результат определяет оператор != для левого операнда SpawnID и правого операнда INDEX_NONE.

AST · строки 21–21

```
21 Возвращает SpawnID != INDEX_NONE
```

<a id="sym-699531"></a>

## FNetworkPredictionID::operator int32

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 23 · function

```
FNetworkPredictionID::operator int32() const
```

Границы Ctags · строки 23–23

```
23 Возвращает SpawnID
```

<a id="sym-699532"></a>

## FNetworkPredictionID::operator <

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 24 · function

```
bool FNetworkPredictionID::operator <(const FNetworkPredictionID & rhs) const
```

AST · строки 24–24

```
24 Возвращает (this->SpawnID < rhs.SpawnID)
```

<a id="sym-699533"></a>

## FNetworkPredictionID::operator <=

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 25 · function

```
bool FNetworkPredictionID::operator <=(const FNetworkPredictionID & rhs) const
```

AST · строки 25–25

```
25 Возвращает (this->SpawnID <= rhs.SpawnID)
```

<a id="sym-699534"></a>

## FNetworkPredictionID::operator >

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 26 · function

```
bool FNetworkPredictionID::operator >(const FNetworkPredictionID & rhs) const
```

AST · строки 26–26

```
26 Возвращает (this->SpawnID > rhs.SpawnID)
```

<a id="sym-699535"></a>

## FNetworkPredictionID::operator >=

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 27 · function

```
bool FNetworkPredictionID::operator >=(const FNetworkPredictionID & rhs) const
```

AST · строки 27–27

```
27 Возвращает (this->SpawnID >= rhs.SpawnID)
```

<a id="sym-699536"></a>

## FNetworkPredictionID::operator ==

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 28 · function

```
bool FNetworkPredictionID::operator ==(const FNetworkPredictionID & rhs) const
```

AST · строки 28–28

```
28 Возвращает (this->SpawnID == rhs.SpawnID)
```

<a id="sym-699537"></a>

## FNetworkPredictionID::operator !=

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionID.h, строка 29 · function

```
bool FNetworkPredictionID::operator !=(const FNetworkPredictionID & rhs) const
```

AST · строки 29–29

```
29 Возвращает (this->SpawnID != rhs.SpawnID)
```

<a id="sym-699538"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetworkPrediction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-699539"></a>

## FNetworkPredictionModelDef::GetName

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 42 · function

```
const TCHAR * FNetworkPredictionModelDef::GetName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-699540"></a>

## FNetworkPredictionModelDef::GetSortPriority

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 44 · function

```
int32 FNetworkPredictionModelDef::GetSortPriority()
```

AST · строки 44–44

```
44 Возвращает (int32)ENetworkPredictionSortPriority::Last
```

<a id="sym-699541"></a>

## FConditionalSimulationPtr::FConditionalSimulationPtr

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 52 · function

```
FConditionalSimulationPtr::FConditionalSimulationPtr(SimulationType * Sim=nullptr)
```

AST · строки 52–52

```
52 Инициализирует — : Simulation(Sim)
52 Пустое тело функции.
```

<a id="sym-699542"></a>

## FConditionalSimulationPtr::operator ->

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 53 · function

```
SimulationType * FConditionalSimulationPtr::operator ->() const
```

AST · строки 53–53

```
53 Возвращает Simulation
```

<a id="sym-699543"></a>

## FConditionalSimulationPtr::FConditionalSimulationPtr

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 62 · function

```
FConditionalSimulationPtr::FConditionalSimulationPtr(void * v=nullptr)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-699544"></a>

## TNetworkPredictionModelInfo::TNetworkPredictionModelInfo

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDef.h, строка 77 · function

```
TNetworkPredictionModelInfo::TNetworkPredictionModelInfo(SimulationType * InSimulation=nullptr,DriverType * InDriver=nullptr,FNetworkPredictionStateView * InView=nullptr)
```

AST · строки 77–78

```
78 Инициализирует — : Simulation(InSimulation), Driver(InDriver), View(InView)
78 Пустое тело функции.
```

<a id="sym-699545"></a>

## FNetworkPredictionModelDefRegistry::FNetworkPredictionModelDefRegistry

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 15 · prototype

```
FNetworkPredictionModelDefRegistry::FNetworkPredictionModelDefRegistry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699546"></a>

## FNetworkPredictionModelDefRegistry::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 19 · prototype

```
FNetworkPredictionModelDefRegistry & FNetworkPredictionModelDefRegistry::Get()
```

[Разбор связанной реализации](symbols-0700.md#sym-699162)

<a id="sym-699547"></a>

## FNetworkPredictionModelDefRegistry::RegisterType

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 22 · function

```
void FNetworkPredictionModelDefRegistry::RegisterType()
```

AST · строки 22–39

```
24 Записывает в bFinalized значение false
26 Если (!npEnsure(ModelDefList.Contains(&ModelDef::ID) == false))
28   Завершает вызов без значения
31 Объявляет — FTypeInfo TypeInfo = { &ModelDef::ID, // Must include NP_MODEL_BODY() ModelDef::GetSortPriority(), // Must implement ::GetSortPriorty() ModelDef::GetName() // Must implement ::GetName() };
38 Вызывает ModelDefList.Emplace(TypeInfo)
```

<a id="sym-699548"></a>

## FNetworkPredictionModelDefRegistry::FinalizeTypes

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 41 · prototype

```
void FNetworkPredictionModelDefRegistry::FinalizeTypes()
```

[Разбор связанной реализации](symbols-0700.md#sym-699163)

<a id="sym-699549"></a>

## FNetworkPredictionModelDefRegistry::FTypeInfo::operator ==

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 46 · function

```
bool FNetworkPredictionModelDefRegistry::FTypeInfo::operator ==(const FModelDefId * OtherIDPtr) const
```

Результат определяет оператор == для левого операнда IDPtr и правого операнда OtherIDPtr.

AST · строки 46–49

```
48 Возвращает IDPtr == OtherIDPtr
```

<a id="sym-699550"></a>

## TNetworkPredictionModelDefRegisterHelper::TNetworkPredictionModelDefRegisterHelper

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModelDefRegistry.h, строка 64 · function

```
TNetworkPredictionModelDefRegisterHelper::TNetworkPredictionModelDefRegisterHelper()
```

AST · строки 64–67

```
66 Вызывает FNetworkPredictionModelDefRegistry::Get().RegisterType<ModelDef>()
```

<a id="sym-699551"></a>

## INetworkPredictionModule::Get

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModule.h, строка 18 · function

```
INetworkPredictionModule & INetworkPredictionModule::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::LoadModuleChecked< INetworkPredictionModule >( "NetworkPrediction" )
```

<a id="sym-699552"></a>

## INetworkPredictionModule::IsAvailable

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionModule.h, строка 28 · function

```
bool INetworkPredictionModule::IsAvailable()
```

AST · строки 28–31

```
30 Возвращает FModuleManager::Get().IsModuleLoaded( "NetworkPrediction" )
```

<a id="sym-699553"></a>

## FNetworkPredictionProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 54 · prototype

```
void FNetworkPredictionProxy::Init(UWorld * World,const FReplicationProxySet & RepProxies,typename ModelDef::Simulation * Simulation=nullptr,typename ModelDef::Driver * Driver=nullptr)
```

[Разбор связанной реализации](symbols-0700.md#sym-699584)

Комментарий исходника

```
The init function that you need to call. This is defined in NetworkPredictionProxyInit.h (which should only be included by your .cpp file)
```

<a id="sym-699554"></a>

## FNetworkPredictionProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 57 · prototype

```
void FNetworkPredictionProxy::Init(const FInitParams<ModelDef> & Params)
```

[Разбор связанной реализации](symbols-0700.md#sym-699582)

<a id="sym-699555"></a>

## FNetworkPredictionProxy::InitForNetworkRole

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 60 · function

```
void FNetworkPredictionProxy::InitForNetworkRole(ENetRole Role,bool bHasNetConnection)
```

AST · строки 60–68

```
62 Записывает в CachedNetRole значение Role
63 Записывает в bCachedHasNetConnection значение bHasNetConnection
64 Если (ConfigFunc)
66   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::UpdateConfigWithDefault)
```

<a id="sym-699556"></a>

## FNetworkPredictionProxy::SetArchetype

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 71 · function

```
void FNetworkPredictionProxy::SetArchetype(const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionInstanceConfig & Config)
```

AST · строки 71–75

```
73 Операция — ArchetypeDirtyCount++
74 Вызывает Configure(Config)
```

<a id="sym-699557"></a>

## FNetworkPredictionProxy::Configure

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 78 · function

```
void FNetworkPredictionProxy::Configure(const FNetworkPredictionInstanceConfig & Config)
```

AST · строки 78–85

```
80 Записывает в CachedConfig значение Config
81 Если (ConfigFunc)
83   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::None)
```

<a id="sym-699558"></a>

## FNetworkPredictionProxy::EndPlay

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 88 · function

```
void FNetworkPredictionProxy::EndPlay()
```

AST · строки 88–94

```
90 Если (ConfigFunc)
92   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::EndPlay)
```

<a id="sym-699559"></a>

## FNetworkPredictionProxy::ReadInputCmd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 102 · function

```
const TInputCmd * FNetworkPredictionProxy::ReadInputCmd() const
```

AST · строки 102–105

```
104 Возвращает static_cast<TInputCmd*>(View.PendingInputCmd)
```

<a id="sym-699560"></a>

## FNetworkPredictionProxy::ReadSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 109 · function

```
const TSyncState * FNetworkPredictionProxy::ReadSyncState(ENetworkPredictionStateRead ReadType=ENetworkPredictionStateRead::Presentation) const
```

AST · строки 109–117

```
111 Если (ReadType == ENetworkPredictionStateRead::Presentation && View.PresentationSyncState)
113   Возвращает static_cast<TSyncState*>(View.PresentationSyncState)
116 Возвращает static_cast<TSyncState*>(View.PendingSyncState)
```

<a id="sym-699561"></a>

## FNetworkPredictionProxy::ReadPrevPresentationSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 121 · function

```
const TSyncState * FNetworkPredictionProxy::ReadPrevPresentationSyncState() const
```

AST · строки 121–130

```
124 Если (View.PrevPresentationSyncState)
126   Возвращает static_cast<TSyncState*>(View.PrevPresentationSyncState)
129 Возвращает static_cast<TSyncState*>(View.PendingSyncState)
```

<a id="sym-699562"></a>

## FNetworkPredictionProxy::ReadAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 134 · function

```
const TAuxState * FNetworkPredictionProxy::ReadAuxState(ENetworkPredictionStateRead ReadType=ENetworkPredictionStateRead::Presentation) const
```

AST · строки 134–142

```
136 Если (ReadType == ENetworkPredictionStateRead::Presentation && View.PresentationAuxState)
138   Возвращает static_cast<TAuxState*>(View.PresentationAuxState)
141 Возвращает static_cast<TAuxState*>(View.PendingAuxState)
```

<a id="sym-699563"></a>

## FNetworkPredictionProxy::ReadPrevPresentationAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 146 · function

```
const TAuxState * FNetworkPredictionProxy::ReadPrevPresentationAuxState() const
```

AST · строки 146–154

```
148 Если (View.PrevPresentationAuxState)
150   Возвращает static_cast<TAuxState*>(View.PrevPresentationAuxState)
153 Возвращает static_cast<TAuxState*>(View.PendingAuxState)
```

<a id="sym-699564"></a>

## FNetworkPredictionProxy::WriteInputCmd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 159 · prototype

```
const TInputCmd * FNetworkPredictionProxy::WriteInputCmd(TFunctionRef<void (TInputCmd &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699586)

Комментарий исходника

```
Writes - must include NetworkPredictionProxyWrite.h in places that call this
Note that writes are implicitly done on the simulation state. It is not valid to modify the presentation value out of band.
```

<a id="sym-699565"></a>

## FNetworkPredictionProxy::WriteSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 162 · prototype

```
const TSyncState * FNetworkPredictionProxy::WriteSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699587)

<a id="sym-699566"></a>

## FNetworkPredictionProxy::WritePresentationSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 165 · prototype

```
const TSyncState * FNetworkPredictionProxy::WritePresentationSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699588)

<a id="sym-699567"></a>

## FNetworkPredictionProxy::WritePrevPresentationSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 168 · prototype

```
const TSyncState * FNetworkPredictionProxy::WritePrevPresentationSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699589)

<a id="sym-699568"></a>

## FNetworkPredictionProxy::WriteAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 171 · prototype

```
const TAuxState * FNetworkPredictionProxy::WriteAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699590)

<a id="sym-699569"></a>

## FNetworkPredictionProxy::WritePresentationAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 174 · prototype

```
const TAuxState * FNetworkPredictionProxy::WritePresentationAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699591)

<a id="sym-699570"></a>

## FNetworkPredictionProxy::WritePrevPresentationAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 177 · prototype

```
const TAuxState * FNetworkPredictionProxy::WritePrevPresentationAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0700.md#sym-699592)

<a id="sym-699571"></a>

## FNetworkPredictionProxy::GetCueDispatcher

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 182 · function

```
FNetSimCueDispatcher * FNetworkPredictionProxy::GetCueDispatcher() const
```

AST · строки 182–185

```
184 Возвращает View.CueDispatcher
```

<a id="sym-699572"></a>

## FNetworkPredictionProxy::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 187 · function

```
bool FNetworkPredictionProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 187–200

```
189 Объявляет — uint32 RawID=(uint32)ID;
190 Вызывает Ar.SerializeIntPacked(RawID)
191 Вызывает CachedArchetype.NetSerialize(Ar)
193 Если (Ar.IsLoading())
195   Вызывает ConfigureAfterLoading(RawID)
198 Записывает в bOutSuccess значение !Ar.IsError()
199 Возвращает true
```

<a id="sym-699573"></a>

## FNetworkPredictionProxy::ConfigureAfterLoading

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 202 · function

```
void FNetworkPredictionProxy::ConfigureAfterLoading(uint32 LoadedID)
```

AST · строки 202–226

```
204 Если ((int32)ID != LoadedID)
206   Если (ConfigFunc)
209     Объявляет — FNetworkPredictionID NewID(LoadedID, ID.GetTraceID());
210     Вызывает ConfigFunc(this, NewID, EConfigAction::UpdateConfigWithDefault)
212   Иначе
215     Записывает в ID значение FNetworkPredictionID(LoadedID)
218 Иначе
220   Если (npEnsureMsgf((ConfigFunc != nullptr), TEXT("Attempting to configure with a changed archetype but no ConfigFunc has been set yet!")))
223     Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::UpdateConfigWithDefault)
```

<a id="sym-699574"></a>

## FNetworkPredictionProxy::Identical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 228 · function

```
bool FNetworkPredictionProxy::Identical(const FNetworkPredictionProxy * Other,uint32 PortFlags) const
```

AST · строки 228–231

```
230 Возвращает ID == Other->ID && ArchetypeDirtyCount == Other->ArchetypeDirtyCount
```

<a id="sym-699575"></a>

## FNetworkPredictionProxy::GetPendingFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 235 · function

```
int32 FNetworkPredictionProxy::GetPendingFrame() const
```

AST · строки 235–235

```
235 Возвращает View.PendingFrame
```

<a id="sym-699576"></a>

## FNetworkPredictionProxy::GetTotalSimTimeMS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 236 · function

```
int32 FNetworkPredictionProxy::GetTotalSimTimeMS() const
```

AST · строки 236–236

```
236 Возвращает View.SimTimeMS
```

<a id="sym-699577"></a>

## FNetworkPredictionProxy::GetCachedNetRole

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 237 · function

```
ENetRole FNetworkPredictionProxy::GetCachedNetRole() const
```

AST · строки 237–237

```
237 Возвращает CachedNetRole
```

<a id="sym-699578"></a>

## FNetworkPredictionProxy::GetCachedHasNetConnection

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 238 · function

```
bool FNetworkPredictionProxy::GetCachedHasNetConnection() const
```

AST · строки 238–238

```
238 Возвращает bCachedHasNetConnection
```

<a id="sym-699579"></a>

## FNetworkPredictionProxy::GetID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 241 · function

```
FNetworkPredictionID & FNetworkPredictionProxy::GetID()
```

Границы Ctags · строки 241–241

```
241 Возвращает ID
```

<a id="sym-699580"></a>

## FNetworkPredictionProxy::GetCachedArchetype

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 242 · function

```
FNetworkPredictionInstanceArchetype & FNetworkPredictionProxy::GetCachedArchetype()
```

Границы Ctags · строки 242–242

```
242 Возвращает CachedArchetype
```

<a id="sym-699581"></a>

## FNetworkPredictionProxy::TraceViaConfigFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxy.h, строка 258 · prototype

```
void FNetworkPredictionProxy::TraceViaConfigFunc(EConfigAction Action)
```

[Разбор связанной реализации](symbols-0700.md#sym-699585)

<a id="sym-699582"></a>

## FNetworkPredictionProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyInit.h, строка 14 · function

```
void FNetworkPredictionProxy::Init(const FInitParams<ModelDef> & Params)
```

AST · строки 14–83

```
16 Операция — using StateTypes = typename ModelDef::StateTypes;
17 Операция — using InputType = typename StateTypes::InputType;
18 Операция — using SyncType = typename StateTypes::SyncType;
19 Операция — using AuxType = typename StateTypes::AuxType;
22 Записывает в WorldManager значение Params.WorldManager
23 Вызывает npCheckSlow(WorldManager)
25 Если (ID.IsValid() == false)
28   Если (!FNetworkPredictionDriver<ModelDef>::GetDefaultArchetype(CachedArchetype, WorldManager->PreferredDefaultTickingPolicy()))
30     Вызывает UE_LOGF(LogNetworkPrediction, Error, "Unable to initialize DefaultArchetype. Skipping registration with NetworkPrediction")
31     Завершает вызов без значения
35   Записывает в ID значение WorldManager->CreateSimulationID(Params.Mode == NM_Client)
38 Вызывает WorldManager->RegisterInstance<ModelDef>(ID, TNetworkPredictionModelInfo<ModelDef>(Params.Simulation, Params.Driver, &View))
40 Объявляет — const FReplicationProxySet& RepProxies = Params.RepProxies;
41 Записывает в ConfigFunc значение [RepProxies](FNetworkPredictionProxy* const This, FNetworkPredictionID NewID, EConfigAction Action) { if (This->WorldManager == nullptr) { return; } switch (Action) { case EConfigAction::EndPlay: This->WorldManager->UnregisterInstance<ModelDef>(This->ID); return; case EConfigAction::UpdateConfigWithDefault: npEnsureSlow(This->CachedNetRole != ROLE_None); // role must have already been set This->CachedConfig = FNetworkPredictionDriver<ModelDef>::GetConfig(This->CachedArchetype, This->WorldManager->GetSettings(), This->CachedNetRole, This->bCachedHasNetConnection); break; // purposefully breaking, not returning, so that we do call ConfigureInstance case EConfigAction::TraceInput: UE_NP_TRACE_USER_STATE_INPUT(ModelDef, (InputType*)This->View.PendingInputCmd); return; case EConfigAction::TraceSync: UE_NP_TRACE_USER_STATE_SYNC(ModelDef, (SyncType*)This->View.PendingSyncState); return; case EConfigAction::TraceAux: UE_NP_TRACE_USER_STATE_AUX(ModelDef, (AuxType*)This->View.PendingAuxState); return; }; if (NewID.IsValid()) { This->WorldManager->RemapClientSimulationID<ModelDef>(This->ID, NewID); This->ID = NewID; } if (This->CachedNetRole != ROLE_None && (int32)This->ID > 0) // Don't configure until NetRole and server-assigned ID are present { This->WorldManager->ConfigureInstance<ModelDef>(This->ID, This->CachedArchetype, This->CachedConfig, RepProxies, This->CachedNetRole, This->bCachedHasNetConnection); } }
```

<a id="sym-699583"></a>

## FNetworkPredictionProxy::Init::__anonaf9c86920102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyInit.h, строка 42 · function

```
FNetworkPredictionProxy::Init::__anonaf9c86920102(FNetworkPredictionProxy* const This, FNetworkPredictionID NewID, EConfigAction Action)
```

Лямбда AST · строки 42–82

```
41 Захват лямбды — [RepProxies]
43 Если (This->WorldManager == nullptr)
45   Завершает вызов без значения
48 Выбор ветви — switch (Action)
50   Ветка EConfigAction::EndPlay
51     Вызывает This->WorldManager->UnregisterInstance<ModelDef>(This->ID)
52     Завершает вызов без значения
54   Ветка EConfigAction::UpdateConfigWithDefault
55     Вызывает npEnsureSlow(This->CachedNetRole != ROLE_None)
56     Записывает в This->CachedConfig значение FNetworkPredictionDriver<ModelDef>::GetConfig(This->CachedArchetype, This->WorldManager->GetSettings(), This->CachedNetRole, This->bCachedHasNetConnection)
57     Выходит из ближайшего цикла или switch — break;
59   Ветка EConfigAction::TraceInput
60     Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, (InputType*)This->View.PendingInputCmd)
61     Завершает вызов без значения
63   Ветка EConfigAction::TraceSync
64     Вызывает UE_NP_TRACE_USER_STATE_SYNC(ModelDef, (SyncType*)This->View.PendingSyncState)
65     Завершает вызов без значения
67   Ветка EConfigAction::TraceAux
68     Вызывает UE_NP_TRACE_USER_STATE_AUX(ModelDef, (AuxType*)This->View.PendingAuxState)
69     Завершает вызов без значения
70 Операция — ;
72 Если (NewID.IsValid())
74   Вызывает This->WorldManager->RemapClientSimulationID<ModelDef>(This->ID, NewID)
75   Записывает в This->ID значение NewID
78 Если (This->CachedNetRole != ROLE_None && (int32)This->ID > 0)
80   Вызывает This->WorldManager->ConfigureInstance<ModelDef>(This->ID, This->CachedArchetype, This->CachedConfig, RepProxies, This->CachedNetRole, This->bCachedHasNetConnection)
```

<a id="sym-699584"></a>

## FNetworkPredictionProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyInit.h, строка 86 · function

```
void FNetworkPredictionProxy::Init(UWorld * World,const FReplicationProxySet & RepProxies,typename ModelDef::Simulation * Simulation,typename ModelDef::Driver * Driver)
```

AST · строки 86–90

```
88 Объявляет — FNetworkPredictionProxy::FInitParams<ModelDef> Params = {World->GetSubsystem<UNetworkPredictionWorldManager>(), World->GetNetMode(), RepProxies, Simulation, Driver};
89 Вызывает Init<ModelDef>(Params)
```

<a id="sym-699585"></a>

## FNetworkPredictionProxy::TraceViaConfigFunc

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 8 · function

```
void FNetworkPredictionProxy::TraceViaConfigFunc(EConfigAction Action)
```

AST · строки 8–19

```
13 Ветка препроцессора — #if UE_NP_TRACE_USER_STATES_ENABLED
14   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(NetworkPredictionChannel))
16     Вызывает ConfigFunc(this, FNetworkPredictionID(), Action)
```

<a id="sym-699586"></a>

## FNetworkPredictionProxy::WriteInputCmd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 22 · function

```
const TInputCmd * FNetworkPredictionProxy::WriteInputCmd(TFunctionRef<void (TInputCmd &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 22–33

```
24 Если (TInputCmd* InputCmd = static_cast<TInputCmd*>(View.PendingInputCmd))
26   Вызывает WriteFunc(*InputCmd)
28   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
29   Вызывает TraceViaConfigFunc(EConfigAction::TraceInput)
30   Возвращает InputCmd
32 Возвращает nullptr
```

<a id="sym-699587"></a>

## FNetworkPredictionProxy::WriteSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 36 · function

```
const TSyncState * FNetworkPredictionProxy::WriteSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 36–46

```
38 Если (TSyncState* SyncState = static_cast<TSyncState*>(View.PendingSyncState))
40   Вызывает WriteFunc(*SyncState)
41   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
42   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceSync)
43   Возвращает SyncState
45 Возвращает nullptr
```

<a id="sym-699588"></a>

## FNetworkPredictionProxy::WritePresentationSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 49 · function

```
const TSyncState * FNetworkPredictionProxy::WritePresentationSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 49–59

```
51 Если (TSyncState* SyncState = static_cast<TSyncState*>(View.PresentationSyncState))
53   Вызывает WriteFunc(*SyncState)
54   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
55   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceSync)
56   Возвращает SyncState
58 Возвращает nullptr
```

<a id="sym-699589"></a>

## FNetworkPredictionProxy::WritePrevPresentationSyncState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 62 · function

```
const TSyncState * FNetworkPredictionProxy::WritePrevPresentationSyncState(TFunctionRef<void (TSyncState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 62–72

```
64 Если (TSyncState* SyncState = static_cast<TSyncState*>(View.PrevPresentationSyncState))
66   Вызывает WriteFunc(*SyncState)
67   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
68   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceSync)
69   Возвращает SyncState
71 Возвращает nullptr
```

<a id="sym-699590"></a>

## FNetworkPredictionProxy::WriteAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 75 · function

```
const TAuxState * FNetworkPredictionProxy::WriteAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 75–85

```
77 Если (TAuxState* AuxState = static_cast<TAuxState*>(View.PendingAuxState))
79   Вызывает WriteFunc(*AuxState)
80   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
81   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceAux)
82   Возвращает AuxState
84 Возвращает nullptr
```

<a id="sym-699591"></a>

## FNetworkPredictionProxy::WritePresentationAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 88 · function

```
const TAuxState * FNetworkPredictionProxy::WritePresentationAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 88–98

```
90 Если (TAuxState* AuxState = static_cast<TAuxState*>(View.PresentationAuxState))
92   Вызывает WriteFunc(*AuxState)
93   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
94   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceAux)
95   Возвращает AuxState
97 Возвращает nullptr
```

<a id="sym-699592"></a>

## FNetworkPredictionProxy::WritePrevPresentationAuxState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionProxyWrite.h, строка 101 · function

```
const TAuxState * FNetworkPredictionProxy::WritePrevPresentationAuxState(TFunctionRef<void (TAuxState &)> WriteFunc,const FAnsiStringView & TraceMsg)
```

AST · строки 101–111

```
103 Если (TAuxState* AuxState = static_cast<TAuxState*>(View.PrevPresentationAuxState))
105   Вызывает WriteFunc(*AuxState)
106   Вызывает UE_NP_TRACE_OOB_STATE_MOD(ID.GetTraceID(), View.PendingFrame, TraceMsg)
107   Вызывает ConfigFunc(this, FNetworkPredictionID(), EConfigAction::TraceAux)
108   Возвращает AuxState
110 Возвращает nullptr
```

<a id="sym-699593"></a>

## ANetworkPredictionReplicatedManager::ANetworkPredictionReplicatedManager

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 40 · prototype

```
UE_API ANetworkPredictionReplicatedManager::ANetworkPredictionReplicatedManager()
```

[Разбор связанной реализации](symbols-0700.md#sym-699255)

<a id="sym-699594"></a>

## ANetworkPredictionReplicatedManager::OnAuthoritySpawn

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 42 · prototype

```
UE_API FDelegateHandle ANetworkPredictionReplicatedManager::OnAuthoritySpawn(const TFunction<void (ANetworkPredictionReplicatedManager *)> & Func)
```

[Разбор связанной реализации](symbols-0700.md#sym-699258)

<a id="sym-699595"></a>

## ANetworkPredictionReplicatedManager::UnregisterOnAuthoritySpawn

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 43 · function

```
void ANetworkPredictionReplicatedManager::UnregisterOnAuthoritySpawn(FDelegateHandle Handle)
```

Передаёт управление OnAuthoritySpawnDelegate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает OnAuthoritySpawnDelegate.Remove(Handle)
```

<a id="sym-699596"></a>

## ANetworkPredictionReplicatedManager::BeginPlay

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 45 · prototype

```
UE_API void ANetworkPredictionReplicatedManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0700.md#sym-699256)

<a id="sym-699597"></a>

## ANetworkPredictionReplicatedManager::AddObjectToSharedPackageMap

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 47 · prototype

```
UE_API uint8 ANetworkPredictionReplicatedManager::AddObjectToSharedPackageMap(TSoftObjectPtr<UObject> SoftPtr)
```

[Разбор связанной реализации](symbols-0700.md#sym-699261)

<a id="sym-699598"></a>

## ANetworkPredictionReplicatedManager::GetIDForObject

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 49 · prototype

```
UE_API uint8 ANetworkPredictionReplicatedManager::GetIDForObject(UObject * Obj) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699259)

<a id="sym-699599"></a>

## ANetworkPredictionReplicatedManager::GetObjectForID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 51 · prototype

```
UE_API TSoftObjectPtr<UObject> ANetworkPredictionReplicatedManager::GetObjectForID(uint8 ID) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699260)

<a id="sym-699600"></a>

## ANetworkPredictionReplicatedManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicatedManager.h, строка 58 · prototype

```
ANetworkPredictionReplicatedManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAuthoritySpawn,ANetworkPredictionReplicatedManager *)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAuthoritySpawn,ANetworkPredictionReplicatedManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-699601"></a>

## LexToString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 26 · function

```
FString LexToString(EReplicationProxyTarget A)
```

AST · строки 26–29

```
28 Возвращает *UEnum::GetValueAsString(TEXT("NetworkPrediction.EReplicationProxyTarget"), A)
```

<a id="sym-699602"></a>

## FNetSerializeParams::FNetSerializeParams

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 34 · function

```
FNetSerializeParams::FNetSerializeParams(FArchive & InAr,UPackageMap * InMap=nullptr)
```

AST · строки 34–34

```
34 Инициализирует — : Ar(InAr), Map(InMap)
34 Пустое тело функции.
```

<a id="sym-699603"></a>

## FReplicationProxy::Init

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 48 · prototype

```
UE_API void FReplicationProxy::Init(FNetworkPredictionProxy * InNetSimProxy,EReplicationProxyTarget InReplicationTarget)
```

[Разбор связанной реализации](symbols-0700.md#sym-699262)

<a id="sym-699604"></a>

## FReplicationProxy::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 49 · prototype

```
UE_API bool FReplicationProxy::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0700.md#sym-699263)

<a id="sym-699605"></a>

## FReplicationProxy::OnPreReplication

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 50 · prototype

```
UE_API void FReplicationProxy::OnPreReplication()
```

[Разбор связанной реализации](symbols-0700.md#sym-699264)

<a id="sym-699606"></a>

## FReplicationProxy::Identical

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 51 · prototype

```
UE_API bool FReplicationProxy::Identical(const FReplicationProxy * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699265)

<a id="sym-699607"></a>

## FReplicationProxy::GetCachedPendingFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 53 · function

```
int32 FReplicationProxy::GetCachedPendingFrame() const
```

AST · строки 53–56

```
55 Возвращает CachedPendingFrame
```

<a id="sym-699608"></a>

## FReplicationProxySet::UnbindAll

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 106 · function

```
void FReplicationProxySet::UnbindAll() const
```

AST · строки 106–113

```
108 Вызывает npCheckSlow(ServerRPC && AutonomousProxy && SimulatedProxy && Replay)
109 Записывает в ServerRPC->NetSerializeFunc значение nullptr
110 Записывает в AutonomousProxy->NetSerializeFunc значение nullptr
111 Записывает в SimulatedProxy->NetSerializeFunc значение nullptr
112 Записывает в Replay->NetSerializeFunc значение nullptr
```

<a id="sym-699609"></a>

## FServerReplicationRPCParameter::FServerReplicationRPCParameter

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 130 · function

```
FServerReplicationRPCParameter::FServerReplicationRPCParameter()
```

AST · строки 130–130

```
130 Инициализирует — : Proxy(nullptr)
130 Пустое тело функции.
```

<a id="sym-699610"></a>

## FServerReplicationRPCParameter::FServerReplicationRPCParameter

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 133 · function

```
FServerReplicationRPCParameter::FServerReplicationRPCParameter(FReplicationProxy & InProxy)
```

AST · строки 133–133

```
133 Инициализирует — : Proxy(&InProxy)
133 Пустое тело функции.
```

<a id="sym-699611"></a>

## FServerReplicationRPCParameter::SetReplicationProxy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 134 · function

```
void FServerReplicationRPCParameter::SetReplicationProxy(FReplicationProxy & InProxy)
```

AST · строки 134–134

```
134 Записывает в Proxy значение &InProxy
```

<a id="sym-699612"></a>

## FServerReplicationRPCParameter::SerializeToProxy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 135 · prototype

```
UE_API bool FServerReplicationRPCParameter::SerializeToProxy(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0700.md#sym-699267)

<a id="sym-699613"></a>

## FServerReplicationRPCParameter::NetSerialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 136 · prototype

```
UE_API bool FServerReplicationRPCParameter::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0700.md#sym-699266)

<a id="sym-699614"></a>

## FServerReplicationRPCParameter::GetPackageMap

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 138 · function

```
UPackageMap * FServerReplicationRPCParameter::GetPackageMap() const
```

AST · строки 138–141

```
140 Возвращает CachedPackageMap
```

<a id="sym-699615"></a>

## FServerReplicationRPCParameter::GetIrisPackageMapToCaptureReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 145 · prototype

```
UIrisObjectReferencePackageMap * FServerReplicationRPCParameter::GetIrisPackageMapToCaptureReferences(UNetConnection * NetConnection,UE::Net::FIrisPackageMapExports & PackageMapExports)
```

[Разбор связанной реализации](symbols-0700.md#sym-699268)

Комментарий исходника

```
Iris support
```

<a id="sym-699616"></a>

## FServerReplicationRPCParameter::GetIrisPackageMapToReadReferences

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 146 · prototype

```
UIrisObjectReferencePackageMap * FServerReplicationRPCParameter::GetIrisPackageMapToReadReferences(const UNetConnection * NetConnection,UE::Net::FIrisPackageMapExports & PackageMapExports)
```

[Разбор связанной реализации](symbols-0700.md#sym-699269)

<a id="sym-699617"></a>

## FScopedBandwidthLimitBypass::FScopedBandwidthLimitBypass

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 182 · prototype

```
UE_API FScopedBandwidthLimitBypass::FScopedBandwidthLimitBypass(AActor * OwnerActor)
```

[Разбор связанной реализации](symbols-0700.md#sym-699270)

<a id="sym-699618"></a>

## FScopedBandwidthLimitBypass::~FScopedBandwidthLimitBypass

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionReplicationProxy.h, строка 183 · prototype

```
UE_API FScopedBandwidthLimitBypass::~FScopedBandwidthLimitBypass()
```

[Разбор связанной реализации](symbols-0700.md#sym-699271)

<a id="sym-699619"></a>

## FNetworkPredictionSerialization::SerializeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 59 · function

```
int32 FNetworkPredictionSerialization::SerializeFrame(FArchive & Ar,int32 Frame,int32 RelativeFrame)
```

AST · строки 59–68

```
61 Если (Ar.IsSaving())
63   Вызывает ((FNetBitWriter&)Ar).WriteIntWrapped( Frame, MAX_FRAME_WRITE )
64   Возвращает Frame
67 Возвращает MakeRelative(((FNetBitReader&)Ar).ReadInt( MAX_FRAME_WRITE ), RelativeFrame, MAX_FRAME_WRITE )
```

<a id="sym-699620"></a>

## FNetworkPredictionSerialization::WriteCompressedFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 71 · function

```
void FNetworkPredictionSerialization::WriteCompressedFrame(FArchive & Ar,int32 Frame)
```

AST · строки 71–77

```
73 Операция — Ar << Frame
```

<a id="sym-699621"></a>

## FNetworkPredictionSerialization::ReadCompressedFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 80 · function

```
int32 FNetworkPredictionSerialization::ReadCompressedFrame(FArchive & Ar,int32 RelativeFrame)
```

AST · строки 80–88

```
82 Объявляет — int32 Frame = 0;
83 Операция — Ar << Frame
84 Возвращает Frame
```

<a id="sym-699622"></a>

## FNetworkPredictionSerialization::SerializeTimeMS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 91 · function

```
void FNetworkPredictionSerialization::SerializeTimeMS(FArchive & Ar,int32 & TimestampMS)
```

AST · строки 91–95

```
94 Операция — Ar << TimestampMS
```

<a id="sym-699623"></a>

## FNetworkPredictionSerialization::SerializeDeltaMS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 98 · function

```
void FNetworkPredictionSerialization::SerializeDeltaMS(FArchive & Ar,int32 & DeltaTimeMS)
```

AST · строки 98–101

```
100 Вызывает Ar.SerializeIntPacked((uint32&)DeltaTimeMS)
```

<a id="sym-699624"></a>

## TFixedTickReplicator_Server::SetNumInputsPerSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 121 · function

```
void TFixedTickReplicator_Server::SetNumInputsPerSend(int32 NumToSend)
```

Выполняет присваивание NumInputsPerSend из NumToSend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в NumInputsPerSend значение NumToSend
```

<a id="sym-699625"></a>

## TFixedTickReplicator_Server::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 129 · function

```
void TFixedTickReplicator_Server::NetRecv(const FNetSerializeParams & P,TServerRecvData_Fixed<ModelDef> & ServerRecvData,TModelDataStore<ModelDef> * DataStore,FFixedTickState * TickState)
```

AST · строки 129–185

```
131 Объявляет — FArchive& Ar = P.Ar;
132 Вызывает NETSIM_CHECKSUM(Ar)
134 Объявляет — const int32 EndFrame = FNetworkPredictionSerialization::ReadCompressedFrame(Ar, ServerRecvData.LastRecvFrame);
135 Объявляет — const int32 StartFrame = EndFrame - NumInputsPerSend;
136 Объявляет — const bool bIsStarvedForInput = ServerRecvData.LastRecvFrame <= ServerRecvData.LastConsumedFrame;
138 Цикл — for (int32 Frame=StartFrame; Frame < EndFrame; ++Frame)
140   Если (Frame <= ServerRecvData.LastRecvFrame || Frame <= ServerRecvData.LastConsumedFrame)
142     Вызывает EatCmd(P)
144   Иначе
146     Если (!bIsStarvedForInput)
148       Цикл — for (int32 DroppedFrame = ServerRecvData.LastRecvFrame+1; DroppedFrame < Frame; ++DroppedFrame)
150         Вызывает UE_NP_TRACE_SYSTEM_FAULT("Gap in input stream detected on server. Client frames involved: LastConsumedFrame: %d LastRecvFrame: %d. DroppedFrame: %d", ServerRecvData.LastConsumedFrame, ServerRecvData.LastRecvFrame, DroppedFrame)
151         Если (DroppedFrame > 0)
154           Записывает в ServerRecvData.InputBuffer[DroppedFrame] значение ServerRecvData.InputBuffer[DroppedFrame-1]
158     Иначе
161       Если (!NetworkPredictionCVars::EnableTimeDilation->GetBool())
163         Вызывает UE_NP_TRACE_SYSTEM_FAULT("Recovering from input stream starvation on server. Advancing over dropped client frames [%d-%d]", ServerRecvData.LastConsumedFrame + 1, StartFrame - 1)
164         Записывает в ServerRecvData.LastConsumedFrame значение StartFrame - 1
166       Иначе
168         Вызывает UE_NP_TRACE_SYSTEM_FAULT("Recovering from input stream starvation on server. Advancing over dropped client frame %d", ServerRecvData.LastConsumedFrame + 1)
172     Вызывает npEnsure(Frame >= 0)
174     Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ServerRecvData.InputBuffer[Frame], P)
176     Записывает в ServerRecvData.LastRecvFrame значение Frame
179     Объявляет — const int32 ExpectedFrameDelay = ServerRecvData.LastRecvFrame - ServerRecvData.LastConsumedFrame;
180     Объявляет — const int32 ExpectedConsumeFrame = TickState->PendingFrame + ExpectedFrameDelay - 1;
181     Вызывает UE_NP_TRACE_NET_RECV(ExpectedConsumeFrame, ExpectedConsumeFrame * TickState->FixedStepMS)
182     Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, ServerRecvData.InputBuffer[Frame].Get())
```

<a id="sym-699626"></a>

## TFixedTickReplicator_Server::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 190 · function

```
void TFixedTickReplicator_Server::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,FFixedTickState * TickState)
```

AST · строки 190–223

```
192 Объявляет — FArchive& Ar = P.Ar;
193 Вызывает NETSIM_CHECKSUM(Ar)
195 Объявляет — TInstanceFrameState<ModelDef>* Frames = DataStore->Frames.Find(ID);
196 Вызывает npCheckSlow(Frames)
198 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(Ar, TickState->PendingFrame)
200 Объявляет — const int32 EndFrame = TickState->PendingFrame;
201 Объявляет — const int32 StartFrame = EndFrame - NumInputsPerSend;
203 Цикл — for (int32 Frame = StartFrame; Frame < EndFrame; ++Frame)
205   Если (Frame < 0)
207     Вызывает EatCmd(P)
209   Иначе
211     Если (NetworkPredictionCVars::ForceSendDefaultInputCommands())
214       Объявляет — static TConditionalState<InputType> DefaultInputCmd;
215       Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(DefaultInputCmd, P)
217     Иначе
219       Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(Frames->Buffer[Frame].InputCmd, P)
```

<a id="sym-699627"></a>

## TFixedTickReplicator_Server::EatCmd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 225 · function

```
void TFixedTickReplicator_Server::EatCmd(const FNetSerializeParams & P)
```

AST · строки 225–229

```
227 Объявляет — TConditionalState<InputType> Empty;
228 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(Empty, P)
```

<a id="sym-699628"></a>

## TIndependentTickReplicator_Server::SetNumInputsPerSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 245 · function

```
void TIndependentTickReplicator_Server::SetNumInputsPerSend(int32 NumToSend)
```

Выполняет присваивание NumInputsPerSend из NumToSend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в NumInputsPerSend значение NumToSend
```

<a id="sym-699629"></a>

## TIndependentTickReplicator_Server::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 253 · function

```
void TIndependentTickReplicator_Server::NetRecv(const FNetSerializeParams & P,TServerRecvData_Independent<ModelDef> & ServerRecvData,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 253–310

```
255 Объявляет — FArchive& Ar = P.Ar;
256 Вызывает NETSIM_CHECKSUM(Ar)
258 Объявляет — const int32 EndFrame = FNetworkPredictionSerialization::ReadCompressedFrame(Ar, ServerRecvData.LastRecvFrame);
259 Объявляет — const int32 StartFrame = EndFrame - NumInputsPerSend;
263 Если (ServerRecvData.LastConsumedFrame+1 < StartFrame)
265   Записывает в ServerRecvData.LastConsumedFrame значение StartFrame-1
266   Записывает в ServerRecvData.LastRecvFrame значение StartFrame-1
269 Объявляет — int32 ExpectedTimeMS = ServerRecvData.TotalSimTimeMS;
270 Цикл — for (int32 Frame=ServerRecvData.LastConsumedFrame+1; Frame >= 0 && Frame <= ServerRecvData.LastRecvFrame; ++Frame)
272   Обновляет ExpectedTimeMS операцией += с ServerRecvData.InputBuffer[Frame].DeltaTimeMS
275 Цикл — for (int32 Frame=StartFrame; Frame < EndFrame; ++Frame)
277   Если (Frame <= ServerRecvData.LastRecvFrame)
279     Вызывает EatCmd(P)
281   Иначе
283     Вызывает npEnsure(Frame >= 0)
285     Цикл — for (int32 DroppedFrame = ServerRecvData.LastRecvFrame+1; DroppedFrame < Frame; ++DroppedFrame)
288       Вызывает UE_NP_TRACE_SYSTEM_FAULT("Gap in input stream detected on server. LastRecvFrame: %d. New Frame: %d", ServerRecvData.LastRecvFrame, DroppedFrame)
289       Записывает в ServerRecvData.InputBuffer[DroppedFrame].DeltaTimeMS значение 0
292     Объявляет — typename TServerRecvData_Independent<ModelDef>::FFrame& RecvFrame = ServerRecvData.InputBuffer[Frame];
294     Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(RecvFrame.InputCmd, P)
295     Вызывает FNetworkPredictionSerialization::SerializeDeltaMS(P.Ar, RecvFrame.DeltaTimeMS)
298     Объявляет — const int32 ExpectedFrameDelay = ServerRecvData.LastRecvFrame - ServerRecvData.LastConsumedFrame;
299     Объявляет — const int32 ExpectedConsumeFrame = ServerRecvData.PendingFrame + ExpectedFrameDelay;
301     Вызывает npEnsure(ExpectedConsumeFrame >= 0)
302     Вызывает UE_NP_TRACE_NET_RECV(ExpectedConsumeFrame, ExpectedTimeMS)
303     Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, ServerRecvData.InputBuffer[Frame].InputCmd.Get())
306     Обновляет ExpectedTimeMS операцией += с RecvFrame.DeltaTimeMS
307     Записывает в ServerRecvData.LastRecvFrame значение Frame
```

<a id="sym-699630"></a>

## TIndependentTickReplicator_Server::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 315 · function

```
void TIndependentTickReplicator_Server::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,FVariableTickState * TickState)
```

AST · строки 315–350

```
317 Объявляет — FArchive& Ar = P.Ar;
318 Вызывает NETSIM_CHECKSUM(Ar)
320 Объявляет — TInstanceFrameState<ModelDef>* Frames = DataStore->Frames.Find(ID);
321 Вызывает npCheckSlow(Frames)
323 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(Ar, TickState->PendingFrame)
325 Объявляет — const int32 EndFrame = TickState->PendingFrame;
326 Объявляет — const int32 StartFrame = EndFrame - NumInputsPerSend;
328 Цикл — for (int32 Frame = StartFrame; Frame < EndFrame; ++Frame)
330   Если (Frame < 0)
332     Вызывает EatCmd(P)
334   Иначе
336     Если (NetworkPredictionCVars::ForceSendDefaultInputCommands())
339       Объявляет — static TConditionalState<InputType> DefaultInputCmd;
340       Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(DefaultInputCmd, P)
342     Иначе
344       Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(Frames->Buffer[Frame].InputCmd, P)
347     Вызывает FNetworkPredictionSerialization::SerializeDeltaMS(P.Ar, TickState->Frames[Frame].DeltaMS)
```

<a id="sym-699631"></a>

## TIndependentTickReplicator_Server::EatCmd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 354 · function

```
void TIndependentTickReplicator_Server::EatCmd(const FNetSerializeParams & P)
```

AST · строки 354–361

```
356 Объявляет — TConditionalState<InputType> Empty;
357 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(Empty, P)
359 Объявляет — int32 TimeMS = 0;
360 Вызывает FNetworkPredictionSerialization::SerializeDeltaMS(P.Ar, TimeMS)
```

<a id="sym-699632"></a>

## TCommonReplicator_AP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 382 · function

```
void TCommonReplicator_AP::NetRecv(const FNetSerializeParams & P,TInstanceData<ModelDef> & InstanceData,TClientRecvData<ModelDef> & ClientRecvState)
```

AST · строки 382–391

```
384 Вызывает NETSIM_CHECKSUM(P.Ar)
386 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ClientRecvState.SyncState, P)
387 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ClientRecvState.AuxState, P)
389 Вызывает UE_NP_TRACE_USER_STATE_SYNC(ModelDef, ClientRecvState.SyncState.Get())
390 Вызывает UE_NP_TRACE_USER_STATE_AUX(ModelDef, ClientRecvState.AuxState.Get())
```

<a id="sym-699633"></a>

## TCommonReplicator_AP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 393 · function

```
void TCommonReplicator_AP::NetSend(const FNetSerializeParams & P,TInstanceData<ModelDef> & InstanceData,typename TInstanceFrameState<ModelDef>::FFrame & FrameData)
```

AST · строки 393–399

```
395 Вызывает NETSIM_CHECKSUM(P.Ar)
397 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(FrameData.SyncState, P)
398 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(FrameData.AuxState, P)
```

<a id="sym-699634"></a>

## TFixedTickReplicator_AP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 414 · function

```
void TFixedTickReplicator_AP::NetRecv(const FNetSerializeParams & P,TClientRecvData<ModelDef> & ClientRecvState,TModelDataStore<ModelDef> * DataStore,FFixedTickState * TickState)
```

AST · строки 414–474

```
416 Объявляет — FArchive& Ar = P.Ar;
418 Объявляет — const int32 LastConsumedInputFrame = FNetworkPredictionSerialization::ReadCompressedFrame(Ar, TickState->PendingFrame);
419 Объявляет — const int32 ServerFrame = FNetworkPredictionSerialization::ReadCompressedFrame(Ar, TickState->PendingFrame + TickState->Offset);
421 Вызывает Ar.SerializeBits(&TickState->bHasTimeDilation, 1)
422 Если (TickState->bHasTimeDilation)
424   Объявляет — int16 NetworkTimeDilation = 1;
425   Операция — Ar << NetworkTimeDilation
426   Записывает в TickState->SuggestedTimeDilation значение FMath::Clamp((float)NetworkTimeDilation / TimeDilationNetSerializationScale, NetworkPredictionCVars::TimeDilationMin->GetFloat(), NetworkPredictionCVars::TimeDilationMax->GetFloat())
428 Иначе
430   Записывает в TickState->SuggestedTimeDilation значение 1.f
433 Вызывает npEnsure(LastConsumedInputFrame <= TickState->PendingFrame)
434 Вызывает npEnsure(ServerFrame >= 0)
436 Если (LastConsumedInputFrame == INDEX_NONE)
442   Записывает в TickState->Offset значение 0
444 Иначе
458   Записывает в TickState->Offset значение ServerFrame - LastConsumedInputFrame - 1
462 Записывает в TickState->Interpolation.LatestRecvFrameAP значение ServerFrame
463 Записывает в TickState->ConfirmedFrame значение ServerFrame - TickState->Offset
465 Записывает в ClientRecvState.ServerFrame значение ServerFrame
466 Вызывает UE_NP_TRACE_NET_RECV(ServerFrame, ServerFrame * TickState->FixedStepMS)
468 Вызывает npEnsureSlow(ClientRecvState.InstanceIdx >= 0)
469 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvState.InstanceIdx);
471 Вызывает TCommonReplicator_AP<ModelDef>::NetRecv(P, InstanceData, ClientRecvState)
473 Вызывает InstanceData.CueDispatcher->NetRecvSavedCues(P.Ar, true, ServerFrame, 0)
```

<a id="sym-699635"></a>

## TFixedTickReplicator_AP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 479 · function

```
void TFixedTickReplicator_AP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,const FFixedTickState * TickState)
```

AST · строки 479–543

```
481 Объявляет — FArchive& Ar = P.Ar;
483 Объявляет — TInstanceData<ModelDef>* Instance = DataStore->Instances.Find(ID);
484 Вызывает npCheckSlow(Instance)
486 Объявляет — TInstanceFrameState<ModelDef>* Frames = DataStore->Frames.Find(ID);
487 Вызывает npCheckSlow(Frames)
489 Объявляет — int32 LastConsumedFrame = INDEX_NONE;
490 Объявляет — int32 LastReceivedFrame = INDEX_NONE;
491 Объявляет — TServerRecvData_Fixed<ModelDef>* ServerRecvState = DataStore->ServerRecv.Find(ID);
492 Если (ServerRecvState)
494   Записывает в LastConsumedFrame значение ServerRecvState->LastConsumedFrame
495   Записывает в LastReceivedFrame значение ServerRecvState->LastRecvFrame
498 Объявляет — const int32 PendingFrame = TickState->PendingFrame;
499 Вызывает npEnsureSlow(PendingFrame >= 0)
501 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(Ar, LastConsumedFrame)
502 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(Ar, PendingFrame)
504 Объявляет — int32 BufferOffset = LastConsumedFrame - LastReceivedFrame + 2;
506 Если (!NetworkPredictionCVars::AllowTimeDilationEscalation->GetBool())
508   Записывает в BufferOffset значение FMath::Clamp(BufferOffset, -1, 1)
511 Если (LastReceivedFrame == INDEX_NONE || LastConsumedFrame == INDEX_NONE)
513   Записывает в BufferOffset значение 0
517 Объявляет — float CalculatedTimeDilation = 1.f;
518 Объявляет — bool HasTimeDilation = false;
520 Если (BufferOffset != 0)
522   Объявляет — const float TimeDilationDecay = FMath::Clamp(1.0f - (NetworkPredictionCVars::TimeDilationEscalationDecay->GetFloat() * FMath::Abs(BufferOffset)), NetworkPredictionCVars::TimeDilationEscalationDecayMax->GetFloat(), 1.0f);
523   Записывает в CalculatedTimeDilation значение 1.0f + ((NetworkPredictionCVars::TimeDilationAmount->GetFloat() * -BufferOffset) * TimeDilationDecay)
524   Записывает в CalculatedTimeDilation значение FMath::Clamp(CalculatedTimeDilation, NetworkPredictionCVars::TimeDilationMin->GetFloat(), NetworkPredictionCVars::TimeDilationMax->GetFloat())
525   Записывает в HasTimeDilation значение true
527 Иначе
529   Записывает в CalculatedTimeDilation значение 0.f
532 Вызывает Ar.SerializeBits(&HasTimeDilation, 1)
534 Если (HasTimeDilation)
536   Объявляет — int16 NetworkTimeDilation = FMath::RoundToInt(CalculatedTimeDilation * TimeDilationNetSerializationScale);
537   Операция — Ar << NetworkTimeDilation
540 Вызывает TCommonReplicator_AP<ModelDef>::NetSend(P, *Instance, Frames->Buffer[PendingFrame])
542 Вызывает Instance->CueDispatcher->NetSendSavedCues(P.Ar, ENetSimCueReplicationTarget::AutoProxy, true)
```

<a id="sym-699636"></a>

## TIndependentTickReplicator_AP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 556 · function

```
void TIndependentTickReplicator_AP::NetRecv(const FNetSerializeParams & P,TClientRecvData<ModelDef> & ClientRecvState,TModelDataStore<ModelDef> * DataStore,FVariableTickState * TickState)
```

AST · строки 556–571

```
558 Объявляет — FArchive& Ar = P.Ar;
559 Объявляет — const int32 LastConsumedInputFrame = FNetworkPredictionSerialization::ReadCompressedFrame(Ar, TickState->PendingFrame);
560 Записывает в ClientRecvState.ServerFrame значение LastConsumedInputFrame + 1
561 Вызывает npEnsure(ClientRecvState.ServerFrame >= 0)
563 Записывает в TickState->ConfirmedFrame значение ClientRecvState.ServerFrame
565 Вызывает FNetworkPredictionSerialization::SerializeTimeMS(P.Ar, ClientRecvState.SimTimeMS)
567 Вызывает UE_NP_TRACE_NET_RECV(ClientRecvState.ServerFrame, ClientRecvState.SimTimeMS)
569 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvState.InstanceIdx);
570 Вызывает TCommonReplicator_AP<ModelDef>::NetRecv(P, InstanceData, ClientRecvState)
```

<a id="sym-699637"></a>

## TIndependentTickReplicator_AP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 576 · function

```
void TIndependentTickReplicator_AP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,TServerRecvData_Independent<ModelDef> & ServerRecvData,const FVariableTickState * VariableTickState)
```

AST · строки 576–586

```
578 Объявляет — FArchive& Ar = P.Ar;
579 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(Ar, ServerRecvData.LastConsumedFrame)
580 Вызывает FNetworkPredictionSerialization::SerializeTimeMS(Ar, ServerRecvData.TotalSimTimeMS)
582 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ServerRecvData.InstanceIdx);
583 Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ServerRecvData.FramesIdx);
585 Вызывает TCommonReplicator_AP<ModelDef>::NetSend(P, InstanceData, Frames.Buffer[ServerRecvData.PendingFrame])
```

<a id="sym-699638"></a>

## TCommonReplicator_SP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 608 · function

```
void TCommonReplicator_SP::NetRecv(const FNetSerializeParams & P,ClientRecvDataType & ClientRecvState,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 608–620

```
610 Объявляет — FArchive& Ar = P.Ar;
611 Вызывает NETSIM_CHECKSUM(Ar)
613 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ClientRecvState.InputCmd, P)
614 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ClientRecvState.SyncState, P)
615 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(ClientRecvState.AuxState, P)
617 Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, ClientRecvState.InputCmd.Get())
618 Вызывает UE_NP_TRACE_USER_STATE_SYNC(ModelDef, ClientRecvState.SyncState.Get())
619 Вызывает UE_NP_TRACE_USER_STATE_AUX(ModelDef, ClientRecvState.AuxState.Get())
```

<a id="sym-699639"></a>

## TCommonReplicator_SP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 622 · function

```
void TCommonReplicator_SP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,TInstanceData<ModelDef> * InstanceData,int32 PendingFrame)
```

AST · строки 622–636

```
624 Вызывает npCheckSlow(InstanceData)
626 Объявляет — FArchive& Ar = P.Ar;
627 Вызывает NETSIM_CHECKSUM(Ar)
629 Объявляет — TInstanceFrameState<ModelDef>* Frames = DataStore->Frames.Find(ID);
630 Вызывает npCheckSlow(Frames)
632 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& FrameData = Frames->Buffer[PendingFrame];
633 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(FrameData.InputCmd, P)
634 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(FrameData.SyncState, P)
635 Вызывает FNetworkPredictionDriver<ModelDef>::NetSerialize(FrameData.AuxState, P)
```

<a id="sym-699640"></a>

## TFixedTickReplicator_SP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 649 · function

```
void TFixedTickReplicator_SP::NetRecv(const FNetSerializeParams & P,TClientRecvData<ModelDef> & ClientRecvState,TModelDataStore<ModelDef> * DataStore,FFixedTickState * TickState)
```

AST · строки 649–665

```
651 Записывает в ClientRecvState.ServerFrame значение FNetworkPredictionSerialization::ReadCompressedFrame(P.Ar, TickState->PendingFrame + TickState->Offset)
652 Вызывает npEnsure(ClientRecvState.ServerFrame >= 0)
654 Записывает в TickState->Interpolation.LatestRecvFrameSP значение FMath::Max(TickState->Interpolation.LatestRecvFrameSP, ClientRecvState.ServerFrame)
656 Вызывает UE_NP_TRACE_NET_RECV(ClientRecvState.ServerFrame, ClientRecvState.ServerFrame * TickState->FixedStepMS)
658 Вызывает TCommonReplicator_SP<ModelDef>::NetRecv(P, ClientRecvState, DataStore)
660 Вызывает npEnsureSlow(ClientRecvState.InstanceIdx >= 0)
661 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvState.InstanceIdx);
663 Объявляет — const bool bSerializeCueFrames = true;
664 Вызывает InstanceData.CueDispatcher->NetRecvSavedCues(P.Ar, bSerializeCueFrames, ClientRecvState.ServerFrame, 0)
```

<a id="sym-699641"></a>

## TFixedTickReplicator_SP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 670 · function

```
void TFixedTickReplicator_SP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,const FFixedTickState * TickState)
```

AST · строки 670–684

```
672 Объявляет — const int32 PendingFrame = TickState->PendingFrame;
673 Вызывает npEnsure(PendingFrame >= 0)
675 Объявляет — TInstanceData<ModelDef>* Instance = DataStore->Instances.Find(ID);
676 Вызывает npCheckSlow(Instance)
678 Вызывает FNetworkPredictionSerialization::WriteCompressedFrame(P.Ar, PendingFrame)
680 Вызывает TCommonReplicator_SP<ModelDef>::NetSend(P, ID, DataStore, Instance, PendingFrame)
682 Объявляет — const bool bSerializeCueFrames = true;
683 Вызывает Instance->CueDispatcher->NetSendSavedCues(P.Ar, ENetSimCueReplicationTarget::SimulatedProxy | ENetSimCueReplicationTarget::Interpolators, bSerializeCueFrames)
```

<a id="sym-699642"></a>

## TIndependentTickReplicator_SP::NetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 697 · function

```
void TIndependentTickReplicator_SP::NetRecv(const FNetSerializeParams & P,TClientRecvData<ModelDef> & ClientRecvState,TModelDataStore<ModelDef> * DataStore,FVariableTickState * TickState)
```

AST · строки 697–728

```
699 Вызывает FNetworkPredictionSerialization::SerializeTimeMS(P.Ar, ClientRecvState.SimTimeMS)
702 Ветка препроцессора — #if UE_NP_TRACE_ENABLED
703   Объявляет — int32 TraceSimTime = 0;
704   Вызывает FNetworkPredictionSerialization::SerializeTimeMS(P.Ar, TraceSimTime)
705   Ветка препроцессора — #else
706     Объявляет — int32 TraceSimTime = ClientRecvState.SimTimeMS;
711 Записывает в TickState->Interpolation.LatestRecvTimeMS значение FMath::Max(TickState->Interpolation.LatestRecvTimeMS, ClientRecvState.SimTimeMS)
716 Объявляет — const int32 TraceFrame = TickState->PendingFrame;
717 Вызывает npEnsure(TraceFrame >= 0)
719 Вызывает UE_NP_TRACE_NET_RECV(TraceFrame, TraceSimTime)
721 Вызывает TCommonReplicator_SP<ModelDef>::NetRecv(P, ClientRecvState, DataStore)
723 Вызывает npEnsureSlow(ClientRecvState.InstanceIdx >= 0)
724 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvState.InstanceIdx);
726 Объявляет — const bool bSerializeCueFrames = true;
727 Вызывает InstanceData.CueDispatcher->NetRecvSavedCues(P.Ar, bSerializeCueFrames, INDEX_NONE, ClientRecvState.SimTimeMS)
```

<a id="sym-699643"></a>

## TIndependentTickReplicator_SP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 736 · function

```
void TIndependentTickReplicator_SP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,const FVariableTickState * TickState)
```

AST · строки 736–740

```
738 Объявляет — const int32 TotalSimTime = TickState->Frames[TickState->PendingFrame].TotalMS;
739 Вызывает NetSend(P, ID, DataStore, TotalSimTime, TotalSimTime, TickState->PendingFrame)
```

<a id="sym-699644"></a>

## TIndependentTickReplicator_SP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 743 · function

```
void TIndependentTickReplicator_SP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,const TServerRecvData_Independent<ModelDef> & IndependentTickState,const FVariableTickState * VariableTickState)
```

AST · строки 743–759

```
752 Объявляет — const int32 VariableTickTimeMS = VariableTickState->Frames[VariableTickState->PendingFrame].TotalMS;
754 Объявляет — TServerRecvData_Independent<ModelDef>* IndependentTickData = DataStore->ServerRecv_IndependentTick.Find(ID);
755 Вызывает npCheckSlow(IndependentTickData)
756 Объявляет — const int32 IndependentSimTimeMS = IndependentTickData->TotalSimTimeMS;
758 Вызывает NetSend(P, ID, DataStore, IndependentSimTimeMS, VariableTickTimeMS, IndependentTickState.PendingFrame)
```

<a id="sym-699645"></a>

## TIndependentTickReplicator_SP::NetSend

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSerialization.h, строка 763 · function

```
void TIndependentTickReplicator_SP::NetSend(const FNetSerializeParams & P,FNetworkPredictionID ID,TModelDataStore<ModelDef> * DataStore,int32 IndependentSimTime,int32 ServerTotalSimTime,int32 PendingFrame)
```

AST · строки 763–778

```
765 Объявляет — TInstanceData<ModelDef>* Instance = DataStore->Instances.Find(ID);
766 Вызывает npCheckSlow(Instance)
768 Вызывает FNetworkPredictionSerialization::SerializeTimeMS(P.Ar, ServerTotalSimTime)
770 Ветка препроцессора — #if UE_NP_TRACE_ENABLED
771   Вызывает FNetworkPredictionSerialization::SerializeTimeMS(P.Ar, IndependentSimTime)
774 Вызывает TCommonReplicator_SP<ModelDef>::NetSend(P, ID, DataStore, Instance, PendingFrame)
776 Объявляет — const bool bSerializeCueFrames = false;
777 Вызывает Instance->CueDispatcher->NetSendSavedCues(P.Ar, ENetSimCueReplicationTarget::SimulatedProxy | ENetSimCueReplicationTarget::Interpolators, bSerializeCueFrames)
```

<a id="sym-699646"></a>

## UNetworkPredictionSettingsObject::PostEditChangeProperty

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSettings.h, строка 127 · prototype

```
void UNetworkPredictionSettingsObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0700.md#sym-699272)

<a id="sym-699647"></a>

## TNetSimOutput::TNetSimOutput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionSimulation.h, строка 26 · function

```
TNetSimOutput::TNetSimOutput(SyncType * InSync,const TNetSimLazyWriter<AuxType> & InAux,FNetSimCueDispatcher & InCueDispatch)
```

AST · строки 26–27

```
27 Инициализирует — : Sync(InSync), Aux(InAux), CueDispatch(InCueDispatch)
27 Пустое тело функции.
```

<a id="sym-699648"></a>

## LexToString

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateTypes.h, строка 13 · function

```
const TCHAR * LexToString(ENetworkPredictionStateType A)
```

AST · строки 13–22

```
15 Выбор ветви — switch(A)
17   Ветка ENetworkPredictionStateType::Input
17     Возвращает TEXT("Input")
18   Ветка ENetworkPredictionStateType::Sync
18     Возвращает TEXT("Sync")
19   Ветка ENetworkPredictionStateType::Aux
19     Возвращает TEXT("Aux")
20 Операция — ;
21 Возвращает TEXT("Unknown")
```

<a id="sym-699649"></a>

## TNetworkPredictionState::TNetworkPredictionState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateTypes.h, строка 45 · function

```
TNetworkPredictionState::TNetworkPredictionState(const InputType * InInputCmd,const SyncType * InSync,const AuxType * InAux)
```

AST · строки 45–46

```
46 Инициализирует — : Cmd(InInputCmd), Sync(InSync), Aux(InAux)
46 Пустое тело функции.
```

<a id="sym-699650"></a>

## TNetworkPredictionState::TNetworkPredictionState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateTypes.h, строка 50 · function

```
TNetworkPredictionState::TNetworkPredictionState(const TNetworkPredictionState<T> & Other)
```

AST · строки 50–51

```
51 Инициализирует — : Cmd(Other.Cmd), Sync(Other.Sync), Aux(Other.Aux)
51 Пустое тело функции.
```

<a id="sym-699651"></a>

## TSyncAuxPair::TSyncAuxPair

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateTypes.h, строка 64 · function

```
TSyncAuxPair::TSyncAuxPair(const SyncType * InSync,const AuxType * InAux)
```

AST · строки 64–65

```
65 Инициализирует — : Sync(InSync), Aux(InAux)
65 Пустое тело функции.
```

<a id="sym-699652"></a>

## TSyncAuxPair::TSyncAuxPair

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateTypes.h, строка 69 · function

```
TSyncAuxPair::TSyncAuxPair(const TSyncAuxPair<T> & Other)
```

AST · строки 69–70

```
70 Инициализирует — : Sync(Other.Sync), Aux(Other.Aux)
70 Пустое тело функции.
```

<a id="sym-699653"></a>

## FNetworkPredictionStateView::UpdateView

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateView.h, строка 46 · function

```
void FNetworkPredictionStateView::UpdateView(int32 Frame,int32 InSimTimMS,void * Input,void * Sync,void * Aux)
```

AST · строки 46–54

```
48 Записывает в PendingFrame значение Frame
49 Записывает в SimTimeMS значение InSimTimMS
51 Записывает в PendingInputCmd значение Input
52 Записывает в PendingSyncState значение Sync
53 Записывает в PendingAuxState значение Aux
```

<a id="sym-699654"></a>

## FNetworkPredictionStateView::UpdatePresentationView

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateView.h, строка 56 · function

```
void FNetworkPredictionStateView::UpdatePresentationView(void * Sync,void * Aux)
```

AST · строки 56–60

```
58 Записывает в PresentationSyncState значение Sync
59 Записывает в PresentationAuxState значение Aux
```

<a id="sym-699655"></a>

## FNetworkPredictionStateView::UpdatePrevPresentationView

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateView.h, строка 62 · function

```
void FNetworkPredictionStateView::UpdatePrevPresentationView(void * Sync,void * Aux)
```

AST · строки 62–66

```
64 Записывает в PrevPresentationSyncState значение Sync
65 Записывает в PrevPresentationAuxState значение Aux
```

<a id="sym-699656"></a>

## FNetworkPredictionStateView::ClearPresentationView

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionStateView.h, строка 68 · function

```
void FNetworkPredictionStateView::ClearPresentationView()
```

AST · строки 68–74

```
70 Записывает в PresentationSyncState значение nullptr
71 Записывает в PresentationAuxState значение nullptr
72 Записывает в PrevPresentationSyncState значение nullptr
73 Записывает в PrevPresentationAuxState значение nullptr
```

<a id="sym-699657"></a>

## FFixedTickState::GetNextTimeStep

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 89 · function

```
FNetSimTimeStep FFixedTickState::GetNextTimeStep() const
```

AST · строки 89–92

```
91 Возвращает FNetSimTimeStep{FixedStepMS, GetTotalSimTimeMS(), PendingFrame+1 + Offset}
```

<a id="sym-699658"></a>

## FFixedTickState::GetNextServiceTimeStep

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 94 · function

```
FServiceTimeStep FFixedTickState::GetNextServiceTimeStep() const
```

AST · строки 94–97

```
96 Возвращает FServiceTimeStep{PendingFrame, PendingFrame+1,(PendingFrame+Offset+1) * FixedStepMS}
```

<a id="sym-699659"></a>

## FFixedTickState::GetTotalSimTimeMS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 99 · function

```
int32 FFixedTickState::GetTotalSimTimeMS() const
```

AST · строки 99–102

```
101 Возвращает (PendingFrame+Offset) * FixedStepMS
```

<a id="sym-699660"></a>

## FVariableTickState::FVariableTickState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 116 · function

```
FVariableTickState::FVariableTickState()
```

AST · строки 116–116

```
116 Инициализирует — : Frames(64)
116 Пустое тело функции.
```

<a id="sym-699661"></a>

## FVariableTickState::GetNextTimeStep

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 131 · function

```
FNetSimTimeStep FVariableTickState::GetNextTimeStep() const
```

Возвращает результат GetNextTimeStep с аргументами Frames[PendingFrame]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает GetNextTimeStep(Frames[PendingFrame])
```

<a id="sym-699662"></a>

## FVariableTickState::GetNextTimeStep

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 136 · function

```
FNetSimTimeStep FVariableTickState::GetNextTimeStep(const FFrame & PendingFrameData) const
```

AST · строки 136–139

```
138 Возвращает FNetSimTimeStep{PendingFrameData.DeltaMS, PendingFrameData.TotalMS, PendingFrame+1}
```

<a id="sym-699663"></a>

## FVariableTickState::GetNextServiceTimeStep

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTickState.h, строка 141 · function

```
FServiceTimeStep FVariableTickState::GetNextServiceTimeStep(const FFrame & PendingFrameData) const
```

AST · строки 141–144

```
143 Возвращает FServiceTimeStep{PendingFrame, PendingFrame+1, PendingFrameData.TotalMS + PendingFrameData.DeltaMS}
```

<a id="sym-699664"></a>

## FNetworkPredictionTrace::TraceSimulationCreated

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 134 · function

```
void FNetworkPredictionTrace::TraceSimulationCreated(FNetworkPredictionID ID,typename ModelDef::Driver * Driver)
```

AST · строки 134–139

```
136 Объявляет — TStringBuilder<256> Builder;
137 Вызывает FNetworkPredictionDriver<ModelDef>::GetTraceString(Driver, Builder)
138 Вызывает TraceSimulationCreated_Internal(ID, Builder)
```

<a id="sym-699665"></a>

## FNetworkPredictionTrace::TraceWorldFrameStart

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 141 · prototype

```
UE_API void FNetworkPredictionTrace::TraceWorldFrameStart(UGameInstance * GameInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0700.md#sym-699280)

<a id="sym-699666"></a>

## FNetworkPredictionTrace::TraceSimulationConfig

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 142 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSimulationConfig(int32 TraceID,ENetRole NetRole,bool bHasNetConnection,const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionInstanceConfig & Config,int32 ServiceMask)
```

[Разбор связанной реализации](symbols-0700.md#sym-699281)

<a id="sym-699667"></a>

## FNetworkPredictionTrace::TracePIEStart

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 144 · prototype

```
UE_API void FNetworkPredictionTrace::TracePIEStart()
```

[Разбор связанной реализации](symbols-0700.md#sym-699291)

<a id="sym-699668"></a>

## FNetworkPredictionTrace::TraceWorldPreInit

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 145 · prototype

```
UE_API void FNetworkPredictionTrace::TraceWorldPreInit()
```

[Разбор связанной реализации](symbols-0700.md#sym-699292)

<a id="sym-699669"></a>

## FNetworkPredictionTrace::TraceSystemFault

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 146 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSystemFault(const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-0700.md#sym-699298)

<a id="sym-699670"></a>

## FNetworkPredictionTrace::TraceSimulationScope

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 148 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSimulationScope(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699282)

<a id="sym-699671"></a>

## FNetworkPredictionTrace::TraceTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 150 · prototype

```
UE_API void FNetworkPredictionTrace::TraceTick(int32 StartMS,int32 DeltaMS,int32 OutputFrame)
```

[Разбор связанной реализации](symbols-0700.md#sym-699284)

<a id="sym-699672"></a>

## FNetworkPredictionTrace::TraceSimTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 151 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSimTick(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699285)

<a id="sym-699673"></a>

## FNetworkPredictionTrace::TraceSimState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 153 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSimState(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699283)

Комментарий исходника

```
Used to lazy update user state after a simtick
```

<a id="sym-699674"></a>

## FNetworkPredictionTrace::TraceNetRecv

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 155 · prototype

```
UE_API void FNetworkPredictionTrace::TraceNetRecv(int32 Frame,int32 TimeMS)
```

[Разбор связанной реализации](symbols-0700.md#sym-699287)

<a id="sym-699675"></a>

## FNetworkPredictionTrace::TraceReconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 157 · prototype

```
UE_API void FNetworkPredictionTrace::TraceReconcile(const FAnsiStringView & StrView)
```

[Разбор связанной реализации](symbols-0700.md#sym-699288)

<a id="sym-699676"></a>

## FNetworkPredictionTrace::TraceShouldReconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 159 · prototype

```
UE_API void FNetworkPredictionTrace::TraceShouldReconcile(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699289)

<a id="sym-699677"></a>

## FNetworkPredictionTrace::TraceRollbackInject

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 160 · prototype

```
UE_API void FNetworkPredictionTrace::TraceRollbackInject(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699290)

<a id="sym-699678"></a>

## FNetworkPredictionTrace::TracePushInputFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 162 · prototype

```
UE_API void FNetworkPredictionTrace::TracePushInputFrame(int32 Frame)
```

[Разбор связанной реализации](symbols-0700.md#sym-699293)

<a id="sym-699679"></a>

## FNetworkPredictionTrace::TraceFixedTickOffset

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 163 · prototype

```
UE_API void FNetworkPredictionTrace::TraceFixedTickOffset(int32 Offset,bool bChanged)
```

[Разбор связанной реализации](symbols-0700.md#sym-699294)

<a id="sym-699680"></a>

## FNetworkPredictionTrace::TraceBufferedInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 164 · prototype

```
UE_API void FNetworkPredictionTrace::TraceBufferedInput(int32 NumBufferedFrames,bool bFault)
```

[Разбор связанной реализации](symbols-0700.md#sym-699295)

<a id="sym-699681"></a>

## FNetworkPredictionTrace::TraceProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 165 · prototype

```
UE_API void FNetworkPredictionTrace::TraceProduceInput(int32 TraceID)
```

[Разбор связанной реализации](symbols-0700.md#sym-699296)

<a id="sym-699682"></a>

## FNetworkPredictionTrace::TraceOOBStateMod

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 167 · prototype

```
UE_API void FNetworkPredictionTrace::TraceOOBStateMod(int32 SimulationId,int32 Frame,const FAnsiStringView & StrView)
```

[Разбор связанной реализации](symbols-0700.md#sym-699297)

<a id="sym-699683"></a>

## FNetworkPredictionTrace::TraceUserState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 177 · function

```
void FNetworkPredictionTrace::TraceUserState(const StateType * State,ETraceUserState StateTypeEnum)
```

AST · строки 177–194

```
179 Ветка препроцессора — #if UE_NP_TRACE_USER_STATES_ENABLED
180   Если (std::is_void_v<StateType>)
182     Завершает вызов без значения
185   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(NetworkPredictionChannel))
187     Вызывает npCheckSlow(State)
189     Объявляет — TAnsiStringBuilder<512> Builder;
190     Вызывает FNetworkPredictionDriver<ModelDef>::TraceUserStateString(State, Builder)
191     Вызывает TraceUserState_Internal(StateTypeEnum, Builder)
```

<a id="sym-699684"></a>

## FNetworkPredictionTrace::TraceSimulationCreated_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 198 · prototype

```
UE_API void FNetworkPredictionTrace::TraceSimulationCreated_Internal(FNetworkPredictionID ID,FStringBuilderBase & Builder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0700.md#sym-699664)

<a id="sym-699685"></a>

## FNetworkPredictionTrace::TraceUserState_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionTrace.h, строка 203 · prototype

```
UE_API void FNetworkPredictionTrace::TraceUserState_Internal(ETraceUserState StateType,FAnsiStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-0700.md#sym-699286)

<a id="sym-699686"></a>

## NpResizeAndSetBit

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionUtil.h, строка 44 · function

```
void NpResizeAndSetBit(BitArrayType & BitArray,int32 Index,bool Value=true)
```

AST · строки 44–55

```
46 Если (!BitArray.IsValidIndex(Index))
48   Объявляет — const int32 PreNum = BitArray.Num();
49   Вызывает BitArray.SetNumUninitialized(Index+1)
50   Вызывает BitArray.SetRange(PreNum, BitArray.Num() - PreNum, false)
51   Вызывает npCheckSlow(BitArray.IsValidIndex(Index))
54 Записывает в BitArray[Index] значение Value
```

<a id="sym-699687"></a>

## NpResizeBitArray

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionUtil.h, строка 59 · function

```
void NpResizeBitArray(BitArrayType & BitArray,int32 NewNum)
```

AST · строки 59–68

```
61 Если (BitArray.Num() < NewNum)
63   Объявляет — const int32 PreNum = BitArray.Num();
64   Вызывает BitArray.SetNumUninitialized(NewNum)
65   Вызывает BitArray.SetRange(PreNum, BitArray.Num() - PreNum, false)
66   Вызывает npCheckSlow(BitArray.Num() == NewNum)
```

<a id="sym-699688"></a>

## NpClearBitArray

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionUtil.h, строка 72 · function

```
void NpClearBitArray(BitArrayType & BitArray)
```

AST · строки 72–75

```
74 Вызывает BitArray.SetRange(0, BitArray.Num(), false)
```

<a id="sym-699689"></a>

## NpResizeForIndex

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionUtil.h, строка 78 · function

```
void NpResizeForIndex(ArrayType & Array,int32 Index)
```

AST · строки 78–85

```
80 Вызывает npEnsure(Index >= 0)
81 Если (Array.IsValidIndex(Index) == false)
83   Вызывает Array.SetNum(Index + UE_NP::FrameStorageGrowth)
```

<a id="sym-699690"></a>

## UNetworkPredictionWorldManager::UNetworkPredictionWorldManager

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 29 · prototype

```
UE_API UNetworkPredictionWorldManager::UNetworkPredictionWorldManager()
```

[Разбор связанной реализации](symbols-0700.md#sym-699299)

<a id="sym-699691"></a>

## UNetworkPredictionWorldManager::Initialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 36 · prototype

```
UE_API void UNetworkPredictionWorldManager::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0700.md#sym-699300)

Комментарий исходника

```
Subsystem Init/Deinit
```

<a id="sym-699692"></a>

## UNetworkPredictionWorldManager::Deinitialize

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 37 · prototype

```
UE_API void UNetworkPredictionWorldManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0700.md#sym-699301)

<a id="sym-699693"></a>

## UNetworkPredictionWorldManager::CreateSimulationID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 41 · function

```
FNetworkPredictionID UNetworkPredictionWorldManager::CreateSimulationID(const bool bForClient)
```

Возвращает результат FNetworkPredictionID с аргументами bForClient ? TempClientSpawnCount-- : InstanceSpawnCounter++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FNetworkPredictionID(bForClient ? TempClientSpawnCount-- : InstanceSpawnCounter++)
```

<a id="sym-699694"></a>

## UNetworkPredictionWorldManager::RemapClientSimulationID

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 47 · function

```
void UNetworkPredictionWorldManager::RemapClientSimulationID(FNetworkPredictionID ClientID,FNetworkPredictionID ServerID)
```

AST · строки 47–56

```
49 Вызывает npEnsure((int32)ClientID < INDEX_NONE && (int32)ServerID >= 0)
50 Вызывает npEnsure(ClientID.GetTraceID() == ServerID.GetTraceID())
52 Объявляет — TModelDataStore<ModelDef>* DataStore = Services.GetDataStore<ModelDef>();
53 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.FindOrAdd(ServerID);
54 Записывает в InstanceData значение MoveTemp(DataStore->Instances.FindOrAdd(ClientID))
55 Вызывает DataStore->Instances.Remove(ClientID)
```

<a id="sym-699695"></a>

## UNetworkPredictionWorldManager::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 59 · function

```
void UNetworkPredictionWorldManager::RegisterInstance(FNetworkPredictionID ID,const TNetworkPredictionModelInfo<ModelDef> & ModelInfo)
```

AST · строки 59–68

```
62 Объявляет — TModelDataStore<ModelDef>* DataStore = Services.GetDataStore<ModelDef>();
63 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.FindOrAdd(ID);
64 Записывает в InstanceData.Info значение ModelInfo
65 Записывает в InstanceData.TraceID значение ID.GetTraceID()
66 Записывает в InstanceData.CueDispatcher->Driver значение ModelInfo.Driver
67 Записывает в InstanceData.Info.View->CueDispatcher значение &InstanceData.CueDispatcher.Get()
```

<a id="sym-699696"></a>

## UNetworkPredictionWorldManager::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 71 · function

```
void UNetworkPredictionWorldManager::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 71–84

```
73 Если (!bLockServices)
75   Вызывает Services.UnregisterInstance<ModelDef>(ID)
77 Иначе
79   Вызывает DeferredServiceConfigDelegate.AddLambda([ID](UNetworkPredictionWorldManager* Manager) { Manager->Services.UnregisterInstance<ModelDef>(ID); })
```

<a id="sym-699697"></a>

## UNetworkPredictionWorldManager::UnregisterInstance::__anonfd61d8df0102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 80 · function

```
UNetworkPredictionWorldManager::UnregisterInstance::__anonfd61d8df0102(UNetworkPredictionWorldManager* Manager)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [ID]
81 Вызывает Manager->Services.UnregisterInstance<ModelDef>(ID)
```

<a id="sym-699698"></a>

## UNetworkPredictionWorldManager::ConfigureInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 87 · prototype

```
void UNetworkPredictionWorldManager::ConfigureInstance(FNetworkPredictionID ID,const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionInstanceConfig & Config,FReplicationProxySet RepProxies,ENetRole Role,bool bHasNetConnection)
```

[Разбор связанной реализации](symbols-0700.md#sym-699722)

<a id="sym-699699"></a>

## UNetworkPredictionWorldManager::PreferredDefaultTickingPolicy

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 89 · prototype

```
UE_API ENetworkPredictionTickingPolicy UNetworkPredictionWorldManager::PreferredDefaultTickingPolicy() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699309)

<a id="sym-699700"></a>

## UNetworkPredictionWorldManager::SyncNetworkPredictionSettings

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 91 · prototype

```
UE_API void UNetworkPredictionWorldManager::SyncNetworkPredictionSettings(const UNetworkPredictionSettingsObject * Settings)
```

[Разбор связанной реализации](symbols-0700.md#sym-699302)

<a id="sym-699701"></a>

## UNetworkPredictionWorldManager::GetSettings

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 93 · function

```
const FNetworkPredictionSettings & UNetworkPredictionWorldManager::GetSettings() const
```

Границы Ctags · строки 93–93

```
93 Возвращает Settings
```

<a id="sym-699702"></a>

## UNetworkPredictionWorldManager::GetFixedTickState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 95 · function

```
const FFixedTickState & UNetworkPredictionWorldManager::GetFixedTickState() const
```

Границы Ctags · строки 95–95

```
95 Возвращает FixedTickState
```

<a id="sym-699703"></a>

## UNetworkPredictionWorldManager::GetVariableTickState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 96 · function

```
const FVariableTickState & UNetworkPredictionWorldManager::GetVariableTickState() const
```

Границы Ctags · строки 96–96

```
96 Возвращает VariableTickState
```

<a id="sym-699704"></a>

## UNetworkPredictionWorldManager::OnWorldPreTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 106 · prototype

```
UE_API void UNetworkPredictionWorldManager::OnWorldPreTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0700.md#sym-699303)

<a id="sym-699705"></a>

## UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 107 · prototype

```
UE_API void UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate()
```

[Разбор связанной реализации](symbols-0700.md#sym-699305)

<a id="sym-699706"></a>

## UNetworkPredictionWorldManager::BeginNewSimulationFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 108 · prototype

```
UE_API void UNetworkPredictionWorldManager::BeginNewSimulationFrame(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0700.md#sym-699307)

<a id="sym-699707"></a>

## UNetworkPredictionWorldManager::OnWorldPreTick_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 112 · prototype

```
UE_API void UNetworkPredictionWorldManager::OnWorldPreTick_Internal(float InDeltaSeconds,float InFixedFrameRate)
```

[Разбор связанной реализации](symbols-0700.md#sym-699304)

<a id="sym-699708"></a>

## UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 113 · prototype

```
UE_API void UNetworkPredictionWorldManager::ReconcileSimulationsPostNetworkUpdate_Internal()
```

[Разбор связанной реализации](symbols-0700.md#sym-699306)

<a id="sym-699709"></a>

## UNetworkPredictionWorldManager::BeginNewSimulationFrame_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 114 · prototype

```
UE_API void UNetworkPredictionWorldManager::BeginNewSimulationFrame_Internal(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0700.md#sym-699308)

<a id="sym-699710"></a>

## UNetworkPredictionWorldManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 125 · prototype

```
UNetworkPredictionWorldManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHandleDeferredServiceConfig,UNetworkPredictionWorldManager *)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHandleDeferredServiceConfig,UNetworkPredictionWorldManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-699711"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 132 · prototype

```
void UNetworkPredictionWorldManager::BindServerNetRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

[Разбор связанной реализации](symbols-0700.md#sym-699724)

<a id="sym-699712"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Independent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 135 · prototype

```
void UNetworkPredictionWorldManager::BindServerNetRecv_Independent(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

[Разбор связанной реализации](symbols-0700.md#sym-699726)

<a id="sym-699713"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 140 · prototype

```
void UNetworkPredictionWorldManager::BindClientNetRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699728)

<a id="sym-699714"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Independent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 143 · prototype

```
void UNetworkPredictionWorldManager::BindClientNetRecv_Independent(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699730)

<a id="sym-699715"></a>

## UNetworkPredictionWorldManager::BindNetSend_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 148 · prototype

```
void UNetworkPredictionWorldManager::BindNetSend_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

[Разбор связанной реализации](symbols-0700.md#sym-699732)

<a id="sym-699716"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentLocal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 151 · prototype

```
void UNetworkPredictionWorldManager::BindNetSend_IndependentLocal(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

[Разбор связанной реализации](symbols-0700.md#sym-699734)

<a id="sym-699717"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentRemote

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 154 · prototype

```
void UNetworkPredictionWorldManager::BindNetSend_IndependentRemote(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

[Разбор связанной реализации](symbols-0700.md#sym-699736)

<a id="sym-699718"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 159 · prototype

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699738)

<a id="sym-699719"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 162 · prototype

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699740)

<a id="sym-699720"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 165 · prototype

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699742)

<a id="sym-699721"></a>

## UNetworkPredictionWorldManager::InitClientRecvData

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 170 · prototype

```
void UNetworkPredictionWorldManager::InitClientRecvData(FNetworkPredictionID ID,TClientRecvData<ModelDef> & ClientRecvData,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

[Разбор связанной реализации](symbols-0700.md#sym-699744)

<a id="sym-699722"></a>

## UNetworkPredictionWorldManager::ConfigureInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 177 · function

```
void UNetworkPredictionWorldManager::ConfigureInstance(FNetworkPredictionID ID,const FNetworkPredictionInstanceArchetype & Archetype,const FNetworkPredictionInstanceConfig & Config,FReplicationProxySet RepProxies,ENetRole Role,bool bHasNetConnection)
```

AST · строки 177–427

```
179 Объявляет — static constexpr FNetworkPredictionModelDefCapabilities Capabilities = FNetworkPredictionDriver<ModelDef>::GetCapabilities();
181 Вызывает npCheckSlow((int32)ID > 0)
182 Вызывает npEnsure(Role != ROLE_None)
184 Объявляет — TModelDataStore<ModelDef>* DataStore = Services.GetDataStore<ModelDef>();
185 Объявляет — TInstanceData<ModelDef>& InstanceData = *DataStore->Instances.Find(ID);
186 Объявляет — TInstanceFrameState<ModelDef>& FrameData = DataStore->Frames.FindOrAdd(ID);
188 Объявляет — const int32 PrevPendingFrame = InstanceData.Info.View->PendingFrame;
189 Объявляет — const bool bNewInstance = (InstanceData.NetRole == ROLE_None);
190 Записывает в InstanceData.NetRole значение Role
192 Вызывает TRemoteInputService<ModelDef>::SetMaxFaultLimit(Settings.MaximumRemoteInputFaultLimit)
194 Объявляет — ENetworkPredictionService ServiceMask = ENetworkPredictionService::None;
196 Если (Archetype.TickingMode == ENetworkPredictionTickingPolicy::Independent)
199   Вызывает InstanceData.Info.View->UpdateView(VariableTickState.PendingFrame, VariableTickState.GetNextTimeStep().TotalSimulationTime, &FrameData.Buffer[VariableTickState.PendingFrame].InputCmd, &FrameData.Buffer[VariableTickState.PendingFrame].SyncState, &FrameData.Buffer[VariableTickState.PendingFrame].AuxState)
205   Выбор ветви — switch (Role)
207     Ветка ENetRole::ROLE_Authority
209       Если (bHasNetConnection)
212         Вызывает BindServerNetRecv_Independent<ModelDef>(ID, RepProxies.ServerRPC, DataStore)
213         Вызывает BindNetSend_IndependentRemote<TIndependentTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore)
214         Вызывает BindNetSend_IndependentRemote<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore)
215         Вызывает BindReplayNetSendRecv_IndependentRemote<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
217         Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentRemoteTick
218         Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentRemoteFinalize
221         Объявляет — TServerRecvData_Independent<ModelDef>* ServerRecvData = DataStore->ServerRecv_IndependentTick.Find(ID);
222         Вызывает npCheckSlow(ServerRecvData)
224         Объявляет — const int32 ServerRecvPendingFrame = ServerRecvData->PendingFrame;
226         Объявляет — auto& PendingFrameData = FrameData.Buffer[ServerRecvPendingFrame];
227         Вызывает InstanceData.Info.View->UpdateView(ServerRecvPendingFrame, ServerRecvData->TotalSimTimeMS, &PendingFrameData.InputCmd, &PendingFrameData.SyncState, &PendingFrameData.AuxState)
233       Иначе
236         Вызывает BindNetSend_IndependentLocal<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore)
237         Вызывает BindReplayNetSendRecv_IndependentLocal<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
239         Если (FNetworkPredictionDriver<ModelDef>::HasSimulation())
241           Если (FNetworkPredictionDriver<ModelDef>::HasInput())
243             Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalInput
245           Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalTick
246           Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalFinalize
250       Выходит из ближайшего цикла или switch — break;
252     Ветка ENetRole::ROLE_AutonomousProxy
254       Вызывает BindClientNetRecv_Independent<TIndependentTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore, Role)
255       Вызывает BindNetSend_IndependentLocal<TIndependentTickReplicator_Server<ModelDef>>(ID, RepProxies.ServerRPC, DataStore)
256       Вызывает BindReplayNetSendRecv_IndependentLocal<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
258       Вызывает npCheckf(FNetworkPredictionDriver<ModelDef>::HasSimulation(), TEXT("AP must have Simulation."))
259       Вызывает npCheckf(FNetworkPredictionDriver<ModelDef>::HasInput(), TEXT("AP sim doesn't have Input?"))
261       Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalInput
262       Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalTick
263       Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentLocalFinalize
265       Обновляет ServiceMask операцией |= с ENetworkPredictionService::ServerRPC
266       Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentRollback
267       Выходит из ближайшего цикла или switch — break;
269     Ветка ENetRole::ROLE_SimulatedProxy
271       Вызывает BindClientNetRecv_Independent<TIndependentTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore, Role)
272       Вызывает BindClientNetRecv_Independent<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore, Role)
273       Вызывает BindReplayNetSendRecv_IndependentLocal<TIndependentTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
277       Обновляет ServiceMask операцией |= с ENetworkPredictionService::IndependentInterpolate
278       Выходит из ближайшего цикла или switch — break;
280   Операция — ;
282 Иначе
282   Если (Archetype.TickingMode == ENetworkPredictionTickingPolicy::Fixed)
285     Вызывает InstanceData.Info.View->UpdateView(FixedTickState.PendingFrame + FixedTickState.Offset, FixedTickState.GetTotalSimTimeMS(), &FrameData.Buffer[FixedTickState.PendingFrame].InputCmd, &FrameData.Buffer[FixedTickState.PendingFrame].SyncState, &FrameData.Buffer[FixedTickState.PendingFrame].AuxState)
292     Выбор ветви — switch (Role)
294       Ветка ENetRole::ROLE_Authority
296         Если (FNetworkPredictionDriver<ModelDef>::HasSimulation())
298           Вызывает BindServerNetRecv_Fixed<ModelDef>(ID, RepProxies.ServerRPC, DataStore)
299           Вызывает BindNetSend_Fixed<TFixedTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore)
301           Если (FNetworkPredictionDriver<ModelDef>::HasInput())
303             Обновляет ServiceMask операцией |= с bHasNetConnection ? ENetworkPredictionService::FixedInputRemote : ENetworkPredictionService::FixedInputLocal
307         Вызывает BindNetSend_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore)
308         Вызывает BindReplayNetSendRecv_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
309         Выходит из ближайшего цикла или switch — break;
311       Ветка ENetRole::ROLE_AutonomousProxy
313         Вызывает npCheckf(FNetworkPredictionDriver<ModelDef>::HasSimulation(), TEXT("AP must have Simulation."))
314         Вызывает npCheckf(FNetworkPredictionDriver<ModelDef>::HasInput(), TEXT("AP sim doesn't have Input?"))
316         Вызывает BindClientNetRecv_Fixed<TFixedTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore, Role)
317         Вызывает BindClientNetRecv_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore, Role)
319         Вызывает BindNetSend_Fixed<TFixedTickReplicator_Server<ModelDef>>(ID, RepProxies.ServerRPC, DataStore)
320         Вызывает BindReplayNetSendRecv_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
323         Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedInputLocal
324         Обновляет ServiceMask операцией |= с ENetworkPredictionService::ServerRPC
325         Выходит из ближайшего цикла или switch — break;
327       Ветка ENetRole::ROLE_SimulatedProxy
329         Вызывает BindClientNetRecv_Fixed<TFixedTickReplicator_AP<ModelDef>>(ID, RepProxies.AutonomousProxy, DataStore, Role)
330         Вызывает BindClientNetRecv_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.SimulatedProxy, DataStore, Role)
332         Вызывает BindReplayNetSendRecv_Fixed<TFixedTickReplicator_SP<ModelDef>>(ID, RepProxies.Replay, DataStore, Role)
333         Выходит из ближайшего цикла или switch — break;
335     Операция — ;
338     Если (Role == ROLE_Authority)
340       Если (FNetworkPredictionDriver<ModelDef>::HasSimulation())
342         Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedTick
343         Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedFinalize
345         Если (FNetworkPredictionDriver<ModelDef>::HasFinalizeSmoothingFrame && Settings.bEnableFixedTickSmoothing)
347           Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedSmoothing
352     Иначе
355       Выбор ветви — switch(Config.NetworkLOD)
357         Ветка ENetworkLOD::ForwardPredict
358           Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedRollback
360           Если (FNetworkPredictionDriver<ModelDef>::HasSimulation())
362             Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedTick
363             Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedFinalize
365             Если (FNetworkPredictionDriver<ModelDef>::HasFinalizeSmoothingFrame && Settings.bEnableFixedTickSmoothing)
367               Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedSmoothing
371           Выходит из ближайшего цикла или switch — break;
373         Ветка ENetworkLOD::Interpolated
374           Обновляет ServiceMask операцией |= с ENetworkPredictionService::FixedInterpolate
375           Выходит из ближайшего цикла или switch — break;
381 Если (Role != ROLE_Authority)
383   Если (EnumHasAnyFlags(ServiceMask, ENetworkPredictionService::FixedInterpolate | ENetworkPredictionService::IndependentInterpolate))
385     Вызывает InstanceData.CueDispatcher->SetReceiveReplicationTarget(ENetSimCueReplicationTarget::Interpolators)
387   Иначе
389     Вызывает InstanceData.CueDispatcher->SetReceiveReplicationTarget( Role == ROLE_AutonomousProxy ? ENetSimCueReplicationTarget::AutoProxy : ENetSimCueReplicationTarget::SimulatedProxy)
394 Если (!bLockServices)
396   Вызывает Services.RegisterInstance<ModelDef>(ID, InstanceData, ServiceMask)
398 Иначе
400   Вызывает DeferredServiceConfigDelegate.AddLambda([ID, ServiceMask](UNetworkPredictionWorldManager* Manager) { TModelDataStore<ModelDef>* DataStore = Manager->Services.GetDataStore<ModelDef>(); TInstanceData<ModelDef>& InstanceData = *DataStore->Instances.Find(ID); Manager->Services.RegisterInstance<ModelDef>(ID, InstanceData, ServiceMask); })
409 Если (bNewInstance)
411   Вызывает UE_NP_TRACE_SIM_CREATED(ID, InstanceData.Info.Driver, ModelDef)
412   Если (FNetworkPredictionDriver<ModelDef>::HasNpState())
414     Вызывает FNetworkPredictionDriver<ModelDef>::InitializeSimulationState(InstanceData.Info.Driver, InstanceData.Info.View)
417 Иначе
417   Если (PrevPendingFrame != InstanceData.Info.View->PendingFrame)
420     Если (FNetworkPredictionDriver<ModelDef>::HasNpState())
422       Записывает в FrameData.Buffer[InstanceData.Info.View->PendingFrame] значение FrameData.Buffer[PrevPendingFrame]
426 Вызывает UE_NP_TRACE_SIM_CONFIG(ID.GetTraceID(), Role, bHasNetConnection, Archetype, Config, ServiceMask)
```

<a id="sym-699723"></a>

## UNetworkPredictionWorldManager::ConfigureInstance::__anonfd61d8df0202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 401 · function

```
UNetworkPredictionWorldManager::ConfigureInstance::__anonfd61d8df0202(UNetworkPredictionWorldManager* Manager)
```

Лямбда AST · строки 401–405

```
400 Захват лямбды — [ID, ServiceMask]
402 Объявляет — TModelDataStore<ModelDef>* DataStore = Manager->Services.GetDataStore<ModelDef>();
403 Объявляет — TInstanceData<ModelDef>& InstanceData = *DataStore->Instances.Find(ID);
404 Вызывает Manager->Services.RegisterInstance<ModelDef>(ID, InstanceData, ServiceMask)
```

<a id="sym-699724"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 436 · function

```
void UNetworkPredictionWorldManager::BindServerNetRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 436–457

```
438 Если (!RepProxy)
439   Завершает вызов без значения
441 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv.GetIndex(ID);
443 Вызывает TFixedTickReplicator_Server<ModelDef>::SetNumInputsPerSend(Settings.FixedTickInputSendCount)
445 Объявляет — TServerRecvData_Fixed<ModelDef>& ServerRecvData = DataStore->ServerRecv.GetByIndexChecked(ServerRecvIdx);
446 Записывает в ServerRecvData.TraceID значение ID.GetTraceID()
448 Объявляет — FFixedTickState* TickState = &this->FixedTickState;
449 Записывает в RepProxy->NetSerializeFunc значение [DataStore, ServerRecvIdx, TickState](const FNetSerializeParams& P) { npEnsure(P.Ar.IsLoading()); TServerRecvData_Fixed<ModelDef>& ServerRecvData = DataStore->ServerRecv.GetByIndexChecked(ServerRecvIdx); UE_NP_TRACE_SIM(ServerRecvData.TraceID); TFixedTickReplicator_Server<ModelDef>::NetRecv(P, ServerRecvData, DataStore, TickState); }
```

<a id="sym-699725"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Fixed::__anonfd61d8df0302

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 450 · function

```
UNetworkPredictionWorldManager::BindServerNetRecv_Fixed::__anonfd61d8df0302(const FNetSerializeParams& P)
```

Лямбда AST · строки 450–456

```
449 Захват лямбды — [DataStore, ServerRecvIdx, TickState]
451 Вызывает npEnsure(P.Ar.IsLoading())
452 Объявляет — TServerRecvData_Fixed<ModelDef>& ServerRecvData = DataStore->ServerRecv.GetByIndexChecked(ServerRecvIdx);
454 Вызывает UE_NP_TRACE_SIM(ServerRecvData.TraceID)
455 Вызывает TFixedTickReplicator_Server<ModelDef>::NetRecv(P, ServerRecvData, DataStore, TickState)
```

<a id="sym-699726"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Independent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 460 · function

```
void UNetworkPredictionWorldManager::BindServerNetRecv_Independent(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 460–487

```
462 Если (!RepProxy)
463   Завершает вызов без значения
465 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv_IndependentTick.GetIndex(ID);
467 Вызывает TIndependentTickReplicator_Server<ModelDef>::SetNumInputsPerSend(Settings.IndependentTickInputSendCount)
469 Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecvData = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx);
470 Записывает в ServerRecvData.TraceID значение ID.GetTraceID()
471 Записывает в ServerRecvData.InstanceIdx значение DataStore->Instances.GetIndex(ID)
472 Записывает в ServerRecvData.FramesIdx значение DataStore->Frames.GetIndex(ID)
473 Записывает в ServerRecvData.PendingFrame значение 0
474 Записывает в ServerRecvData.TotalSimTimeMS значение 0
475 Записывает в ServerRecvData.UnspentTimeMS значение 0.f
476 Записывает в ServerRecvData.LastConsumedFrame значение INDEX_NONE
477 Записывает в ServerRecvData.LastRecvFrame значение INDEX_NONE
479 Записывает в RepProxy->NetSerializeFunc значение [DataStore, ServerRecvIdx](const FNetSerializeParams& P) { npEnsure(P.Ar.IsLoading()); TServerRecvData_Independent<ModelDef>& ServerRecvData = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx); UE_NP_TRACE_SIM(ServerRecvData.TraceID); TIndependentTickReplicator_Server<ModelDef>::NetRecv(P, ServerRecvData, DataStore); }
```

<a id="sym-699727"></a>

## UNetworkPredictionWorldManager::BindServerNetRecv_Independent::__anonfd61d8df0402

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 480 · function

```
UNetworkPredictionWorldManager::BindServerNetRecv_Independent::__anonfd61d8df0402(const FNetSerializeParams& P)
```

Лямбда AST · строки 480–486

```
479 Захват лямбды — [DataStore, ServerRecvIdx]
481 Вызывает npEnsure(P.Ar.IsLoading())
482 Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecvData = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx);
484 Вызывает UE_NP_TRACE_SIM(ServerRecvData.TraceID)
485 Вызывает TIndependentTickReplicator_Server<ModelDef>::NetRecv(P, ServerRecvData, DataStore)
```

<a id="sym-699728"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 501 · function

```
void UNetworkPredictionWorldManager::BindClientNetRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 501–524

```
503 Если (!RepProxy)
504   Завершает вызов без значения
506 Вызывает TFixedTickReplicator_Server<ModelDef>::SetNumInputsPerSend(Settings.FixedTickInputSendCount)
508 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndex(ID);
509 Вызывает NpResizeAndSetBit(DataStore->ClientRecvBitMask, ClientRecvIdx, false)
511 Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
512 Вызывает InitClientRecvData<ModelDef>(ID, ClientRecvData, DataStore, NetRole)
514 Объявляет — FFixedTickState* TickState = &this->FixedTickState;
515 Записывает в RepProxy->NetSerializeFunc значение [DataStore, ClientRecvIdx, TickState](const FNetSerializeParams& P) { npEnsure(P.Ar.IsLoading()); DataStore->ClientRecvBitMask[ClientRecvIdx] = true; auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx); UE_NP_TRACE_SIM(ClientRecvData.TraceID); ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState); }
```

<a id="sym-699729"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Fixed::__anonfd61d8df0502

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 516 · function

```
UNetworkPredictionWorldManager::BindClientNetRecv_Fixed::__anonfd61d8df0502(const FNetSerializeParams& P)
```

Лямбда AST · строки 516–523

```
515 Захват лямбды — [DataStore, ClientRecvIdx, TickState]
517 Вызывает npEnsure(P.Ar.IsLoading())
518 Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение true
519 Объявляет — auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
521 Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
522 Вызывает ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState)
```

<a id="sym-699730"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Independent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 527 · function

```
void UNetworkPredictionWorldManager::BindClientNetRecv_Independent(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 527–550

```
529 Если (!RepProxy)
530   Завершает вызов без значения
532 Вызывает TIndependentTickReplicator_Server<ModelDef>::SetNumInputsPerSend(Settings.IndependentTickInputSendCount)
534 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndex(ID);
535 Вызывает NpResizeAndSetBit(DataStore->ClientRecvBitMask, ClientRecvIdx, false)
537 Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
538 Вызывает InitClientRecvData<ModelDef>(ID, ClientRecvData, DataStore, NetRole)
540 Объявляет — FVariableTickState* TickState = &this->VariableTickState;
541 Записывает в RepProxy->NetSerializeFunc значение [DataStore, ClientRecvIdx, TickState](const FNetSerializeParams& P) { npEnsure(P.Ar.IsLoading()); DataStore->ClientRecvBitMask[ClientRecvIdx] = true; auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx); UE_NP_TRACE_SIM(ClientRecvData.TraceID); ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState); }
```

<a id="sym-699731"></a>

## UNetworkPredictionWorldManager::BindClientNetRecv_Independent::__anonfd61d8df0602

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 542 · function

```
UNetworkPredictionWorldManager::BindClientNetRecv_Independent::__anonfd61d8df0602(const FNetSerializeParams& P)
```

Лямбда AST · строки 542–549

```
541 Захват лямбды — [DataStore, ClientRecvIdx, TickState]
543 Вызывает npEnsure(P.Ar.IsLoading())
544 Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение true
545 Объявляет — auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
547 Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
548 Вызывает ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState)
```

<a id="sym-699732"></a>

## UNetworkPredictionWorldManager::BindNetSend_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 566 · function

```
void UNetworkPredictionWorldManager::BindNetSend_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 566–579

```
568 Если (!RepProxy)
569   Завершает вызов без значения
572 Объявляет — FFixedTickState* TickState = &this->FixedTickState;
573 Записывает в RepProxy->NetSerializeFunc значение [ID, DataStore, TickState](const FNetSerializeParams& P) { npEnsure(P.Ar.IsSaving()); UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, TickState); }
```

<a id="sym-699733"></a>

## UNetworkPredictionWorldManager::BindNetSend_Fixed::__anonfd61d8df0702

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 574 · function

```
UNetworkPredictionWorldManager::BindNetSend_Fixed::__anonfd61d8df0702(const FNetSerializeParams& P)
```

Лямбда AST · строки 574–578

```
573 Захват лямбды — [ID, DataStore, TickState]
575 Вызывает npEnsure(P.Ar.IsSaving())
576 Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
577 Вызывает ReplicatorType::NetSend(P, ID, DataStore, TickState)
```

<a id="sym-699734"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentLocal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 582 · function

```
void UNetworkPredictionWorldManager::BindNetSend_IndependentLocal(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 582–595

```
584 Если (!RepProxy)
585   Завершает вызов без значения
588 Объявляет — FVariableTickState* TickState = &this->VariableTickState;
589 Записывает в RepProxy->NetSerializeFunc значение [ID, DataStore, TickState](const FNetSerializeParams& P) { npEnsure(P.Ar.IsSaving()); UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, TickState); }
```

<a id="sym-699735"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentLocal::__anonfd61d8df0802

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 590 · function

```
UNetworkPredictionWorldManager::BindNetSend_IndependentLocal::__anonfd61d8df0802(const FNetSerializeParams& P)
```

Лямбда AST · строки 590–594

```
589 Захват лямбды — [ID, DataStore, TickState]
591 Вызывает npEnsure(P.Ar.IsSaving())
592 Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
593 Вызывает ReplicatorType::NetSend(P, ID, DataStore, TickState)
```

<a id="sym-699736"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentRemote

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 598 · function

```
void UNetworkPredictionWorldManager::BindNetSend_IndependentRemote(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore)
```

AST · строки 598–612

```
600 Если (!RepProxy)
601   Завершает вызов без значения
604 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv_IndependentTick.GetIndex(ID);
605 Записывает в RepProxy->NetSerializeFunc значение [ID, this, DataStore, ServerRecvIdx](const FNetSerializeParams& P) { npEnsureSlow(P.Ar.IsSaving()); TServerRecvData_Independent<ModelDef>& ServerRecv = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx); UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, ServerRecv, &this->VariableTickState); }
```

<a id="sym-699737"></a>

## UNetworkPredictionWorldManager::BindNetSend_IndependentRemote::__anonfd61d8df0902

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 606 · function

```
UNetworkPredictionWorldManager::BindNetSend_IndependentRemote::__anonfd61d8df0902(const FNetSerializeParams& P)
```

Лямбда AST · строки 606–611

```
605 Захват лямбды — [ID, this, DataStore, ServerRecvIdx]
607 Вызывает npEnsureSlow(P.Ar.IsSaving())
608 Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecv = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx);
609 Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
610 Вызывает ReplicatorType::NetSend(P, ID, DataStore, ServerRecv, &this->VariableTickState)
```

<a id="sym-699738"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 621 · function

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 621–651

```
623 Если (!RepProxy)
625   Завершает вызов без значения
628 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndex(ID);
629 Вызывает NpResizeAndSetBit(DataStore->ClientRecvBitMask, ClientRecvIdx, false)
631 Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
632 Вызывает InitClientRecvData<ModelDef>(ID, ClientRecvData, DataStore, NetRole)
634 Объявляет — FFixedTickState* TickState = &this->FixedTickState;
635 Записывает в RepProxy->NetSerializeFunc значение [ID, DataStore, ClientRecvIdx, TickState](const FNetSerializeParams& P) { if (P.Ar.IsLoading()) // Receiving replay data { DataStore->ClientRecvBitMask[ClientRecvIdx] = true; auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx); UE_NP_TRACE_SIM(ClientRecvData.TraceID); ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState); } else // Sending replay data { UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, TickState); } }
```

<a id="sym-699739"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed::__anonfd61d8df0a02

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 636 · function

```
UNetworkPredictionWorldManager::BindReplayNetSendRecv_Fixed::__anonfd61d8df0a02(const FNetSerializeParams& P)
```

Лямбда AST · строки 636–650

```
635 Захват лямбды — [ID, DataStore, ClientRecvIdx, TickState]
637 Если (P.Ar.IsLoading())
639   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение true
640   Объявляет — auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
642   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
643   Вызывает ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState)
645 Иначе
647   Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
648   Вызывает ReplicatorType::NetSend(P, ID, DataStore, TickState)
```

<a id="sym-699740"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 655 · function

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 655–685

```
657 Если (!RepProxy)
659   Завершает вызов без значения
662 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndex(ID);
663 Вызывает NpResizeAndSetBit(DataStore->ClientRecvBitMask, ClientRecvIdx, false)
665 Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
666 Вызывает InitClientRecvData<ModelDef>(ID, ClientRecvData, DataStore, NetRole)
668 Объявляет — FVariableTickState* TickState = &this->VariableTickState;
669 Записывает в RepProxy->NetSerializeFunc значение [ID, DataStore, ClientRecvIdx, TickState](const FNetSerializeParams& P) { if (P.Ar.IsLoading()) // Receiving replay data { DataStore->ClientRecvBitMask[ClientRecvIdx] = true; auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx); UE_NP_TRACE_SIM(ClientRecvData.TraceID); ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState); } else // Sending replay data { UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, TickState); } }
```

<a id="sym-699741"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal::__anonfd61d8df0b02

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 670 · function

```
UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentLocal::__anonfd61d8df0b02(const FNetSerializeParams& P)
```

Лямбда AST · строки 670–684

```
669 Захват лямбды — [ID, DataStore, ClientRecvIdx, TickState]
671 Если (P.Ar.IsLoading())
673   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение true
674   Объявляет — auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
676   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
677   Вызывает ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState)
679 Иначе
681   Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
682   Вызывает ReplicatorType::NetSend(P, ID, DataStore, TickState)
```

<a id="sym-699742"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 689 · function

```
void UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote(FNetworkPredictionID ID,FReplicationProxy * RepProxy,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 689–723

```
691 Если (!RepProxy)
693   Завершает вызов без значения
696 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndex(ID);
697 Вызывает NpResizeAndSetBit(DataStore->ClientRecvBitMask, ClientRecvIdx, false)
699 Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
700 Вызывает InitClientRecvData<ModelDef>(ID, ClientRecvData, DataStore, NetRole)
702 Объявляет — FVariableTickState* TickState = &this->VariableTickState;
704 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv_IndependentTick.GetIndex(ID);
706 Записывает в RepProxy->NetSerializeFunc значение [ID, DataStore, ClientRecvIdx, TickState, ServerRecvIdx](const FNetSerializeParams& P) { if (P.Ar.IsLoading()) // Receiving replay data { DataStore->ClientRecvBitMask[ClientRecvIdx] = true; auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx); UE_NP_TRACE_SIM(ClientRecvData.TraceID); ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState); } else // Sending replay data { TServerRecvData_Independent<ModelDef>& ServerRecv = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx); UE_NP_TRACE_SIM(ID.GetTraceID()); ReplicatorType::NetSend(P, ID, DataStore, ServerRecv, TickState); } }
```

<a id="sym-699743"></a>

## UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote::__anonfd61d8df0c02

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 707 · function

```
UNetworkPredictionWorldManager::BindReplayNetSendRecv_IndependentRemote::__anonfd61d8df0c02(const FNetSerializeParams& P)
```

Лямбда AST · строки 707–722

```
706 Захват лямбды — [ID, DataStore, ClientRecvIdx, TickState, ServerRecvIdx]
708 Если (P.Ar.IsLoading())
710   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение true
711   Объявляет — auto& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
713   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
714   Вызывает ReplicatorType::NetRecv(P, ClientRecvData, DataStore, TickState)
716 Иначе
718   Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecv = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx);
719   Вызывает UE_NP_TRACE_SIM(ID.GetTraceID())
720   Вызывает ReplicatorType::NetSend(P, ID, DataStore, ServerRecv, TickState)
```

<a id="sym-699744"></a>

## UNetworkPredictionWorldManager::InitClientRecvData

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/NetworkPredictionWorldManager.h, строка 728 · function

```
void UNetworkPredictionWorldManager::InitClientRecvData(FNetworkPredictionID ID,TClientRecvData<ModelDef> & ClientRecvData,TModelDataStore<ModelDef> * DataStore,ENetRole NetRole)
```

AST · строки 728–734

```
730 Записывает в ClientRecvData.TraceID значение ID.GetTraceID()
731 Записывает в ClientRecvData.InstanceIdx значение DataStore->Instances.GetIndexChecked(ID)
732 Записывает в ClientRecvData.FramesIdx значение DataStore->Frames.GetIndexChecked(ID)
733 Записывает в ClientRecvData.NetRole значение NetRole
```

<a id="sym-699745"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceData.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(ENetworkPredictionService)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-699746"></a>

## TInstanceFrameState::TInstanceFrameState

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceData.h, строка 84 · function

```
TInstanceFrameState::TInstanceFrameState()
```

AST · строки 84–85

```
85 Инициализирует — : Buffer(64)
85 Пустое тело функции.
```

<a id="sym-699747"></a>

## TServerRecvData_Fixed::TServerRecvData_Fixed

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceData.h, строка 126 · function

```
TServerRecvData_Fixed::TServerRecvData_Fixed()
```

AST · строки 126–127

```
127 Инициализирует — : InputBuffer(32)
127 Пустое тело функции.
```

<a id="sym-699748"></a>

## TServerRecvData_Independent::TServerRecvData_Independent

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceData.h, строка 143 · function

```
TServerRecvData_Independent::TServerRecvData_Independent()
```

AST · строки 143–144

```
144 Инициализирует — : InputBuffer(16)
144 Пустое тело функции.
```

<a id="sym-699749"></a>

## TInstanceMap::FindOrAdd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 15 · function

```
T & TInstanceMap::FindOrAdd(const FNetworkPredictionID & ID)
```

Границы Ctags · строки 15–18

```
17 Возвращает Data[GetIndex(ID)]
```

<a id="sym-699750"></a>

## TInstanceMap::Find

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 20 · function

```
T * TInstanceMap::Find(const FNetworkPredictionID & ID)
```

AST · строки 20–29

```
22 Объявляет — FIndex* MappedIdx = Lookup.Find((int32)ID);
23 Если (MappedIdx)
25   Вызывает npEnsure(MappedIdx->idx != INDEX_NONE)
26   Возвращает &Data[MappedIdx->idx]
28 Возвращает nullptr
```

<a id="sym-699751"></a>

## TInstanceMap::Remove

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 31 · function

```
void TInstanceMap::Remove(const FNetworkPredictionID & ID)
```

AST · строки 31–39

```
33 Объявляет — FIndex RemovedIdx;
34 Если (Lookup.RemoveAndCopyValue((int32)ID, RemovedIdx))
36   Вызывает Data.RemoveAt(RemovedIdx.idx)
37   Записывает в LastFreeIndex значение FMath::Min(LastFreeIndex, RemovedIdx.idx)
```

<a id="sym-699752"></a>

## TInstanceMap::GetIndexChecked

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 41 · function

```
int32 TInstanceMap::GetIndexChecked(const FNetworkPredictionID & ID)
```

AST · строки 41–44

```
43 Возвращает Lookup.FindChecked((int32)ID).idx
```

<a id="sym-699753"></a>

## TInstanceMap::GetIndex

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 46 · function

```
int32 TInstanceMap::GetIndex(const FNetworkPredictionID & ID)
```

AST · строки 46–56

```
48 Объявляет — FIndex& MappedIdx = Lookup.FindOrAdd((int32)ID);
49 Если (MappedIdx.idx == INDEX_NONE)
51   Объявляет — FSparseArrayAllocationInfo AllocationInfo = Data.AddUninitializedAtLowestFreeIndex(LastFreeIndex);
52   Записывает в MappedIdx.idx значение AllocationInfo.Index
53   Операция — new (AllocationInfo.Pointer) T()
55 Возвращает MappedIdx.idx
```

<a id="sym-699754"></a>

## TInstanceMap::GetByIndexChecked

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 58 · function

```
T & TInstanceMap::GetByIndexChecked(int32 idx)
```

Границы Ctags · строки 58–62

```
60 Вызывает npCheckSlow(Data.IsValidIndex(idx))
61 Возвращает Data[idx]
```

<a id="sym-699755"></a>

## TStableInstanceMap::FindOrAdd

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 76 · function

```
T & TStableInstanceMap::FindOrAdd(const FNetworkPredictionID & ID)
```

Границы Ctags · строки 76–79

```
78 Возвращает Data[GetIndex(ID)].Get()
```

<a id="sym-699756"></a>

## TStableInstanceMap::Find

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 81 · function

```
T * TStableInstanceMap::Find(const FNetworkPredictionID & ID)
```

AST · строки 81–90

```
83 Объявляет — FIndex* MappedIdx = Lookup.Find((int32)ID);
84 Если (MappedIdx)
86   Вызывает npEnsure(MappedIdx->idx != INDEX_NONE)
87   Возвращает &Data[MappedIdx->idx].Get()
89 Возвращает nullptr
```

<a id="sym-699757"></a>

## TStableInstanceMap::Remove

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 92 · function

```
void TStableInstanceMap::Remove(const FNetworkPredictionID & ID)
```

AST · строки 92–100

```
94 Объявляет — FIndex RemovedIdx;
95 Если (Lookup.RemoveAndCopyValue((int32)ID, RemovedIdx))
97   Вызывает Data.RemoveAt(RemovedIdx.idx)
98   Записывает в LastFreeIndex значение FMath::Min(LastFreeIndex, RemovedIdx.idx)
```

<a id="sym-699758"></a>

## TStableInstanceMap::GetIndexChecked

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 102 · function

```
int32 TStableInstanceMap::GetIndexChecked(const FNetworkPredictionID & ID)
```

AST · строки 102–105

```
104 Возвращает Lookup.FindChecked((int32)ID).idx
```

<a id="sym-699759"></a>

## TStableInstanceMap::GetIndex

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 107 · function

```
int32 TStableInstanceMap::GetIndex(const FNetworkPredictionID & ID)
```

AST · строки 107–117

```
109 Объявляет — FIndex& MappedIdx = Lookup.FindOrAdd((int32)ID);
110 Если (MappedIdx.idx == INDEX_NONE)
112   Объявляет — FSparseArrayAllocationInfo AllocationInfo = Data.AddUninitializedAtLowestFreeIndex(LastFreeIndex);
113   Записывает в MappedIdx.idx значение AllocationInfo.Index
114   Операция — new (AllocationInfo.Pointer) TUniqueObj<T>()
116 Возвращает MappedIdx.idx
```

<a id="sym-699760"></a>

## TStableInstanceMap::GetByIndexChecked

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionInstanceMap.h, строка 119 · function

```
T & TStableInstanceMap::GetByIndexChecked(int32 idx)
```

Границы Ctags · строки 119–123

```
121 Вызывает npCheckSlow(Data.IsValidIndex(idx))
122 Возвращает Data[idx].Get()
```

<a id="sym-699761"></a>

## FNetworkPredictionServiceRegistry::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 81 · function

```
void FNetworkPredictionServiceRegistry::RegisterInstance(FNetworkPredictionID ID,TInstanceData<ModelDef> & InstanceData,ENetworkPredictionService ServiceMask)
```

AST · строки 81–108

```
84 Вызывает npEnsureSlow(EnumHasAnyFlags(ServiceMask, ENetworkPredictionService::ANY_FIXED) ^ EnumHasAnyFlags(ServiceMask, ENetworkPredictionService::ANY_INDEPENDENT))
85 Если (InstanceData.ServiceMask != ENetworkPredictionService::None)
88   Объявляет — const ENetworkPredictionService UnregisterMask = InstanceData.ServiceMask & ~(ServiceMask);
89   Объявляет — const ENetworkPredictionService RegisterMask = ServiceMask & ~(InstanceData.ServiceMask);
91   Вызывает UnregisterInstance_Internal<ModelDef>(ID, UnregisterMask)
93   Вызывает ForEachService<ModelDef>(RegisterMask, [ID](auto Ptr) { Ptr->RegisterInstance(ID); })
98 Иначе
101   Вызывает ForEachService<ModelDef>(ServiceMask, [ID](auto Ptr) { Ptr->RegisterInstance(ID); })
107 Записывает в InstanceData.ServiceMask значение ServiceMask
```

<a id="sym-699762"></a>

## FNetworkPredictionServiceRegistry::RegisterInstance::__anona2f33d790102

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 94 · function

```
FNetworkPredictionServiceRegistry::RegisterInstance::__anona2f33d790102(auto Ptr)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [ID]
95 Вызывает Ptr->RegisterInstance(ID)
```

<a id="sym-699763"></a>

## FNetworkPredictionServiceRegistry::RegisterInstance::__anona2f33d790202

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 102 · function

```
FNetworkPredictionServiceRegistry::RegisterInstance::__anona2f33d790202(auto Ptr)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [ID]
103 Вызывает Ptr->RegisterInstance(ID)
```

<a id="sym-699764"></a>

## FNetworkPredictionServiceRegistry::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 111 · function

```
void FNetworkPredictionServiceRegistry::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 111–119

```
113 Объявляет — TModelDataStore<ModelDef>* DataStore = GetDataStore<ModelDef>();
114 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.FindOrAdd(ID);
115 Объявляет — const ENetworkPredictionService Mask = ENetworkPredictionService::None;
117 Вызывает UnregisterInstance_Internal<ModelDef>(ID, InstanceData.ServiceMask)
118 Записывает в InstanceData.ServiceMask значение ENetworkPredictionService::None
```

<a id="sym-699765"></a>

## FNetworkPredictionServiceRegistry::GetDataStore

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 126 · function

```
TModelDataStore<ModelDef> * FNetworkPredictionServiceRegistry::GetDataStore()
```

AST · строки 126–147

```
128 Вызывает npEnsureMsgf(ModelDef::ID > 0, TEXT("ModelDef %s has invalid ID assigned. Could be missing NP_MODEL_REGISTER."), ModelDef::GetName())
130 Операция — struct FThisDataStore : IDataStore { TModelDataStore<ModelDef> Self; }
135 Если (DataStoreArray.IsValidIndex(ModelDef::ID) == false)
137   Вызывает DataStoreArray.SetNum(ModelDef::ID+1)
140 Объявляет — TUniquePtr<IDataStore>& Item = DataStoreArray[ModelDef::ID];
141 Если (Item.IsValid() == false)
143   Записывает в Item значение MakeUnique<FThisDataStore>()
146 Возвращает &((FThisDataStore*)Item.Get())->Self
```

<a id="sym-699766"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 165 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(ServerRPC,IServerRPCService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

Комментарий исходника

```
Declares generic storage for the service type: TServiceStorage<InterfaceType>
```

<a id="sym-699767"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 167 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedRollback,IFixedRollbackService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699768"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 168 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedInterpolate,IFixedInterpolateService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699769"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 169 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedInputLocal,IInputService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699770"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 170 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedInputRemote,IInputService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699771"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 171 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedTick,ILocalTickService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699772"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 172 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedFinalize,IFinalizeService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699773"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 173 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(FixedSmoothing,IFixedSmoothingService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699774"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 175 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentRollback,IIndependentRollbackService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699775"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 176 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentInterpolate,IIndependentInterpolateService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699776"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 177 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentLocalInput,IInputService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699777"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 178 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentLocalTick,ILocalTickService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699778"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 179 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentRemoteTick,IRemoteIndependentTickService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699779"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 180 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentLocalFinalize,IFinalizeService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699780"></a>

## FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 181 · prototype

```
FNetworkPredictionServiceRegistry::NP_DECLARE_SERVICE(IndependentRemoteFinalize,IRemoteFinalizeService)
```

[Одноимённые определения макроса](macros.md#macro-1584)

<a id="sym-699781"></a>

## FNetworkPredictionServiceRegistry::ForEachService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 186 · function

```
void FNetworkPredictionServiceRegistry::ForEachService(ENetworkPredictionService Mask,const FuncRefType & Func)
```

AST · строки 186–211

```
189 Вызывает NP_DEFINE_SERVICE_CALL(ServerRPC, TServerRPCService)
191 Если (EnumHasAnyFlags(Mask, ENetworkPredictionService::ANY_FIXED))
193   Вызывает NP_DEFINE_SERVICE_CALL(FixedRollback, TFixedRollbackService)
194   Вызывает NP_DEFINE_SERVICE_CALL(FixedInterpolate, TFixedInterpolateService)
195   Вызывает NP_DEFINE_SERVICE_CALL(FixedInputLocal, TLocalInputService)
196   Вызывает NP_DEFINE_SERVICE_CALL(FixedInputRemote, TRemoteInputService)
197   Вызывает NP_DEFINE_SERVICE_CALL(FixedTick, TLocalTickService)
198   Вызывает NP_DEFINE_SERVICE_CALL(FixedFinalize, TFinalizeService)
199   Вызывает NP_DEFINE_SERVICE_CALL(FixedSmoothing, TFixedSmoothingService)
201 Иначе
201   Если (EnumHasAnyFlags(Mask, ENetworkPredictionService::ANY_INDEPENDENT))
203     Вызывает NP_DEFINE_SERVICE_CALL(IndependentRollback, TIndependentRollbackService)
204     Вызывает NP_DEFINE_SERVICE_CALL(IndependentInterpolate, TIndependentInterpolateService)
205     Вызывает NP_DEFINE_SERVICE_CALL(IndependentLocalInput, TLocalInputService)
206     Вызывает NP_DEFINE_SERVICE_CALL(IndependentLocalTick, TLocalTickService)
207     Вызывает NP_DEFINE_SERVICE_CALL(IndependentRemoteTick, TRemoteIndependentTickService)
208     Вызывает NP_DEFINE_SERVICE_CALL(IndependentLocalFinalize, TFinalizeService)
209     Вызывает NP_DEFINE_SERVICE_CALL(IndependentRemoteFinalize, TRemoteFinalizeService)
```

<a id="sym-699782"></a>

## FNetworkPredictionServiceRegistry::ConditionalCallFuncOnService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 214 · function

```
void FNetworkPredictionServiceRegistry::ConditionalCallFuncOnService(ServiceStorageType & ServiceStorage,const FuncRefType & Func,ENetworkPredictionService Mask)
```

AST · строки 214–235

```
216 Операция — using ModelDef = typename ServiceType::ModelDef;
217 Если (EnumHasAllFlags(Mask, ServiceMask))
220   Если (ServiceStorage.Array.IsValidIndex(ModelDef::ID) == false)
222     Объявляет — FSparseArrayAllocationInfo AllocationInfo = ServiceStorage.Array.InsertUninitialized(ModelDef::ID);
223     Операция — new (AllocationInfo.Pointer) TUniquePtr<typename ServiceStorageType::ServiceInterface>()
227   Объявляет — auto& Ptr = ServiceStorage.Array[ModelDef::ID];
228   Если (Ptr.IsValid() == false)
230     Записывает в Ptr значение MakeUnique<ServiceType>(GetDataStore<ModelDef>())
233   Вызывает Func((ServiceType*)Ptr.Get())
```

<a id="sym-699783"></a>

## FNetworkPredictionServiceRegistry::GetService_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 238 · function

```
ServiceType * FNetworkPredictionServiceRegistry::GetService_Internal(ArrayType & Array)
```

AST · строки 238–250

```
240 Операция — using ModelDef = typename ServiceType::ModelDef;
241 Если (Array.IsValidIndex(ModelDef::ID) == false)
243   Объявляет — FSparseArrayAllocationInfo AllocationInfo = Array.InsertUninitialized(ModelDef::ID);
244   Операция — new (AllocationInfo.Pointer) TUniquePtr<ServiceType>(new ServiceType(GetDataStore<ModelDef>()))
247 Объявляет — auto& Item = Array[ModelDef::ID];
248 Вызывает npCheckf(Item.IsValid(), TEXT("Service not initialized"))
249 Возвращает (ServiceType*)Item.Get()
```

<a id="sym-699784"></a>

## FNetworkPredictionServiceRegistry::UnregisterInstance_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 253 · function

```
void FNetworkPredictionServiceRegistry::UnregisterInstance_Internal(FNetworkPredictionID ID,ENetworkPredictionService ServiceMask)
```

AST · строки 253–259

```
255 Вызывает ForEachService<ModelDef>(ServiceMask, [ID](auto Ptr) { Ptr->UnregisterInstance(ID); })
```

<a id="sym-699785"></a>

## FNetworkPredictionServiceRegistry::UnregisterInstance_Internal::__anona2f33d790302

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 256 · function

```
FNetworkPredictionServiceRegistry::UnregisterInstance_Internal::__anona2f33d790302(auto Ptr)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [ID]
257 Вызывает Ptr->UnregisterInstance(ID)
```

<a id="sym-699786"></a>

## FNetworkPredictionServiceRegistry::IDataStore::~IDataStore

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionServiceRegistry.h, строка 263 · prototype

```
FNetworkPredictionServiceRegistry::IDataStore::~IDataStore()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699787"></a>

## IFinalizeService::~IFinalizeService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 13 · prototype

```
IFinalizeService::~IFinalizeService()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699788"></a>

## IFinalizeService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 14 · prototype

```
void IFinalizeService::FinalizeFrame(float DeltaTimeSeconds,const int32 SimFrame,const int32 SimTimeMS,const int32 FixedStepMS)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699789"></a>

## TFinalizeService::TFinalizeService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 29 · function

```
TFinalizeService::TFinalizeService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 29–30

```
30 Инициализирует — : DataStore(InDataStore)
30 Пустое тело функции.
```

<a id="sym-699790"></a>

## TFinalizeService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 32 · function

```
void TFinalizeService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 32–36

```
34 Объявляет — const int32 InstanceIdx = DataStore->Instances.GetIndex(ID);
35 Вызывает NpResizeAndSetBit(FinalizeBitArray, InstanceIdx)
```

<a id="sym-699791"></a>

## TFinalizeService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 38 · function

```
void TFinalizeService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 38–42

```
40 Объявляет — const int32 InstanceIdx = DataStore->Instances.GetIndex(ID);
41 Записывает в FinalizeBitArray[InstanceIdx] значение false
```

<a id="sym-699792"></a>

## TFinalizeService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 44 · function

```
void TFinalizeService::FinalizeFrame(float DeltaTimeSeconds,const int32 ServerSimFrame,const int32 SimTimeMS,const int32 FixedStepMS)
```

AST · строки 44–62

```
46 Цикл — for (TConstSetBitIterator<> BitIt(FinalizeBitArray); BitIt; ++BitIt)
48   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(BitIt.GetIndex());
50   Вызывает npCheckSlow(InstanceData.Info.View)
51   Вызывает npCheckSlow(InstanceData.Info.View->PendingSyncState && InstanceData.Info.View->PendingAuxState)
53   Объявляет — SyncType* SyncState = (SyncType*)InstanceData.Info.View->PendingSyncState;
54   Объявляет — AuxType* AuxState = (AuxType*)InstanceData.Info.View->PendingAuxState;
56   Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, SyncState, AuxState)
60   Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, ServerSimFrame, SimTimeMS, FixedStepMS)
```

<a id="sym-699793"></a>

## IRemoteFinalizeService::~IRemoteFinalizeService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 76 · prototype

```
IRemoteFinalizeService::~IRemoteFinalizeService()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699794"></a>

## IRemoteFinalizeService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 77 · prototype

```
void IRemoteFinalizeService::FinalizeFrame(float DeltaTimeSeconds)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699795"></a>

## TRemoteFinalizeService::TRemoteFinalizeService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 92 · function

```
TRemoteFinalizeService::TRemoteFinalizeService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 92–93

```
93 Инициализирует — : DataStore(InDataStore)
93 Пустое тело функции.
```

<a id="sym-699796"></a>

## TRemoteFinalizeService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 95 · function

```
void TRemoteFinalizeService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 95–99

```
97 Объявляет — const int32 InstanceIdx = DataStore->ServerRecv_IndependentTick.GetIndex(ID);
98 Вызывает NpResizeAndSetBit(FinalizeBitArray, InstanceIdx)
```

<a id="sym-699797"></a>

## TRemoteFinalizeService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 101 · function

```
void TRemoteFinalizeService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 101–105

```
103 Объявляет — const int32 InstanceIdx = DataStore->ServerRecv_IndependentTick.GetIndex(ID);
104 Записывает в FinalizeBitArray[InstanceIdx] значение false
```

<a id="sym-699798"></a>

## TRemoteFinalizeService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Finalize.inl, строка 107 · function

```
void TRemoteFinalizeService::FinalizeFrame(float DeltaTimeSeconds)
```

AST · строки 107–126

```
109 Цикл — for (TConstSetBitIterator<> BitIt(FinalizeBitArray); BitIt; ++BitIt)
111   Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecvData = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(BitIt.GetIndex());
112   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ServerRecvData.InstanceIdx);
114   Вызывает npCheckSlow(InstanceData.Info.View)
115   Вызывает npCheckSlow(InstanceData.Info.View->PendingSyncState && InstanceData.Info.View->PendingAuxState)
117   Объявляет — SyncType* SyncState = (SyncType*)InstanceData.Info.View->PendingSyncState;
118   Объявляет — AuxType* AuxState = (AuxType*)InstanceData.Info.View->PendingAuxState;
120   Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, SyncState, AuxState)
124   Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, ServerRecvData.PendingFrame, ServerRecvData.TotalSimTimeMS, 0)
```

<a id="sym-699799"></a>

## IInputService::~IInputService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 14 · prototype

```
IInputService::~IInputService()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699800"></a>

## IInputService::ProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 15 · prototype

```
void IInputService::ProduceInput(int32 DeltaTimeMS)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699801"></a>

## TLocalInputService::TLocalInputService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 31 · function

```
TLocalInputService::TLocalInputService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 31–32

```
32 Инициализирует — : DataStore(InDataStore)
32 Пустое тело функции.
```

<a id="sym-699802"></a>

## TLocalInputService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 34 · function

```
void TLocalInputService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 34–42

```
36 Вызывает npCheckfSlow(!std::is_void_v<InputType>, TEXT("ModelDef %s with null InputCmd type was registered for local input service."), ModelDef::GetName())
38 Объявляет — TInstanceData<ModelDef>* InstanceData = DataStore->Instances.Find(ID);
39 Вызывает npCheckSlow(InstanceData)
41 Вызывает InstanceMap.Add((int32)ID, FInstance{ID.GetTraceID(), InstanceData->Info.View, InstanceData->Info.Driver})
```

<a id="sym-699803"></a>

## TLocalInputService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 44 · function

```
void TLocalInputService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 44–47

```
46 Вызывает InstanceMap.Remove((int32)ID)
```

<a id="sym-699804"></a>

## TLocalInputService::ProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 49 · function

```
void TLocalInputService::ProduceInput(int32 DeltaTimeMS)
```

AST · строки 49–64

```
51 Перебор — for (auto& MapIt : InstanceMap)
53   Объявляет — FInstance& Instance = MapIt.Value;
55   Вызывает npCheckSlow(Instance.Driver)
56   Вызывает npCheckSlow(Instance.View)
57   Вызывает npCheckSlow(Instance.View->PendingInputCmd)
59   Вызывает FNetworkPredictionDriver<ModelDef>::ProduceInput(Instance.Driver, DeltaTimeMS, (InputType*)Instance.View->PendingInputCmd)
61   Вызывает UE_NP_TRACE_PRODUCE_INPUT(Instance.TraceID)
62   Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, (InputType*)Instance.View->PendingInputCmd)
```

<a id="sym-699805"></a>

## TRemoteInputService::TRemoteInputService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 90 · function

```
TRemoteInputService::TRemoteInputService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 90–91

```
91 Инициализирует — : DataStore(InDataStore)
91 Пустое тело функции.
```

<a id="sym-699806"></a>

## TRemoteInputService::SetMaxFaultLimit

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 93 · function

```
void TRemoteInputService::SetMaxFaultLimit(int32 InMaxFaultLimit)
```

Выполняет присваивание MaxFaultLimit из InMaxFaultLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в MaxFaultLimit значение InMaxFaultLimit
```

<a id="sym-699807"></a>

## TRemoteInputService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 98 · function

```
void TRemoteInputService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 98–105

```
100 Объявляет — TInstanceData<ModelDef>* InstanceData = DataStore->Instances.Find(ID);
101 Вызывает npCheckSlow(InstanceData)
103 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv.GetIndex(ID);
104 Вызывает InstanceMap.Add((int32)ID, FInstance{ID.GetTraceID(), InstanceData->Info.View, ServerRecvIdx})
```

<a id="sym-699808"></a>

## TRemoteInputService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 107 · function

```
void TRemoteInputService::UnregisterInstance(FNetworkPredictionID ID)
```

Передаёт управление InstanceMap.Remove с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает InstanceMap.Remove(ID)
```

<a id="sym-699809"></a>

## TRemoteInputService::ProduceInput

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Input.inl, строка 112 · function

```
void TRemoteInputService::ProduceInput(int32 DeltaTimeMS)
```

AST · строки 112–173

```
114 Перебор — for (auto& MapIt : InstanceMap)
116   Объявляет — FInstance& Remote = MapIt.Value;
118   Вызывает npCheckSlow(Remote.View)
119   Вызывает npCheckSlow(Remote.View->PendingInputCmd)
120   Вызывает npCheckSlow(Remote.View->PendingFrame >= 0)
122   Вызывает UE_NP_TRACE_PRODUCE_INPUT(Remote.TraceID)
123   Вызывает UE_NP_TRACE_PUSH_INPUT_FRAME(Remote.View->PendingFrame)
125   Объявляет — TServerRecvData_Fixed<ModelDef>& ServerRecvData = DataStore->ServerRecv.GetByIndexChecked(Remote.ServerRecvIdx);
126   Если (ServerRecvData.LastRecvFrame == INDEX_NONE)
129     Переходит к следующей итерации — continue;
132   Объявляет — const int32 NumBufferedInputCmds = ServerRecvData.LastRecvFrame - ServerRecvData.LastConsumedFrame;
135   Если (NumBufferedInputCmds >= ServerRecvData.InputBuffer.Capacity())
137     Вызывает UE_NP_TRACE_SYSTEM_FAULT("[Remote.Input] overflow %d %d -> %d", ServerRecvData.LastRecvFrame, ServerRecvData.LastConsumedFrame, ServerRecvData.LastRecvFrame - ServerRecvData.LastConsumedFrame)
138     Записывает в ServerRecvData.LastConsumedFrame значение ServerRecvData.LastRecvFrame - ServerRecvData.InputBuffer.Capacity() + 1
142   Если (Remote.bFault)
144     Если (NumBufferedInputCmds < Remote.FaultLimit)
148       Вызывает UE_NP_TRACE_BUFFERED_INPUT(NumBufferedInputCmds, true)
149       Переходит к следующей итерации — continue;
152     Вызывает UE_NP_TRACE_SYSTEM_FAULT("[Remote.Input] Recovered from Fault. FaultLimit now: %d", Remote.FaultLimit)
153     Записывает в Remote.bFault значение false
155   Иначе
155     Если (NumBufferedInputCmds == 0)
159       Записывает в Remote.bFault значение true
160       Записывает в Remote.FaultLimit значение FMath::Min(Remote.FaultLimit + 1, FMath::Min(MaxFaultLimit, ServerRecvData.InputBuffer.Capacity()))
162       Вызывает UE_NP_TRACE_SYSTEM_FAULT("[Remote.Input] New Fault. No cmds to process. New FaultLimit=%d", Remote.FaultLimit)
163       Вызывает UE_NP_TRACE_BUFFERED_INPUT(0, true)
164       Переходит к следующей итерации — continue;
168   Вызывает ServerRecvData.InputBuffer[++ServerRecvData.LastConsumedFrame].CopyTo((InputType*)Remote.View->PendingInputCmd)
170   Вызывает UE_NP_TRACE_BUFFERED_INPUT(NumBufferedInputCmds, false)
171   Вызывает UE_NP_TRACE_USER_STATE_INPUT(ModelDef, (InputType*)Remote.View->PendingInputCmd)
```

<a id="sym-699810"></a>

## IFixedInterpolateService::~IFixedInterpolateService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 56 · prototype

```
IFixedInterpolateService::~IFixedInterpolateService()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699811"></a>

## IFixedInterpolateService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 57 · prototype

```
void IFixedInterpolateService::Reconcile(const FFixedTickState * TickState)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699812"></a>

## IFixedInterpolateService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 58 · prototype

```
void IFixedInterpolateService::FinalizeFrame(float DeltaTimeSeconds,const FFixedTickState * TickState)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699813"></a>

## TFixedInterpolateService::TFixedInterpolateService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 72 · function

```
TFixedInterpolateService::TFixedInterpolateService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 72–73

```
73 Инициализирует — : DataStore(InDataStore)
73 Пустое тело функции.
```

<a id="sym-699814"></a>

## TFixedInterpolateService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 75 · function

```
void TFixedInterpolateService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 75–90

```
77 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
78 Вызывает NpResizeAndSetBit(ClientRecvBitMask, ClientRecvIdx)
80 Объявляет — const int32 InstanceDataIdx = DataStore->Instances.GetIndexChecked(ID);
81 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InstanceDataIdx);
84 Объявляет — FSparseArrayAllocationInfo AllocInfo = Instances.InsertUninitialized(ClientRecvIdx);
85 Операция — new (AllocInfo.Pointer) FInstance(ID.GetTraceID(), InstanceDataIdx, DataStore->Frames.GetIndexChecked(ID))
88 Объявляет — FInstance* InternalInstance = (FInstance*)AllocInfo.Pointer;
89 Вызывает InstanceData.Info.View->UpdatePresentationView(InternalInstance->SyncState, InternalInstance->AuxState)
```

<a id="sym-699815"></a>

## TFixedInterpolateService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 92 · function

```
void TFixedInterpolateService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 92–109

```
94 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
96 Объявляет — const TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
97 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
98 Вызывает InstanceData.Info.View->ClearPresentationView()
100 Объявляет — FInstance& InterpolationData = Instances[ClientRecvIdx];
101 Если (InterpolationData.bTwoValidFrames == false)
104   Вызывает FNetworkPredictionDriver<ModelDef>::SetHiddenForInterpolation(InstanceData.Info.Driver, false)
107 Записывает в ClientRecvBitMask[ClientRecvIdx] значение false
108 Вызывает Instances.RemoveAt(ClientRecvIdx)
```

<a id="sym-699816"></a>

## TFixedInterpolateService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 111 · function

```
void TFixedInterpolateService::Reconcile(const FFixedTickState * TickState)
```

AST · строки 111–192

```
113 Объявляет — const int32 FixedStepMS = TickState->FixedStepMS;
114 Объявляет — const int32 FromFrame = TickState->Interpolation.ToFrame-1;
115 Объявляет — const int32 ToFrame = TickState->Interpolation.ToFrame;
117 Вызывает npCheckSlow(ToFrame != INDEX_NONE)
120 Вызывает NpResizeBitArray(ClientRecvBitMask, DataStore->ClientRecvBitMask.Num())
122 Цикл — for (TConstDualSetBitIterator<FDefaultBitArrayAllocator,FDefaultBitArrayAllocator> BitIt(ClientRecvBitMask, DataStore->ClientRecvBitMask); BitIt; ++BitIt)
124   Объявляет — const int32 ClientRecvIdx = BitIt.GetIndex();
125   Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
126   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
128   Объявляет — const int32 LocalFrame = ClientRecvData.ServerFrame;
129   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& LocalFrameData = Frames.Buffer[LocalFrame];
131   Вызывает npEnsure(ToFrame == INDEX_NONE || LocalFrame - ToFrame < Frames.Buffer.Capacity())
133   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
136   Записывает в LocalFrameData.SyncState значение ClientRecvData.SyncState
137   Записывает в LocalFrameData.AuxState значение ClientRecvData.AuxState
139   Объявляет — FInstance& InterpolationData = Instances[ClientRecvIdx];
141   Если (InterpolationData.bTwoValidFrames == false)
143     Если (InterpolationData.LastWrittenFrame != INDEX_NONE)
145       Записывает в InterpolationData.bTwoValidFrames значение true
146       Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InterpolationData.InstanceIdx);
147       Вызывает FNetworkPredictionDriver<ModelDef>::SetHiddenForInterpolation(InstanceData.Info.Driver, false)
149     Иначе
151       Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InterpolationData.InstanceIdx);
152       Вызывает FNetworkPredictionDriver<ModelDef>::SetHiddenForInterpolation(InstanceData.Info.Driver, true)
157   Если (ToFrame != INDEX_NONE)
159     Объявляет — const int32 StartFrame = FMath::Max(FromFrame, InterpolationData.LastWrittenFrame+1);
160     Объявляет — const int32 EndFrame = LocalFrame;
162     Объявляет — const bool bLastWrittenFrameValid = InterpolationData.LastWrittenFrame != INDEX_NONE && InterpolationData.LastWrittenFrame > (LocalFrame - Frames.Buffer.Capacity());
163     Объявляет — const int32 GapFromFrame = bLastWrittenFrameValid ? InterpolationData.LastWrittenFrame : LocalFrame;
164     Объявляет — const int32 GapToFrame = LocalFrame;
166     Вызывает npEnsureMsgfSlow(StartFrame - EndFrame <= Frames.Buffer.Capacity(), TEXT("Gap longer than expected. StartFrame: %d. EndFrame: %d (%d)"), StartFrame, EndFrame, StartFrame - EndFrame)
168     Цикл — for (int32 Frame = StartFrame; Frame < EndFrame; ++Frame)
170       Если (GapFromFrame < Frame)
173         Вызывает Interpolate(GapFromFrame, GapToFrame, Frame, Frames, InterpolationData, FixedStepMS)
175       Иначе
178         Вызывает CopyFrameData(GapToFrame, Frame, Frames, InterpolationData)
181       Записывает в InterpolationData.LastWrittenFrame значение Frame
182       Вызывает npEnsureSlow(InterpolationData.LastWrittenFrame >= 0)
186   Записывает в InterpolationData.LastWrittenFrame значение LocalFrame
187   Вызывает npEnsureSlow(InterpolationData.LastWrittenFrame >= 0)
190   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение false
```

<a id="sym-699817"></a>

## TFixedInterpolateService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 194 · function

```
void TFixedInterpolateService::FinalizeFrame(float DeltaTimeSeconds,const FFixedTickState * TickState)
```

AST · строки 194–274

```
196 Объявляет — const int32 FromFrame = TickState->Interpolation.ToFrame-1;
197 Объявляет — const int32 ToFrame = TickState->Interpolation.ToFrame;
198 Объявляет — const float PCT = TickState->Interpolation.PCT;
199 Объявляет — const int32 InterpolatedTimeMS = TickState->Interpolation.InterpolatedTimeMS;
201 Вызывает npEnsureSlow(FromFrame > INDEX_NONE)
202 Вызывает npEnsureSlow(ToFrame > FromFrame)
204 Если ( NetworkPredictionCVars::DisableInterpolation() > 0)
206   Цикл — for (TConstSetBitIterator<> BitIt(ClientRecvBitMask); BitIt; ++BitIt)
208     Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(BitIt.GetIndex());
209     Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
210     Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
212     Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, ClientRecvData.SyncState, ClientRecvData.AuxState)
214     Вызывает InstanceData.Info.View->UpdateView(ToFrame, ClientRecvData.SimTimeMS, &Frames.Buffer[TickState->PendingFrame].InputCmd, &ClientRecvData.SyncState, &ClientRecvData.AuxState)
217     Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, ClientRecvData.ServerFrame, ClientRecvData.SimTimeMS, 0)
220   Завершает вызов без значения
225 Перебор — for (auto& It : Instances)
227   Объявляет — FInstance& Instance = It;
228   Вызывает UE_NP_TRACE_SIM(Instance.TraceID)
230   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(Instance.FramesIdx);
233   Если (Instance.LastWrittenFrame < ToFrame)
235     Если (Instance.LastWrittenFrame == INDEX_NONE)
237       Вызывает UE_NP_TRACE_SYSTEM_FAULT("No valid frames for interpolation. LastWrittenFrame: %d. ToFrame: %d", Instance.LastWrittenFrame, ToFrame)
238       Переходит к следующей итерации — continue;
241     Вызывает UE_NP_TRACE_SYSTEM_FAULT("Invalid interpolation frames. Copying old content forward. LastWrittenFrame: %d. ToFrame: %d", Instance.LastWrittenFrame, ToFrame)
242     Если (Instance.LastWrittenFrame < FromFrame)
244       Вызывает CopyFrameData(Instance.LastWrittenFrame, FromFrame, Frames, Instance)
247     Вызывает CopyFrameData(Instance.LastWrittenFrame, ToFrame, Frames, Instance)
249     Записывает в Instance.LastWrittenFrame значение ToFrame
250     Вызывает npEnsureSlow(Instance.LastWrittenFrame >= 0)
255   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& FromFrameData = Frames.Buffer[FromFrame];
256   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& ToFrameData = Frames.Buffer[ToFrame];
258   Вызывает FNetworkPredictionDriver<ModelDef>::Interpolate(SyncAuxType{FromFrameData.SyncState, FromFrameData.AuxState}, SyncAuxType{ToFrameData.SyncState, ToFrameData.AuxState}, PCT, Instance.SyncState, Instance.AuxState)
262   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(Instance.InstanceIdx);
263   Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, Instance.SyncState, Instance.AuxState)
269   Вызывает InstanceData.Info.View->UpdateView(ToFrame, InterpolatedTimeMS, &Frames.Buffer[TickState->PendingFrame].InputCmd, ToFrameData.SyncState, ToFrameData.AuxState)
271   Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, FromFrame, InterpolatedTimeMS, 0)
```

<a id="sym-699818"></a>

## TFixedInterpolateService::FInstance::FInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 280 · function

```
TFixedInterpolateService::FInstance::FInstance(int32 InTraceID,int32 InInstanceIdx,int32 InFramesIdx)
```

AST · строки 280–281

```
281 Инициализирует — : TraceID(InTraceID), InstanceIdx(InInstanceIdx), FramesIdx(InFramesIdx)
281 Пустое тело функции.
```

<a id="sym-699819"></a>

## TFixedInterpolateService::CopyFrameData

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 301 · function

```
void TFixedInterpolateService::CopyFrameData(int32 SourceFrame,int32 DestFrame,TInstanceFrameState<ModelDef> & Frames,FInstance & Instance)
```

AST · строки 301–308

```
303 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& SourceFrameData = Frames.Buffer[SourceFrame];
304 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& DestFrameData = Frames.Buffer[DestFrame];
306 Записывает в DestFrameData.SyncState значение SourceFrameData.SyncState
307 Записывает в DestFrameData.AuxState значение SourceFrameData.AuxState
```

<a id="sym-699820"></a>

## TFixedInterpolateService::Interpolate

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 310 · function

```
void TFixedInterpolateService::Interpolate(const int32 FromSourceFrame,const int32 ToSourceFrame,const int32 DestFrame,TInstanceFrameState<ModelDef> & Frames,FInstance & Instance,const int32 FixedStepMS)
```

AST · строки 310–332

```
312 Вызывает npEnsureSlow(FromSourceFrame < ToSourceFrame)
313 Вызывает npEnsureSlow(FromSourceFrame < DestFrame)
314 Вызывает npEnsureSlow(DestFrame < ToSourceFrame)
316 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& FromFrameData = Frames.Buffer[FromSourceFrame];
317 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& ToFrameData = Frames.Buffer[ToSourceFrame];
318 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& DestFrameData = Frames.Buffer[DestFrame];
320 Объявляет — const int32 FromMS = FromSourceFrame * FixedStepMS;
321 Объявляет — const int32 ToMS = ToSourceFrame * FixedStepMS;
322 Объявляет — const int32 DestMS = DestFrame * FixedStepMS;
324 Объявляет — const int32 SpreadMS = ToMS - FromMS;
325 Объявляет — const int32 InterpolateMS = DestMS - FromMS;
327 Вызывает npCheckSlow(SpreadMS != 0)
328 Объявляет — const float PCT = (float)InterpolateMS/(float)SpreadMS;
330 Вызывает FNetworkPredictionDriver<ModelDef>::Interpolate(SyncAuxType{FromFrameData.SyncState, FromFrameData.AuxState}, SyncAuxType{ToFrameData.SyncState, ToFrameData.AuxState}, PCT, DestFrameData.SyncState, DestFrameData.AuxState)
```

<a id="sym-699821"></a>

## IIndependentInterpolateService::~IIndependentInterpolateService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 353 · prototype

```
IIndependentInterpolateService::~IIndependentInterpolateService()
```

Явное объявление · строки 353–353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699822"></a>

## IIndependentInterpolateService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 354 · prototype

```
void IIndependentInterpolateService::Reconcile(const FVariableTickState * TickState)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699823"></a>

## IIndependentInterpolateService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 355 · prototype

```
void IIndependentInterpolateService::FinalizeFrame(float DeltaTimeSeconds,const FVariableTickState * TickState)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699824"></a>

## TIndependentInterpolateService::TIndependentInterpolateService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 370 · function

```
TIndependentInterpolateService::TIndependentInterpolateService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 370–371

```
371 Инициализирует — : DataStore(InDataStore)
371 Пустое тело функции.
```

<a id="sym-699825"></a>

## TIndependentInterpolateService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 373 · function

```
void TIndependentInterpolateService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 373–387

```
375 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
376 Вызывает NpResizeAndSetBit(ClientRecvBitMask, ClientRecvIdx)
378 Объявляет — const int32 InstanceDataIdx = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx).InstanceIdx;
380 Объявляет — FSparseArrayAllocationInfo AllocInfo = Instances.InsertUninitialized(ClientRecvIdx);
381 Операция — new (AllocInfo.Pointer) FInstance(ID.GetTraceID(), InstanceDataIdx)
383 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InstanceDataIdx);
384 Объявляет — FInstance* InternalInstance = (FInstance*)AllocInfo.Pointer;
386 Вызывает InstanceData.Info.View->UpdatePresentationView(InternalInstance->SyncState, InternalInstance->AuxState)
```

<a id="sym-699826"></a>

## TIndependentInterpolateService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 389 · function

```
void TIndependentInterpolateService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 389–399

```
391 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
392 Объявляет — const int32 InstanceDataIdx = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx).InstanceIdx;
394 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InstanceDataIdx);
395 Вызывает InstanceData.Info.View->ClearPresentationView()
397 Записывает в ClientRecvBitMask[ClientRecvIdx] значение false
398 Вызывает Instances.RemoveAt(ClientRecvIdx)
```

<a id="sym-699827"></a>

## TIndependentInterpolateService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 401 · function

```
void TIndependentInterpolateService::Reconcile(const FVariableTickState * TickState)
```

AST · строки 401–429

```
404 Вызывает NpResizeBitArray(ClientRecvBitMask, DataStore->ClientRecvBitMask.Num())
406 Цикл — for (TConstDualSetBitIterator<FDefaultBitArrayAllocator,FDefaultBitArrayAllocator> BitIt(ClientRecvBitMask, DataStore->ClientRecvBitMask); BitIt; ++BitIt)
408   Объявляет — const int32 ClientRecvIdx = BitIt.GetIndex();
409   Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
410   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
411   Объявляет — FInstance& InterpolationData = Instances[ClientRecvIdx];
413   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
414   Объявляет — const int32 LocalFrame = ++InterpolationData.LastWrittenFrame;
416   Объявляет — typename FInstance::FFrame& RecvFrame = InterpolationData.ClientRecvFrames[LocalFrame];
417   Записывает в RecvFrame.SyncState значение ClientRecvData.SyncState
418   Записывает в RecvFrame.AuxState значение ClientRecvData.AuxState
419   Записывает в RecvFrame.SimTimeMS значение ClientRecvData.SimTimeMS
421   Если (LocalFrame >= 1)
423     Вызывает npEnsureMsgfSlow(RecvFrame.SimTimeMS >= InterpolationData.ClientRecvFrames[LocalFrame-1].SimTimeMS, TEXT("Time in reverse? %d %d"), RecvFrame.SimTimeMS, InterpolationData.ClientRecvFrames[LocalFrame-1].SimTimeMS)
427   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение false
```

<a id="sym-699828"></a>

## TIndependentInterpolateService::FinalizeFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 431 · function

```
void TIndependentInterpolateService::FinalizeFrame(float DeltaTimeSeconds,const FVariableTickState * TickState)
```

AST · строки 431–558

```
433 Объявляет — const float fInterpolationTimeMS = TickState->Interpolation.fTimeMS;
434 Объявляет — const int32 InterpolationTimeMS = (int32)TickState->Interpolation.fTimeMS;
436 Перебор — for (auto& It : Instances)
438   Объявляет — FInstance& Instance = It;
440   Если (Instance.LastWrittenFrame == INDEX_NONE)
442     Переходит к следующей итерации — continue;
445   Объявляет — const int32 MinFrame = FMath::Max(0, Instance.LastWrittenFrame - Instance.ClientRecvFrames.Capacity() + 1);
446   Объявляет — const int32 MaxFrame = Instance.LastWrittenFrame;
448   Объявляет — int32 FromFrame = MaxFrame;
449   Объявляет — int32 ToFrame = MaxFrame;
451   Цикл — for (int32 Frame=MaxFrame; Frame >= MinFrame; --Frame)
453     Если (Instance.ClientRecvFrames[Frame].SimTimeMS <= InterpolationTimeMS)
455       Записывает в FromFrame значение Frame
456       Выходит из ближайшего цикла или switch — break;
460   Цикл — for (int32 Frame=FromFrame; Frame <= MaxFrame; ++Frame)
462     Если (Instance.ClientRecvFrames[Frame].SimTimeMS >= InterpolationTimeMS)
464       Записывает в ToFrame значение Frame
465       Выходит из ближайшего цикла или switch — break;
469   Вызывает npEnsureSlow(FromFrame != INDEX_NONE)
470   Вызывает npEnsureSlow(ToFrame != INDEX_NONE)
471   Вызывает npEnsureSlow(FromFrame <= ToFrame)
472   Вызывает npEnsureSlow(FromFrame >= MinFrame)
473   Вызывает npEnsureSlow(ToFrame <= MaxFrame)
479   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(Instance.InstanceIdx);
481   Если (FromFrame != ToFrame)
483     Объявляет — typename FInstance::FFrame& FromFrameData = Instance.ClientRecvFrames[FromFrame];
484     Объявляет — typename FInstance::FFrame& ToFromData = Instance.ClientRecvFrames[ToFrame];
486     Объявляет — const int32 FromTimeMS = FromFrameData.SimTimeMS;
487     Объявляет — const int32 ToTimeMS = ToFromData.SimTimeMS;
488     Объявляет — const int32 DeltaMS = ToTimeMS - FromTimeMS;
489     Вызывает npEnsureSlow(DeltaMS > 0)
491     Объявляет — const float fDeltaInterpolateMS = fInterpolationTimeMS - (float)FromTimeMS;
492     Вызывает npEnsureSlow(fDeltaInterpolateMS >= 0)
494     Объявляет — const float PCT = fDeltaInterpolateMS / (float)DeltaMS;
495     Вызывает npEnsure(PCT >= 0.f && PCT <= 1.f)
497     Вызывает npEnsureMsgfSlow(Instance.ClientRecvFrames[FromFrame].SimTimeMS <= InterpolationTimeMS, TEXT("Unexpected FromFrame time: %d > Interpolation Time %d"), Instance.ClientRecvFrames[FromFrame].SimTimeMS, InterpolationTimeMS)
498     Вызывает npEnsureMsgfSlow(Instance.ClientRecvFrames[ToFrame].SimTimeMS >= InterpolationTimeMS, TEXT("Unexpected ToFrame time: %d > Interpolation Time %d"), Instance.ClientRecvFrames[ToFrame].SimTimeMS, InterpolationTimeMS)
500     Вызывает FNetworkPredictionDriver<ModelDef>::Interpolate(SyncAuxType{FromFrameData.SyncState, FromFrameData.AuxState}, SyncAuxType{ToFromData.SyncState, ToFromData.AuxState}, PCT, Instance.SyncState, Instance.AuxState)
503     Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, Instance.SyncState, Instance.AuxState)
505     Вызывает InstanceData.Info.View->UpdateView(ToFrame, InterpolationTimeMS, nullptr, ToFromData.SyncState, ToFromData.AuxState)
507     Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, FromFrame, InterpolationTimeMS, 0)
509     Если (NetworkPredictionCVars::DrawInterpolation())
511       Вызывает FNetworkPredictionDriver<ModelDef>::DrawDebugOutline(InstanceData.Info.Driver, FColor::Green, 0.f)
513       Объявляет — const int32 DeltaFromHead = Instance.LastWrittenFrame - FromFrame;
515       Вызывает FNetworkPredictionDriver<ModelDef>::DrawDebugText3D(InstanceData.Info.Driver, *FString::Printf(TEXT("[%d-%d] %d. %.2f"), FromFrame, ToFrame, DeltaFromHead, PCT), FColor::Black)
518     Если (NetworkPredictionCVars::PrintSyncInterpolation())
520       Вызывает UE_LOGF(LogNetworkPrediction, Display, "")
521       Вызывает UE_LOGF(LogNetworkPrediction, Display, "Interpolation %ls. Frames: %d - %d. InterpolationTimeMS: %d. PCT: %.2f", ModelDef::GetName(), FromFrame, ToFrame, InterpolationTimeMS, PCT)
523       Вызывает UE_LOGF(LogNetworkPrediction, Display, "From: %d", FromTimeMS)
524       Вызывает FNetworkPredictionDriver<ModelDef>::template LogUserState<SyncType>(FromFrameData.SyncState)
526       Вызывает UE_LOGF(LogNetworkPrediction, Display, "To: %d", ToTimeMS)
527       Вызывает FNetworkPredictionDriver<ModelDef>::template LogUserState<SyncType>(ToFromData.SyncState)
529       Вызывает UE_LOGF(LogNetworkPrediction, Display, "Interpolated: ")
530       Вызывает FNetworkPredictionDriver<ModelDef>::template LogUserState<SyncType>(Instance.SyncState)
532       Вызывает UE_LOGF(LogNetworkPrediction, Display, "")
535   Иначе
537     Объявляет — const int32 ActualTimeMS = Instance.ClientRecvFrames[FromFrame].SimTimeMS;
539     Если (FMath::Abs(ActualTimeMS - InterpolationTimeMS) > 100)
541       Вызывает UE_LOGF(LogNetworkPrediction, Display, "[Interpolate] Interpolation out of sync. We don't have valid frames for this time for this sim. Frame %d. TimeMS: %d. @ %d", FromFrame, ActualTimeMS, InterpolationTimeMS)
544     Объявляет — typename FInstance::FFrame& FrameData = Instance.ClientRecvFrames[FromFrame];
545     Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeFrame(InstanceData.Info.Driver, FrameData.SyncState, FrameData.AuxState)
547     Вызывает InstanceData.Info.View->UpdateView(FromFrame, ActualTimeMS, nullptr, FrameData.SyncState, FrameData.AuxState)
549     Вызывает FNetworkPredictionDriver<ModelDef>::DispatchCues(&InstanceData.CueDispatcher.Get(), InstanceData.Info.Driver, FromFrame, ActualTimeMS, 0)
551     Если (NetworkPredictionCVars::DrawInterpolation())
553       Вызывает FNetworkPredictionDriver<ModelDef>::DrawDebugOutline(InstanceData.Info.Driver, FColor::Yellow, 0.f)
554       Вызывает FNetworkPredictionDriver<ModelDef>::DrawDebugText3D(InstanceData.Info.Driver, *FString::Printf(TEXT("[%d] %d/%d (%d)"), FromFrame, ActualTimeMS, InterpolationTimeMS, (InterpolationTimeMS-ActualTimeMS)), FColor::Black)
```

<a id="sym-699829"></a>

## TIndependentInterpolateService::FInstance::FInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Interpolate.inl, строка 564 · function

```
TIndependentInterpolateService::FInstance::FInstance(int32 InTraceID,int32 InInstanceIdx)
```

AST · строки 564–565

```
565 Инициализирует — : TraceID(InTraceID), InstanceIdx(InInstanceIdx), ClientRecvFrames(16)
565 Пустое тело функции.
```

<a id="sym-699830"></a>

## IFixedRollbackService::~IFixedRollbackService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 24 · prototype

```
IFixedRollbackService::~IFixedRollbackService()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699831"></a>

## IFixedRollbackService::QueryRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 25 · prototype

```
int32 IFixedRollbackService::QueryRollback(const FFixedTickState * TickState)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699832"></a>

## IFixedRollbackService::PreStepRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 27 · prototype

```
void IFixedRollbackService::PreStepRollback(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep,const int32 Offset,const bool bFirstStepInResim)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699833"></a>

## IFixedRollbackService::StepRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 28 · prototype

```
void IFixedRollbackService::StepRollback(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699834"></a>

## TFixedRollbackService::TFixedRollbackService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 42 · function

```
TFixedRollbackService::TFixedRollbackService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 42–43

```
43 Инициализирует — : DataStore(InDataStore), InternalTickService(InDataStore)
43 Пустое тело функции.
```

<a id="sym-699835"></a>

## TFixedRollbackService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 45 · function

```
void TFixedRollbackService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 45–54

```
47 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
48 Вызывает NpResizeAndSetBit(InstanceBitArray, ClientRecvIdx)
50 Если (bNeedsTickService)
52   Вызывает InternalTickService.RegisterInstance(ID)
```

<a id="sym-699836"></a>

## TFixedRollbackService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 56 · function

```
void TFixedRollbackService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 56–65

```
58 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
59 Записывает в InstanceBitArray[ClientRecvIdx] значение false
61 Если (bNeedsTickService)
63   Вызывает InternalTickService.UnregisterInstance(ID)
```

<a id="sym-699837"></a>

## TFixedRollbackService::QueryRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 67 · function

```
int32 TFixedRollbackService::QueryRollback(const FFixedTickState * TickState)
```

AST · строки 67–148

```
69 Вызывает npCheckSlow(TickState)
70 Вызывает NpClearBitArray(RollbackBitArray)
73 Вызывает NpResizeBitArray(InstanceBitArray, DataStore->ClientRecvBitMask.Num())
75 Объявляет — const int32 Offset = TickState->Offset;
76 Объявляет — int32 RollbackFrame = INDEX_NONE;
77 Цикл — for (TConstDualSetBitIterator<FDefaultBitArrayAllocator,FDefaultBitArrayAllocator> BitIt(InstanceBitArray, DataStore->ClientRecvBitMask); BitIt; ++BitIt)
79   Объявляет — const int32 ClientRecvIdx = BitIt.GetIndex();
80   Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
81   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
83   Вызывает UE_NP_TRACE_SIM(ClientRecvData.TraceID)
85   Объявляет — const int32 LocalFrame = ClientRecvData.ServerFrame - Offset;
86   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& LocalFrameData = Frames.Buffer[LocalFrame];
88   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
90   Объявляет — bool bDoRollback = false;
92   Если (NetworkPredictionCVars::ForceReconcile() > 0)
94     Вызывает UE_NP_TRACE_SHOULD_RECONCILE(ClientRecvData.TraceID)
95     Записывает в bDoRollback значение true
96     Записывает в RollbackFrame значение LocalFrame - FMath::Max(0, NetworkPredictionCVars::ForceReconcileExtraFrames())
98     Если (NetworkPredictionCVars::PrintReconciles())
100       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Reconcile activated due to ForceReconcile (to RollbackFrame=%i, including %i extra rollback frames)", RollbackFrame, -(RollbackFrame-LocalFrame))
103     Вызывает NetworkPredictionCVars::SetForceReconcile(0)
105   Иначе
105     Если (FNetworkPredictionDriver<ModelDef>::ShouldReconcile(InstanceData.Info.Driver, SyncAuxType(LocalFrameData.SyncState, LocalFrameData.AuxState), SyncAuxType(ClientRecvData.SyncState, ClientRecvData.AuxState)))
107       Вызывает UE_NP_TRACE_SHOULD_RECONCILE(ClientRecvData.TraceID)
108       Записывает в bDoRollback значение true
110       Если (NetworkPredictionCVars::PrintReconciles())
112         Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Reconcile required due to Sync/Aux mismatch. LocalFrame: %d. Recv Frame: %d. Offset: %d. Idx: %d", LocalFrame, ClientRecvData.ServerFrame, Offset, LocalFrame % Frames.Buffer.Capacity())
114         Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Received:")
115         Вызывает FNetworkPredictionDriver<ModelDef>::LogUserStates({ClientRecvData.InputCmd, ClientRecvData.SyncState, ClientRecvData.AuxState })
117         Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Local:")
118         Вызывает FNetworkPredictionDriver<ModelDef>::LogUserStates({LocalFrameData.InputCmd, LocalFrameData.SyncState, LocalFrameData.AuxState })
122   Если (bDoRollback && !NetworkPredictionCVars::SkipReconcile())
124     Записывает в RollbackFrame значение (RollbackFrame == INDEX_NONE) ? LocalFrame : FMath::Min(RollbackFrame, LocalFrame)
126   Иначе
131     Если (ClientRecvData.NetRole == ROLE_SimulatedProxy)
133       Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& PendingFrameData = Frames.Buffer[TickState->PendingFrame];
134       Записывает в PendingFrameData.InputCmd значение ClientRecvData.InputCmd
141   Вызывает NpResizeAndSetBit(RollbackBitArray, ClientRecvIdx)
144   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение false
147 Возвращает RollbackFrame
```

<a id="sym-699838"></a>

## TFixedRollbackService::PreStepRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 150 · function

```
void TFixedRollbackService::PreStepRollback(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep,const int32 Offset,const bool bFirstStepInResim)
```

AST · строки 150–180

```
152 Если (bFirstStepInResim)
155   Вызывает ApplyCorrection<false>(ServiceStep.LocalInputFrame, Offset)
158   Вызывает InternalTickService.BeginRollback(ServiceStep.LocalInputFrame, Step.TotalSimulationTime, Step.Frame)
163   Вызывает QUICK_SCOPE_CYCLE_COUNTER(NP_Rollback_RestoreFrame)
164   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NetworkPrediction::RestoreFrame)
166   Цикл — for (TConstSetBitIterator<> BitIt(InstanceBitArray); BitIt; ++BitIt)
168     Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(BitIt.GetIndex());
169     Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
170     Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
171     Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& LocalFrameData = Frames.Buffer[ServiceStep.LocalInputFrame];
173     Вызывает FNetworkPredictionDriver<ModelDef>::RestoreFrame(InstanceData.Info.Driver, LocalFrameData.SyncState.Get(), LocalFrameData.AuxState.Get())
176 Иначе
178   Вызывает ApplyCorrection<true>(ServiceStep.LocalInputFrame, Offset)
```

<a id="sym-699839"></a>

## TFixedRollbackService::StepRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 182 · function

```
void TFixedRollbackService::StepRollback(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 182–188

```
184 Если (bNeedsTickService)
186   Вызывает InternalTickService.TickResim(Step, ServiceStep)
```

<a id="sym-699840"></a>

## TFixedRollbackService::ApplyCorrection

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 193 · function

```
void TFixedRollbackService::ApplyCorrection(const int32 LocalInputFrame,const int32 Offset)
```

AST · строки 193–229

```
196 Цикл — for (TConstSetBitIterator<> BitIt(RollbackBitArray); BitIt; ++BitIt)
198   Объявляет — const int32 ClientRecvIdx = BitIt.GetIndex();
199   Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
201   Объявляет — const int32 LocalFrame = ClientRecvData.ServerFrame - Offset;
202   Если (LocalFrame == LocalInputFrame)
205     Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
206     Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& LocalFrameData = Frames.Buffer[LocalFrame];
208     Записывает в LocalFrameData.SyncState значение ClientRecvData.SyncState
209     Записывает в LocalFrameData.AuxState значение ClientRecvData.AuxState
211     Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
214     Если (ClientRecvData.NetRole == ROLE_SimulatedProxy)
216       Записывает в LocalFrameData.InputCmd значение ClientRecvData.InputCmd
219     Записывает в RollbackBitArray[ClientRecvIdx] значение false
220     Вызывает UE_NP_TRACE_ROLLBACK_INJECT(ClientRecvData.TraceID)
222     Если (FlushCorrection)
225       Вызывает FNetworkPredictionDriver<ModelDef>::RestoreFrame(InstanceData.Info.Driver, LocalFrameData.SyncState.Get(), LocalFrameData.AuxState.Get())
```

<a id="sym-699841"></a>

## IIndependentRollbackService::~IIndependentRollbackService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 245 · prototype

```
IIndependentRollbackService::~IIndependentRollbackService()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699842"></a>

## IIndependentRollbackService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 246 · prototype

```
void IIndependentRollbackService::Reconcile(const FVariableTickState * TickState)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699843"></a>

## TIndependentRollbackService::TIndependentRollbackService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 258 · function

```
TIndependentRollbackService::TIndependentRollbackService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 258–259

```
259 Инициализирует — : DataStore(InDataStore)
259 Пустое тело функции.
```

<a id="sym-699844"></a>

## TIndependentRollbackService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 261 · function

```
void TIndependentRollbackService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 261–268

```
263 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
264 Вызывает NpResizeAndSetBit(InstanceBitArray, ClientRecvIdx)
267 Вызывает npEnsureSlow(DataStore->Instances.GetByIndexChecked( DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx).InstanceIdx ).NetRole == ROLE_AutonomousProxy)
```

<a id="sym-699845"></a>

## TIndependentRollbackService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 270 · function

```
void TIndependentRollbackService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 270–274

```
272 Объявляет — const int32 ClientRecvIdx = DataStore->ClientRecv.GetIndexChecked(ID);
273 Записывает в InstanceBitArray[ClientRecvIdx] значение false
```

<a id="sym-699846"></a>

## TIndependentRollbackService::Reconcile

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Rollback.inl, строка 276 · function

```
void TIndependentRollbackService::Reconcile(const FVariableTickState * TickState)
```

AST · строки 276–337

```
279 Вызывает NpResizeBitArray(InstanceBitArray, DataStore->ClientRecvBitMask.Num())
281 Цикл — for (TConstDualSetBitIterator<FDefaultBitArrayAllocator,FDefaultBitArrayAllocator> BitIt(InstanceBitArray, DataStore->ClientRecvBitMask); BitIt; ++BitIt)
283   Объявляет — const int32 ClientRecvIdx = BitIt.GetIndex();
284   Объявляет — TClientRecvData<ModelDef>& ClientRecvData = DataStore->ClientRecv.GetByIndexChecked(ClientRecvIdx);
285   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ClientRecvData.FramesIdx);
287   Объявляет — const int32 LocalFrame = ClientRecvData.ServerFrame;
288   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& LocalFrameData = Frames.Buffer[LocalFrame];
290   Объявляет — TInstanceData<ModelDef>& Instance = DataStore->Instances.GetByIndexChecked(ClientRecvData.InstanceIdx);
292   Если (FNetworkPredictionDriver<ModelDef>::ShouldReconcile( Instance.Info.Driver, SyncAuxType(LocalFrameData.SyncState, LocalFrameData.AuxState), SyncAuxType(ClientRecvData.SyncState, ClientRecvData.AuxState) ))
294     Вызывает UE_NP_TRACE_SHOULD_RECONCILE(ClientRecvData.TraceID)
295     Если (NetworkPredictionCVars::PrintReconciles())
297       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "ShouldReconcile. Frame: %d.", LocalFrame)
299       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Received:")
300       Вызывает FNetworkPredictionDriver<ModelDef>::LogUserStates({ClientRecvData.InputCmd, ClientRecvData.SyncState, ClientRecvData.AuxState })
302       Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Local:")
303       Вызывает FNetworkPredictionDriver<ModelDef>::LogUserStates({LocalFrameData.InputCmd, LocalFrameData.SyncState, LocalFrameData.AuxState })
306     Записывает в LocalFrameData.SyncState значение ClientRecvData.SyncState
307     Записывает в LocalFrameData.AuxState значение ClientRecvData.AuxState
309     Вызывает FNetworkPredictionDriver<ModelDef>::RestoreFrame(Instance.Info.Driver, LocalFrameData.SyncState.Get(), LocalFrameData.AuxState.Get())
312     Объявляет — const int32 EndFrame = TickState->PendingFrame;
313     Цикл — for (int32 Frame = LocalFrame; Frame < EndFrame; ++Frame)
315       Объявляет — const int32 InputFrame = Frame;
316       Объявляет — const int32 OutputFrame = Frame+1;
318       Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& InputFrameData = Frames.Buffer[InputFrame];
319       Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame];
321       Объявляет — const FVariableTickState::FFrame& TickData = TickState->Frames[InputFrame];
323       Объявляет — FNetSimTimeStep Step {TickData.DeltaMS, TickData.TotalMS, OutputFrame };
325       Объявляет — const int32 EndTimeMS = TickData.TotalMS + TickData.DeltaMS;
327       Вызывает TTickUtil<ModelDef>::DoTick(Instance, InputFrameData, OutputFrameData, Step, EndTimeMS, ESimulationTickContext::Resimulate)
329       Вызывает UE_NP_TRACE_PUSH_TICK(Step.TotalSimulationTime, Step.StepMS, Step.Frame)
330       Вызывает UE_NP_TRACE_SIM_TICK(ClientRecvData.TraceID)
335   Записывает в DataStore->ClientRecvBitMask[ClientRecvIdx] значение false
```

<a id="sym-699847"></a>

## IServerRPCService::~IServerRPCService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 18 · prototype

```
IServerRPCService::~IServerRPCService()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699848"></a>

## IServerRPCService::CallServerRPC

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 19 · prototype

```
void IServerRPCService::CallServerRPC(float DeltaTimeSeconds)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699849"></a>

## TServerRPCService::TServerRPCService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 30 · function

```
TServerRPCService::TServerRPCService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 30–31

```
31 Инициализирует — : DataStore(InDataStore)
31 Пустое тело функции.
```

<a id="sym-699850"></a>

## TServerRPCService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 33 · function

```
void TServerRPCService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 33–39

```
35 Объявляет — TInstanceData<ModelDef>* InstanceData = DataStore->Instances.Find(ID);
36 Вызывает npCheckSlow(InstanceData)
38 Вызывает Instances.Add((int32)ID, FInstance{InstanceData->TraceID, InstanceData->Info.Driver})
```

<a id="sym-699851"></a>

## TServerRPCService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 41 · function

```
void TServerRPCService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 41–44

```
43 Вызывает Instances.Remove((int32)ID)
```

<a id="sym-699852"></a>

## TServerRPCService::CallServerRPC

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_ServerRPC.inl, строка 46 · function

```
void TServerRPCService::CallServerRPC(float DeltaTimeSeconds)
```

AST · строки 46–53

```
48 Перебор — for (auto& MapIt : Instances)
50   Объявляет — FInstance& Instance = MapIt.Value;
51   Вызывает FNetworkPredictionDriver<ModelDef>::CallServerRPC(Instance.Driver)
```

<a id="sym-699853"></a>

## IFixedSmoothingService::~IFixedSmoothingService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 30 · prototype

```
IFixedSmoothingService::~IFixedSmoothingService()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699854"></a>

## IFixedSmoothingService::UpdateSmoothing

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 31 · prototype

```
void IFixedSmoothingService::UpdateSmoothing(const FServiceTimeStep & ServiceStep,const FFixedTickState * TickState)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699855"></a>

## IFixedSmoothingService::FinalizeSmoothingFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 32 · prototype

```
void IFixedSmoothingService::FinalizeSmoothingFrame(const FFixedTickState * TickState)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699856"></a>

## TFixedSmoothingService::TFixedSmoothingService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 47 · function

```
TFixedSmoothingService::TFixedSmoothingService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 47–48

```
48 Инициализирует — : DataStore(InDataStore)
48 Пустое тело функции.
```

<a id="sym-699857"></a>

## TFixedSmoothingService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 50 · function

```
void TFixedSmoothingService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 50–76

```
52 Объявляет — const int32 InstanceDataIdx = DataStore->Instances.GetIndex(ID);
54 Объявляет — const int32 PreviousSize = Instances.GetAllocatedSize();
56 Объявляет — FSparseArrayAllocationInfo AllocInfo = Instances.InsertUninitialized(InstanceDataIdx);
59 Объявляет — const bool bNeedsAllViewsUpdated = PreviousSize != Instances.GetAllocatedSize();
61 Операция — new (AllocInfo.Pointer) FInstance(ID.GetTraceID(), InstanceDataIdx, DataStore->Frames.GetIndex(ID))
63 Если (bNeedsAllViewsUpdated)
65   Вызывает UpdateAllInstancePresentationViews()
67 Иначе
69   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(InstanceDataIdx);
72   Объявляет — FInstance* InternalInstance = (FInstance*)AllocInfo.Pointer;
73   Вызывает InstanceData.Info.View->UpdatePresentationView(InternalInstance->SyncState, InternalInstance->AuxState)
74   Вызывает InstanceData.Info.View->UpdatePrevPresentationView(InternalInstance->LastSyncState, InternalInstance->LastAuxState)
```

<a id="sym-699858"></a>

## TFixedSmoothingService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 78 · function

```
void TFixedSmoothingService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 78–84

```
80 Объявляет — const int32 Idx = DataStore->Instances.GetIndex(ID);
81 Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(Idx);
82 Вызывает InstanceData.Info.View->ClearPresentationView()
83 Вызывает Instances.RemoveAt(Idx)
```

<a id="sym-699859"></a>

## TFixedSmoothingService::UpdateSmoothing

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 86 · function

```
void TFixedSmoothingService::UpdateSmoothing(const FServiceTimeStep & ServiceStep,const FFixedTickState * TickState)
```

AST · строки 86–116

```
88 Объявляет — const int32 OutputFrame = ServiceStep.LocalOutputFrame;
90 Перебор — for (auto& It : Instances)
92   Объявляет — FInstance& Instance = It;
94   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(Instance.FramesIdx);
96   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame];
97   Если (NetworkPredictionCVars::DisableSmoothing() != 0 || !Instance.bHasTwoFrames)
99     Вызывает OutputFrameData.SyncState.CopyTo(Instance.SyncState)
100     Вызывает OutputFrameData.AuxState.CopyTo(Instance.AuxState)
101     Вызывает OutputFrameData.SyncState.CopyTo(Instance.LastSyncState)
102     Вызывает OutputFrameData.AuxState.CopyTo(Instance.LastAuxState)
103     Записывает в Instance.bHasTwoFrames значение true
104     Переходит к следующей итерации — continue;
109   Вызывает Instance.SyncState.CopyTo(Instance.LastSyncState)
110   Вызывает Instance.AuxState.CopyTo(Instance.LastAuxState)
113   Вызывает OutputFrameData.SyncState.CopyTo(Instance.SyncState)
114   Вызывает OutputFrameData.AuxState.CopyTo(Instance.AuxState)
```

<a id="sym-699860"></a>

## TFixedSmoothingService::FinalizeSmoothingFrame

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 118 · function

```
void TFixedSmoothingService::FinalizeSmoothingFrame(const FFixedTickState * TickState)
```

AST · строки 118–158

```
120 Объявляет — const float RemainingTime = TickState->UnspentTimeMS;
121 Объявляет — const float TimeStep = TickState->FixedStepMS;
122 Объявляет — const float Alpha = FMath::Clamp(RemainingTime / TimeStep,0.f,1.f);
124 Если (NetworkPredictionCVars::DisableSmoothing() != 0)
126   Перебор — for (auto& It : Instances)
128     Объявляет — const FInstance& Instance = It;
131     Объявляет — const TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(Instance.InstanceIdx);
132     Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeSmoothingFrame(InstanceData.Info.Driver, Instance.SyncState.Get(), Instance.AuxState.Get())
136   Завершает вызов без значения
140 Перебор — for (auto& It : Instances)
142   Объявляет — const FInstance& Instance = It;
146   Объявляет — TConditionalState<SyncType> SmoothedSyncState;
147   Объявляет — TConditionalState<AuxType> SmoothedAuxState;
149   Вызывает FNetworkPredictionDriver<ModelDef>::Interpolate(SyncAuxType{Instance.LastSyncState.Get(), Instance.LastAuxState.Get()}, SyncAuxType{Instance.SyncState.Get(), Instance.AuxState.Get()}, Alpha, SmoothedSyncState, SmoothedAuxState)
153   Объявляет — const TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(Instance.InstanceIdx);
154   Вызывает FNetworkPredictionDriver<ModelDef>::FinalizeSmoothingFrame(InstanceData.Info.Driver, SmoothedSyncState, SmoothedAuxState)
```

<a id="sym-699861"></a>

## TFixedSmoothingService::UpdateAllInstancePresentationViews

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 161 · function

```
void TFixedSmoothingService::UpdateAllInstancePresentationViews()
```

AST · строки 161–171

```
163 Перебор — for (auto& It : Instances)
165   Объявляет — FInstance& InternalInstance = It;
167   Объявляет — TInstanceData<ModelDef>& RemapInstanceData = DataStore->Instances.GetByIndexChecked(InternalInstance.InstanceIdx);
168   Вызывает RemapInstanceData.Info.View->UpdatePresentationView(InternalInstance.SyncState, InternalInstance.AuxState)
169   Вызывает RemapInstanceData.Info.View->UpdatePrevPresentationView(InternalInstance.LastSyncState, InternalInstance.LastAuxState)
```

<a id="sym-699862"></a>

## TFixedSmoothingService::FInstance::FInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Smooth.inl, строка 175 · function

```
TFixedSmoothingService::FInstance::FInstance(int32 InTraceID,int32 InInstanceIdx,int32 InFramesIdx)
```

AST · строки 175–176

```
176 Инициализирует — : TraceID(InTraceID), InstanceIdx(InInstanceIdx), FramesIdx(InFramesIdx)
176 Пустое тело функции.
```

<a id="sym-699863"></a>

## TTickUtil::DoTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 24 · function

```
TEnableIf<!std::is_same_v<SimulationType,void>>::Type TTickUtil::DoTick(TInstanceData<ModelDef> & Instance,FrameDataType & InputFrameData,FrameDataType & OutputFrameData,const FNetSimTimeStep & Step,const int32 CueTimeMS,ESimulationTickContext TickContext)
```

AST · строки 24–48

```
26 Вызывает Instance.CueDispatcher->PushContext({Step.Frame, CueTimeMS, TickContext})
30 Объявляет — FNetworkPredictionStateView* View = Instance.Info.View;
31 Записывает в View->bTickInProgress значение true
32 Вызывает View->UpdateView(Step.Frame, Step.TotalSimulationTime, &OutputFrameData.InputCmd, &OutputFrameData.SyncState, &OutputFrameData.AuxState)
35 Записывает в OutputFrameData.AuxState значение InputFrameData.AuxState
36 Объявляет — TNetSimLazyWriterFunc<AuxType> LazyAux((void*)&OutputFrameData.AuxState);
38 Вызывает Instance.Info.Simulation->SimulationTick( Step, { InputFrameData.InputCmd, InputFrameData.SyncState, InputFrameData.AuxState }, // TNetSimInput { OutputFrameData.SyncState, LazyAux, Instance.CueDispatcher.Get() } )
42 Записывает в View->bTickInProgress значение false
43 Вызывает Instance.CueDispatcher->PopContext()
46 Вызывает UE_NP_TRACE_USER_STATE_SYNC(ModelDef, OutputFrameData.SyncState.Get())
47 Вызывает UE_NP_TRACE_USER_STATE_AUX(ModelDef, OutputFrameData.AuxState.Get())
```

<a id="sym-699864"></a>

## TTickUtil::DoTick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 51 · function

```
TEnableIf<std::is_same_v<SimulationType,void>>::Type TTickUtil::DoTick(TInstanceData<ModelDef> & Instance,FrameDataType & InputFrameData,FrameDataType & OutputFrameData,const FNetSimTimeStep & Step,const int32 EndTimeMS,ESimulationTickContext TickContext)
```

AST · строки 51–54

```
53 Вызывает npCheckf(false, TEXT("DoTick called on %s with no Simulation defined"), ModelDef::GetName())
```

<a id="sym-699865"></a>

## ILocalTickService::~ILocalTickService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 62 · prototype

```
ILocalTickService::~ILocalTickService()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699866"></a>

## ILocalTickService::Tick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 63 · prototype

```
void ILocalTickService::Tick(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699867"></a>

## TLocalTickServiceBase::TLocalTickServiceBase

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 77 · function

```
TLocalTickServiceBase::TLocalTickServiceBase(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 77–78

```
78 Инициализирует — : DataStore(InDataStore)
78 Пустое тело функции.
```

<a id="sym-699868"></a>

## TLocalTickServiceBase::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 80 · function

```
void TLocalTickServiceBase::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 80–83

```
82 Вызывает InstancesToTick.Add((int32)ID, FInstance {ID.GetTraceID(), DataStore->Instances.GetIndex(ID), DataStore->Frames.GetIndex(ID)} )
```

<a id="sym-699869"></a>

## TLocalTickServiceBase::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 85 · function

```
void TLocalTickServiceBase::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 85–88

```
87 Вызывает InstancesToTick.Remove((int32)ID)
```

<a id="sym-699870"></a>

## TLocalTickServiceBase::Tick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 90 · function

```
void TLocalTickServiceBase::Tick(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 90–93

```
92 Вызывает Tick_Internal<false>(Step, ServiceStep)
```

<a id="sym-699871"></a>

## TLocalTickServiceBase::TickResim

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 95 · function

```
void TLocalTickServiceBase::TickResim(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 95–98

```
97 Вызывает Tick_Internal<true>(Step, ServiceStep)
```

<a id="sym-699872"></a>

## TLocalTickServiceBase::BeginRollback

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 100 · function

```
void TLocalTickServiceBase::BeginRollback(const int32 LocalFrame,const int32 StartTimeMS,const int32 ServerFrame)
```

AST · строки 100–108

```
102 Перебор — for (auto It : InstancesToTick)
104   Объявляет — TInstanceData<ModelDef>& Instance = DataStore->Instances.GetByIndexChecked(It.Value.InstanceIdx);
105   Вызывает UE_NP_TRACE_SIM(Instance.TraceID)
106   Вызывает Instance.CueDispatcher->NotifyRollback(ServerFrame)
```

<a id="sym-699873"></a>

## TLocalTickServiceBase::Tick_Internal

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 113 · function

```
void TLocalTickServiceBase::Tick_Internal(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 113–140

```
115 Объявляет — const int32 InputFrame = ServiceStep.LocalInputFrame;
116 Объявляет — const int32 OutputFrame = ServiceStep.LocalOutputFrame;
118 Объявляет — const int32 StartTime = Step.TotalSimulationTime;
119 Объявляет — const int32 EndTime = ServiceStep.EndTotalSimulationTime;
121 Перебор — for (auto It : InstancesToTick)
123   Объявляет — TInstanceData<ModelDef>& Instance = DataStore->Instances.GetByIndexChecked(It.Value.InstanceIdx);
124   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(It.Value.FrameBufferIdx);
126   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& InputFrameData = Frames.Buffer[InputFrame];
127   Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame];
129   Вызывает UE_NP_TRACE_SIM_TICK(It.Value.TraceID)
133   Если (!bIsResim || Instance.NetRole == ROLE_SimulatedProxy)
135     Записывает в OutputFrameData.InputCmd значение InputFrameData.InputCmd
138   Вызывает TTickUtil<ModelDef>::DoTick(Instance, InputFrameData, OutputFrameData, Step, EndTime, GetTickContext<bIsResim>(Instance.NetRole))
```

<a id="sym-699874"></a>

## TLocalTickServiceBase::GetTickContext

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 143 · function

```
ESimulationTickContext TLocalTickServiceBase::GetTickContext(ENetRole NetRole)
```

AST · строки 143–175

```
145 Если (bIsResim)
147   Выбор ветви — switch(NetRole)
149     Ветка ENetRole::ROLE_AutonomousProxy
150       Возвращает ESimulationTickContext::Resimulate
151       Выходит из ближайшего цикла или switch — break;
152     Ветка ENetRole::ROLE_SimulatedProxy
153       Возвращает ESimulationTickContext::Resimulate
154       Выходит из ближайшего цикла или switch — break;
157 Иначе
159   Выбор ветви — switch(NetRole)
161     Ветка ENetRole::ROLE_Authority
162       Возвращает ESimulationTickContext::Authority
163       Выходит из ближайшего цикла или switch — break;
164     Ветка ENetRole::ROLE_AutonomousProxy
165       Возвращает ESimulationTickContext::Predict
166       Выходит из ближайшего цикла или switch — break;
167     Ветка ENetRole::ROLE_SimulatedProxy
168       Возвращает ESimulationTickContext::Predict
169       Выходит из ближайшего цикла или switch — break;
173 Вызывает npEnsureMsgf(false, TEXT("Unexpected NetRole %d during regular tick"), NetRole)
174 Возвращает ESimulationTickContext::None
```

<a id="sym-699875"></a>

## TLocalTickService::TLocalTickService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 194 · function

```
TLocalTickService::TLocalTickService(TModelDataStore<InModelDef> * InDataStore)
```

AST · строки 194–198

```
195 Инициализирует — : TLocalTickServiceBase<InModelDef>(InDataStore)
196 Пустое тело функции.
```

<a id="sym-699876"></a>

## IRemoteIndependentTickService::~IRemoteIndependentTickService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 210 · prototype

```
IRemoteIndependentTickService::~IRemoteIndependentTickService()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-699877"></a>

## IRemoteIndependentTickService::Tick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 211 · prototype

```
void IRemoteIndependentTickService::Tick(float DeltaTimeSeconds,const FVariableTickState * VariableTickState)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-699878"></a>

## TRemoteIndependentTickService::TRemoteIndependentTickService

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 228 · function

```
TRemoteIndependentTickService::TRemoteIndependentTickService(TModelDataStore<ModelDef> * InDataStore)
```

AST · строки 228–229

```
229 Инициализирует — : DataStore(InDataStore)
229 Пустое тело функции.
```

<a id="sym-699879"></a>

## TRemoteIndependentTickService::RegisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 231 · function

```
void TRemoteIndependentTickService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 231–235

```
233 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv_IndependentTick.GetIndexChecked(ID);
234 Вызывает NpResizeAndSetBit(InstanceBitArray, ServerRecvIdx)
```

<a id="sym-699880"></a>

## TRemoteIndependentTickService::UnregisterInstance

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 237 · function

```
void TRemoteIndependentTickService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 237–241

```
239 Объявляет — const int32 ServerRecvIdx = DataStore->ServerRecv_IndependentTick.GetIndexChecked(ID);
240 Записывает в InstanceBitArray[ServerRecvIdx] значение false
```

<a id="sym-699881"></a>

## TRemoteIndependentTickService::Tick

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/Public/Services/NetworkPredictionService_Ticking.inl, строка 243 · function

```
void TRemoteIndependentTickService::Tick(float DeltaTimeSeconds,const FVariableTickState * VariableTickState)
```

AST · строки 243–322

```
245 Вызывает npEnsureSlow(VariableTickState->PendingFrame >= 0)
247 Объявляет — const float fEngineFrameDeltaTimeMS = DeltaTimeSeconds * 1000.f;
248 Объявляет — const int32 CueTimeMS = VariableTickState->Frames[VariableTickState->PendingFrame].TotalMS;
250 Цикл — for (TConstSetBitIterator<> BitIt(InstanceBitArray); BitIt; ++BitIt)
252   Объявляет — const int32 ServerRecvIdx = BitIt.GetIndex();
253   Объявляет — TServerRecvData_Independent<ModelDef>& ServerRecvData = DataStore->ServerRecv_IndependentTick.GetByIndexChecked(ServerRecvIdx);
254   Обновляет ServerRecvData.UnspentTimeMS операцией += с fEngineFrameDeltaTimeMS
256   Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(ServerRecvData.FramesIdx);
257   Объявляет — TInstanceData<ModelDef>& InstanceData = DataStore->Instances.GetByIndexChecked(ServerRecvData.InstanceIdx);
259   Объявляет — int32 TotalFrames = 0;
260   Объявляет — int32 TotalMS = 0;
262   Объявляет — const int32 TraceID = ServerRecvData.TraceID;
264   Цикл с условием — while (ServerRecvData.LastConsumedFrame < ServerRecvData.LastRecvFrame)
266     Объявляет — const int32 NextFrame = ++ServerRecvData.LastConsumedFrame;
267     Объявляет — typename TServerRecvData_Independent<ModelDef>::FFrame& NextRecvData = ServerRecvData.InputBuffer[NextFrame];
269     Если (NextRecvData.DeltaTimeMS == 0)
272       Переходит к следующей итерации — continue;
275     Объявляет — const int32 InputCmdMS = FMath::Clamp(NextRecvData.DeltaTimeMS, MinRemoteClientStepMS, MaxRemoteClientTotalMSPerFrame);
277     Если (InputCmdMS > (int32)ServerRecvData.UnspentTimeMS)
279       Выходит из ближайшего цикла или switch — break;
282     Объявляет — const int32 NewTotalMS = TotalMS + InputCmdMS;
283     Если (NewTotalMS > MaxRemoteClientTotalMSPerFrame)
285       Выходит из ближайшего цикла или switch — break;
290     Записывает в TotalMS значение NewTotalMS
291     Обновляет ServerRecvData.UnspentTimeMS операцией -= с (float)InputCmdMS
292     Если (FMath::IsNearlyZero(ServerRecvData.UnspentTimeMS))
294       Записывает в ServerRecvData.UnspentTimeMS значение 0.f
297     Объявляет — const int32 InputFrame = ServerRecvData.PendingFrame++;
298     Объявляет — const int32 OutputFrame = ServerRecvData.PendingFrame;
300     Записывает в Frames.Buffer[InputFrame].InputCmd значение NextRecvData.InputCmd
302     Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& InputFrameData = Frames.Buffer[InputFrame];
303     Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame];
305     Объявляет — FNetSimTimeStep Step {InputCmdMS, ServerRecvData.TotalSimTimeMS, OutputFrame };
307     Обновляет ServerRecvData.TotalSimTimeMS операцией += с InputCmdMS
309     Вызывает UE_NP_TRACE_PUSH_TICK(Step.TotalSimulationTime, Step.StepMS, Step.Frame)
310     Вызывает UE_NP_TRACE_SIM_TICK(TraceID)
312     Вызывает TTickUtil<ModelDef>::DoTick(InstanceData, InputFrameData, OutputFrameData, Step, CueTimeMS, ESimulationTickContext::Authority)
316     Если (++TotalFrames == MaxRemoteClientStepsPerFrame)
318       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-699882"></a>

## UBaseMovementComponent::UBaseMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 11 · function

```
UBaseMovementComponent::UBaseMovementComponent()
```

AST · строки 11–20

```
13 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
16 Записывает в bWantsInitializeComponent значение true
17 Записывает в bAutoActivate значение true
18 Вызывает SetIsReplicatedByDefault(true)
19 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-699883"></a>

## UBaseMovementComponent::RegisterComponentTickFunctions

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 22 · function

```
void UBaseMovementComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 22–36

```
24 Вызывает Super::RegisterComponentTickFunctions(bRegister)
27 Вызывает UpdateTickRegistration()
30 Объявляет — AActor* Owner = GetOwner();
32 Если (bRegister && PrimaryComponentTick.bCanEverTick && Owner && Owner->CanEverTick())
34   Вызывает Owner->PrimaryActorTick.AddPrerequisite(this, PrimaryComponentTick)
```

<a id="sym-699884"></a>

## UBaseMovementComponent::UpdateTickRegistration

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 38 · function

```
void UBaseMovementComponent::UpdateTickRegistration()
```

AST · строки 38–42

```
40 Объявляет — const bool bHasUpdatedComponent = (UpdatedComponent != NULL);
41 Вызывает SetComponentTickEnabled(bHasUpdatedComponent && bAutoActivate)
```

<a id="sym-699885"></a>

## UBaseMovementComponent::InitializeComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 44 · function

```
void UBaseMovementComponent::InitializeComponent()
```

AST · строки 44–66

```
46 Объявляет — TGuardValue<bool> InInitializeComponentGuard(bInInitializeComponent, true);
49 Если (!UpdatedComponent)
52   Если (AActor* MyActor = GetOwner())
54     Если (USceneComponent* NewUpdatedComponent = MyActor->GetRootComponent())
56       Вызывает SetUpdatedComponent(NewUpdatedComponent)
58     Иначе
60       Вызывает ensureMsgf(false, TEXT("No root component found on %s. Simulation initialization will most likely fail."), *GetPathNameSafe(MyActor))
65 Вызывает Super::InitializeComponent()
```

<a id="sym-699886"></a>

## UBaseMovementComponent::OnRegister

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 68 · function

```
void UBaseMovementComponent::OnRegister()
```

AST · строки 68–91

```
70 Объявляет — TGuardValue<bool> InOnRegisterGuard(bInOnRegister, true);
72 Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
73 Вызывает Super::OnRegister()
75 Объявляет — const UWorld* MyWorld = GetWorld();
76 Если (MyWorld && MyWorld->IsGameWorld())
78   Объявляет — USceneComponent* NewUpdatedComponent = UpdatedComponent;
79   Если (!UpdatedComponent)
82     Объявляет — AActor* MyActor = GetOwner();
83     Если (MyActor)
85       Записывает в NewUpdatedComponent значение MyActor->GetRootComponent()
89   Вызывает SetUpdatedComponent(NewUpdatedComponent)
```

<a id="sym-699887"></a>

## UBaseMovementComponent::SetUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 93 · function

```
void UBaseMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

AST · строки 93–140

```
95 Если (UpdatedComponent && UpdatedComponent != NewUpdatedComponent)
97   Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(false)
98   Если (IsValid(UpdatedComponent))
100     Вызывает UpdatedComponent->SetPhysicsVolume(NULL, true)
101     Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.RemoveDynamic(this, &UBaseMovementComponent::PhysicsVolumeChanged)
105   Вызывает UpdatedComponent->PrimaryComponentTick.RemovePrerequisite(this, PrimaryComponentTick)
108 Если (UpdatedPrimitive && UpdatedPrimitive != NewUpdatedComponent)
110   Вызывает UpdatedPrimitive->OnComponentBeginOverlap.RemoveDynamic(this, &UBaseMovementComponent::OnBeginOverlap)
114 Записывает в UpdatedComponent значение GetValid(NewUpdatedComponent)
115 Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
118 Если (UpdatedComponent)
120   Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(true)
121   Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.AddUniqueDynamic(this, &UBaseMovementComponent::PhysicsVolumeChanged)
123   Если (!bInOnRegister && !bInInitializeComponent)
126     Вызывает UpdatedComponent->UpdatePhysicsVolume(true)
130   Вызывает UpdatedComponent->PrimaryComponentTick.AddPrerequisite(this, PrimaryComponentTick)
133 Если (IsValid(UpdatedPrimitive))
135   Вызывает UpdatedPrimitive->OnComponentBeginOverlap.AddDynamic(this, &UBaseMovementComponent::OnBeginOverlap)
139 Вызывает UpdateTickRegistration()
```

<a id="sym-699888"></a>

## UBaseMovementComponent::PhysicsVolumeChanged

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementComponent.cpp, строка 142 · function

```
void UBaseMovementComponent::PhysicsVolumeChanged(APhysicsVolume * NewVolume)
```

AST · строки 142–147

```
143 Пустое тело функции.
```

<a id="sym-699889"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBaseMovement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699890"></a>

## FBaseMovementSimulation::GetPenetrationAdjustment

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 40 · function

```
FVector FBaseMovementSimulation::GetPenetrationAdjustment(const FHitResult & Hit) const
```

AST · строки 40–54

```
42 Если (!Hit.bStartPenetrating)
44   Возвращает FVector::ZeroVector
47 Объявляет — FVector Result;
48 Объявляет — const float PullBackDistance = FMath::Abs(BaseMovementCVars::PenetrationPullbackDistance);
49 Объявляет — const float PenetrationDepth = (Hit.PenetrationDepth > 0.f ? Hit.PenetrationDepth : 0.125f);
51 Записывает в Result значение Hit.Normal * (PenetrationDepth + PullBackDistance)
53 Возвращает Result
```

<a id="sym-699891"></a>

## FBaseMovementSimulation::OverlapTest

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 56 · function

```
bool FBaseMovementSimulation::OverlapTest(const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor) const
```

AST · строки 56–62

```
58 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(MovementOverlapTest), false, IgnoreActor);
59 Объявляет — FCollisionResponseParams ResponseParam;
60 Вызывает InitCollisionParams(QueryParams, ResponseParam)
61 Возвращает UpdatedComponent->GetWorld()->OverlapBlockingTestByChannel(Location, RotationQuat, CollisionChannel, CollisionShape, QueryParams, ResponseParam)
```

<a id="sym-699892"></a>

## FBaseMovementSimulation::InitCollisionParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 64 · function

```
void FBaseMovementSimulation::InitCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

AST · строки 64–70

```
66 Если (UpdatedPrimitive)
68   Вызывает UpdatedPrimitive->InitSweepCollisionParams(OutParams, OutResponseParam)
```

<a id="sym-699893"></a>

## FBaseMovementSimulation::ResolvePenetration

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 72 · function

```
bool FBaseMovementSimulation::ResolvePenetration(const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotationQuat) const
```

AST · строки 72–147

```
75 Объявляет — const FVector Adjustment = ProposedAdjustment;
76 Если (!Adjustment.IsZero() && UpdatedPrimitive)
78   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BaseMovementComponent_ResolvePenetration)
80   Объявляет — AActor* ActorOwner = UpdatedComponent->GetOwner();
81   Если (!ActorOwner)
83     Возвращает false
86   Вызывает UE_LOGF(LogBaseMovement, Verbose, "ResolvePenetration: %ls.%ls at location %ls inside %ls.%ls at location %ls by %.3f (netmode: %d)", *ActorOwner->GetName(), *UpdatedComponent->GetName(), *UpdatedComponent->GetComponentLocation().ToString(), *Hit.GetHitObjectHandle().GetName(), *GetNameSafe(Hit.GetComponent()), Hit.Component.IsValid() ? *Hit.GetComponent()->GetComponentLocation().ToString() : TEXT("<unknown>"), Hit.PenetrationDepth, (uint32)ActorOwner->GetNetMode())
98   Объявляет — const float OverlapInflation = BaseMovementCVars::PenetrationOverlapCheckInflation;
99   Объявляет — bool bEncroached = OverlapTest(Hit.TraceStart + Adjustment, NewRotationQuat, UpdatedPrimitive->GetCollisionObjectType(), UpdatedPrimitive->GetCollisionShape(OverlapInflation), ActorOwner);
100   Если (!bEncroached)
103     Вызывает MoveUpdatedComponent(Adjustment, NewRotationQuat, false, nullptr, ETeleportType::TeleportPhysics)
104     Вызывает UE_LOGF(LogBaseMovement, Verbose, "ResolvePenetration:   teleport by %ls", *Adjustment.ToString())
105     Возвращает true
107   Иначе
110     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, EMoveComponentFlags(MoveComponentFlags & (~MOVECOMP_NeverIgnoreBlockingOverlaps)));
113     Объявляет — FHitResult SweepOutHit(1.f);
114     Объявляет — bool bMoved = MoveUpdatedComponent(Adjustment, NewRotationQuat, true, &SweepOutHit, ETeleportType::TeleportPhysics);
115     Вызывает UE_LOGF(LogBaseMovement, Verbose, "ResolvePenetration:   sweep by %ls (success = %d)", *Adjustment.ToString(), bMoved)
118     Если (!bMoved && SweepOutHit.bStartPenetrating)
121       Объявляет — const FVector SecondMTD = GetPenetrationAdjustment(SweepOutHit);
122       Объявляет — const FVector CombinedMTD = Adjustment + SecondMTD;
123       Если (SecondMTD != Adjustment && !CombinedMTD.IsZero())
125         Записывает в bMoved значение MoveUpdatedComponent(CombinedMTD, NewRotationQuat, true, nullptr, ETeleportType::TeleportPhysics)
126         Вызывает UE_LOGF(LogBaseMovement, Verbose, "ResolvePenetration:   sweep by %ls (MTD combo success = %d)", *CombinedMTD.ToString(), bMoved)
131     Если (!bMoved)
134       Объявляет — const FVector MoveDelta = (Hit.TraceEnd - Hit.TraceStart);
135       Если (!MoveDelta.IsZero())
137         Записывает в bMoved значение MoveUpdatedComponent(Adjustment + MoveDelta, NewRotationQuat, true, nullptr, ETeleportType::TeleportPhysics)
138         Вызывает UE_LOGF(LogBaseMovement, Verbose, "ResolvePenetration:   sweep by %ls (adjusted attempt success = %d)", *(Adjustment + MoveDelta).ToString(), bMoved)
142     Возвращает bMoved
146 Возвращает false
```

<a id="sym-699894"></a>

## FBaseMovementSimulation::SafeMoveUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 149 · function

```
bool FBaseMovementSimulation::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport) const
```

AST · строки 149–176

```
151 Если (UpdatedComponent == NULL)
153   Вызывает OutHit.Reset(1.f)
154   Возвращает false
157 Объявляет — bool bMoveResult = false;
161 Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, &OutHit, Teleport)
165 Если (OutHit.bStartPenetrating && UpdatedComponent)
167   Объявляет — const FVector RequestedAdjustment = GetPenetrationAdjustment(OutHit);
168   Если (ResolvePenetration(RequestedAdjustment, OutHit, NewRotation))
171     Записывает в bMoveResult значение MoveUpdatedComponent(Delta, NewRotation, bSweep, &OutHit, Teleport)
175 Возвращает bMoveResult
```

<a id="sym-699895"></a>

## FBaseMovementSimulation::MoveUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 178 · function

```
bool FBaseMovementSimulation::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,ETeleportType Teleport) const
```

AST · строки 178–187

```
180 Если (UpdatedComponent)
182   Объявляет — const FVector NewDelta = Delta;
183   Возвращает UpdatedComponent->MoveComponent(NewDelta, NewRotation, bSweep, OutHit, MoveComponentFlags, Teleport)
186 Возвращает false
```

<a id="sym-699896"></a>

## FBaseMovementSimulation::GetUpdateComponentTransform

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/BaseMovementSimulation.cpp, строка 190 · function

```
FTransform FBaseMovementSimulation::GetUpdateComponentTransform() const
```

AST · строки 190–197

```
192 Если (ensure(UpdatedComponent))
194   Возвращает UpdatedComponent->GetComponentTransform()
196 Возвращает FTransform::Identity
```

<a id="sym-699897"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCharacterMotion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699898"></a>

## UCharacterMotionComponent::GetDefaultMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 32 · function

```
float UCharacterMotionComponent::GetDefaultMaxSpeed()
```

AST · строки 32–32

```
32 Возвращает CharacterMotionCVars::MaxSpeed
```

<a id="sym-699899"></a>

## FCharacterMotionModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 42 · prototype

```
FCharacterMotionModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-699900"></a>

## FCharacterMotionModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 48 · function

```
const TCHAR * FCharacterMotionModelDef::GetName()
```

Возвращает результат TEXT с аргументами "CharacterMotion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("CharacterMotion")
```

<a id="sym-699901"></a>

## FCharacterMotionModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 49 · function

```
int32 FCharacterMotionModelDef::GetSortPriority()
```

AST · строки 49–49

```
49 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers
```

<a id="sym-699902"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 52 · prototype

```
NP_MODEL_REGISTER(FCharacterMotionModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-699903"></a>

## UCharacterMotionComponent::UCharacterMotionComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 58 · function

```
UCharacterMotionComponent::UCharacterMotionComponent()
```

AST · строки 58–61

```
59 Пустое тело функции.
```

<a id="sym-699904"></a>

## UCharacterMotionComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 63 · function

```
void UCharacterMotionComponent::InitializeNetworkPredictionProxy()
```

AST · строки 63–69

```
65 Записывает в OwnedMovementSimulation значение MakePimpl<FCharacterMotionSimulation>()
66 Вызывает InitCharacterMotionSimulation(OwnedMovementSimulation.Get())
68 Вызывает NetworkPredictionProxy.Init<FCharacterMotionModelDef>(GetWorld(), GetReplicationProxies(), OwnedMovementSimulation.Get(), this)
```

<a id="sym-699905"></a>

## UCharacterMotionComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 71 · function

```
void UCharacterMotionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 71–127

```
74 Если (AActor* Owner = GetOwner())
76   Если (UCharacterMovementComponent* OldComp = Owner->FindComponentByClass<UCharacterMovementComponent>())
78     Если (OldComp->IsActive())
80       Вызывает OldComp->Deactivate()
84   Вызывает Owner->SetReplicatingMovement(false)
87 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
88 Объявляет — const ENetRole OwnerRole = GetOwnerRole();
91 Если (OwnerRole == ROLE_Authority && CharacterMotionCVars::RequestMispredict)
93   Записывает в FCharacterMotionSimulation::ForceMispredict значение true
94   Записывает в CharacterMotionCVars::RequestMispredict значение 0
98 Объявляет — static bool bDrawSimLocation = true;
99 Объявляет — static bool bDrawPresentationLocation = true;
```

<a id="sym-699906"></a>

## UCharacterMotionComponent::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 129 · function

```
void UCharacterMotionComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 129–135

```
131 Если (ActiveMovementSimulation)
133   Вызывает ActiveMovementSimulation->OnBeginOverlap(OverlappedComp, Other, OtherComp, OtherBodyIndex, bFromSweep, SweepResult)
```

<a id="sym-699907"></a>

## UCharacterMotionComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 137 · function

```
void UCharacterMotionComponent::ProduceInput(const int32 DeltaTimeMS,FCharacterMotionInputCmd * Cmd)
```

Передаёт управление ProduceInputDelegate.ExecuteIfBound с аргументами DeltaTimeMS, *Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 137–141

```
140 Вызывает ProduceInputDelegate.ExecuteIfBound(DeltaTimeMS, *Cmd)
```

<a id="sym-699908"></a>

## UCharacterMotionComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 143 · function

```
void UCharacterMotionComponent::RestoreFrame(const FCharacterMotionSyncState * SyncState,const FCharacterMotionAuxState * AuxState)
```

AST · строки 143–148

```
145 Объявляет — FTransform Transform(SyncState->Rotation.Quaternion(), SyncState->Location, UpdatedComponent->GetComponentTransform().GetScale3D() );
146 Вызывает UpdatedComponent->SetWorldTransform(Transform, false, nullptr, ETeleportType::TeleportPhysics)
147 Записывает в UpdatedComponent->ComponentVelocity значение SyncState->Velocity
```

<a id="sym-699909"></a>

## UCharacterMotionComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 150 · function

```
void UCharacterMotionComponent::FinalizeFrame(const FCharacterMotionSyncState * SyncState,const FCharacterMotionAuxState * AuxState)
```

AST · строки 150–157

```
153 Если (UpdatedComponent->GetComponentLocation().Equals(SyncState->Location) == false || UpdatedComponent->GetComponentQuat().Rotator().Equals(SyncState->Rotation, FCharacterMotionSimulation::ROTATOR_TOLERANCE) == false)
155   Вызывает RestoreFrame(SyncState, AuxState)
```

<a id="sym-699910"></a>

## UCharacterMotionComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 159 · function

```
void UCharacterMotionComponent::InitializeSimulationState(FCharacterMotionSyncState * Sync,FCharacterMotionAuxState * Aux)
```

AST · строки 159–169

```
161 Вызывает npCheckSlow(UpdatedComponent)
162 Вызывает npCheckSlow(Sync)
163 Вызывает npCheckSlow(Aux)
165 Записывает в Sync->Location значение UpdatedComponent->GetComponentLocation()
166 Записывает в Sync->Rotation значение UpdatedComponent->GetComponentQuat().Rotator()
168 Записывает в Aux->MaxSpeed значение GetDefaultMaxSpeed()
```

<a id="sym-699911"></a>

## UCharacterMotionComponent::InitCharacterMotionSimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 172 · function

```
void UCharacterMotionComponent::InitCharacterMotionSimulation(FCharacterMotionSimulation * Simulation)
```

AST · строки 172–179

```
174 Вызывает check(UpdatedComponent)
175 Вызывает check(ActiveMovementSimulation == nullptr)
176 Записывает в ActiveMovementSimulation значение Simulation
178 Вызывает Simulation->SetComponents(UpdatedComponent, UpdatedPrimitive)
```

<a id="sym-699912"></a>

## UCharacterMotionComponent::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 181 · function

```
float UCharacterMotionComponent::GetMaxMoveSpeed() const
```

AST · строки 181–188

```
183 Если (const FCharacterMotionAuxState* AuxState = NetworkPredictionProxy.ReadAuxState<FCharacterMotionAuxState>())
185   Возвращает AuxState->MaxSpeed
187 Возвращает 0
```

<a id="sym-699913"></a>

## UCharacterMotionComponent::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 190 · function

```
void UCharacterMotionComponent::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

AST · строки 190–196

```
192 Вызывает NetworkPredictionProxy.WriteAuxState<FCharacterMotionAuxState>([NewMaxMoveSpeed](FCharacterMotionAuxState& AuxState) { AuxState.MaxSpeed = NewMaxMoveSpeed; }, "SetMaxMoveSpeed")
```

<a id="sym-699914"></a>

## UCharacterMotionComponent::SetMaxMoveSpeed::__anon6d16bcbc0102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 193 · function

```
UCharacterMotionComponent::SetMaxMoveSpeed::__anon6d16bcbc0102(FCharacterMotionAuxState& AuxState)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [NewMaxMoveSpeed]
194 Записывает в AuxState.MaxSpeed значение NewMaxMoveSpeed
```

<a id="sym-699915"></a>

## UCharacterMotionComponent::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 198 · function

```
void UCharacterMotionComponent::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

AST · строки 198–204

```
200 Вызывает NetworkPredictionProxy.WriteAuxState<FCharacterMotionAuxState>([AdditiveMaxMoveSpeed](FCharacterMotionAuxState& AuxState) { AuxState.MaxSpeed += AdditiveMaxMoveSpeed; }, "AddMaxMoveSpeed")
```

<a id="sym-699916"></a>

## UCharacterMotionComponent::AddMaxMoveSpeed::__anon6d16bcbc0202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionComponent.cpp, строка 201 · function

```
UCharacterMotionComponent::AddMaxMoveSpeed::__anon6d16bcbc0202(FCharacterMotionAuxState& AuxState)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [AdditiveMaxMoveSpeed]
202 Обновляет AuxState.MaxSpeed операцией += с AdditiveMaxMoveSpeed
```

<a id="sym-699917"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCharacterMotionSimulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699918"></a>

## FCharacterMotionAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 19 · function

```
bool FCharacterMotionAuxState::ShouldReconcile(const FCharacterMotionAuxState & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-699919"></a>

## FCharacterMotionSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 24 · function

```
bool FCharacterMotionSyncState::ShouldReconcile(const FCharacterMotionSyncState & AuthorityState) const
```

AST · строки 24–28

```
26 Объявляет — const float ErrorTolerance = CharacterMotionSimCVars::ErrorTolerance;
27 Возвращает !AuthorityState.Location.Equals(Location, ErrorTolerance)
```

<a id="sym-699920"></a>

## FFloorTestResult::SetFromSweep

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 35 · function

```
void FFloorTestResult::SetFromSweep(const FHitResult & InHit,const float InSweepFloorDist,const bool bIsWalkableFloor)
```

AST · строки 35–41

```
37 Записывает в bBlockingHit значение InHit.IsValidBlockingHit()
38 Записывает в bWalkableFloor значение bIsWalkableFloor
39 Записывает в FloorDist значение InSweepFloorDist
40 Записывает в HitResult значение InHit
```

<a id="sym-699921"></a>

## FCharacterMotionSimulation::IsExceedingMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 43 · function

```
bool FCharacterMotionSimulation::IsExceedingMaxSpeed(const FVector & Velocity,float InMaxSpeed) const
```

AST · строки 43–51

```
45 Записывает в InMaxSpeed значение FMath::Max(0.f, InMaxSpeed)
46 Объявляет — const float MaxSpeedSquared = FMath::Square(InMaxSpeed);
49 Объявляет — const float OverVelocityPercent = 1.01f;
50 Возвращает (Velocity.SizeSquared() > MaxSpeedSquared * OverVelocityPercent)
```

<a id="sym-699922"></a>

## FCharacterMotionSimulation::ComputeSlideVector

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 53 · function

```
FVector FCharacterMotionSimulation::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

AST · строки 53–56

```
55 Возвращает FVector::VectorPlaneProject(Delta, Normal) * Time
```

<a id="sym-699923"></a>

## FCharacterMotionSimulation::TwoWallAdjust

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 58 · function

```
void FCharacterMotionSimulation::TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal) const
```

AST · строки 58–91

```
60 Объявляет — FVector Delta = OutDelta;
61 Объявляет — const FVector HitNormal = Hit.Normal;
63 Если ((OldHitNormal | HitNormal) <= 0.f)
65   Объявляет — const FVector DesiredDir = Delta;
66   Объявляет — FVector NewDir = (HitNormal ^ OldHitNormal);
67   Записывает в NewDir значение NewDir.GetSafeNormal()
68   Записывает в Delta значение (Delta | NewDir) * (1.f - Hit.Time) * NewDir
69   Если ((DesiredDir | Delta) < 0.f)
71     Записывает в Delta значение -1.f * Delta
74 Иначе
76   Объявляет — const FVector DesiredDir = Delta;
77   Записывает в Delta значение ComputeSlideVector(Delta, 1.f - Hit.Time, HitNormal, Hit)
78   Если ((Delta | DesiredDir) <= 0.f)
80     Записывает в Delta значение FVector::ZeroVector
82   Иначе
82     Если ( FMath::Abs((HitNormal | OldHitNormal) - 1.f) < KINDA_SMALL_NUMBER )
86       Обновляет Delta операцией += с HitNormal * 0.01f
90 Записывает в OutDelta значение Delta
```

<a id="sym-699924"></a>

## FCharacterMotionSimulation::SlideAlongSurface

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 93 · function

```
float FCharacterMotionSimulation::SlideAlongSurface(const FVector & Delta,float Time,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

AST · строки 93–142

```
95 Если (!Hit.bBlockingHit)
97   Возвращает 0.f
100 Объявляет — float PercentTimeApplied = 0.f;
101 Объявляет — const FVector OldHitNormal = Normal;
103 Объявляет — FVector SlideDelta = ComputeSlideVector(Delta, Time, Normal, Hit);
105 Если ((SlideDelta | Delta) > 0.f)
107   Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, ETeleportType::None)
109   Объявляет — const float FirstHitPercent = Hit.Time;
110   Записывает в PercentTimeApplied значение FirstHitPercent
111   Если (Hit.IsValidBlockingHit())
114     Если (bHandleImpact)
120     Вызывает TwoWallAdjust(SlideDelta, Hit, OldHitNormal)
123     Если (!SlideDelta.IsNearlyZero(1e-3f) && (SlideDelta | Delta) > 0.f)
126       Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, ETeleportType::None)
127       Объявляет — const float SecondHitPercent = Hit.Time * (1.f - FirstHitPercent);
128       Обновляет PercentTimeApplied операцией += с SecondHitPercent
131       Если (bHandleImpact && Hit.bBlockingHit)
138   Возвращает FMath::Clamp(PercentTimeApplied, 0.f, 1.f)
141 Возвращает 0.f
```

<a id="sym-699925"></a>

## FCharacterMotionSimulation::InvalidateCache

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 145 · function

```
void FCharacterMotionSimulation::InvalidateCache()
```

Передаёт управление CachedFloor.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает CachedFloor.Clear()
```

<a id="sym-699926"></a>

## FCharacterMotionSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 151 · function

```
void FCharacterMotionSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output)
```

AST · строки 151–186

```
153 Вызывает InvalidateCache()
154 Записывает в *Output.Sync значение *Input.Sync
156 Объявляет — const float DeltaSeconds = (float)TimeStep.StepMS / 1000.f;
165 Объявляет — const FRotator LocalSpaceRotation = ComputeLocalRotation(TimeStep, Input, Output);
167 Обновляет Output.Sync->Rotation операцией += с (LocalSpaceRotation * DeltaSeconds)
168 Вызывает Output.Sync->Rotation.Normalize()
170 Объявляет — const FVector LocalSpaceMovementInput = ComputeLocalInput(TimeStep, Input, Output);
178 Вызывает PerformMovement(DeltaSeconds, Input, Output, LocalSpaceMovementInput)
181 Объявляет — const FTransform UpdateComponentTransform = GetUpdateComponentTransform();
182 Записывает в Output.Sync->Location значение UpdateComponentTransform.GetLocation()
```

<a id="sym-699927"></a>

## FCharacterMotionSimulation::ComputeLocalRotation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 189 · function

```
FRotator FCharacterMotionSimulation::ComputeLocalRotation(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

AST · строки 189–198

```
191 Объявляет — FRotator LocalRotation = Input.Cmd->RotationInput;
194 Записывает в LocalRotation.Pitch значение 0.f
195 Записывает в LocalRotation.Roll значение 0.f
197 Возвращает LocalRotation
```

<a id="sym-699928"></a>

## FCharacterMotionSimulation::ComputeLocalInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 201 · function

```
FVector FCharacterMotionSimulation::ComputeLocalInput(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

AST · строки 201–227

```
203 Объявляет — FVector LocalInput = Output.Sync->Rotation.RotateVector(Input.Cmd->MovementInput);
206 Выбор ветви — switch (Input.Sync->MovementMode)
208   Ветка ECharacterMovementMode::Walking
210     Записывает в LocalInput.Z значение 0.f
212     Записывает в LocalInput значение LocalInput.GetSafeNormal()
213     Выходит из ближайшего цикла или switch — break;
216   Ветка ECharacterMovementMode::Falling
218     Записывает в LocalInput.Z значение 0.f
219     Выходит из ближайшего цикла или switch — break;
222   Ветка default
223     Выходит из ближайшего цикла или switch — break;
226 Возвращает LocalInput
```

<a id="sym-699929"></a>

## FCharacterMotionSimulation::ComputeVelocity

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 230 · function

```
FVector FCharacterMotionSimulation::ComputeVelocity(float DeltaSeconds,const FVector & InitialVelocity,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput) const
```

AST · строки 230–280

```
232 Объявляет — const FVector ControlAcceleration = LocalSpaceMovementInput.GetClampedToMaxSize(1.f);
233 Объявляет — FVector Velocity = InitialVelocity;
235 Объявляет — const float AnalogInputModifier = (ControlAcceleration.SizeSquared() > 0.f ? ControlAcceleration.Size() : 0.f);
236 Объявляет — const float MaxPawnSpeed = Input.Aux->MaxSpeed * AnalogInputModifier;
237 Объявляет — const bool bExceedingMaxSpeed = IsExceedingMaxSpeed(Velocity, MaxPawnSpeed);
239 Если (AnalogInputModifier > 0.f && !bExceedingMaxSpeed)
242   Если (Velocity.SizeSquared() > 0.f)
246     Объявляет — const float TimeScale = FMath::Clamp(DeltaSeconds * Input.Aux->TurningBoost, 0.f, 1.f);
247     Записывает в Velocity значение Velocity + (ControlAcceleration * Velocity.Size() - Velocity) * TimeScale
250 Иначе
253   Если (Velocity.SizeSquared() > 0.f)
256     Объявляет — const FVector OldVelocity = Velocity;
257     Объявляет — const float VelSize = FMath::Max(Velocity.Size() - FMath::Abs(Input.Aux->Deceleration) * DeltaSeconds, 0.f);
258     Записывает в Velocity значение Velocity.GetSafeNormal() * VelSize
261     Если (bExceedingMaxSpeed && Velocity.SizeSquared() < FMath::Square(MaxPawnSpeed))
263       Записывает в Velocity значение OldVelocity.GetSafeNormal() * MaxPawnSpeed
269 Объявляет — const float NewMaxSpeed = (IsExceedingMaxSpeed(Velocity, MaxPawnSpeed)) ? Velocity.Size() : MaxPawnSpeed;
270 Обновляет Velocity операцией += с ControlAcceleration * FMath::Abs(Input.Aux->Acceleration) * DeltaSeconds
271 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxSpeed)
273 Если (FCharacterMotionSimulation::ForceMispredict)
275   Обновляет Velocity операцией += с CMForceMispredictVelocityMagnitude
276   Записывает в FCharacterMotionSimulation::ForceMispredict значение false
279 Возвращает Velocity
```

<a id="sym-699930"></a>

## FCharacterMotionSimulation::PerformMovement

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 283 · function

```
void FCharacterMotionSimulation::PerformMovement(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

AST · строки 283–317

```
291 Выбор ветви — switch (Input.Sync->MovementMode)
293   Ветка ECharacterMovementMode::None
294     Выходит из ближайшего цикла или switch — break;
296   Ветка ECharacterMovementMode::Walking
297     Вызывает Movement_Walking(DeltaSeconds, Input, Output, LocalSpaceMovementInput)
298     Выходит из ближайшего цикла или switch — break;
300   Ветка ECharacterMovementMode::Falling
301     Вызывает Movement_Falling(DeltaSeconds, Input, Output, LocalSpaceMovementInput)
302     Выходит из ближайшего цикла или switch — break;
304   Ветка default
305     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-699931"></a>

## FCharacterMotionSimulation::Movement_Walking

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 320 · function

```
void FCharacterMotionSimulation::Movement_Walking(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

AST · строки 320–367

```
322 Записывает в Output.Sync->Velocity значение ComputeVelocity(DeltaSeconds, Input.Sync->Velocity, Input, Output, LocalSpaceMovementInput)
323 Записывает в Output.Sync->Velocity.Z значение 0.f
325 Объявляет — FVector Delta = Output.Sync->Velocity * DeltaSeconds;
326 Объявляет — const FQuat OutputQuat = Output.Sync->Rotation.Quaternion();
327 Объявляет — FHitResult Hit(1.f);
329 Если (!Delta.IsNearlyZero(1e-6f))
331   Вызывает SafeMoveUpdatedComponent(Delta, OutputQuat, true, Hit, ETeleportType::None)
336 Если (!UpdatedPrimitive)
338   Завершает вызов без значения
341 Вызывает FindFloor(Input, Output, UpdatedPrimitive->GetComponentLocation(), CachedFloor)
342 Если (!CachedFloor.IsWalkableFloor())
344   Вызывает SetMovementMode(ECharacterMovementMode::Falling, Input, Output)
346   Завершает вызов без значения
349 Если (Hit.IsValidBlockingHit())
352   Вызывает SlideAlongSurface(Delta, 1.f - Hit.Time, OutputQuat, Hit.Normal, Hit, true)
355 Если (!UpdatedPrimitive)
357   Завершает вызов без значения
360 Вызывает FindFloor(Input, Output, UpdatedPrimitive->GetComponentLocation(), CachedFloor)
361 Если (!CachedFloor.IsWalkableFloor())
363   Вызывает SetMovementMode(ECharacterMovementMode::Falling, Input, Output)
365   Завершает вызов без значения
```

<a id="sym-699932"></a>

## FCharacterMotionSimulation::Movement_Falling

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 370 · function

```
void FCharacterMotionSimulation::Movement_Falling(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

AST · строки 370–427

```
372 Объявляет — const FVector InputVelocity = Input.Sync->Velocity;
375 Объявляет — const FVector HorizontalVelocity = FVector(InputVelocity.X, InputVelocity.Y, 0.f);
376 Записывает в Output.Sync->Velocity значение ComputeVelocity(DeltaSeconds, HorizontalVelocity, Input, Output, LocalSpaceMovementInput)
377 Записывает в Output.Sync->Velocity.Z значение InputVelocity.Z
379 Объявляет — FVector OldVelocity = Output.Sync->Velocity;
380 Объявляет — FVector Delta = OldVelocity * DeltaSeconds;
381 Объявляет — const FQuat OutputQuat = Output.Sync->Rotation.Quaternion();
383 Объявляет — const FVector Gravity = ComputeGravity(DeltaSeconds, Input, Output, Delta);
384 Объявляет — const FVector FallVelocity = OldVelocity + (Gravity * DeltaSeconds);
387 Объявляет — FVector FallDelta = 0.5f * (OldVelocity + FallVelocity) * DeltaSeconds;
389 Объявляет — FHitResult Hit(1.f);
390 Вызывает SafeMoveUpdatedComponent(FallDelta, OutputQuat, true, Hit, ETeleportType::None)
393 Записывает в Output.Sync->Velocity.Z значение 0.5f * (OldVelocity.Z + (FallVelocity.Z * Hit.Time))
396 Если (Hit.IsValidBlockingHit() && UpdatedPrimitive)
398   Если (IsValidLandingSpot(UpdatedPrimitive->GetComponentLocation(), Hit, Input, Output, FallDelta))
400     Вызывает SetMovementMode(ECharacterMovementMode::Walking, Input, Output)
402     Завершает вызов без значения
405   Объявляет — float LastMoveTimeSlice = DeltaSeconds;
406   Объявляет — float SubTimeTickRemaining = LastMoveTimeSlice * (1.f - Hit.Time);
408   Объявляет — const FVector OldHitNormal = Hit.Normal;
409   Объявляет — const FVector DeflectDelta = ComputeSlideVector(FallDelta, 1.f - Hit.Time, OldHitNormal, Hit);
411   Если (SubTimeTickRemaining > KINDA_SMALL_NUMBER && (DeflectDelta | FallDelta) > 0.f)
414     Вызывает SafeMoveUpdatedComponent(DeflectDelta, OutputQuat, true, Hit, ETeleportType::None)
416     Если (Hit.IsValidBlockingHit() && UpdatedPrimitive)
418       Если (IsValidLandingSpot(UpdatedPrimitive->GetComponentLocation(), Hit, Input, Output, DeflectDelta))
420         Вызывает SetMovementMode(ECharacterMovementMode::Walking, Input, Output)
422         Завершает вызов без значения
```

<a id="sym-699933"></a>

## FCharacterMotionSimulation::SetMovementMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 430 · function

```
void FCharacterMotionSimulation::SetMovementMode(ECharacterMovementMode MovementMode,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output)
```

AST · строки 430–439

```
432 Записывает в Output.Sync->MovementMode значение MovementMode
435 Если (MovementMode == ECharacterMovementMode::Walking)
437   Записывает в Output.Sync->Velocity.Z значение 0.f
```

<a id="sym-699934"></a>

## FCharacterMotionSimulation::ComputeGravity

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 442 · function

```
FVector FCharacterMotionSimulation::ComputeGravity(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Delta) const
```

Возвращает результат FVector с аргументами 0.f, 0.f, -9800.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–449

```
448 Возвращает FVector(0.f, 0.f, -9800.f)
```

<a id="sym-699935"></a>

## FCharacterMotionSimulation::IsWalkable

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 452 · function

```
bool FCharacterMotionSimulation::IsWalkable(const FHitResult & Hit,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

AST · строки 452–487

```
458 Если (!Hit.IsValidBlockingHit())
461   Возвращает false
465 Если (Hit.ImpactNormal.Z < KINDA_SMALL_NUMBER)
467   Возвращает false
470 Объявляет — float TestWalkableZ = Input.Aux->WalkableFloorZ;
473 Объявляет — const UPrimitiveComponent* HitComponent = Hit.Component.Get();
474 Если (HitComponent)
476   Объявляет — const FWalkableSlopeOverride& SlopeOverride = HitComponent->GetWalkableSlopeOverride();
477   Записывает в TestWalkableZ значение SlopeOverride.ModifyWalkableFloorZ(TestWalkableZ)
481 Если (Hit.ImpactNormal.Z < TestWalkableZ)
483   Возвращает false
486 Возвращает true
```

<a id="sym-699936"></a>

## FCharacterMotionSimulation::IsValidLandingSpot

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 489 · function

```
bool FCharacterMotionSimulation::IsValidLandingSpot(const FVector & Location,const FHitResult & Hit,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Delta) const
```

AST · строки 489–521

```
495 Если (!Hit.bBlockingHit)
497   Возвращает false
500 Если (Hit.bStartPenetrating)
502   Возвращает false
506 Если (!IsWalkable(Hit, Input, Output))
508   Возвращает false
512 Объявляет — FFloorTestResult FloorResult;
513 Вызывает FindFloor(Input, Output, Location, FloorResult)
515 Если (!FloorResult.IsWalkableFloor())
517   Возвращает false
520 Возвращает true
```

<a id="sym-699937"></a>

## FCharacterMotionSimulation::FindFloor

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 524 · function

```
void FCharacterMotionSimulation::FindFloor(const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Location,FFloorTestResult & OutFloorResult) const
```

AST · строки 524–535

```
526 Если (!UpdatedComponent || !UpdatedComponent->IsQueryCollisionEnabled())
528   Вызывает OutFloorResult.Clear()
529   Завершает вызов без значения
533 Объявляет — const float SweepDistance = Input.Aux->FloorSweepDistance;
534 Вызывает ComputeFloorDist(Input, Output, Location, OutFloorResult, SweepDistance)
```

<a id="sym-699938"></a>

## FCharacterMotionSimulation::ComputeFloorDist

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 538 · function

```
void FCharacterMotionSimulation::ComputeFloorDist(const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Location,FFloorTestResult & OutFloorResult,float SweepDistance) const
```

AST · строки 538–606

```
540 Вызывает OutFloorResult.Clear()
543 Если (SweepDistance > 0.f && UpdatedPrimitive)
545   Объявляет — FHitResult Hit(1.f);
546   Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(ComputeFloorDist), false, UpdatedPrimitive->GetOwner());
547   Объявляет — FCollisionResponseParams ResponseParam;
548   Вызывает InitCollisionParams(QueryParams, ResponseParam)
549   Объявляет — const ECollisionChannel CollisionChannel = UpdatedComponent->GetCollisionObjectType();
554   Объявляет — float PawnRadius, PawnHalfHeight;
555   Вызывает UpdatedPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
557   Объявляет — const float ShrinkScale = 0.9f;
558   Объявляет — const float ShrinkScaleOverlap = 0.1f;
559   Объявляет — float ShrinkHeight = (PawnHalfHeight - PawnRadius) * (1.f - ShrinkScale);
560   Объявляет — float TraceDist = SweepDistance + ShrinkHeight;
561   Объявляет — FCollisionShape CapsuleShape = FCollisionShape::MakeCapsule(PawnRadius, PawnHalfHeight - ShrinkHeight);
564   Объявляет — const FVector SweepDirection = FVector(0.f, 0.f, -SweepDistance);
565   Объявляет — bool bBlockingHit = FloorSweepTest(Hit, Location, Location + SweepDirection, CollisionChannel, CapsuleShape, QueryParams, ResponseParam);
567   Если (bBlockingHit)
591     Объявляет — const float MAX_FLOOR_DIST = 1.5f;
592     Объявляет — const float MaxPenetrationAdjust = FMath::Max(MAX_FLOOR_DIST, PawnRadius);
593     Объявляет — const float SweepResult = FMath::Max(-MaxPenetrationAdjust, Hit.Time * TraceDist - ShrinkHeight);
595     Вызывает OutFloorResult.SetFromSweep(Hit, SweepResult, false)
596     Если (Hit.IsValidBlockingHit() && IsWalkable(Hit, Input, Output))
598       Если (SweepResult <= SweepDistance)
601         Записывает в OutFloorResult.bWalkableFloor значение true
```

<a id="sym-699939"></a>

## FCharacterMotionSimulation::FloorSweepTest

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 609 · function

```
bool FCharacterMotionSimulation::FloorSweepTest(FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam) const
```

AST · строки 609–627

```
619 Объявляет — bool bBlockingHit = false;
621 Если (UpdatedPrimitive)
623   Записывает в bBlockingHit значение UpdatedPrimitive->GetWorld()->SweepSingleByChannel(OutHit, Start, End, FQuat::Identity, TraceChannel, CollisionShape, Params, ResponseParam)
626 Возвращает bBlockingHit
```

<a id="sym-699940"></a>

## FCharacterMotionSimulation::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/CharacterMotionSimulation.cpp, строка 630 · function

```
void FCharacterMotionSimulation::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 630–633

```
631 Пустое тело функции.
```

<a id="sym-699941"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFlyingMovement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699942"></a>

## UFlyingMovementComponent::GetDefaultMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 32 · function

```
float UFlyingMovementComponent::GetDefaultMaxSpeed()
```

AST · строки 32–32

```
32 Возвращает FlyingMovementCVars::MaxSpeed
```

<a id="sym-699943"></a>

## FFlyingMovementModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 42 · prototype

```
FFlyingMovementModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-699944"></a>

## FFlyingMovementModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 48 · function

```
const TCHAR * FFlyingMovementModelDef::GetName()
```

Возвращает результат TEXT с аргументами "FlyingMovement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("FlyingMovement")
```

<a id="sym-699945"></a>

## FFlyingMovementModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 49 · function

```
int32 FFlyingMovementModelDef::GetSortPriority()
```

AST · строки 49–49

```
49 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers
```

<a id="sym-699946"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 52 · prototype

```
NP_MODEL_REGISTER(FFlyingMovementModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-699947"></a>

## UFlyingMovementComponent::UFlyingMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 58 · function

```
UFlyingMovementComponent::UFlyingMovementComponent()
```

AST · строки 58–61

```
59 Пустое тело функции.
```

<a id="sym-699948"></a>

## UFlyingMovementComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 63 · function

```
void UFlyingMovementComponent::InitializeNetworkPredictionProxy()
```

AST · строки 63–69

```
65 Записывает в OwnedMovementSimulation значение MakePimpl<FFlyingMovementSimulation>()
66 Вызывает InitFlyingMovementSimulation(OwnedMovementSimulation.Get())
68 Вызывает NetworkPredictionProxy.Init<FFlyingMovementModelDef>(GetWorld(), GetReplicationProxies(), OwnedMovementSimulation.Get(), this)
```

<a id="sym-699949"></a>

## UFlyingMovementComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 71 · function

```
void UFlyingMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 71–127

```
74 Если (AActor* Owner = GetOwner())
76   Если (UCharacterMovementComponent* OldComp = Owner->FindComponentByClass<UCharacterMovementComponent>())
78     Если (OldComp->IsActive())
80       Вызывает OldComp->Deactivate()
84   Вызывает Owner->SetReplicatingMovement(false)
87 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
88 Объявляет — const ENetRole OwnerRole = GetOwnerRole();
91 Если (OwnerRole == ROLE_Authority && FlyingMovementCVars::RequestMispredict)
93   Записывает в FFlyingMovementSimulation::ForceMispredict значение true
94   Записывает в FlyingMovementCVars::RequestMispredict значение 0
98 Объявляет — static bool bDrawSimLocation = true;
99 Объявляет — static bool bDrawPresentationLocation = true;
```

<a id="sym-699950"></a>

## UFlyingMovementComponent::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 129 · function

```
void UFlyingMovementComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 129–135

```
131 Если (ActiveMovementSimulation)
133   Вызывает ActiveMovementSimulation->OnBeginOverlap(OverlappedComp, Other, OtherComp, OtherBodyIndex, bFromSweep, SweepResult)
```

<a id="sym-699951"></a>

## UFlyingMovementComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 137 · function

```
void UFlyingMovementComponent::ProduceInput(const int32 DeltaTimeMS,FFlyingMovementInputCmd * Cmd)
```

Передаёт управление ProduceInputDelegate.ExecuteIfBound с аргументами DeltaTimeMS, *Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 137–141

```
140 Вызывает ProduceInputDelegate.ExecuteIfBound(DeltaTimeMS, *Cmd)
```

<a id="sym-699952"></a>

## UFlyingMovementComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 143 · function

```
void UFlyingMovementComponent::RestoreFrame(const FFlyingMovementSyncState * SyncState,const FFlyingMovementAuxState * AuxState)
```

AST · строки 143–148

```
145 Объявляет — FTransform Transform(SyncState->Rotation.Quaternion(), SyncState->Location, UpdatedComponent->GetComponentTransform().GetScale3D() );
146 Вызывает UpdatedComponent->SetWorldTransform(Transform, false, nullptr, ETeleportType::TeleportPhysics)
147 Записывает в UpdatedComponent->ComponentVelocity значение SyncState->Velocity
```

<a id="sym-699953"></a>

## UFlyingMovementComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 150 · function

```
void UFlyingMovementComponent::FinalizeFrame(const FFlyingMovementSyncState * SyncState,const FFlyingMovementAuxState * AuxState)
```

AST · строки 150–157

```
153 Если (UpdatedComponent->GetComponentLocation().Equals(SyncState->Location) == false || UpdatedComponent->GetComponentQuat().Rotator().Equals(SyncState->Rotation, FFlyingMovementSimulation::ROTATOR_TOLERANCE) == false)
155   Вызывает RestoreFrame(SyncState, AuxState)
```

<a id="sym-699954"></a>

## UFlyingMovementComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 159 · function

```
void UFlyingMovementComponent::InitializeSimulationState(FFlyingMovementSyncState * Sync,FFlyingMovementAuxState * Aux)
```

AST · строки 159–169

```
161 Вызывает npCheckSlow(UpdatedComponent)
162 Вызывает npCheckSlow(Sync)
163 Вызывает npCheckSlow(Aux)
165 Записывает в Sync->Location значение UpdatedComponent->GetComponentLocation()
166 Записывает в Sync->Rotation значение UpdatedComponent->GetComponentQuat().Rotator()
168 Записывает в Aux->MaxSpeed значение GetDefaultMaxSpeed()
```

<a id="sym-699955"></a>

## UFlyingMovementComponent::InitFlyingMovementSimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 172 · function

```
void UFlyingMovementComponent::InitFlyingMovementSimulation(FFlyingMovementSimulation * Simulation)
```

AST · строки 172–179

```
174 Вызывает check(UpdatedComponent)
175 Вызывает check(ActiveMovementSimulation == nullptr)
176 Записывает в ActiveMovementSimulation значение Simulation
178 Вызывает Simulation->SetComponents(UpdatedComponent, UpdatedPrimitive)
```

<a id="sym-699956"></a>

## UFlyingMovementComponent::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 181 · function

```
float UFlyingMovementComponent::GetMaxMoveSpeed() const
```

AST · строки 181–188

```
183 Если (const FFlyingMovementAuxState* AuxState = NetworkPredictionProxy.ReadAuxState<FFlyingMovementAuxState>())
185   Возвращает AuxState->MaxSpeed
187 Возвращает 0
```

<a id="sym-699957"></a>

## UFlyingMovementComponent::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 190 · function

```
void UFlyingMovementComponent::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

AST · строки 190–196

```
192 Вызывает NetworkPredictionProxy.WriteAuxState<FFlyingMovementAuxState>([NewMaxMoveSpeed](FFlyingMovementAuxState& AuxState) { AuxState.MaxSpeed = NewMaxMoveSpeed; }, "SetMaxMoveSpeed")
```

<a id="sym-699958"></a>

## UFlyingMovementComponent::SetMaxMoveSpeed::__anon041bda0d0102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 193 · function

```
UFlyingMovementComponent::SetMaxMoveSpeed::__anon041bda0d0102(FFlyingMovementAuxState& AuxState)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [NewMaxMoveSpeed]
194 Записывает в AuxState.MaxSpeed значение NewMaxMoveSpeed
```

<a id="sym-699959"></a>

## UFlyingMovementComponent::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 198 · function

```
void UFlyingMovementComponent::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

AST · строки 198–204

```
200 Вызывает NetworkPredictionProxy.WriteAuxState<FFlyingMovementAuxState>([AdditiveMaxMoveSpeed](FFlyingMovementAuxState& AuxState) { AuxState.MaxSpeed += AdditiveMaxMoveSpeed; }, "AddMaxMoveSpeed")
```

<a id="sym-699960"></a>

## UFlyingMovementComponent::AddMaxMoveSpeed::__anon041bda0d0202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementComponent.cpp, строка 201 · function

```
UFlyingMovementComponent::AddMaxMoveSpeed::__anon041bda0d0202(FFlyingMovementAuxState& AuxState)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [AdditiveMaxMoveSpeed]
202 Обновляет AuxState.MaxSpeed операцией += с AdditiveMaxMoveSpeed
```

<a id="sym-699961"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFlyingPawnSimulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699962"></a>

## FFlyingMovementAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 18 · function

```
bool FFlyingMovementAuxState::ShouldReconcile(const FFlyingMovementAuxState & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–21

```
20 Возвращает false
```

<a id="sym-699963"></a>

## FFlyingMovementSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 23 · function

```
bool FFlyingMovementSyncState::ShouldReconcile(const FFlyingMovementSyncState & AuthorityState) const
```

AST · строки 23–28

```
25 Объявляет — const float ErrorTolerance = FlyingPawnSimCVars::ErrorTolerance;
26 Вызывает UE_NP_TRACE_RECONCILE(!AuthorityState.Location.Equals(Location, ErrorTolerance), "Loc:")
27 Возвращает false
```

<a id="sym-699964"></a>

## IsExceedingMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 35 · function

```
bool IsExceedingMaxSpeed(const FVector & Velocity,float InMaxSpeed)
```

AST · строки 35–43

```
37 Записывает в InMaxSpeed значение FMath::Max(0.f, InMaxSpeed)
38 Объявляет — const float MaxSpeedSquared = FMath::Square(InMaxSpeed);
41 Объявляет — const float OverVelocityPercent = 1.01f;
42 Возвращает (Velocity.SizeSquared() > MaxSpeedSquared * OverVelocityPercent)
```

<a id="sym-699965"></a>

## ComputeSlideVector

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 45 · function

```
FVector ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit)
```

AST · строки 45–48

```
47 Возвращает FVector::VectorPlaneProject(Delta, Normal) * Time
```

<a id="sym-699966"></a>

## TwoWallAdjust

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 50 · function

```
void TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal)
```

AST · строки 50–83

```
52 Объявляет — FVector Delta = OutDelta;
53 Объявляет — const FVector HitNormal = Hit.Normal;
55 Если ((OldHitNormal | HitNormal) <= 0.f)
57   Объявляет — const FVector DesiredDir = Delta;
58   Объявляет — FVector NewDir = (HitNormal ^ OldHitNormal);
59   Записывает в NewDir значение NewDir.GetSafeNormal()
60   Записывает в Delta значение (Delta | NewDir) * (1.f - Hit.Time) * NewDir
61   Если ((DesiredDir | Delta) < 0.f)
63     Записывает в Delta значение -1.f * Delta
66 Иначе
68   Объявляет — const FVector DesiredDir = Delta;
69   Записывает в Delta значение ComputeSlideVector(Delta, 1.f - Hit.Time, HitNormal, Hit)
70   Если ((Delta | DesiredDir) <= 0.f)
72     Записывает в Delta значение FVector::ZeroVector
74   Иначе
74     Если ( FMath::Abs((HitNormal | OldHitNormal) - 1.f) < KINDA_SMALL_NUMBER )
78       Обновляет Delta операцией += с HitNormal * 0.01f
82 Записывает в OutDelta значение Delta
```

<a id="sym-699967"></a>

## FFlyingMovementSimulation::SlideAlongSurface

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 85 · function

```
float FFlyingMovementSimulation::SlideAlongSurface(const FVector & Delta,float Time,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

AST · строки 85–134

```
87 Если (!Hit.bBlockingHit)
89   Возвращает 0.f
92 Объявляет — float PercentTimeApplied = 0.f;
93 Объявляет — const FVector OldHitNormal = Normal;
95 Объявляет — FVector SlideDelta = ComputeSlideVector(Delta, Time, Normal, Hit);
97 Если ((SlideDelta | Delta) > 0.f)
99   Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, ETeleportType::None)
101   Объявляет — const float FirstHitPercent = Hit.Time;
102   Записывает в PercentTimeApplied значение FirstHitPercent
103   Если (Hit.IsValidBlockingHit())
106     Если (bHandleImpact)
112     Вызывает TwoWallAdjust(SlideDelta, Hit, OldHitNormal)
115     Если (!SlideDelta.IsNearlyZero(1e-3f) && (SlideDelta | Delta) > 0.f)
118       Вызывает SafeMoveUpdatedComponent(SlideDelta, Rotation, true, Hit, ETeleportType::None)
119       Объявляет — const float SecondHitPercent = Hit.Time * (1.f - FirstHitPercent);
120       Обновляет PercentTimeApplied операцией += с SecondHitPercent
123       Если (bHandleImpact && Hit.bBlockingHit)
130   Возвращает FMath::Clamp(PercentTimeApplied, 0.f, 1.f)
133 Возвращает 0.f
```

<a id="sym-699968"></a>

## FFlyingMovementSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 139 · function

```
void FFlyingMovementSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<FlyingMovementStateTypes> & Input,const TNetSimOutput<FlyingMovementStateTypes> & Output)
```

AST · строки 139–246

```
141 Записывает в *Output.Sync значение *Input.Sync
143 Объявляет — const float DeltaSeconds = (float)TimeStep.StepMS / 1000.f;
152 Обновляет Output.Sync->Rotation операцией += с (Input.Cmd->RotationInput * DeltaSeconds)
153 Вызывает Output.Sync->Rotation.Normalize()
155 Объявляет — const FQuat OutputQuat = Output.Sync->Rotation.Quaternion();
157 Объявляет — const FVector LocalSpaceMovementInput = Output.Sync->Rotation.RotateVector( Input.Cmd->MovementInput );
163 Объявляет — const FVector ControlAcceleration = LocalSpaceMovementInput.GetClampedToMaxSize(1.f);
164 Объявляет — FVector Velocity = Input.Sync->Velocity;
166 Объявляет — const float AnalogInputModifier = (ControlAcceleration.SizeSquared() > 0.f ? ControlAcceleration.Size() : 0.f);
167 Объявляет — const float MaxPawnSpeed = Input.Aux->MaxSpeed * AnalogInputModifier;
168 Объявляет — const bool bExceedingMaxSpeed = IsExceedingMaxSpeed(Velocity, MaxPawnSpeed);
170 Если (AnalogInputModifier > 0.f && !bExceedingMaxSpeed)
173   Если (Velocity.SizeSquared() > 0.f)
176     Объявляет — const float TimeScale = FMath::Clamp(DeltaSeconds * Input.Aux->TurningBoost, 0.f, 1.f);
177     Записывает в Velocity значение Velocity + (ControlAcceleration * Velocity.Size() - Velocity) * TimeScale
180 Иначе
183   Если (Velocity.SizeSquared() > 0.f)
185     Объявляет — const FVector OldVelocity = Velocity;
186     Объявляет — const float VelSize = FMath::Max(Velocity.Size() - FMath::Abs(Input.Aux->Deceleration) * DeltaSeconds, 0.f);
187     Записывает в Velocity значение Velocity.GetSafeNormal() * VelSize
190     Если (bExceedingMaxSpeed && Velocity.SizeSquared() < FMath::Square(MaxPawnSpeed))
192       Записывает в Velocity значение OldVelocity.GetSafeNormal() * MaxPawnSpeed
198 Объявляет — const float NewMaxSpeed = (IsExceedingMaxSpeed(Velocity, MaxPawnSpeed)) ? Velocity.Size() : MaxPawnSpeed;
199 Обновляет Velocity операцией += с ControlAcceleration * FMath::Abs(Input.Aux->Acceleration) * DeltaSeconds
200 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxSpeed)
203 Записывает в Output.Sync->Velocity значение Velocity
205 Если (FFlyingMovementSimulation::ForceMispredict)
207   Обновляет Output.Sync->Velocity операцией += с ForceMispredictVelocityMagnitude
208   Записывает в ForceMispredict значение false
217 Объявляет — FVector Delta = Output.Sync->Velocity * DeltaSeconds;
219 Если (!Delta.IsNearlyZero(1e-6f))
221   Объявляет — FHitResult Hit(1.f);
222   Вызывает SafeMoveUpdatedComponent(Delta, OutputQuat, true, Hit, ETeleportType::None)
224   Если (Hit.IsValidBlockingHit())
227     Вызывает SlideAlongSurface(Delta, 1.f-Hit.Time, OutputQuat, Hit.Normal, Hit, true)
241 Объявляет — const FTransform UpdateComponentTransform = GetUpdateComponentTransform();
242 Записывает в Output.Sync->Location значение UpdateComponentTransform.GetLocation()
```

<a id="sym-699969"></a>

## FFlyingMovementSimulation::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/FlyingMovementSimulation.cpp, строка 248 · function

```
void FFlyingMovementSimulation::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-699970"></a>

## FMockAbilityModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 45 · prototype

```
FMockAbilityModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-699971"></a>

## FMockAbilityModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 61 · function

```
const TCHAR * FMockAbilityModelDef::GetName()
```

Возвращает результат TEXT с аргументами "MockAbilityModelDef". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает TEXT("MockAbilityModelDef")
```

<a id="sym-699972"></a>

## FMockAbilityModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 62 · function

```
int32 FMockAbilityModelDef::GetSortPriority()
```

AST · строки 62–62

```
62 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers + 2
```

<a id="sym-699973"></a>

## FMockAbilitySyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 65 · function

```
bool FMockAbilitySyncState::ShouldReconcile(const FMockAbilitySyncState & AuthorityState) const
```

AST · строки 65–70

```
67 Вызывает UE_NP_TRACE_RECONCILE(Stamina != AuthorityState.Stamina, "Stamina:")
69 Возвращает FFlyingMovementSyncState::ShouldReconcile(AuthorityState)
```

<a id="sym-699974"></a>

## FMockAbilityAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 72 · function

```
bool FMockAbilityAuxState::ShouldReconcile(const FMockAbilityAuxState & AuthorityState) const
```

AST · строки 72–82

```
74 Вызывает UE_NP_TRACE_RECONCILE(MaxStamina != AuthorityState.MaxStamina, "MaxStamina:")
75 Вызывает UE_NP_TRACE_RECONCILE(StaminaRegenRate != AuthorityState.StaminaRegenRate, "StaminaRegenRate:")
76 Вызывает UE_NP_TRACE_RECONCILE(DashTimeLeft != AuthorityState.DashTimeLeft, "DashTimeLeft:")
77 Вызывает UE_NP_TRACE_RECONCILE(BlinkWarmupLeft != AuthorityState.BlinkWarmupLeft, "BlinkWarmupLeft:")
78 Вызывает UE_NP_TRACE_RECONCILE(PrimaryCooldown != AuthorityState.PrimaryCooldown, "PrimaryCooldown:")
79 Вызывает UE_NP_TRACE_RECONCILE(bIsSprinting != AuthorityState.bIsSprinting, "bIsSprinting:")
81 Возвращает FFlyingMovementAuxState::ShouldReconcile(AuthorityState)
```

<a id="sym-699975"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 84 · prototype

```
NP_MODEL_REGISTER(FMockAbilityModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-699976"></a>

## NETSIMCUESET_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 95 · prototype

```
NETSIMCUESET_REGISTER(UMockFlyingAbilityComponent,FMockAbilityCueSet)
```

[Одноимённые определения макроса](macros.md#macro-1580)

<a id="sym-699977"></a>

## FMockAbilitySimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 101 · function

```
void FMockAbilitySimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockAbilityBufferTypes> & Input,const TNetSimOutput<TMockAbilityBufferTypes> & Output)
```

AST · строки 101–462

```
125 Объявляет — const float DeltaSeconds = (float)TimeStep.StepMS / 1000.f;
128 Объявляет — FMockAbilityInputCmd LocalCmd = *Input.Cmd;
129 Объявляет — FMockAbilitySyncState LocalSync = *Input.Sync;
130 Объявляет — FMockAbilityAuxState LocalAux = *Input.Aux;
132 Объявляет — const bool bAlreadyBlinking = Input.Aux->BlinkWarmupLeft > 0;
133 Объявляет — const bool bAlreadyDashing = Input.Aux->DashTimeLeft > 0;
134 Объявляет — const bool bAllowNewActivations = !bAlreadyBlinking && !bAlreadyDashing;
143 Объявляет — const float NewStamina = FMath::Min<float>( LocalSync.Stamina + (DeltaSeconds * LocalAux.StaminaRegenRate), LocalAux.MaxStamina );
144 Записывает в LocalSync.Stamina значение NewStamina
145 Записывает в Output.Sync->Stamina значение NewStamina
152 Объявляет — static float BlinkCost = 25.f;
153 Объявляет — const int16 BlinkWarmupMS = MockAbilityCVars::BlinkWarmupMS();
155 Объявляет — auto GetBlinkDestination = [&LocalSync]() { static float BlinkDist = 1000.f; const FVector DestLocation = LocalSync.Location + LocalSync.Rotation.RotateVector( FVector(BlinkDist, 0.f, 0.f) ); return DestLocation; };
162 Объявляет — const bool bBlinkActivate = (Input.Cmd->bBlinkPressed && Input.Sync->Stamina > BlinkCost && bAllowNewActivations);
163 Если (bBlinkActivate)
165   Записывает в LocalAux.BlinkWarmupLeft значение BlinkWarmupMS
170   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Invoking FMockAbilityBlinkActivateCue from sim")
171   Вызывает Output.CueDispatch.Invoke<FMockAbilityBlinkActivateCue>( GetBlinkDestination(), FMath::Rand() % 255 )
174 Если (LocalAux.BlinkWarmupLeft > 0)
176   Объявляет — const int16 NewBlinkWarmupLeft = FMath::Max<int16>(0, LocalAux.BlinkWarmupLeft - TimeStep.StepMS);
177   Записывает в Output.Aux.Get()->BlinkWarmupLeft значение NewBlinkWarmupLeft
181   Вызывает LocalCmd.MovementInput.Set(0.f, 0.f, 0.f)
182   Записывает в LocalCmd.bDashPressed значение false
183   Записывает в LocalCmd.bSprintPressed значение false
184   Записывает в LocalCmd.RotationInput значение FRotator::ZeroRotator
186   Вызывает LocalSync.Velocity.Set(0.f, 0.f, 0.f)
188   Если (NewBlinkWarmupLeft <= 0)
190     Объявляет — const FVector DestLocation = GetBlinkDestination();
191     Объявляет — AActor* OwningActor = UpdatedComponent->GetOwner();
192     Вызывает check(OwningActor)
199     Если (OwningActor->TeleportTo(DestLocation, LocalSync.Rotation))
202       Объявляет — const FTransform UpdateComponentTransform = GetUpdateComponentTransform();
203       Записывает в LocalSync.Location значение UpdateComponentTransform.GetLocation()
205       Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - BlinkCost);
206       Записывает в LocalSync.Stamina значение NewStamina
207       Записывает в Output.Sync->Stamina значение NewStamina
215       Выбор ветви — switch (MockAbilityCVars::BlinkCueType()) // Only for dev/testing. Not a normal setup.
217         Ветка 0
219           Выходит из ближайшего цикла или switch — break;
220         Ветка 1
221           Вызывает Output.CueDispatch.Invoke<FMockAbilityBlinkCue_Weak>( Input.Sync->Location, DestLocation )
222           Выходит из ближайшего цикла или switch — break;
223         Ветка 2
224           Вызывает Output.CueDispatch.Invoke<FMockAbilityBlinkCue_ReplicatedNonPredicted>( Input.Sync->Location, DestLocation )
225           Выходит из ближайшего цикла или switch — break;
227         Ветка 3
228           Вызывает Output.CueDispatch.Invoke<FMockAbilityBlinkCue_ReplicatedXOrPredicted>( Input.Sync->Location, DestLocation )
229           Выходит из ближайшего цикла или switch — break;
231         Ветка 4
232           Вызывает Output.CueDispatch.Invoke<FMockAbilityBlinkCue_Strong>( Input.Sync->Location, DestLocation )
233           Выходит из ближайшего цикла или switch — break;
235       Операция — ;
249 Объявляет — static float DashCost = 25.f;
250 Объявляет — static int16 DashDurationMS = 500;
252 Объявляет — const bool bDashActivate = (Input.Cmd->bDashPressed && Input.Sync->Stamina > DashCost && bAllowNewActivations);
253 Если (bDashActivate)
256   Записывает в LocalAux.DashTimeLeft значение DashDurationMS
258   Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - DashCost);
259   Записывает в LocalSync.Stamina значение NewStamina
260   Записывает в Output.Sync->Stamina значение NewStamina
263 Если (LocalAux.DashTimeLeft > 0)
265   Объявляет — const int16 NewDashTimeLeft = FMath::Max<int16>(LocalAux.DashTimeLeft - (int16)(DeltaSeconds * 1000.f), 0);
266   Записывает в Output.Aux.Get()->DashTimeLeft значение NewDashTimeLeft
268   Записывает в LocalAux.MaxSpeed значение MockAbilityCVars::DashMaxSpeed()
269   Записывает в LocalAux.Acceleration значение MockAbilityCVars::DashAcceleration()
271   Вызывает LocalCmd.MovementInput.Set(1.f, 0.f, 0.f)
272   Записывает в LocalCmd.bBlinkPressed значение false
273   Записывает в LocalCmd.bSprintPressed значение false
275   Вызывает FFlyingMovementSimulation::SimulationTick(TimeStep, { &LocalCmd, &LocalSync, &LocalAux }, { Output.Sync, Output.Aux, Output.CueDispatch })
277   Если (NewDashTimeLeft == 0)
280     Вызывает Output.Sync->Velocity.Set(0.f, 0.f, 0.f)
283   Завершает вызов без значения
295 Объявляет — static float SprintBaseCost = 100.f;
296 Объявляет — static float SprintStartMinPCT = 0.15f;
298 Объявляет — bool bIsSprinting = false;
299 Если (Input.Cmd->bSprintPressed && bAllowNewActivations)
301   Объявляет — const float SprintCostThisFrame = SprintBaseCost * DeltaSeconds;
303   Если (Input.Aux->bIsSprinting)
306     Записывает в bIsSprinting значение LocalSync.Stamina > SprintCostThisFrame
308   Иначе
311     Записывает в bIsSprinting значение LocalSync.Stamina > (SprintStartMinPCT * LocalAux.MaxStamina)
314   Если (bIsSprinting)
316     Записывает в LocalAux.MaxSpeed значение MockAbilityCVars::SprintMaxSpeed()
318     Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - SprintCostThisFrame);
319     Записывает в LocalSync.Stamina значение NewStamina
320     Записывает в Output.Sync->Stamina значение NewStamina
326 Если (bIsSprinting != Input.Aux->bIsSprinting)
328   Записывает в Output.Aux.Get()->bIsSprinting значение bIsSprinting
331 Вызывает FFlyingMovementSimulation::SimulationTick(TimeStep, { &LocalCmd, &LocalSync, &LocalAux }, { Output.Sync, Output.Aux, Output.CueDispatch })
334 Если (LocalAux.PrimaryCooldown > 0)
336   Объявляет — const int16 NewPrimaryCooldown = FMath::Max<int16>(0, LocalAux.PrimaryCooldown - TimeStep.StepMS);
337   Записывает в Output.Aux.Get()->PrimaryCooldown значение NewPrimaryCooldown
340 Объявляет — const bool bDisablePhysicsGun = UpdatedComponent->GetOwnerRole() == ROLE_Authority ? MockAbilityCVars::DisablePhysicsGunServer() > 0: MockAbilityCVars::DisablePhysicsGunClient() > 0;
342 Если (LocalCmd.bPrimaryPressed && LocalAux.PrimaryCooldown <= 0 && !bDisablePhysicsGun)
344   Объявляет — const FVector Start = Output.Sync->Location;
345   Объявляет — const FVector End = Start + Output.Sync->Rotation.RotateVector( FVector(5000, 0.f, 0.f) );
346   Объявляет — const float Radius = 100.f;
347   Объявляет — const float Strength = -1.f * MockAbilityCVars::PhysicsGunImpulse();
349   Объявляет — TArray<TEnumAsByte<EObjectTypeQuery> > ObjectTypes { UEngineTypes::ConvertToObjectType(ECollisionChannel::ECC_PhysicsBody) };
350   Объявляет — TArray<AActor*> ActorsToIgnore { UpdatedComponent->GetOwner() };
351   Объявляет — TArray<UPrimitiveComponent*> OutComponents;
352   Объявляет — TArray<FHitResult> OutHits;
354   Объявляет — TArray<FVector_NetQuantize100> HitLocations;
356   Если (UKismetSystemLibrary::SphereTraceMultiForObjects(UpdatedComponent, Start, End, Radius, ObjectTypes, false, ActorsToIgnore, EDrawDebugTrace::None, OutHits, true))
358     Перебор — for (FHitResult& Hit : OutHits)
360       Если (UPrimitiveComponent* HitComponent = Hit.Component.Get())
363         Если (HitComponent->IsSimulatingPhysics())
365           Вызывает UE_LOGF(LogNetworkPrediction, Warning, "[%d] %ls. PhysicsGun Adding Impulses! ImpactPoint: %ls", TimeStep.Frame, UpdatedComponent->GetOwnerRole() == ROLE_Authority ? TEXT("Server") : TEXT("Client"), *Hit.ImpactPoint.ToString())
366           Вызывает HitComponent->AddImpulseAtLocation(Hit.ImpactNormal * Strength, Hit.ImpactPoint)
369         Вызывает HitLocations.Add(Hit.ImpactPoint)
375   Если (!MockAbilityCVars::DisablePhysicsGunCues())
377     Вызывает Output.CueDispatch.Invoke<FMockAbilityPhysicsGunFireCue>( Start, End, true, MoveTemp(HitLocations) )
380   Записывает в Output.Aux.Get()->PrimaryCooldown значение MockAbilityCVars::PhysicsGunCooldown()
383 Если (LocalCmd.bSecondaryPressed && !(MockAbilityCVars::DisablePhysicsGunServer() && UpdatedComponent->GetOwnerRole() == ROLE_Authority))
385   Объявляет — const FVector Start = Output.Sync->Location;
386   Объявляет — const FVector End = Start + Output.Sync->Rotation.RotateVector( FVector(5000, 0.f, 0.f) );
387   Объявляет — const float Radius = 100.f;
388   Объявляет — const float Strength = -0.2f * MockAbilityCVars::PhysicsGunImpulse();
390   Объявляет — TArray<TEnumAsByte<EObjectTypeQuery> > ObjectTypes { UEngineTypes::ConvertToObjectType(ECollisionChannel::ECC_PhysicsBody) };
391   Объявляет — TArray<AActor*> ActorsToIgnore { UpdatedComponent->GetOwner() };
392   Объявляет — TArray<UPrimitiveComponent*> OutComponents;
393   Объявляет — TArray<FHitResult> OutHits;
395   Объявляет — TArray<FVector_NetQuantize100> HitLocations;
397   Если (UKismetSystemLibrary::SphereTraceMultiForObjects(UpdatedComponent, Start, End, Radius, ObjectTypes, false, ActorsToIgnore, EDrawDebugTrace::None, OutHits, true))
399     Перебор — for (FHitResult& Hit : OutHits)
401       Если (UPrimitiveComponent* HitComponent = Hit.Component.Get())
404         Если (HitComponent->IsSimulatingPhysics())
406           Вызывает UE_LOGF(LogNetworkPrediction, Warning, "[%d] %ls. PhysicsGun Adding Impulses! ImpactPoint: %ls", TimeStep.Frame, UpdatedComponent->GetOwnerRole() == ROLE_Authority ? TEXT("Server") : TEXT("Client"), *Hit.ImpactPoint.ToString())
407           Вызывает HitComponent->AddImpulseAtLocation(Hit.ImpactNormal * Strength, Hit.ImpactPoint)
410         Вызывает HitLocations.Add(Hit.ImpactPoint)
416   Если (!MockAbilityCVars::DisablePhysicsGunCues())
418     Вызывает Output.CueDispatch.Invoke<FMockAbilityPhysicsGunFireCue>( Start, End, false, MoveTemp(HitLocations) )
```

<a id="sym-699978"></a>

## FMockAbilitySimulation::SimulationTick::__anon45a1a2830102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 156 · function

```
FMockAbilitySimulation::SimulationTick::__anon45a1a2830102()
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [&LocalSync]
157 Объявляет — static float BlinkDist = 1000.f;
158 Объявляет — const FVector DestLocation = LocalSync.Location + LocalSync.Rotation.RotateVector( FVector(BlinkDist, 0.f, 0.f) );
159 Возвращает DestLocation
```

<a id="sym-699979"></a>

## UMockFlyingAbilityComponent::UMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 468 · function

```
UMockFlyingAbilityComponent::UMockFlyingAbilityComponent()
```

AST · строки 468–471

```
469 Пустое тело функции.
```

<a id="sym-699980"></a>

## UMockFlyingAbilityComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 473 · function

```
void UMockFlyingAbilityComponent::InitializeNetworkPredictionProxy()
```

AST · строки 473–481

```
475 Вызывает check(UpdatedComponent)
477 Записывает в OwnedAbilitySimulation значение MakePimpl<FMockAbilitySimulation>()
478 Вызывает InitMockAbilitySimulation(OwnedAbilitySimulation.Get())
480 Вызывает NetworkPredictionProxy.Init<FMockAbilityModelDef>(GetWorld(), GetReplicationProxies(), OwnedAbilitySimulation.Get(), this)
```

<a id="sym-699981"></a>

## UMockFlyingAbilityComponent::InitMockAbilitySimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 483 · function

```
void UMockFlyingAbilityComponent::InitMockAbilitySimulation(FMockAbilitySimulation * Simulation)
```

AST · строки 483–487

```
485 Записывает в ActiveAbilitySimulation значение Simulation
486 Вызывает InitFlyingMovementSimulation(Simulation)
```

<a id="sym-699982"></a>

## UMockFlyingAbilityComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 489 · function

```
void UMockFlyingAbilityComponent::InitializeSimulationState(FMockAbilitySyncState * SyncState,FMockAbilityAuxState * AuxState)
```

Передаёт управление UFlyingMovementComponent::InitializeSimulationState с аргументами SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает UFlyingMovementComponent::InitializeSimulationState(SyncState, AuxState)
```

<a id="sym-699983"></a>

## UMockFlyingAbilityComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 494 · function

```
void UMockFlyingAbilityComponent::ProduceInput(const int32 SimTimeMS,FMockAbilityInputCmd * Cmd)
```

Передаёт управление ProduceInputDelegate.ExecuteIfBound с аргументами SimTimeMS, *Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 494–498

```
497 Вызывает ProduceInputDelegate.ExecuteIfBound(SimTimeMS, *Cmd)
```

<a id="sym-699984"></a>

## UMockFlyingAbilityComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 500 · function

```
void UMockFlyingAbilityComponent::FinalizeFrame(const FMockAbilitySyncState * SyncState,const FMockAbilityAuxState * AuxState)
```

AST · строки 500–526

```
502 Вызывает npCheckSlow(SyncState)
503 Вызывает npCheckSlow(AuxState)
505 Вызывает UFlyingMovementComponent::FinalizeFrame(SyncState, AuxState)
507 Если (AuxState->bIsSprinting != bIsSprinting)
509   Записывает в bIsSprinting значение AuxState->bIsSprinting
510   Вызывает OnSprintStateChange.Broadcast(AuxState->bIsSprinting)
513 Объявляет — const bool bLocalIsDashing = (AuxState->DashTimeLeft > 0);
514 Если (bLocalIsDashing != bIsDashing)
516   Записывает в bIsDashing значение bLocalIsDashing
517   Вызывает OnDashStateChange.Broadcast(bIsDashing)
520 Объявляет — const bool bLocalIsBlinking = (AuxState->BlinkWarmupLeft > 0);
521 Если (bLocalIsBlinking != bIsBlinking)
523   Записывает в bIsBlinking значение bLocalIsBlinking
524   Вызывает OnBlinkStateChange.Broadcast(bLocalIsBlinking)
```

<a id="sym-699985"></a>

## UMockFlyingAbilityComponent::GetBlinkWarmupTimeSeconds

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 528 · function

```
float UMockFlyingAbilityComponent::GetBlinkWarmupTimeSeconds() const
```

AST · строки 528–531

```
530 Возвращает MockAbilityCVars::BlinkWarmupMS() / 1000.f
```

<a id="sym-699986"></a>

## UMockFlyingAbilityComponent::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 533 · function

```
float UMockFlyingAbilityComponent::GetStamina() const
```

AST · строки 533–540

```
535 Если (const FMockAbilitySyncState* Sync = NetworkPredictionProxy.ReadSyncState<FMockAbilitySyncState>())
537   Возвращает Sync->Stamina
539 Возвращает 0.f
```

<a id="sym-699987"></a>

## UMockFlyingAbilityComponent::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 542 · function

```
float UMockFlyingAbilityComponent::GetMaxStamina() const
```

AST · строки 542–549

```
544 Если (const FMockAbilityAuxState* Aux = NetworkPredictionProxy.ReadAuxState<FMockAbilityAuxState>())
546   Возвращает Aux->MaxStamina
548 Возвращает 0.f
```

<a id="sym-699988"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 553 · function

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityBlinkActivateCue & BlinkCue,const FNetSimCueSystemParamemters & SystemParameters)
```

AST · строки 553–570

```
555 Объявляет — FString RoleStr = GetOwnerRole() == ROLE_Authority ? TEXT("Server") : GetOwnerRole() == ROLE_SimulatedProxy ? TEXT("SP Client") : TEXT("AP Client");
556 Вызывает UE_LOGF(LogNetworkPrediction, Display, "[%ls] BlinkActivatedCue! TimeMS: %d", *RoleStr, SystemParameters.TimeSinceInvocation)
558 Вызывает this->OnBlinkActivateEvent.Broadcast(BlinkCue.Destination, BlinkCue.RandomType, (float)SystemParameters.TimeSinceInvocation / 1000.f)
560 Если (SystemParameters.Callbacks)
562   Вызывает UE_LOGF(LogNetworkPrediction, Display, "  System Callbacks available!")
564   Вызывает SystemParameters.Callbacks->OnRollback.AddLambda([RoleStr, this]() { UE_LOGF(LogNetworkPrediction, Display, "  %ls BlinkActivatedCue Rollback!", *RoleStr); this->OnBlinkActivateEventRollback.Broadcast(); })
```

<a id="sym-699989"></a>

## UMockFlyingAbilityComponent::HandleCue::__anon45a1a2830202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 565 · function

```
UMockFlyingAbilityComponent::HandleCue::__anon45a1a2830202()
```

Лямбда AST · строки 565–568

```
564 Захват лямбды — [RoleStr, this]
566 Вызывает UE_LOGF(LogNetworkPrediction, Display, "  %ls BlinkActivatedCue Rollback!", *RoleStr)
567 Вызывает this->OnBlinkActivateEventRollback.Broadcast()
```

<a id="sym-699990"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 576 · function

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityBlinkCue & BlinkCue,const FNetSimCueSystemParamemters & SystemParameters)
```

AST · строки 576–597

```
578 Объявляет — FString RoleStr = *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwnerRole());
579 Объявляет — FVector Delta = GetOwner()->GetActorLocation() - BlinkCue.StopLocation;
581 Вызывает UE_LOGF(LogNetworkPrediction, Display, "[%ls] BlinkCue! : <%f, %f, %f> - <%f, %f, %f>. ElapsedTimeMS: %d. Delta: %.3f", *RoleStr, BlinkCue.StartLocation.X, BlinkCue.StartLocation.Y, BlinkCue.StartLocation.Z, BlinkCue.StopLocation.X, BlinkCue.StopLocation.Y, BlinkCue.StopLocation.Z, SystemParameters.TimeSinceInvocation, Delta.Size())
585 Объявляет — float Duration = FMath::Max<float>(0.1f, BlinkCueDuration - ((float)SystemParameters.TimeSinceInvocation/1000.f));
586 Вызывает DrawDebugLine(GetWorld(), BlinkCue.StartLocation, BlinkCue.StopLocation, (FMath::Rand() % 2) == 0 ? FColor::Red : FColor::Blue, false, Duration)
588 Если (SystemParameters.Callbacks)
590   Вызывает UE_LOGF(LogNetworkPrediction, Display, "  System Callbacks available!")
592   Вызывает SystemParameters.Callbacks->OnRollback.AddLambda([RoleStr, this]() { UE_LOGF(LogNetworkPrediction, Display, "  %ls BlinkCue Rollback!", *RoleStr); })
```

<a id="sym-699991"></a>

## UMockFlyingAbilityComponent::HandleCue::__anon45a1a2830302

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 593 · function

```
UMockFlyingAbilityComponent::HandleCue::__anon45a1a2830302()
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [RoleStr, this]
594 Вызывает UE_LOGF(LogNetworkPrediction, Display, "  %ls BlinkCue Rollback!", *RoleStr)
```

<a id="sym-699992"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockAbilitySimulation.cpp, строка 599 · function

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityPhysicsGunFireCue & FireCue,const FNetSimCueSystemParamemters & SystemParameters)
```

AST · строки 599–602

```
601 Вызывает OnPhysicsGunFirEvent.Broadcast(FireCue.Start, FireCue.End, FireCue.bHasCooldown, FireCue.HitLocations, (float)SystemParameters.TimeSinceInvocation / 1000.f)
```

<a id="sym-699993"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCharacterAbilitySimulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-699994"></a>

## FMockCharacterAbilityModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 40 · prototype

```
FMockCharacterAbilityModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-699995"></a>

## FMockCharacterAbilityModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 56 · function

```
const TCHAR * FMockCharacterAbilityModelDef::GetName()
```

Возвращает результат TEXT с аргументами "MockCharacterAbilityModelDef". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("MockCharacterAbilityModelDef")
```

<a id="sym-699996"></a>

## FMockCharacterAbilityModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 57 · function

```
int32 FMockCharacterAbilityModelDef::GetSortPriority()
```

AST · строки 57–57

```
57 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers + 2
```

<a id="sym-699997"></a>

## FMockCharacterAbilitySyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 60 · function

```
bool FMockCharacterAbilitySyncState::ShouldReconcile(const FMockCharacterAbilitySyncState & AuthorityState) const
```

AST · строки 60–68

```
62 Если (Stamina != AuthorityState.Stamina)
64   Возвращает true
67 Возвращает FCharacterMotionSyncState::ShouldReconcile(AuthorityState)
```

<a id="sym-699998"></a>

## FMockCharacterAbilityAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 70 · function

```
bool FMockCharacterAbilityAuxState::ShouldReconcile(const FMockCharacterAbilityAuxState & AuthorityState) const
```

AST · строки 70–84

```
72 Если (MaxStamina != AuthorityState.MaxStamina || StaminaRegenRate != AuthorityState.StaminaRegenRate || DashTimeLeft != AuthorityState.DashTimeLeft || BlinkWarmupLeft != AuthorityState.BlinkWarmupLeft || PrimaryCooldown != AuthorityState.PrimaryCooldown || bIsSprinting != AuthorityState.bIsSprinting || bIsJumping != AuthorityState.bIsJumping)
80   Возвращает true
83 Возвращает FCharacterMotionAuxState::ShouldReconcile(AuthorityState)
```

<a id="sym-699999"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 86 · prototype

```
NP_MODEL_REGISTER(FMockCharacterAbilityModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-700000"></a>

## UMockCharacterAbilityComponent::UMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 89 · function

```
UMockCharacterAbilityComponent::UMockCharacterAbilityComponent()
```

AST · строки 89–92

```
90 Пустое тело функции.
```

