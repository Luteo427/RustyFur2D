# Записи 954001–955000

[По модулям](README.md) · [Предыдущий том](symbols-0954.md) · [Следующий том](symbols-0956.md)

<a id="sym-954001"></a>

## FLocalizationServiceModule::StartupModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 21 · prototype

```
void FLocalizationServiceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0954.md#sym-953982)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-954002"></a>

## FLocalizationServiceModule::ShutdownModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 22 · prototype

```
void FLocalizationServiceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0954.md#sym-953983)

<a id="sym-954003"></a>

## FLocalizationServiceModule::Tick

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 25 · prototype

```
void FLocalizationServiceModule::Tick()
```

[Разбор связанной реализации](symbols-0954.md#sym-953986)

Комментарий исходника

```
ILocalizationServiceModule implementation
```

<a id="sym-954004"></a>

## FLocalizationServiceModule::IsEnabled

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 26 · prototype

```
bool FLocalizationServiceModule::IsEnabled() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953987)

<a id="sym-954005"></a>

## FLocalizationServiceModule::GetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 27 · prototype

```
ILocalizationServiceProvider & FLocalizationServiceModule::GetProvider() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953988)

<a id="sym-954006"></a>

## FLocalizationServiceModule::SetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 28 · prototype

```
void FLocalizationServiceModule::SetProvider(const FName & InName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953989)

<a id="sym-954007"></a>

## FLocalizationServiceModule::GetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 29 · prototype

```
bool FLocalizationServiceModule::GetUseGlobalSettings() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953997)

<a id="sym-954008"></a>

## FLocalizationServiceModule::SetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 30 · prototype

```
void FLocalizationServiceModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

[Разбор связанной реализации](symbols-0954.md#sym-953998)

<a id="sym-954009"></a>

## FLocalizationServiceModule::SaveSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 33 · prototype

```
void FLocalizationServiceModule::SaveSettings()
```

[Разбор связанной реализации](symbols-0954.md#sym-953984)

Комментарий исходника

```
Save the settings to the ini file
```

<a id="sym-954010"></a>

## FLocalizationServiceModule::GetNumLocalizationServiceProviders

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 38 · prototype

```
int32 FLocalizationServiceModule::GetNumLocalizationServiceProviders()
```

[Разбор связанной реализации](symbols-0954.md#sym-953991)

Комментарий исходника

```
Get the number of currently registered translation service providers.
```

<a id="sym-954011"></a>

## FLocalizationServiceModule::SetCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 43 · prototype

```
void FLocalizationServiceModule::SetCurrentLocalizationServiceProvider(int32 ProviderIndex)
```

[Разбор связанной реализации](symbols-0954.md#sym-953992)

Комментарий исходника

```
Set the current translation service provider by index.
```

<a id="sym-954012"></a>

## FLocalizationServiceModule::GetLocalizationServiceProviderName

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 48 · prototype

```
FName FLocalizationServiceModule::GetLocalizationServiceProviderName(int32 ProviderIndex)
```

[Разбор связанной реализации](symbols-0954.md#sym-953994)

Комментарий исходника

```
Get the name of the translation service provider at the specified index.
```

<a id="sym-954013"></a>

## FLocalizationServiceModule::Get

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 55 · function

```
FLocalizationServiceModule & FLocalizationServiceModule::Get()
```

Границы Ctags · строки 55–58

```
57 Возвращает FModuleManager::LoadModuleChecked<FLocalizationServiceModule>("LocalizationService")
```

<a id="sym-954014"></a>

## FLocalizationServiceModule::InitializeLocalizationServiceProviders

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 62 · prototype

```
void FLocalizationServiceModule::InitializeLocalizationServiceProviders()
```

[Разбор связанной реализации](symbols-0954.md#sym-953985)

Комментарий исходника

```
Refresh & initialize the current translation service provider
```

<a id="sym-954015"></a>

## FLocalizationServiceModule::ClearCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 65 · prototype

```
void FLocalizationServiceModule::ClearCurrentLocalizationServiceProvider()
```

[Разбор связанной реализации](symbols-0954.md#sym-953990)

Комментарий исходника

```
Close the current translation service provider & set the current to default - 'None'
```

<a id="sym-954016"></a>

## FLocalizationServiceModule::SetCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 68 · prototype

```
void FLocalizationServiceModule::SetCurrentLocalizationServiceProvider(ILocalizationServiceProvider & InProvider)
```

[Разбор связанной реализации](symbols-0954.md#sym-953993)

Комментарий исходника

```
Set the current translation service provider to the passed-in value
```

<a id="sym-954017"></a>

## FLocalizationServiceModule::HandleModularFeatureRegistered

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 71 · prototype

```
void FLocalizationServiceModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0954.md#sym-953995)

Комментарий исходника

```
Delegate handling when translation service features are registered
```

<a id="sym-954018"></a>

## FLocalizationServiceModule::HandleModularFeatureUnregistered

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 74 · prototype

```
void FLocalizationServiceModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0954.md#sym-953996)

Комментарий исходника

```
Delegate handling when translation service features are unregistered
```

<a id="sym-954019"></a>

## FLocalizationServiceSettings::GetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 18 · function

```
const FString & FLocalizationServiceSettings::GetProvider() const
```

Границы Ctags · строки 18–21

```
20 Возвращает Provider
```

<a id="sym-954020"></a>

## FLocalizationServiceSettings::SetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 23 · function

```
void FLocalizationServiceSettings::SetProvider(const FString & InString)
```

Выполняет присваивание Provider из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в Provider значение InString
```

<a id="sym-954021"></a>

## FLocalizationServiceSettings::GetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 28 · function

```
bool FLocalizationServiceSettings::GetUseGlobalSettings() const
```

AST · строки 28–31

```
30 Возвращает bUseGlobalSettings
```

<a id="sym-954022"></a>

## FLocalizationServiceSettings::SetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 33 · function

```
void FLocalizationServiceSettings::SetUseGlobalSettings(bool bInUseGlobalSettings)
```

Выполняет присваивание bUseGlobalSettings из bInUseGlobalSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в bUseGlobalSettings значение bInUseGlobalSettings
```

<a id="sym-954023"></a>

## FLocalizationServiceSettings::LoadSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 38 · function

```
void FLocalizationServiceSettings::LoadSettings()
```

AST · строки 38–68

```
41 Объявляет — const FString& GlobalIniFile = LocalizationServiceHelpers::GetGlobalSettingsIni();
42 Вызывает GConfig->GetBool(*LocalizationServiceSettingsConstants::SettingsSection, TEXT("UseGlobalSettings"), bUseGlobalSettings, GlobalIniFile)
44 Объявляет — TArray<FString> Tokens;
45 Объявляет — TArray<FString> Switches;
46 Вызывает FCommandLine::Parse( FCommandLine::Get(), Tokens, Switches )
47 Объявляет — TMap<FString, FString> SwitchPairs;
48 Цикл — for (int32 SwitchIdx = Switches.Num() - 1; SwitchIdx >= 0; --SwitchIdx)
50   Объявляет — FString& Switch = Switches[SwitchIdx];
51   Объявляет — TArray<FString> SplitSwitch;
52   Если (2 == Switch.ParseIntoArray(SplitSwitch, TEXT("="), true))
54     Вызывает SwitchPairs.Add(SplitSwitch[0], SplitSwitch[1].TrimQuotes())
55     Вызывает Switches.RemoveAt(SwitchIdx)
59 Если ( SwitchPairs.Contains( TEXT("LocalizationServiceProvider") ) )
61   Записывает в Provider значение SwitchPairs[TEXT("LocalizationServiceProvider")]
63 Иначе
65   Объявляет — const FString& IniFile = LocalizationServiceHelpers::GetSettingsIni();
66   Вызывает GConfig->GetString(*LocalizationServiceSettingsConstants::SettingsSection, TEXT("Provider"), Provider, IniFile)
```

<a id="sym-954024"></a>

## FLocalizationServiceSettings::SaveSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.cpp, строка 70 · function

```
void FLocalizationServiceSettings::SaveSettings() const
```

AST · строки 70–76

```
72 Объявляет — const FString& IniFile = LocalizationServiceHelpers::GetSettingsIni();
73 Объявляет — const FString& GlobalIniFile = LocalizationServiceHelpers::GetGlobalSettingsIni();
74 Вызывает GConfig->SetString(*LocalizationServiceSettingsConstants::SettingsSection, TEXT("Provider"), *Provider, IniFile)
75 Вызывает GConfig->SetBool(*LocalizationServiceSettingsConstants::SettingsSection, TEXT("UseGlobalSettings"), bUseGlobalSettings, GlobalIniFile)
```

<a id="sym-954025"></a>

## FLocalizationServiceSettings::FLocalizationServiceSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 10 · function

```
FLocalizationServiceSettings::FLocalizationServiceSettings()
```

AST · строки 10–13

```
11 Инициализирует — : bUseGlobalSettings(false)
12 Пустое тело функции.
```

<a id="sym-954026"></a>

## FLocalizationServiceSettings::GetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 16 · prototype

```
const FString & FLocalizationServiceSettings::GetProvider() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954019)

Комментарий исходника

```
Get the provider we want to use
```

<a id="sym-954027"></a>

## FLocalizationServiceSettings::SetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 19 · prototype

```
void FLocalizationServiceSettings::SetProvider(const FString & InString)
```

[Разбор связанной реализации](symbols-0955.md#sym-954020)

Комментарий исходника

```
Set the provider we want to use
```

<a id="sym-954028"></a>

## FLocalizationServiceSettings::GetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 22 · prototype

```
bool FLocalizationServiceSettings::GetUseGlobalSettings() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954021)

Комментарий исходника

```
Get whether we should use global or per-project settings
```

<a id="sym-954029"></a>

## FLocalizationServiceSettings::SetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 25 · prototype

```
void FLocalizationServiceSettings::SetUseGlobalSettings(bool bInUseGlobalSettings)
```

[Разбор связанной реализации](symbols-0955.md#sym-954022)

Комментарий исходника

```
Set whether we should use global or per-project settings
```

<a id="sym-954030"></a>

## FLocalizationServiceSettings::LoadSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 28 · prototype

```
void FLocalizationServiceSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0955.md#sym-954023)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-954031"></a>

## FLocalizationServiceSettings::SaveSettings

Source/Developer/LocalizationService/Private/LocalizationServiceSettings.h, строка 31 · prototype

```
void FLocalizationServiceSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954024)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-954032"></a>

## SLocalizationServiceProgress::SLATE_BEGIN_ARGS

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 33 · function

```
SLocalizationServiceProgress::SLATE_BEGIN_ARGS(SLocalizationServiceProgress)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-954033"></a>

## SLocalizationServiceProgress::Construct

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 44 · function

```
void SLocalizationServiceProgress::Construct(const FArguments & InArgs)
```

AST · строки 44–131

```
46 Записывает в OnCancelled значение InArgs._OnCancelled
47 Записывает в bCancelClicked значение false
48 Записывает в TimeStamp значение FPlatformTime::Seconds()
50 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("ChildWindow.Background") ) .Padding(16.0f) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(500.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(STextBlock) .Text(InArgs._Text) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) .Visibility(this, &SLocalizationServiceProgress::GetWarningVisibility) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationService.ProgressWindow.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("LongTaskMessage", "Operation is taking a long time to complete. Click cancel to stop the current operation, you can try again later.")) .WrapTextAt(450.0f) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SThrobber) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ // buttons SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("ContinueButtonLabel", "Continue")) .OnClicked(this, &SLocalizationServiceProgress::OnContinueClicked) .Visibility(this, &SLocalizationServiceProgress::GetWarningVisibility) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked(this, &SLocalizationServiceProgress::OnCancelClicked) .IsEnabled(this, &SLocalizationServiceProgress::IsCancelEnabled) .Visibility(this, &SLocalizationServiceProgress::GetCancelVisibility) ] ] ] ] ])
```

<a id="sym-954034"></a>

## SLocalizationServiceProgress::GetCancelVisibility

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 136 · function

```
EVisibility SLocalizationServiceProgress::GetCancelVisibility() const
```

AST · строки 136–139

```
138 Возвращает OnCancelled.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-954035"></a>

## SLocalizationServiceProgress::GetWarningVisibility

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 142 · function

```
EVisibility SLocalizationServiceProgress::GetWarningVisibility() const
```

AST · строки 142–154

```
144 Если (!OnCancelled.IsBound())
146   Возвращает EVisibility::Collapsed
148 Иначе
148   Если (FPlatformTime::Seconds() - TimeStamp > LocalizationServiceConstants::OperationTimeOut)
150     Возвращает EVisibility::Visible
153 Возвращает EVisibility::Hidden
```

<a id="sym-954036"></a>

## SLocalizationServiceProgress::OnContinueClicked

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 157 · function

```
FReply SLocalizationServiceProgress::OnContinueClicked()
```

AST · строки 157–161

```
159 Записывает в TimeStamp значение FPlatformTime::Seconds()
160 Возвращает FReply::Handled()
```

<a id="sym-954037"></a>

## SLocalizationServiceProgress::OnCancelClicked

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 164 · function

```
FReply SLocalizationServiceProgress::OnCancelClicked()
```

AST · строки 164–169

```
166 Записывает в bCancelClicked значение true
167 Вызывает OnCancelled.ExecuteIfBound()
168 Возвращает FReply::Handled()
```

<a id="sym-954038"></a>

## SLocalizationServiceProgress::IsCancelEnabled

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 172 · function

```
bool SLocalizationServiceProgress::IsCancelEnabled() const
```

Возвращает результат применения оператора ! к bCancelClicked.

AST · строки 172–175

```
174 Возвращает !bCancelClicked
```

<a id="sym-954039"></a>

## FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 189 · function

```
FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress(const FText & InText,const FSimpleDelegate & InOnCancelled)
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE
```

AST · строки 189–215

```
191 Если (!(FApp::IsUnattended() || IsRunningCommandlet()) && !InText.IsEmpty())
193   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .IsPopupWindow(true) .SupportsMaximize(false) .SupportsMinimize(false) .CreateTitleBar(false) .SizingRule(ESizingRule::Autosized);
200   Записывает в WindowPtr значение Window
202   Вызывает Window->SetContent( SNew(SLocalizationServiceProgress) .Text(InText) .OnCancelled(InOnCancelled) )
208   Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
209   Вызывает FSlateApplication::Get().AddModalWindow(Window, RootWindow, true)
211   Вызывает Window->ShowWindow()
213   Вызывает Tick()
```

<a id="sym-954040"></a>

## FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 217 · function

```
FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress()
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE
```

AST · строки 217–223

```
219 Если (WindowPtr.IsValid())
221   Вызывает WindowPtr.Pin()->RequestDestroyWindow()
```

<a id="sym-954041"></a>

## FScopedLocalizationServiceProgress::Tick

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 225 · function

```
void FScopedLocalizationServiceProgress::Tick()
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE
```

AST · строки 225–235

```
227 Если (!(FApp::IsUnattended() || IsRunningCommandlet()) && WindowPtr.IsValid() && FSlateApplication::Get().CanDisplayWindows())
230   Вызывает FSlateApplication::Get().Tick()
233   Вызывает FSlateApplication::Get().GetRenderer()->Sync()
```

<a id="sym-954042"></a>

## FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 237 · function

```
FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress(const FText & InText,const FSimpleDelegate & InOnCancelled)
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE → #else
```

AST · строки 237–240

```
238 Пустое тело функции.
```

<a id="sym-954043"></a>

## FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 242 · function

```
FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress()
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE → #else
```

AST · строки 242–245

```
243 Пустое тело функции.
```

<a id="sym-954044"></a>

## FScopedLocalizationServiceProgress::Tick

Source/Developer/LocalizationService/Private/ScopedLocalizationServiceProgress.cpp, строка 247 · function

```
void FScopedLocalizationServiceProgress::Tick()
```

Внешние ветви препроцессора по исходному тексту

```
#if LOCALIZATION_SERVICES_WITH_SLATE → #else
```

AST · строки 247–250

```
248 Пустое тело функции.
```

<a id="sym-954045"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLocalizationService,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-954046"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FLocalizationServiceLoginClosed,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FLocalizationServiceLoginClosed,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954047"></a>

## ILocalizationServiceModule::Tick

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 53 · prototype

```
void ILocalizationServiceModule::Tick()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954048"></a>

## ILocalizationServiceModule::IsEnabled

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 64 · prototype

```
bool ILocalizationServiceModule::IsEnabled() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954049"></a>

## ILocalizationServiceModule::GetProvider

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 69 · prototype

```
ILocalizationServiceProvider & ILocalizationServiceModule::GetProvider() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954050"></a>

## ILocalizationServiceModule::SetProvider

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 76 · prototype

```
void ILocalizationServiceModule::SetProvider(const FName & InName)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954051"></a>

## ILocalizationServiceModule::GetUseGlobalSettings

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 82 · prototype

```
bool ILocalizationServiceModule::GetUseGlobalSettings() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954052"></a>

## ILocalizationServiceModule::SetUseGlobalSettings

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 88 · prototype

```
void ILocalizationServiceModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954053"></a>

## ILocalizationServiceModule::Get

Source/Developer/LocalizationService/Public/ILocalizationServiceModule.h, строка 95 · function

```
ILocalizationServiceModule & ILocalizationServiceModule::Get()
```

Границы Ctags · строки 95–99

```
97 Объявляет — static FName LocalizationServiceModule("LocalizationService");
98 Возвращает FModuleManager::LoadModuleChecked<ILocalizationServiceModule>(LocalizationServiceModule)
```

<a id="sym-954054"></a>

## ILocalizationServiceOperation::~ILocalizationServiceOperation

Source/Developer/LocalizationService/Public/ILocalizationServiceOperation.h, строка 13 · prototype

```
ILocalizationServiceOperation::~ILocalizationServiceOperation()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-954055"></a>

## ILocalizationServiceOperation::GetName

Source/Developer/LocalizationService/Public/ILocalizationServiceOperation.h, строка 16 · prototype

```
FName ILocalizationServiceOperation::GetName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954056"></a>

## ILocalizationServiceOperation::GetInProgressString

Source/Developer/LocalizationService/Public/ILocalizationServiceOperation.h, строка 19 · function

```
FText ILocalizationServiceOperation::GetInProgressString() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FText()
```

<a id="sym-954057"></a>

## ILocalizationServiceOperation::Create

Source/Developer/LocalizationService/Public/ILocalizationServiceOperation.h, строка 26 · function

```
TSharedRef<Type,ESPMode::ThreadSafe> ILocalizationServiceOperation::Create()
```

AST · строки 26–29

```
28 Возвращает MakeShareable( new Type() )
```

<a id="sym-954058"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 70 · prototype

```
DECLARE_DELEGATE_TwoParams(FLocalizationServiceOperationComplete,const FLocalizationServiceOperationRef &,ELocalizationServiceOperationCommandResult::Type)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FLocalizationServiceOperationComplete,const FLocalizationServiceOperationRef &,ELocalizationServiceOperationCommandResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-954059"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 74 · prototype

```
DECLARE_DELEGATE_RetVal(FLocalizationServiceOperationSharedRef,FGetLocalizationServiceOperation)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FLocalizationServiceOperationSharedRef,FGetLocalizationServiceOperation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-954060"></a>

## ILocalizationServiceProvider::~ILocalizationServiceProvider

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 85 · prototype

```
ILocalizationServiceProvider::~ILocalizationServiceProvider()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-954061"></a>

## ILocalizationServiceProvider::Init

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 91 · prototype

```
void ILocalizationServiceProvider::Init(bool bForceConnection=true)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954062"></a>

## ILocalizationServiceProvider::Close

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 96 · prototype

```
void ILocalizationServiceProvider::Close()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954063"></a>

## ILocalizationServiceProvider::GetName

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 99 · prototype

```
const FName & ILocalizationServiceProvider::GetName() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954064"></a>

## ILocalizationServiceProvider::GetDisplayName

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 102 · prototype

```
const FText ILocalizationServiceProvider::GetDisplayName() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954065"></a>

## ILocalizationServiceProvider::GetStatusText

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 105 · prototype

```
FText ILocalizationServiceProvider::GetStatusText() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954066"></a>

## ILocalizationServiceProvider::IsEnabled

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 108 · prototype

```
bool ILocalizationServiceProvider::IsEnabled() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954067"></a>

## ILocalizationServiceProvider::IsAvailable

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 116 · prototype

```
bool ILocalizationServiceProvider::IsAvailable() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954068"></a>

## ILocalizationServiceProvider::Login

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 126 · function

```
ELocalizationServiceOperationCommandResult::Type ILocalizationServiceProvider::Login(const FString & InPassword=FString (),ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

AST · строки 126–131

```
128 Объявляет — TSharedRef<FConnectToProvider, ESPMode::ThreadSafe> ConnectOperation = ILocalizationServiceOperation::Create<FConnectToProvider>();
129 Вызывает ConnectOperation->SetPassword(InPassword)
130 Возвращает Execute(ConnectOperation, FLocalizationServiceTranslationIdentifier(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-954069"></a>

## ILocalizationServiceProvider::GetState

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 140 · prototype

```
ELocalizationServiceOperationCommandResult::Type ILocalizationServiceProvider::GetState(const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,TArray<TSharedRef<ILocalizationServiceState,ESPMode::ThreadSafe>> & OutState,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954070"></a>

## ILocalizationServiceProvider::GetState

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 145 · function

```
TSharedPtr<ILocalizationServiceState,ESPMode::ThreadSafe> ILocalizationServiceProvider::GetState(const FLocalizationServiceTranslationIdentifier & InTranslationId,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

AST · строки 145–156

```
147 Объявляет — TArray<FLocalizationServiceTranslationIdentifier> TranslationIds;
148 Объявляет — TArray< TSharedRef<ILocalizationServiceState, ESPMode::ThreadSafe> > States;
149 Вызывает TranslationIds.Add(InTranslationId)
150 Если (GetState(TranslationIds, States, InStateCacheUsage) == ELocalizationServiceOperationCommandResult::Succeeded)
152   Объявляет — TSharedRef<ILocalizationServiceState, ESPMode::ThreadSafe> State = States[0];
153   Возвращает State
155 Возвращает NULL
```

<a id="sym-954071"></a>

## ILocalizationServiceProvider::Execute

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 166 · prototype

```
ELocalizationServiceOperationCommandResult::Type ILocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954072"></a>

## ILocalizationServiceProvider::Execute

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 171 · function

```
ELocalizationServiceOperationCommandResult::Type ILocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

AST · строки 171–174

```
173 Возвращает Execute(InOperation, TArray<FLocalizationServiceTranslationIdentifier>(), InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-954073"></a>

## ILocalizationServiceProvider::Execute

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 179 · function

```
ELocalizationServiceOperationCommandResult::Type ILocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const FLocalizationServiceTranslationIdentifier & InTranslationId,const ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

AST · строки 179–184

```
181 Объявляет — TArray<FLocalizationServiceTranslationIdentifier> TranslationIds;
182 Вызывает TranslationIds.Add(InTranslationId)
183 Возвращает Execute(InOperation, TranslationIds, InConcurrency, InOperationCompleteDelegate)
```

<a id="sym-954074"></a>

## ILocalizationServiceProvider::CanCancelOperation

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 191 · prototype

```
bool ILocalizationServiceProvider::CanCancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954075"></a>

## ILocalizationServiceProvider::CancelOperation

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 197 · prototype

```
void ILocalizationServiceProvider::CancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954076"></a>

## ILocalizationServiceProvider::Tick

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 202 · prototype

```
void ILocalizationServiceProvider::Tick()
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954077"></a>

## ILocalizationServiceProvider::CustomizeSettingsDetails

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 209 · prototype

```
void ILocalizationServiceProvider::CustomizeSettingsDetails(IDetailCategoryBuilder & DetailCategoryBuilder) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954078"></a>

## ILocalizationServiceProvider::CustomizeTargetDetails

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 215 · prototype

```
void ILocalizationServiceProvider::CustomizeTargetDetails(IDetailCategoryBuilder & DetailCategoryBuilder,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954079"></a>

## ILocalizationServiceProvider::CustomizeTargetToolbar

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 221 · prototype

```
void ILocalizationServiceProvider::CustomizeTargetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954080"></a>

## ILocalizationServiceProvider::CustomizeTargetSetToolbar

Source/Developer/LocalizationService/Public/ILocalizationServiceProvider.h, строка 227 · prototype

```
void ILocalizationServiceProvider::CustomizeTargetSetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet) const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954081"></a>

## ILocalizationServiceRevision::~ILocalizationServiceRevision

Source/Developer/LocalizationService/Public/ILocalizationServiceRevision.h, строка 16 · prototype

```
ILocalizationServiceRevision::~ILocalizationServiceRevision()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-954082"></a>

## ILocalizationServiceRevision::GetRevisionNumber

Source/Developer/LocalizationService/Public/ILocalizationServiceRevision.h, строка 19 · prototype

```
int32 ILocalizationServiceRevision::GetRevisionNumber() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954083"></a>

## ILocalizationServiceRevision::GetRevision

Source/Developer/LocalizationService/Public/ILocalizationServiceRevision.h, строка 22 · prototype

```
const FString & ILocalizationServiceRevision::GetRevision() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954084"></a>

## ILocalizationServiceRevision::GetUserName

Source/Developer/LocalizationService/Public/ILocalizationServiceRevision.h, строка 25 · prototype

```
const FString & ILocalizationServiceRevision::GetUserName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954085"></a>

## ILocalizationServiceRevision::GetDate

Source/Developer/LocalizationService/Public/ILocalizationServiceRevision.h, строка 28 · prototype

```
const FDateTime & ILocalizationServiceRevision::GetDate() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954086"></a>

## FLocalizationServiceTranslationIdentifier::FLocalizationServiceTranslationIdentifier

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 16 · function

```
FLocalizationServiceTranslationIdentifier::FLocalizationServiceTranslationIdentifier()
```

AST · строки 16–18

```
17 Инициализирует — : Culture(nullptr), Namespace(""), Source("")
18 Пустое тело функции.
```

<a id="sym-954087"></a>

## FLocalizationServiceTranslationIdentifier::FLocalizationServiceTranslationIdentifier

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 20 · function

```
FLocalizationServiceTranslationIdentifier::FLocalizationServiceTranslationIdentifier(FCulturePtr InCulturePtr,const FString & InNamespace,const FString & InSource)
```

AST · строки 20–27

```
21 Инициализирует — : LocalizationTargetGuid() , Culture(InCulturePtr) , Namespace(InNamespace) , Source(InSource)
25 Пустое тело функции.
```

<a id="sym-954088"></a>

## ILocalizationServiceState::~ILocalizationServiceState

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 46 · prototype

```
ILocalizationServiceState::~ILocalizationServiceState()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-954089"></a>

## ILocalizationServiceState::GetHistorySize

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 54 · prototype

```
int32 ILocalizationServiceState::GetHistorySize() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954090"></a>

## ILocalizationServiceState::GetSourceString

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 59 · prototype

```
const FString & ILocalizationServiceState::GetSourceString() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954091"></a>

## ILocalizationServiceState::GetTranslationString

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 64 · prototype

```
const FString & ILocalizationServiceState::GetTranslationString() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954092"></a>

## ILocalizationServiceState::GetCulture

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 69 · prototype

```
const FCulturePtr ILocalizationServiceState::GetCulture() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954093"></a>

## ILocalizationServiceState::GetHistoryItem

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 76 · prototype

```
TSharedPtr<class ILocalizationServiceRevision,ESPMode::ThreadSafe> ILocalizationServiceState::GetHistoryItem(int32 HistoryIndex) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954094"></a>

## ILocalizationServiceState::GetIconName

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 82 · prototype

```
FName ILocalizationServiceState::GetIconName() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954095"></a>

## ILocalizationServiceState::GetSmallIconName

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 88 · prototype

```
FName ILocalizationServiceState::GetSmallIconName() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954096"></a>

## ILocalizationServiceState::GetDisplayName

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 94 · prototype

```
FText ILocalizationServiceState::GetDisplayName() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954097"></a>

## ILocalizationServiceState::GetDisplayTooltip

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 100 · prototype

```
FText ILocalizationServiceState::GetDisplayTooltip() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954098"></a>

## ILocalizationServiceState::GetTranslationIdentifier

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 106 · prototype

```
const FLocalizationServiceTranslationIdentifier & ILocalizationServiceState::GetTranslationIdentifier() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954099"></a>

## ILocalizationServiceState::GetTimeStamp

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 112 · prototype

```
const FDateTime & ILocalizationServiceState::GetTimeStamp() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954100"></a>

## ILocalizationServiceState::IsCurrent

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 115 · prototype

```
bool ILocalizationServiceState::IsCurrent() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954101"></a>

## ILocalizationServiceState::IsKnownToLocalizationService

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 118 · prototype

```
bool ILocalizationServiceState::IsKnownToLocalizationService() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954102"></a>

## ILocalizationServiceState::CanEdit

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 121 · prototype

```
bool ILocalizationServiceState::CanEdit() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954103"></a>

## ILocalizationServiceState::IsUnknown

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 124 · prototype

```
bool ILocalizationServiceState::IsUnknown() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954104"></a>

## ILocalizationServiceState::IsModified

Source/Developer/LocalizationService/Public/ILocalizationServiceState.h, строка 127 · prototype

```
bool ILocalizationServiceState::IsModified() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-954105"></a>

## LocalizationServiceHelpers::GetSettingsIni

Source/Developer/LocalizationService/Public/LocalizationServiceHelpers.h, строка 18 · prototype

```
const FString & LocalizationServiceHelpers::GetSettingsIni()
```

[Разбор связанной реализации](symbols-0954.md#sym-953975)

Комментарий исходника

```
Helper function to get the ini filename for storing localization service settings
@return the filename
```

<a id="sym-954106"></a>

## LocalizationServiceHelpers::GetGlobalSettingsIni

Source/Developer/LocalizationService/Public/LocalizationServiceHelpers.h, строка 24 · prototype

```
const FString & LocalizationServiceHelpers::GetGlobalSettingsIni()
```

[Разбор связанной реализации](symbols-0954.md#sym-953976)

Комментарий исходника

```
Helper function to get the ini filename for storing global localization service settings
@return the filename
```

<a id="sym-954107"></a>

## FScopedLocalizationService::FScopedLocalizationService

Source/Developer/LocalizationService/Public/LocalizationServiceHelpers.h, строка 40 · prototype

```
UE_API FScopedLocalizationService::FScopedLocalizationService()
```

[Разбор связанной реализации](symbols-0954.md#sym-953977)

Комментарий исходника

```
Constructor; Initializes localization service Provider
```

<a id="sym-954108"></a>

## FScopedLocalizationService::~FScopedLocalizationService

Source/Developer/LocalizationService/Public/LocalizationServiceHelpers.h, строка 43 · prototype

```
UE_API FScopedLocalizationService::~FScopedLocalizationService()
```

[Разбор связанной реализации](symbols-0954.md#sym-953978)

Комментарий исходника

```
Destructor; Closes localization service Provider
```

<a id="sym-954109"></a>

## FScopedLocalizationService::GetProvider

Source/Developer/LocalizationService/Public/LocalizationServiceHelpers.h, строка 46 · prototype

```
UE_API ILocalizationServiceProvider & FScopedLocalizationService::GetProvider()
```

[Разбор связанной реализации](symbols-0954.md#sym-953979)

Комментарий исходника

```
Get the provider we are using
```

<a id="sym-954110"></a>

## FConnectToProvider::GetName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 18 · function

```
FName FConnectToProvider::GetName() const
```

AST · строки 18–21

```
20 Возвращает "Connect"
```

<a id="sym-954111"></a>

## FConnectToProvider::GetInProgressString

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 23 · function

```
FText FConnectToProvider::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "LocalizationService_Connecting", "Connecting to localization service...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("LocalizationService_Connecting", "Connecting to localization service...")
```

<a id="sym-954112"></a>

## FConnectToProvider::GetPassword

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 28 · function

```
const FString & FConnectToProvider::GetPassword() const
```

Границы Ctags · строки 28–31

```
30 Возвращает Password
```

<a id="sym-954113"></a>

## FConnectToProvider::SetPassword

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 33 · function

```
void FConnectToProvider::SetPassword(const FString & InPassword)
```

Выполняет присваивание Password из InPassword. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Password значение InPassword
```

<a id="sym-954114"></a>

## FConnectToProvider::GetErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 38 · function

```
const FText & FConnectToProvider::GetErrorText() const
```

Границы Ctags · строки 38–41

```
40 Возвращает OutErrorText
```

<a id="sym-954115"></a>

## FConnectToProvider::SetErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 43 · function

```
void FConnectToProvider::SetErrorText(const FText & InErrorText)
```

Выполняет присваивание OutErrorText из InErrorText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в OutErrorText значение InErrorText
```

<a id="sym-954116"></a>

## FDownloadLocalizationTargetFile::GetName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 64 · function

```
FName FDownloadLocalizationTargetFile::GetName() const
```

AST · строки 64–67

```
66 Возвращает "DownloadLocalizationTargetFile"
```

<a id="sym-954117"></a>

## FDownloadLocalizationTargetFile::GetInProgressString

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 69 · function

```
FText FDownloadLocalizationTargetFile::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "LocalizationService_FLocalizationServiceDownloadLocalizationTargetFile", "Getting Localization Target File from localization Service...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("LocalizationService_FLocalizationServiceDownloadLocalizationTargetFile", "Getting Localization Target File from localization Service...")
```

<a id="sym-954118"></a>

## FDownloadLocalizationTargetFile::SetInTargetGuid

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 75 · function

```
void FDownloadLocalizationTargetFile::SetInTargetGuid(const FGuid & NewInTargetGuid)
```

Выполняет присваивание InTargetGuid из NewInTargetGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в InTargetGuid значение NewInTargetGuid
```

<a id="sym-954119"></a>

## FDownloadLocalizationTargetFile::GetInTargetGuid

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 80 · function

```
const FGuid & FDownloadLocalizationTargetFile::GetInTargetGuid() const
```

Границы Ctags · строки 80–83

```
82 Возвращает InTargetGuid
```

<a id="sym-954120"></a>

## FDownloadLocalizationTargetFile::SetInRelativeOutputFilePathAndName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 85 · function

```
void FDownloadLocalizationTargetFile::SetInRelativeOutputFilePathAndName(const FString & NewInRelativeOutputFilePathAndName)
```

Выполняет присваивание InRelativeOutputFilePathAndName из NewInRelativeOutputFilePathAndName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в InRelativeOutputFilePathAndName значение NewInRelativeOutputFilePathAndName
```

<a id="sym-954121"></a>

## FDownloadLocalizationTargetFile::GetInRelativeOutputFilePathAndName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 90 · function

```
const FString & FDownloadLocalizationTargetFile::GetInRelativeOutputFilePathAndName() const
```

Границы Ctags · строки 90–93

```
92 Возвращает InRelativeOutputFilePathAndName
```

<a id="sym-954122"></a>

## FDownloadLocalizationTargetFile::GetInLocale

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 95 · function

```
FString FDownloadLocalizationTargetFile::GetInLocale()
```

AST · строки 95–98

```
97 Возвращает InLocale
```

<a id="sym-954123"></a>

## FDownloadLocalizationTargetFile::SetInLocale

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 100 · function

```
void FDownloadLocalizationTargetFile::SetInLocale(FString NewLocale)
```

Выполняет присваивание InLocale из NewLocale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в InLocale значение NewLocale
```

<a id="sym-954124"></a>

## FDownloadLocalizationTargetFile::GetOutErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 105 · function

```
FText FDownloadLocalizationTargetFile::GetOutErrorText()
```

AST · строки 105–108

```
107 Возвращает OutErrorText
```

<a id="sym-954125"></a>

## FDownloadLocalizationTargetFile::SetOutErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 110 · function

```
void FDownloadLocalizationTargetFile::SetOutErrorText(const FText & NewOutErrorText)
```

Выполняет присваивание OutErrorText из NewOutErrorText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в OutErrorText значение NewOutErrorText
```

<a id="sym-954126"></a>

## FUploadLocalizationTargetFile::FUploadLocalizationTargetFile

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 139 · function

```
FUploadLocalizationTargetFile::FUploadLocalizationTargetFile()
```

AST · строки 139–139

```
139 Инициализирует — : bPreserveAllText(true)
139 Пустое тело функции.
```

<a id="sym-954127"></a>

## FUploadLocalizationTargetFile::GetName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 142 · function

```
FName FUploadLocalizationTargetFile::GetName() const
```

AST · строки 142–145

```
144 Возвращает "UploadLocalizationTargetFile"
```

<a id="sym-954128"></a>

## FUploadLocalizationTargetFile::GetInProgressString

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 147 · function

```
FText FUploadLocalizationTargetFile::GetInProgressString() const
```

Возвращает результат LOCTEXT с аргументами "LocalizationService_FLocalizationServiceUploadLocalizationTargetFile", "Uploading Localization Target File to localization Service...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает LOCTEXT("LocalizationService_FLocalizationServiceUploadLocalizationTargetFile", "Uploading Localization Target File to localization Service...")
```

<a id="sym-954129"></a>

## FUploadLocalizationTargetFile::SetInTargetGuid

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 153 · function

```
void FUploadLocalizationTargetFile::SetInTargetGuid(const FGuid & NewInTargetGuid)
```

Выполняет присваивание InTargetGuid из NewInTargetGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в InTargetGuid значение NewInTargetGuid
```

<a id="sym-954130"></a>

## FUploadLocalizationTargetFile::GetInTargetGuid

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 158 · function

```
const FGuid & FUploadLocalizationTargetFile::GetInTargetGuid() const
```

Границы Ctags · строки 158–161

```
160 Возвращает InTargetGuid
```

<a id="sym-954131"></a>

## FUploadLocalizationTargetFile::SetInRelativeInputFilePathAndName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 163 · function

```
void FUploadLocalizationTargetFile::SetInRelativeInputFilePathAndName(const FString & NewInRelativeInputFilePathAndName)
```

Выполняет присваивание InRelativeInputFilePathAndName из NewInRelativeInputFilePathAndName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в InRelativeInputFilePathAndName значение NewInRelativeInputFilePathAndName
```

<a id="sym-954132"></a>

## FUploadLocalizationTargetFile::GetInRelativeInputFilePathAndName

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 168 · function

```
const FString & FUploadLocalizationTargetFile::GetInRelativeInputFilePathAndName() const
```

Границы Ctags · строки 168–171

```
170 Возвращает InRelativeInputFilePathAndName
```

<a id="sym-954133"></a>

## FUploadLocalizationTargetFile::GetInLocale

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 173 · function

```
FString FUploadLocalizationTargetFile::GetInLocale()
```

AST · строки 173–176

```
175 Возвращает InLocale
```

<a id="sym-954134"></a>

## FUploadLocalizationTargetFile::SetInLocale

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 178 · function

```
void FUploadLocalizationTargetFile::SetInLocale(FString NewLocale)
```

Выполняет присваивание InLocale из NewLocale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в InLocale значение NewLocale
```

<a id="sym-954135"></a>

## FUploadLocalizationTargetFile::GetOutErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 183 · function

```
FText FUploadLocalizationTargetFile::GetOutErrorText()
```

AST · строки 183–186

```
185 Возвращает OutErrorText
```

<a id="sym-954136"></a>

## FUploadLocalizationTargetFile::SetOutErrorText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 188 · function

```
void FUploadLocalizationTargetFile::SetOutErrorText(const FText & NewOutErrorText)
```

Выполняет присваивание OutErrorText из NewOutErrorText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в OutErrorText значение NewOutErrorText
```

<a id="sym-954137"></a>

## FUploadLocalizationTargetFile::GetPreserveAllText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 193 · function

```
bool FUploadLocalizationTargetFile::GetPreserveAllText()
```

AST · строки 193–196

```
195 Возвращает bPreserveAllText
```

<a id="sym-954138"></a>

## FUploadLocalizationTargetFile::SetPreserveAllText

Source/Developer/LocalizationService/Public/LocalizationServiceOperations.h, строка 198 · function

```
void FUploadLocalizationTargetFile::SetPreserveAllText(bool NewPreserveAllText)
```

Выполняет присваивание bPreserveAllText из NewPreserveAllText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в bPreserveAllText значение NewPreserveAllText
```

<a id="sym-954139"></a>

## FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Public/ScopedLocalizationServiceProgress.h, строка 18 · prototype

```
FScopedLocalizationServiceProgress::FScopedLocalizationServiceProgress(const FText & InText,const FSimpleDelegate & InOnCancelled=FSimpleDelegate ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0955.md#sym-954039) · [вариант 2](symbols-0955.md#sym-954042)

Комментарий исходника

```
Constructor.
Progress dialog is shown immediately (if possible) and is closed when this
object goes out of scope.
@param	InText			The text to display in the progress dialog. If this is empty the dialog will not be shown.
@param	InOnCancelled	The delegate to call when the cancel button is clicked.
```

<a id="sym-954140"></a>

## FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress

Source/Developer/LocalizationService/Public/ScopedLocalizationServiceProgress.h, строка 21 · prototype

```
FScopedLocalizationServiceProgress::~FScopedLocalizationServiceProgress()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0955.md#sym-954040) · [вариант 2](symbols-0955.md#sym-954043)

Комментарий исходника

```
Destructor - closes the dialog
```

<a id="sym-954141"></a>

## FScopedLocalizationServiceProgress::Tick

Source/Developer/LocalizationService/Public/ScopedLocalizationServiceProgress.h, строка 24 · prototype

```
void FScopedLocalizationServiceProgress::Tick()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0955.md#sym-954041) · [вариант 2](symbols-0955.md#sym-954044)

Комментарий исходника

```
Makes sure the dialog is ticked
```

<a id="sym-954142"></a>

## FLogVisualizerStyle::Initialize

Source/Developer/LogVisualizer/Internal/LogVisualizerStyle.h, строка 17 · prototype

```
void FLogVisualizerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0955.md#sym-954205)

<a id="sym-954143"></a>

## FLogVisualizerStyle::Shutdown

Source/Developer/LogVisualizer/Internal/LogVisualizerStyle.h, строка 18 · prototype

```
void FLogVisualizerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0955.md#sym-954206)

<a id="sym-954144"></a>

## FLogVisualizerStyle::Get

Source/Developer/LogVisualizer/Internal/LogVisualizerStyle.h, строка 19 · prototype

```
UE_API const ISlateStyle & FLogVisualizerStyle::Get()
```

[Разбор связанной реализации](symbols-0955.md#sym-954209)

<a id="sym-954145"></a>

## FLogVisualizerStyle::GetStyleSetName

Source/Developer/LogVisualizer/Internal/LogVisualizerStyle.h, строка 20 · prototype

```
UE_API FName FLogVisualizerStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0955.md#sym-954207)

<a id="sym-954146"></a>

## FLogVisualizerStyle::Create

Source/Developer/LogVisualizer/Internal/LogVisualizerStyle.h, строка 23 · prototype

```
TSharedRef<FSlateStyleSet> FLogVisualizerStyle::Create()
```

[Разбор связанной реализации](symbols-0955.md#sym-954208)

<a id="sym-954147"></a>

## SVisualLoggerTableRow::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Internal/SVisualLoggerTableRow.h, строка 16 · function

```
SVisualLoggerTableRow::SLATE_BEGIN_ARGS(SVisualLoggerTableRow)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-954148"></a>

## SVisualLoggerTableRow::SLATE_ATTRIBUTE

Source/Developer/LogVisualizer/Internal/SVisualLoggerTableRow.h, строка 19 · prototype

```
SVisualLoggerTableRow::SLATE_ATTRIBUTE(FText,FilterText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-954149"></a>

## SVisualLoggerTableRow::Construct

Source/Developer/LogVisualizer/Internal/SVisualLoggerTableRow.h, строка 26 · function

```
void SVisualLoggerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<FLogEntryItem> InEntryItem)
```

AST · строки 26–31

```
28 Записывает в Item значение InEntryItem
29 Записывает в FilterText значение InArgs._FilterText
30 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-954150"></a>

## SVisualLoggerTableRow::GenerateWidgetForColumn

Source/Developer/LogVisualizer/Internal/SVisualLoggerTableRow.h, строка 33 · function

```
TSharedRef<SWidget> SVisualLoggerTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 33–61

```
35 Если (ColumnName == ColumnId_CategoryLabel)
37   Возвращает SNew(STextBlock) .ColorAndOpacity(FSlateColor(Item->CategoryColor)) .Text(FText::FromString(Item->Category)) .HighlightText(this, &SVisualLoggerTableRow::GetFilterText)
43 Если (ColumnName == ColumnId_VerbosityLabel)
45   Возвращает SNew(STextBlock) .ColorAndOpacity(FSlateColor(Item->Verbosity == ELogVerbosity::Error ? FLinearColor::Red : (Item->Verbosity == ELogVerbosity::Warning ? FLinearColor::Yellow : FLinearColor::Gray))) .Text(FText::FromString(FString(TEXT("(")) + FString(::ToString(Item->Verbosity)) + FString(TEXT(")"))))
50 Если (ColumnName == ColumnId_LogLabel)
52   Возвращает SNew(STextBlock) .AutoWrapText(true) .ColorAndOpacity(FSlateColor(Item->Verbosity == ELogVerbosity::Error ? FLinearColor::Red : (Item->Verbosity == ELogVerbosity::Warning ? FLinearColor::Yellow : FLinearColor::Gray))) .Text(FText::FromString(Item->Line)) .HighlightText(this, &SVisualLoggerTableRow::GetFilterText) .TextStyle(FLogVisualizerStyle::Get(), TEXT("TextLogs.Text"))
60 Возвращает SNullWidget::NullWidget
```

<a id="sym-954151"></a>

## SVisualLoggerTableRow::GetFilterText

Source/Developer/LogVisualizer/Internal/SVisualLoggerTableRow.h, строка 63 · function

```
FText SVisualLoggerTableRow::GetFilterText() const
```

Возвращает результат FilterText.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FilterText.Get()
```

<a id="sym-954152"></a>

## FLogVisualizer::Initialize

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 72 · function

```
void FLogVisualizer::Initialize()
```

AST · строки 72–76

```
74 Записывает в StaticInstance значение MakeShareable(new FLogVisualizer)
75 Записывает в Get().TimeSliderController значение MakeShareable(new FVisualLoggerTimeSliderController(FVisualLoggerTimeSliderArgs()))
```

<a id="sym-954153"></a>

## FLogVisualizer::Shutdown

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 78 · function

```
void FLogVisualizer::Shutdown()
```

Передаёт управление StaticInstance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает StaticInstance.Reset()
```

<a id="sym-954154"></a>

## FLogVisualizer::Reset

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 83 · function

```
void FLogVisualizer::Reset()
```

AST · строки 83–90

```
85 Вызывает TimeSliderController->SetTimesliderArgs(FVisualLoggerTimeSliderArgs())
87 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
88   Вызывает FVisualLogger::Get().OnDataReset()
```

<a id="sym-954155"></a>

## FLogVisualizer::Get

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 92 · function

```
FLogVisualizer & FLogVisualizer::Get()
```

Границы Ctags · строки 92–95

```
94 Возвращает *StaticInstance
```

<a id="sym-954156"></a>

## FLogVisualizer::GetColorForCategory

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 97 · function

```
FLinearColor FLogVisualizer::GetColorForCategory(int32 Index) const
```

AST · строки 97–112

```
99 Если (Index >= 0 && Index < sizeof(FLogVisualizerColorPalette) / sizeof(FLogVisualizerColorPalette[0]))
101   Возвращает FLogVisualizerColorPalette[Index]
104 Объявляет — static bool bReateColorList = false;
105 Объявляет — static FColorList StaticColor;
106 Если (!bReateColorList)
108   Записывает в bReateColorList значение true
109   Вызывает StaticColor.CreateColorMap()
111 Возвращает StaticColor.GetFColorByIndex(Index)
```

<a id="sym-954157"></a>

## FLogVisualizer::GetColorForCategory

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 114 · function

```
FLinearColor FLogVisualizer::GetColorForCategory(const FString & InFilterName) const
```

AST · строки 114–124

```
116 Объявляет — static TArray<FString> Filters;
117 Объявляет — int32 CategoryIndex = Filters.Find(InFilterName);
118 Если (CategoryIndex == INDEX_NONE)
120   Записывает в CategoryIndex значение Filters.Add(InFilterName)
123 Возвращает GetColorForCategory(CategoryIndex)
```

<a id="sym-954158"></a>

## FLogVisualizer::GetWorld

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 126 · function

```
UWorld * FLogVisualizer::GetWorld(UObject * OptionalObject)
```

AST с фрагментами · строки 126–149

```
128 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(OptionalObject, EGetWorldErrorMode::ReturnNull);
129 Ветка препроцессора — #if WITH_EDITOR
130   Если (!World && GIsEditor)
132     Объявляет — UEditorEngine* EEngine = Cast<UEditorEngine>(GEngine);
134     Записывает в World значение EEngine != nullptr && EEngine->PlayWorld != nullptr ? ToRawPtr(EEngine->PlayWorld) : EEngine->GetEditorWorldContext().World()
136   Фрагмент с неоднозначным синтаксисом — else
138 Если (!World && !GIsEditor)
140   Записывает в World значение GEngine->GetWorld()
143 Если (World == nullptr)
145   Записывает в World значение GWorld
148 Возвращает World
```

<a id="sym-954159"></a>

## FLogVisualizer::UpdateCameraPosition

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 151 · function

```
void FLogVisualizer::UpdateCameraPosition(FName RowName,int32 ItemIndes)
```

AST · строки 151–221

```
153 Объявляет — const FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
154 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
155 Если (DBRow.GetCurrentItemIndex() == INDEX_NONE || Entries.IsValidIndex(DBRow.GetCurrentItemIndex()) == false)
157   Завершает вызов без значения
160 Объявляет — UWorld* World = GetWorld();
162 Объявляет — FVector CurrentLocation = Entries[DBRow.GetCurrentItemIndex()].Entry.Location;
164 Объявляет — FVector Extent(150);
165 Объявляет — bool bFoundActor = false;
166 Объявляет — FName OwnerName = Entries[DBRow.GetCurrentItemIndex()].OwnerName;
167 Цикл — for (FActorIterator It(World); It; ++It)
169   Объявляет — AActor* Actor = *It;
170   Если (Actor->GetFName() == OwnerName)
172     Объявляет — FVector Orgin;
173     Вызывает Actor->GetActorBounds(false, Orgin, Extent)
174     Записывает в bFoundActor значение true
175     Выходит из ближайшего цикла или switch — break;
180 Объявляет — const float DefaultCameraDistance = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>()->DefaultCameraDistance;
181 Записывает в Extent значение Extent.SizeSquared() < FMath::Square(DefaultCameraDistance) ? FVector(DefaultCameraDistance) : Extent
183 Ветка препроцессора — #if WITH_EDITOR
184   Объявляет — UEditorEngine *EEngine = Cast<UEditorEngine>(GEngine);
185   Если (GIsEditor && EEngine != NULL)
187     Перебор — for (auto ViewportClient : EEngine->GetAllViewportClients())
189       Вызывает ViewportClient->FocusViewportOnBox(FBox::BuildAABB(CurrentLocation, Extent))
192   Иначе
192     Если (AVisualLoggerCameraController::IsEnabled(World) && AVisualLoggerCameraController::Instance.IsValid() && AVisualLoggerCameraController::Instance->GetSpectatorPawn())
194       Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(AVisualLoggerCameraController::Instance->Player);
195       Если (LocalPlayer && LocalPlayer->ViewportClient && LocalPlayer->ViewportClient->Viewport)
198         Объявляет — FViewport* Viewport = LocalPlayer->ViewportClient->Viewport;
200         Объявляет — FBox BoundingBox = FBox::BuildAABB(CurrentLocation, Extent);
201         Объявляет — const FVector Position = BoundingBox.GetCenter();
202         Объявляет — float Radius = static_cast<float>(BoundingBox.GetExtent().Size());
204         Объявляет — FViewportCameraTransform ViewTransform;
205         Вызывает ViewTransform.TransitionToLocation(Position, nullptr, true)
207         Объявляет — float NewOrthoZoom;
208         Объявляет — const float AspectRatio = 1.777777f;
209         Вызывает CA_SUPPRESS(6326)
210         Объявляет — uint32 MinAxisSize = (AspectRatio > 1.0f) ? Viewport->GetSizeXY().Y : Viewport->GetSizeXY().X;
211         Объявляет — const float Zoom = Radius / (MinAxisSize / 2.0f);
213         Записывает в NewOrthoZoom значение Zoom * (Viewport->GetSizeXY().X*15.0f)
214         Записывает в NewOrthoZoom значение FMath::Clamp<float>(NewOrthoZoom, 250.0f, MAX_FLT)
215         Вызывает ViewTransform.SetOrthoZoom(NewOrthoZoom)
217         Вызывает AVisualLoggerCameraController::Instance->GetSpectatorPawn()->TeleportTo(ViewTransform.GetLocation(), ViewTransform.GetRotation(), false, true)
```

<a id="sym-954160"></a>

## FLogVisualizer::GetNextItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 223 · function

```
int32 FLogVisualizer::GetNextItem(FName RowName,int32 MoveDistance)
```

AST · строки 223–248

```
225 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
226 Объявляет — int32 NewItemIndex = DBRow.GetCurrentItemIndex();
228 Объявляет — int32 Index = 0;
229 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
230 Цикл с условием — while (true)
232   Операция — NewItemIndex++
233   Если (Entries.IsValidIndex(NewItemIndex))
235     Если (DBRow.IsItemVisible(NewItemIndex) == true && ++Index == MoveDistance)
237       Выходит из ближайшего цикла или switch — break;
240   Иначе
242     Записывает в NewItemIndex значение FMath::Clamp(NewItemIndex, 0, Entries.Num() - 1)
243     Выходит из ближайшего цикла или switch — break;
247 Возвращает NewItemIndex
```

<a id="sym-954161"></a>

## FLogVisualizer::GetPreviousItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 250 · function

```
int32 FLogVisualizer::GetPreviousItem(FName RowName,int32 MoveDistance)
```

AST · строки 250–274

```
252 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
253 Объявляет — int32 NewItemIndex = DBRow.GetCurrentItemIndex();
255 Объявляет — int32 Index = 0;
256 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
257 Цикл с условием — while (true)
259   Операция — NewItemIndex--
260   Если (Entries.IsValidIndex(NewItemIndex))
262     Если (DBRow.IsItemVisible(NewItemIndex) == true && ++Index == MoveDistance)
264       Выходит из ближайшего цикла или switch — break;
267   Иначе
269     Записывает в NewItemIndex значение FMath::Clamp(NewItemIndex, 0, Entries.Num() - 1)
270     Выходит из ближайшего цикла или switch — break;
273 Возвращает NewItemIndex
```

<a id="sym-954162"></a>

## FLogVisualizer::GotoNextItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 276 · function

```
void FLogVisualizer::GotoNextItem(FName RowName,int32 MoveDistance)
```

AST · строки 276–285

```
278 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
279 Объявляет — const int32 NewItemIndex = GetNextItem(RowName, MoveDistance);
281 Если (NewItemIndex != DBRow.GetCurrentItemIndex())
283   Вызывает TimeSliderController->CommitScrubPosition(DBRow.GetItems()[NewItemIndex].Entry.TimeStamp, /*bIsScrubbing*/false)
```

<a id="sym-954163"></a>

## FLogVisualizer::GotoPreviousItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 287 · function

```
void FLogVisualizer::GotoPreviousItem(FName RowName,int32 MoveDistance)
```

AST · строки 287–296

```
289 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
290 Объявляет — const int32 NewItemIndex = GetPreviousItem(RowName, MoveDistance);
292 Если (NewItemIndex != DBRow.GetCurrentItemIndex())
294   Вызывает TimeSliderController->CommitScrubPosition(DBRow.GetItems()[NewItemIndex].Entry.TimeStamp, /*bIsScrubbing*/false)
```

<a id="sym-954164"></a>

## FLogVisualizer::GotoFirstItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 298 · function

```
void FLogVisualizer::GotoFirstItem(FName RowName)
```

AST · строки 298–318

```
300 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
301 Объявляет — int32 NewItemIndex = DBRow.GetCurrentItemIndex();
303 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
304 Цикл — for (int32 Index = 0; Index <= DBRow.GetCurrentItemIndex(); Index++)
306   Если (DBRow.IsItemVisible(Index))
308     Записывает в NewItemIndex значение Index
309     Выходит из ближайшего цикла или switch — break;
313 Если (NewItemIndex != DBRow.GetCurrentItemIndex())
316   Вызывает TimeSliderController->CommitScrubPosition(Entries[NewItemIndex].Entry.TimeStamp, /*bIsScrubbing*/false)
```

<a id="sym-954165"></a>

## FLogVisualizer::GotoLastItem

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 320 · function

```
void FLogVisualizer::GotoLastItem(FName RowName)
```

AST · строки 320–340

```
322 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
323 Объявляет — int32 NewItemIndex = DBRow.GetCurrentItemIndex();
325 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
326 Цикл — for (int32 Index = Entries.Num() - 1; Index >= DBRow.GetCurrentItemIndex(); Index--)
328   Если (DBRow.IsItemVisible(Index))
330     Записывает в NewItemIndex значение Index
331     Выходит из ближайшего цикла или switch — break;
335 Если (NewItemIndex != DBRow.GetCurrentItemIndex())
338   Вызывает TimeSliderController->CommitScrubPosition(Entries[NewItemIndex].Entry.TimeStamp, /*bIsScrubbing*/false)
```

<a id="sym-954166"></a>

## FLogVisualizer::GotoLastItemAnyRow

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 342 · function

```
void FLogVisualizer::GotoLastItemAnyRow()
```

AST · строки 342–365

```
344 Объявляет — double LastItemTimeStamp = -1.0;
345 Цикл — for (FVisualLoggerDatabase::FConstRowIterator Iter(FVisualLoggerDatabase::Get().GetConstRowIterator()); Iter; ++Iter)
347   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = Iter->GetItems();
348   Цикл — for (int32 ItemIndex = Entries.Num() - 1; ItemIndex >= 0; ItemIndex--)
350     Если (Iter->IsItemVisible(ItemIndex))
352       Если (Entries[ItemIndex].Entry.TimeStamp > LastItemTimeStamp)
354         Записывает в LastItemTimeStamp значение Entries[ItemIndex].Entry.TimeStamp
355         Выходит из ближайшего цикла или switch — break;
361 Если (LastItemTimeStamp > -1.0)
363   Вызывает TimeSliderController->CommitScrubPosition(LastItemTimeStamp, /*bIsScrubbing*/false)
```

<a id="sym-954167"></a>

## FLogVisualizer::SeekToTime

Source/Developer/LogVisualizer/Private/LogVisualizer.cpp, строка 367 · function

```
void FLogVisualizer::SeekToTime(float Time)
```

AST · строки 367–370

```
369 Вызывает GetTimeSliderController()->CommitScrubPosition(Time, /*bIsScrubbing=*/true)
```

<a id="sym-954168"></a>

## FLogVisualizerModule::StartupModule

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 35 · prototype

```
void FLogVisualizerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0955.md#sym-954171)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-954169"></a>

## FLogVisualizerModule::ShutdownModule

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 36 · prototype

```
void FLogVisualizerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0955.md#sym-954172)

<a id="sym-954170"></a>

## FLogVisualizerModule::SpawnLogVisualizerTab

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 40 · prototype

```
TSharedRef<SDockTab> FLogVisualizerModule::SpawnLogVisualizerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0955.md#sym-954173)

<a id="sym-954171"></a>

## FLogVisualizerModule::StartupModule

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 43 · function

```
void FLogVisualizerModule::StartupModule()
```

AST · строки 43–70

```
45 Вызывает FLogVisualizerStyle::Initialize()
46 Вызывает FVisualLoggerDatabase::Initialize()
47 Вызывает FLogVisualizer::Initialize()
48 Вызывает FVisualLoggerFilters::Initialize()
50 Вызывает FVisualLoggerCommands::Register()
51 Вызывает IModularFeatures::Get().RegisterModularFeature(VisualLoggerTabName, this)
53 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( VisualLoggerTabName, FOnSpawnTab::CreateRaw(this, &FLogVisualizerModule::SpawnLogVisualizerTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetDisplayName(NSLOCTEXT("LogVisualizerApp", "TabTitle", "Visual Logger")) .SetTooltipText(NSLOCTEXT("LogVisualizerApp", "TooltipText", "Opens Visual Logger tool.")) .SetIcon(FSlateIcon(FLogVisualizerStyle::GetStyleSetName(), "LogVisualizerApp.TabIcon"))
61 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
62 Если (SettingsModule != nullptr)
64   Вызывает SettingsModule->RegisterSettings("Editor", "Advanced", "VisualLogger", LOCTEXT("AIToolsSettingsName", "Visual Logger"), LOCTEXT("AIToolsSettingsDescription", "General settings for UE AI Tools."), ULogVisualizerSettings::StaticClass()->GetDefaultObject() )
```

<a id="sym-954172"></a>

## FLogVisualizerModule::ShutdownModule

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 72 · function

```
void FLogVisualizerModule::ShutdownModule()
```

AST · строки 72–88

```
74 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(VisualLoggerTabName)
75 Вызывает FVisualLoggerCommands::Unregister()
76 Вызывает IModularFeatures::Get().UnregisterModularFeature(VisualLoggerTabName, this)
78 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
79 Если (SettingsModule != nullptr)
81   Вызывает SettingsModule->UnregisterSettings("Editor", "General", "VisualLogger")
84 Вызывает FVisualLoggerFilters::Shutdown()
85 Вызывает FLogVisualizer::Shutdown()
86 Вызывает FVisualLoggerDatabase::Shutdown()
87 Вызывает FLogVisualizerStyle::Shutdown()
```

<a id="sym-954173"></a>

## FLogVisualizerModule::SpawnLogVisualizerTab

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 90 · function

```
TSharedRef<SDockTab> FLogVisualizerModule::SpawnLogVisualizerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 90–102

```
92 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SVisualLoggerTab) .TabRole(ETabRole::NomadTab);
95 Объявляет — TSharedPtr<SWidget> TabContent;
97 Записывает в TabContent значение SNew(SVisualLogger, MajorTab, SpawnTabArgs.GetOwnerWindow())
99 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
101 Возвращает MajorTab
```

<a id="sym-954174"></a>

## IMPLEMENT_MODULE

Source/Developer/LogVisualizer/Private/LogVisualizerModule.cpp, строка 104 · prototype

```
IMPLEMENT_MODULE(FLogVisualizerModule,LogVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-954175"></a>

## ULogVisualizerSessionSettings::ULogVisualizerSessionSettings

Source/Developer/LogVisualizer/Private/LogVisualizerSessionSettings.cpp, строка 11 · function

```
ULogVisualizerSessionSettings::ULogVisualizerSessionSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bEnableGraphsVisualization значение false
```

<a id="sym-954176"></a>

## ULogVisualizerSessionSettings::PostEditChangeProperty

Source/Developer/LogVisualizer/Private/LogVisualizerSessionSettings.cpp, строка 17 · function

```
void ULogVisualizerSessionSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–29

```
19 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
21 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
22 Ветка препроцессора — #if 0 //FIXME: should we save this settings too? (SebaK)
23   Если (!FUnrealEdMisc::Get().IsDeletePreferences())
25     Вызывает SaveConfig()
28 Вызывает SettingChangedEvent.Broadcast(Name)
```

<a id="sym-954177"></a>

## ULogVisualizerSettings::ULogVisualizerSettings

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 15 · function

```
ULogVisualizerSettings::ULogVisualizerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–28

```
16 Инициализирует — : Super(ObjectInitializer) , DebugMeshMaterialFakeLightName(TEXT("/Engine/EngineDebugMaterials/DebugMeshMaterialFakeLight.DebugMeshMaterialFakeLight"))
19 Записывает в TrivialLogsThreshold значение 1
20 Записывает в DefaultCameraDistance значение 150
21 Записывает в bSearchInsideLogs значение true
22 Записывает в bUseFilterVolumes значение true
23 Записывает в GraphsBackgroundColor значение FColor(0, 0, 0, 70)
24 Записывает в bResetDataWithNewSession значение false
25 Записывает в bDrawExtremesOnGraphs значение false
26 Записывает в bUsePlayersOnlyForPause значение true
27 Записывает в bConstrainGraphToLocalMinMax значение false
```

<a id="sym-954178"></a>

## ULogVisualizerSettings::GetDebugMeshMaterial

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 30 · function

```
class:UMaterial * ULogVisualizerSettings::GetDebugMeshMaterial()
```

AST · строки 30–38

```
32 Если (DebugMeshMaterialFakeLight == nullptr)
34   Записывает в DebugMeshMaterialFakeLight значение LoadObject<UMaterial>(NULL, *DebugMeshMaterialFakeLightName, NULL, LOAD_None, NULL)
37 Возвращает DebugMeshMaterialFakeLight
```

<a id="sym-954179"></a>

## ULogVisualizerSettings::SavePersistentData

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 40 · function

```
void ULogVisualizerSettings::SavePersistentData()
```

AST · строки 40–59

```
42 Если (bPersistentFilters)
44   Записывает в PersistentFilters значение FVisualLoggerFilters::Get()
45   Цикл — for (int32 Index = PersistentFilters.Categories.Num() - 1; Index >= 0; --Index)
47     Объявляет — FCategoryFilter& Category = PersistentFilters.Categories[Index];
48     Если (Category.bIsInUse == false)
50       Вызывает PersistentFilters.Categories.RemoveAt(Index)
54 Иначе
56   Записывает в PersistentFilters значение FVisualLoggerFilters()
58 Вызывает SaveConfig()
```

<a id="sym-954180"></a>

## ULogVisualizerSettings::ClearPersistentData

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 61 · function

```
void ULogVisualizerSettings::ClearPersistentData()
```

AST · строки 61–67

```
63 Если (bPersistentFilters)
65   Записывает в PersistentFilters значение FVisualLoggerFilters()
```

<a id="sym-954181"></a>

## ULogVisualizerSettings::LoadPersistentData

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 69 · function

```
void ULogVisualizerSettings::LoadPersistentData()
```

AST · строки 69–84

```
71 Если (bPersistentFilters)
73   Цикл — for (int32 Index = PersistentFilters.Categories.Num() - 1; Index >= 0; --Index)
75     Объявляет — FCategoryFilter& Category = PersistentFilters.Categories[Index];
76     Записывает в Category.bIsInUse значение false
78   Вызывает FVisualLoggerFilters::Get().InitWith(PersistentFilters)
80 Иначе
82   Вызывает FVisualLoggerFilters::Get().Reset()
```

<a id="sym-954182"></a>

## ULogVisualizerSettings::ConfigureVisLog

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 86 · function

```
void ULogVisualizerSettings::ConfigureVisLog()
```

AST · строки 86–89

```
88 Вызывает FVisualLogger::Get().SetUseUniqueNames(bForceUniqueLogNames)
```

<a id="sym-954183"></a>

## ULogVisualizerSettings::PostEditChangeProperty

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 92 · function

```
void ULogVisualizerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–109

```
94 Объявляет — static const FName NAME_bForceUniqueLogNames = GET_MEMBER_NAME_CHECKED(ULogVisualizerSettings, bForceUniqueLogNames);
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
98 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
99 Если (!FUnrealEdMisc::Get().IsDeletePreferences())
101   Вызывает SaveConfig()
103 Если (Name == NAME_bForceUniqueLogNames)
105   Вызывает FVisualLogger::Get().SetUseUniqueNames(bForceUniqueLogNames)
108 Вызывает SettingChangedEvent.Broadcast(Name)
```

<a id="sym-954184"></a>

## FVisualLoggerFilters::Get

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 119 · function

```
FVisualLoggerFilters & FVisualLoggerFilters::Get()
```

Границы Ctags · строки 119–122

```
121 Возвращает *StaticInstance
```

<a id="sym-954185"></a>

## FVisualLoggerFilters::Initialize

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 124 · function

```
void FVisualLoggerFilters::Initialize()
```

AST · строки 124–128

```
126 Записывает в StaticInstance значение MakeShareable(new FVisualLoggerFilters)
127 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.AddRaw(StaticInstance.Get(), &FVisualLoggerFilters::OnNewItemHandler)
```

<a id="sym-954186"></a>

## FVisualLoggerFilters::Shutdown

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 130 · function

```
void FVisualLoggerFilters::Shutdown()
```

AST · строки 130–134

```
132 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.RemoveAll(StaticInstance.Get())
133 Вызывает StaticInstance.Reset()
```

<a id="sym-954187"></a>

## FVisualLoggerFilters::OnNewItemHandler

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 136 · function

```
void FVisualLoggerFilters::OnNewItemHandler(const FVisualLoggerDBRow & DBRow,int32 ItemIndex)
```

AST · строки 136–156

```
138 Объявляет — const FVisualLogDevice::FVisualLogEntryItem& Item = DBRow.GetItems()[ItemIndex];
139 Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> VisualLoggerCategories;
140 Вызывает FVisualLoggerHelpers::GetCategories(Item.Entry, VisualLoggerCategories)
141 Перебор — for (auto& CategoryAndVerbosity : VisualLoggerCategories)
143   Вызывает AddCategory(CategoryAndVerbosity.CategoryName.ToString(), ELogVerbosity::All)
146 Объявляет — TMap<FString, TArray<FString> > OutCategories;
147 Вызывает FVisualLoggerHelpers::GetHistogramCategories(Item.Entry, OutCategories)
148 Перебор — for (const auto& CurrentCategory : OutCategories)
150   Перебор — for (const auto& CurrentDataName : CurrentCategory.Value)
152     Объявляет — const FString GraphFilterName = CurrentCategory.Key + TEXT("$") + CurrentDataName;
153     Вызывает AddCategory(GraphFilterName, ELogVerbosity::All)
```

<a id="sym-954188"></a>

## FVisualLoggerFilters::AddCategory

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 158 · function

```
void FVisualLoggerFilters::AddCategory(FString InName,ELogVerbosity::Type InVerbosity)
```

AST · строки 158–186

```
160 Объявляет — const int32 Num = Categories.Num();
161 Цикл — for (int32 Index = 0; Index < Num; ++Index)
163   Объявляет — FCategoryFilter& Filter = Categories[Index];
164   Если (Filter.CategoryName == InName)
166     Записывает в Filter.bIsInUse значение true
167     Завершает вызов без значения
171 Объявляет — FCategoryFilter Filter;
172 Записывает в Filter.CategoryName значение InName
173 Записывает в Filter.LogVerbosity значение InVerbosity
174 Записывает в Filter.Enabled значение true
175 Записывает в Filter.bIsInUse значение true
176 Вызывает Categories.Add(Filter)
178 Вызывает FastCategoryFilterMap.Reset()
179 Вызывает FastCategoryFilterMap.Reserve(Categories.Num())
180 Цикл — for (int32 Index = 0; Index < Categories.Num(); Index++)
182   Вызывает FastCategoryFilterMap.Add(*Categories[Index].CategoryName, &Categories[Index])
185 Вызывает OnFilterCategoryAdded.Broadcast(InName, InVerbosity)
```

<a id="sym-954189"></a>

## FVisualLoggerFilters::RemoveCategory

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 188 · function

```
void FVisualLoggerFilters::RemoveCategory(FString InName)
```

AST · строки 188–202

```
190 Цикл — for (int32 Index = 0; Index < Categories.Num(); ++Index)
192   Объявляет — const FCategoryFilter& Filter = Categories[Index];
193   Если (Filter.CategoryName == InName)
195     Вызывает Categories.RemoveAt(Index)
196     Вызывает FastCategoryFilterMap.Remove(*InName)
197     Выходит из ближайшего цикла или switch — break;
201 Вызывает OnFilterCategoryRemoved.Broadcast(InName)
```

<a id="sym-954190"></a>

## FVisualLoggerFilters::GetCategoryByName

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 204 · function

```
FCategoryFilter & FVisualLoggerFilters::GetCategoryByName(const FName & InName)
```

Границы Ctags · строки 204–214

```
206 Объявляет — FCategoryFilter* FilterPtr = FastCategoryFilterMap.Contains(InName) ? FastCategoryFilterMap[InName] : nullptr;
207 Если (FilterPtr)
209   Возвращает *FilterPtr
212 Объявляет — static FCategoryFilter NoCategory;
213 Возвращает NoCategory
```

<a id="sym-954191"></a>

## FVisualLoggerFilters::GetCategoryByName

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 216 · function

```
FCategoryFilter & FVisualLoggerFilters::GetCategoryByName(const FString & InName)
```

Границы Ctags · строки 216–227

```
218 Объявляет — const FName NameAsName = *InName;
219 Объявляет — FCategoryFilter* FilterPtr = FastCategoryFilterMap.Contains(NameAsName) ? FastCategoryFilterMap[NameAsName] : nullptr;
220 Если (FilterPtr)
222   Возвращает *FilterPtr
225 Объявляет — static FCategoryFilter NoCategory;
226 Возвращает NoCategory
```

<a id="sym-954192"></a>

## FVisualLoggerFilters::MatchObjectName

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 229 · function

```
bool FVisualLoggerFilters::MatchObjectName(FString String)
```

AST · строки 229–232

```
231 Возвращает SelectedClasses.Num() == 0 || SelectedClasses.Find(String) != INDEX_NONE
```

<a id="sym-954193"></a>

## FVisualLoggerFilters::SelectObject

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 235 · function

```
void FVisualLoggerFilters::SelectObject(FString ObjectName)
```

Передаёт управление SelectedClasses.AddUnique с аргументами ObjectName. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает SelectedClasses.AddUnique(ObjectName)
```

<a id="sym-954194"></a>

## FVisualLoggerFilters::RemoveObjectFromSelection

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 240 · function

```
void FVisualLoggerFilters::RemoveObjectFromSelection(FString ObjectName)
```

Передаёт управление SelectedClasses.Remove с аргументами ObjectName. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает SelectedClasses.Remove(ObjectName)
```

<a id="sym-954195"></a>

## FVisualLoggerFilters::GetSelectedObjects

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 245 · function

```
const TArray<FString> & FVisualLoggerFilters::GetSelectedObjects() const
```

Границы Ctags · строки 245–248

```
247 Возвращает SelectedClasses
```

<a id="sym-954196"></a>

## FVisualLoggerFilters::ShouldDisplayLine

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 250 · function

```
bool FVisualLoggerFilters::ShouldDisplayLine(const FVisualLogLine & Line,const bool bSearchInsideLogs) const
```

AST · строки 250–264

```
252 Объявляет — bool bShowLine = ShouldDisplayCategory(Line.Category, Line.Verbosity);
253 Если (bShowLine && bSearchInsideLogs)
255   Объявляет — const FString SearchString = GetSearchString();
256   Если (SearchString.Len() > 0 && Line.Line.Find(SearchString) == INDEX_NONE && Line.Category.ToString().Find(SearchString) == INDEX_NONE)
260     Записывает в bShowLine значение false
263 Возвращает bShowLine
```

<a id="sym-954197"></a>

## FVisualLoggerFilters::ShouldDisplayCategory

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 266 · function

```
bool FVisualLoggerFilters::ShouldDisplayCategory(const FName Name,const ELogVerbosity::Type Verbosity) const
```

AST · строки 266–285

```
268 Объявляет — const ULogVisualizerSettings* Settings = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>();
269 Перебор — for (const FCategoryFilter& Filter : Categories)
271   Если (Filter.CategoryName == Name)
273     Если (Filter.Enabled)
275       Объявляет — const bool bFineWithSearchString = Settings->bSearchInsideLogs == true || (SearchBoxFilter.Len() == 0 || Filter.CategoryName.Find(SearchBoxFilter) != INDEX_NONE);
276       Возвращает bFineWithSearchString && Verbosity <= Filter.LogVerbosity
279     Возвращает false
284 Возвращает true
```

<a id="sym-954198"></a>

## FVisualLoggerFilters::ShouldDisplayCategoryByString

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 287 · function

```
bool FVisualLoggerFilters::ShouldDisplayCategoryByString(const FStringView String,const ELogVerbosity::Type Verbosity) const
```

AST · строки 287–306

```
289 Объявляет — const ULogVisualizerSettings* Settings = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>();
290 Перебор — for (const FCategoryFilter& Filter : Categories)
292   Если (Filter.CategoryName.Equals(String.GetData(), ESearchCase::IgnoreCase))
294     Если (Filter.Enabled)
296       Объявляет — const bool bFineWithSearchString = Settings->bSearchInsideLogs == true || (SearchBoxFilter.Len() == 0 || Filter.CategoryName.Find(SearchBoxFilter) != INDEX_NONE);
297       Возвращает bFineWithSearchString && Verbosity <= Filter.LogVerbosity
300     Возвращает false
305 Возвращает true
```

<a id="sym-954199"></a>

## FVisualLoggerFilters::DeactivateAllButThis

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 308 · function

```
void FVisualLoggerFilters::DeactivateAllButThis(const FString & InName)
```

AST · строки 308–314

```
310 Перебор — for (FCategoryFilter& Filter : Categories)
312   Записывает в Filter.Enabled значение Filter.CategoryName == InName
```

<a id="sym-954200"></a>

## FVisualLoggerFilters::EnableAllCategories

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 316 · function

```
void FVisualLoggerFilters::EnableAllCategories()
```

AST · строки 316–322

```
318 Перебор — for (FCategoryFilter& Filter : Categories)
320   Записывает в Filter.Enabled значение true
```

<a id="sym-954201"></a>

## FVisualLoggerFilters::Reset

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 324 · function

```
void FVisualLoggerFilters::Reset()
```

AST · строки 324–335

```
326 Цикл — for (int32 Index = Categories.Num() - 1; Index >= 0; --Index)
328   Записывает в Categories[Index].bIsInUse значение false
331 Записывает в SearchBoxFilter значение FString()
332 Записывает в ObjectNameFilter значение FString()
334 Вызывает SelectedClasses.Reset()
```

<a id="sym-954202"></a>

## FVisualLoggerFilters::InitWith

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 337 · function

```
void FVisualLoggerFilters::InitWith(const FVisualLoggerFiltersData & NewFiltersData)
```

AST · строки 337–350

```
339 Записывает в SearchBoxFilter значение NewFiltersData.SearchBoxFilter
340 Записывает в ObjectNameFilter значение NewFiltersData.ObjectNameFilter
341 Записывает в Categories значение NewFiltersData.Categories
342 Записывает в SelectedClasses значение NewFiltersData.SelectedClasses
344 Вызывает FastCategoryFilterMap.Reset()
345 Вызывает FastCategoryFilterMap.Reserve(Categories.Num())
346 Цикл — for (int32 Index = 0; Index < Categories.Num(); Index++)
348   Вызывает FastCategoryFilterMap.Add(*Categories[Index].CategoryName, &Categories[Index])
```

<a id="sym-954203"></a>

## FVisualLoggerFilters::DisableGraphData

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 352 · function

```
void FVisualLoggerFilters::DisableGraphData(FName GraphName,FName DataName,bool SetAsDisabled)
```

AST · строки 352–363

```
354 Объявляет — const FName FullName = *(GraphName.ToString() + TEXT("$") + DataName.ToString());
355 Если (SetAsDisabled)
357   Вызывает DisabledGraphDatas.AddUnique(FullName)
359 Иначе
361   Вызывает DisabledGraphDatas.RemoveSwap(FullName)
```

<a id="sym-954204"></a>

## FVisualLoggerFilters::IsGraphDataDisabled

Source/Developer/LogVisualizer/Private/LogVisualizerSettings.cpp, строка 365 · function

```
bool FVisualLoggerFilters::IsGraphDataDisabled(FName GraphName,FName DataName)
```

AST · строки 365–369

```
367 Объявляет — const FName FullName = *(GraphName.ToString() + TEXT("$") + DataName.ToString());
368 Возвращает DisabledGraphDatas.Find(FullName) != INDEX_NONE
```

<a id="sym-954205"></a>

## FLogVisualizerStyle::Initialize

Source/Developer/LogVisualizer/Private/LogVisualizerStyle.cpp, строка 18 · function

```
void FLogVisualizerStyle::Initialize()
```

AST · строки 18–25

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение Create()
23   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-954206"></a>

## FLogVisualizerStyle::Shutdown

Source/Developer/LogVisualizer/Private/LogVisualizerStyle.cpp, строка 27 · function

```
void FLogVisualizerStyle::Shutdown()
```

AST · строки 27–32

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
30 Вызывает ensure(StyleInstance.IsUnique())
31 Вызывает StyleInstance.Reset()
```

<a id="sym-954207"></a>

## FLogVisualizerStyle::GetStyleSetName

Source/Developer/LogVisualizer/Private/LogVisualizerStyle.cpp, строка 34 · function

```
FName FLogVisualizerStyle::GetStyleSetName()
```

AST · строки 34–38

```
36 Объявляет — static FName StyleSetName(TEXT("LogVisualizerStyle"));
37 Возвращает StyleSetName
```

<a id="sym-954208"></a>

## FLogVisualizerStyle::Create

Source/Developer/LogVisualizer/Private/LogVisualizerStyle.cpp, строка 40 · function

```
TSharedRef<FSlateStyleSet> FLogVisualizerStyle::Create()
```

AST · строки 40–263

```
42 Объявляет — const FVector2f Icon8x8(8.0f, 8.0f);
43 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
44 Объявляет — const FVector2f Icon20x20(20.0f, 20.0f);
45 Объявляет — const FVector2f Icon40x40(40.0f, 40.0f);
46 Объявляет — const FVector2f Icon48x48(48.0f, 48.0f);
48 Объявляет — TSharedRef<FSlateStyleSet> StyleRef = MakeShareable(new FSlateStyleSet(FLogVisualizerStyle::GetStyleSetName()));
49 Вызывает StyleRef->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
50 Вызывает StyleRef->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
52 Объявляет — FSlateStyleSet& Style = StyleRef.Get();
54 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", 9)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2f::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f / 8.f)));
62 Объявляет — const FTextBlockStyle LogsText = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Mono", 9));
65 Вызывает Style.Set("TextLogs.Text", LogsText)
68 Вызывает Style.Set("LogVisualizerApp.TabIcon", new IMAGE_BRUSH_SVG("Starship/Common/VisualLogger", Icon16x16))
70 Вызывает Style.Set("LogVisualizer.LogBar.Background", new BOX_BRUSH("Common/ProgressBar_Background", FMargin(5.f / 12.f)))
71 Вызывает Style.Set("LogVisualizer.LogBar.Selected", new CORE_BOX_BRUSH("Common/ProfileVisualizer_Normal", FMargin(5.f / 12.f)))
72 Вызывает Style.Set("LogVisualizer.LogBar.EntryDefault", new CORE_BOX_BRUSH("Common/ProfileVisualizer_Mono", FMargin(5.f / 12.f)))
73 Вызывает Style.Set("LogVisualizer.LogBar.TimeMark", new BOX_BRUSH("Icons/LV_BarMark", FMargin(5.f / 12.f)))
76 Вызывает Style.Set("ToolPanel.GroupBorder", new BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f)))
78 Вызывает Style.Set("NoBorder", new FSlateNoResource())
79 Вызывает Style.Set("ToolBar.Button.Normal", new FSlateNoResource())
80 Вызывает Style.Set("ToolBar.Button.Hovered", new BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.1f, 0.1f, 0.1f)))
84 Объявляет — const FSlateColor SelectionColor = FLinearColor(0.728f, 0.364f, 0.003f);
85 Объявляет — const FSlateColor SelectionColor_Inactive = FLinearColor(0.25f, 0.25f, 0.25f);
86 Объявляет — const FSlateColor SelectorColor = FLinearColor(0.701f, 0.225f, 0.003f);
87 Объявляет — const FSlateColor DefaultForeground = FLinearColor(0.72f, 0.72f, 0.72f, 1.f);
88 Объявляет — const FSlateColor InvertedForeground = FLinearColor(0, 0, 0);
90 Объявляет — FTableRowStyle NormalTableRowStyle = FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetEvenRowBackgroundHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f))) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f))) .SetSelectorFocusedBrush(BORDER_BRUSH("Common/Selector", FMargin(4.f / 16.f), SelectorColor)) .SetActiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetActiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetInactiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor_Inactive)) .SetInactiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor_Inactive)) .SetTextColor(DefaultForeground) .SetSelectedTextColor(InvertedForeground) .SetDropIndicator_Above(BOX_BRUSH("Common/DropZoneIndicator_Above", FMargin(10.0f / 16.0f, 10.0f / 16.0f, 0, 0), SelectionColor)) .SetDropIndicator_Onto(BOX_BRUSH("Common/DropZoneIndicator_Onto", FMargin(4.0f / 16.0f), SelectionColor)) .SetDropIndicator_Below(BOX_BRUSH("Common/DropZoneIndicator_Below", FMargin(10.0f / 16.0f, 0, 0, 10.0f / 16.0f), SelectionColor));
106 Вызывает Style.Set("TableView.DarkRow", FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f))) .SetEvenRowBackgroundHoveredBrush(IMAGE_BRUSH("PropertyView/DetailCategoryMiddle_Hovered", FVector2f(16.f, 16.f))) .SetOddRowBackgroundBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f))) .SetOddRowBackgroundHoveredBrush(IMAGE_BRUSH("PropertyView/DetailCategoryMiddle_Hovered", FVector2f(16.f, 16.f))) .SetSelectorFocusedBrush(BORDER_BRUSH("Common/Selector", FMargin(4.f / 16.f), SelectorColor)) .SetActiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetActiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetInactiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor_Inactive)) .SetInactiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor_Inactive)) .SetTextColor(FLinearColor(1.0f, 1.0f, 1.0f, 0.1f)) )
120 Вызывает Style.Set("GenericFilters.TextStyle", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 9)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.9f)) .SetShadowOffset(FVector2f(1.f, 1.f)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
128 Вызывает Style.Set("Toolbar.Pause", new IMAGE_BRUSH("Icons/icon_pause_40x", Icon40x40))
129 Вызывает Style.Set("Toolbar.Resume", new IMAGE_BRUSH("Icons/icon_simulate_40x", Icon40x40))
130 Вызывает Style.Set("Toolbar.Record", new IMAGE_BRUSH("Icons/LV_Record", Icon40x40))
131 Вызывает Style.Set("Toolbar.Stop", new IMAGE_BRUSH("Icons/LV_Stop", Icon40x40))
132 Вызывает Style.Set("Toolbar.Camera", new IMAGE_BRUSH("Icons/LV_Camera", Icon40x40))
133 Вызывает Style.Set("Toolbar.Save", new IMAGE_BRUSH("Icons/LV_Save", Icon40x40))
134 Вызывает Style.Set("Toolbar.SaveAll", new IMAGE_BRUSH("Icons/icon_file_saveall_40x", Icon40x40))
135 Вызывает Style.Set("Toolbar.Load", new IMAGE_BRUSH("Icons/LV_Load", Icon40x40))
136 Вызывает Style.Set("Toolbar.Remove", new IMAGE_BRUSH("Icons/Edit/icon_Edit_Delete_40x", Icon40x40))
137 Вызывает Style.Set("Toolbar.Graphs", new IMAGE_BRUSH("Icons/icon_MatEd_Stats_40x", Icon40x40))
138 Вызывает Style.Set("Toolbar.HideEmpty", new IMAGE_BRUSH("Icons/icon_levels_visible_40x", Icon40x40))
139 Вызывает Style.Set("Toolbar.AutoScroll", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/AutoScrollRight_20", CoreStyleConstants::Icon16x16))
141 Вызывает Style.Set("Toolbar.Pause.small", new IMAGE_BRUSH("Icons/icon_pause_40x", Icon20x20))
142 Вызывает Style.Set("Toolbar.Resume.small", new IMAGE_BRUSH("Icons/icon_simulate_40x", Icon20x20))
143 Вызывает Style.Set("Toolbar.Record.small", new IMAGE_BRUSH("Icons/LV_Record", Icon20x20))
144 Вызывает Style.Set("Toolbar.Stop.small", new IMAGE_BRUSH("Icons/LV_Stop", Icon20x20))
145 Вызывает Style.Set("Toolbar.Camera.small", new IMAGE_BRUSH("Icons/LV_Camera", Icon20x20))
146 Вызывает Style.Set("Toolbar.Save.small", new IMAGE_BRUSH("Icons/LV_Save", Icon20x20))
147 Вызывает Style.Set("Toolbar.SaveAll.small", new IMAGE_BRUSH("Icons/icon_file_saveall_40x", Icon20x20))
148 Вызывает Style.Set("Toolbar.Load.small", new IMAGE_BRUSH("Icons/LV_Load", Icon20x20))
149 Вызывает Style.Set("Toolbar.Remove.small", new IMAGE_BRUSH("Icons/Edit/icon_Edit_Delete_40x", Icon20x20))
150 Вызывает Style.Set("Toolbar.Graphs.small", new IMAGE_BRUSH("Icons/icon_MatEd_Stats_40x", Icon20x20))
151 Вызывает Style.Set("Toolbar.HideEmpty.small", new IMAGE_BRUSH("Icons/icon_levels_visible_40x", Icon20x20))
152 Вызывает Style.Set("Toolbar.AutoScroll,small", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/AutoScrollRight_20", CoreStyleConstants::Icon16x16))
157 Вызывает Style.Set("Filters.FilterIcon", new CORE_IMAGE_BRUSH("Icons/Profiler/Profiler_Filter_Events_16x", Icon16x16))
158 Вызывает Style.Set("Filters.Style", FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ToolbarComboButton"))
159 Вызывает Style.Set("ContentBrowser.FilterButtonBorder", new BOX_BRUSH("Common/RoundedSelection_16x", FMargin(4.0f / 16.0f)))
164 Объявляет — const FCheckBoxStyle ContentBrowserFilterButtonCheckBoxStyle = FCheckBoxStyle() .SetUncheckedImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2f(10.0f, 14.0f))) .SetUncheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2f(10.0f, 14.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUncheckedPressedImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2f(10.0f, 14.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2f(10.0f, 14.0f))) .SetCheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2f(10.0f, 14.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedPressedImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2f(10.0f, 14.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)));
172 Вызывает Style.Set("ContentBrowser.FilterButton", ContentBrowserFilterButtonCheckBoxStyle)
177 Вызывает Style.Set("Sequencer.ItemTitle.Normal", new BOX_BRUSH("Common/Button/simple_round_normal", FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 1)))
178 Вызывает Style.Set("Sequencer.ItemTitle.Hover", new BOX_BRUSH("Common/Button/simple_round_hovered", FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 1)))
179 Вызывает Style.Set("Sequencer.SectionArea.Background", new FSlateColorBrush(FColor::White))
180 Объявляет — const FTextBlockStyle CLassNameTextStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 7));
182 Вызывает Style.Set("Sequencer.ClassNAme", CLassNameTextStyle)
187 Вызывает Style.Set("RichText.Background", new BOX_BRUSH("Common/FlatColorSquare", FVector2f(1.0f, 1.0f), FMargin(0), FLinearColor(FColor(0xffeff3f3))))
189 Вызывает Style.Set("RichText.RoundedBackground", new BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(FColor(0xffeff3f3))))
191 Объявляет — const FTextBlockStyle NormalRichTextStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FLinearColor(FColor(0xff2c3e50)));
195 Вызывает Style.Set("RichText.Text", NormalRichTextStyle)
196 Вызывает Style.Set("RichText.TextHighlight", FTextBlockStyle(NormalRichTextStyle) .SetColorAndOpacity(FLinearColor(FColor(0xff19bc9c))) )
200 Вызывает Style.Set("RichText.TextBold", FTextBlockStyle(NormalRichTextStyle) .SetFont(DEFAULT_FONT("Bold", 10)))
203 Вызывает Style.Set("RichText.HeaderText2", FTextBlockStyle(NormalRichTextStyle) .SetFontSize(14))
206 Вызывает Style.Set("RichText.HeaderText1", FTextBlockStyle(NormalRichTextStyle) .SetFontSize(20))
210 Объявляет — const FButtonStyle RichTextHyperlinkButton = FButtonStyle() .SetNormal(BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Blue)) .SetPressed(FSlateNoResource()) .SetHovered(BORDER_BRUSH("Old/HyperlinkUnderline", FMargin(0, 0, 0, 3 / 16.0f), FLinearColor::Blue));
215 Объявляет — const FTextBlockStyle RichTextHyperlinkText = FTextBlockStyle(NormalRichTextStyle) .SetColorAndOpacity(FLinearColor::Blue);
218 Вызывает Style.Set("RichText.HyperlinkText", RichTextHyperlinkText)
221 Вызывает Style.Set("RichText.EditableHyperlinkText", RichTextHyperlinkText)
223 Объявляет — const FHyperlinkStyle RichTextHyperlink = FHyperlinkStyle() .SetUnderlineStyle(RichTextHyperlinkButton) .SetTextStyle(RichTextHyperlinkText) .SetPadding(FMargin(0.0f));
227 Вызывает Style.Set("RichText.Hyperlink", RichTextHyperlink)
229 Вызывает Style.Set("RichText.ExternalLink", new IMAGE_BRUSH("Tutorials/ExternalLink", Icon16x16, FLinearColor::Blue))
232 Вызывает Style.Set("RichText.EditableHyperlink", RichTextHyperlink)
237 Вызывает Style.Set("RichText.Tagline.Background", new BOX_BRUSH("Common/FlatColorSquare", FVector2f(1.0f, 1.0f), FMargin(1), FLinearColor(FColor(0xffdbe4e4))))
238 Вызывает Style.Set("RichText.Tagline.DarkBackground", new BOX_BRUSH("Common/FlatColorSquare", FVector2f(1.0f, 1.0f), FMargin(1), FLinearColor(0.55423f, 0.60548f, 0.60548f)))
239 Вызывает Style.Set("RichText.Tagline.Text", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 24)) .SetColorAndOpacity(FLinearColor(FColor(0xff2c3e50))) )
244 Вызывает Style.Set("RichText.Tagline.TextHighlight", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 24)) .SetColorAndOpacity(FLinearColor(FColor(0xff19bc9c))) )
249 Вызывает Style.Set("RichText.Tagline.SubtleText", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 16)) .SetColorAndOpacity(FLinearColor(FColor(0xff2c3e50))) )
254 Вызывает Style.Set("RichText.Tagline.SubtleTextHighlight", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 16)) .SetColorAndOpacity(FLinearColor(FColor(0xff19bc9c))) )
262 Возвращает StyleRef
```

<a id="sym-954209"></a>

## FLogVisualizerStyle::Get

Source/Developer/LogVisualizer/Private/LogVisualizerStyle.cpp, строка 269 · function

```
const ISlateStyle & FLogVisualizerStyle::Get()
```

Границы Ctags · строки 269–272

```
271 Возвращает *StyleInstance
```

<a id="sym-954210"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVisualLogger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-954211"></a>

## __anoncb6495db0111::GetWorldForGivenObject

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 68 · function

```
UWorld * __anoncb6495db0111::GetWorldForGivenObject(const UObject * Object)
```

AST · строки 68–86

```
70 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Object, EGetWorldErrorMode::ReturnNull);
71 Ветка препроцессора — #if WITH_EDITOR
72   Объявляет — UEditorEngine* EEngine = Cast<UEditorEngine>(GEngine);
73   Если (GIsEditor && EEngine != nullptr && World == nullptr)
76     Записывает в World значение EEngine->PlayWorld != nullptr ? ToRawPtr(EEngine->PlayWorld) : EEngine->GetEditorWorldContext().World()
80 Если (!GIsEditor && World == nullptr)
82   Записывает в World значение GEngine->GetWorld()
85 Возвращает World
```

<a id="sym-954212"></a>

## SVisualLogger::SVisualLogger

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 89 · function

```
SVisualLogger::SVisualLogger()
```

AST · строки 89–113

```
90 Инициализирует — : SCompoundWidget(), CommandList(MakeShareable(new FUICommandList))
92 Записывает в bPausedLogger значение false
93 Записывает в bGotHistogramData значение false
94 Записывает в bAutoScrollToLastItem значение false
95 Записывает в bAutoScrollingToLastItem значение false
97 Операция — class FVisualLoggerDevice : public FVisualLogDevice { public: FVisualLoggerDevice(SVisualLogger& InVisualLogger) : VisualLoggerWidget(InVisualLogger) {} virtual ~FVisualLoggerDevice(){} virtual void Serialize(const UObject* InLogOwner, const FName& InOwnerName, const FName& InOwnerDisplayName, const FName& InOwnerClassName, const FVisualLogEntry& InLogEntry) override { VisualLoggerWidget.OnNewLogEntry(FVisualLogDevice::FVisualLogEntryItem(InOwnerName, InOwnerDisplayName, InOwnerClassName, InLogEntry)); } SVisualLogger& VisualLoggerWidget; }
111 Записывает в InternalDevice значение MakeShareable(new FVisualLoggerDevice(*this))
112 Вызывает FVisualLogger::Get().AddDevice(InternalDevice.Get())
```

<a id="sym-954213"></a>

## SVisualLogger::SVisualLogger::FVisualLoggerDevice::FVisualLoggerDevice

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 100 · function

```
SVisualLogger::SVisualLogger::FVisualLoggerDevice::FVisualLoggerDevice(SVisualLogger & InVisualLogger)
```

AST · строки 100–100

```
100 Инициализирует — : VisualLoggerWidget(InVisualLogger)
100 Пустое тело функции.
```

<a id="sym-954214"></a>

## SVisualLogger::SVisualLogger::FVisualLoggerDevice::~FVisualLoggerDevice

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 102 · function

```
SVisualLogger::SVisualLogger::FVisualLoggerDevice::~FVisualLoggerDevice()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-954215"></a>

## SVisualLogger::SVisualLogger::FVisualLoggerDevice::Serialize

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 103 · function

```
void SVisualLogger::SVisualLogger::FVisualLoggerDevice::Serialize(const UObject * InLogOwner,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName,const FVisualLogEntry & InLogEntry)
```

AST · строки 103–106

```
105 Вызывает VisualLoggerWidget.OnNewLogEntry(FVisualLogDevice::FVisualLogEntryItem(InOwnerName, InOwnerDisplayName, InOwnerClassName, InLogEntry))
```

<a id="sym-954216"></a>

## SVisualLogger::~SVisualLogger

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 115 · function

```
SVisualLogger::~SVisualLogger()
```

AST · строки 115–160

```
117 Ветка препроцессора — #if WITH_EDITOR
118   Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(PostWorldInitializationHandle)
119   Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().RemoveAll(this)
122 Вызывает TabManager->CloseAllAreas()
123 Вызывает TabManager->UnregisterAllTabSpawners()
125 Вызывает GEngine->OnWorldAdded().RemoveAll(this)
127 Вызывает FVisualLogger::Get().RemoveDevice(InternalDevice.Get())
128 Вызывает InternalDevice.Reset()
130 Ветка препроцессора — #if WITH_EDITOR
131   Вызывает GetMutableDefault<ULogVisualizerSettings>()->SavePersistentData()
132   Вызывает GetMutableDefault<ULogVisualizerSettings>()->OnSettingChanged().RemoveAll(this)
135 Если (LastUsedWorld.IsValid())
137   Цикл — for (TActorIterator<AVisualLoggerRenderingActor> It(LastUsedWorld.Get()); It; ++It)
139     Вызывает LastUsedWorld->DestroyActor(*It)
144 Вызывает UDebugDrawService::Unregister(DrawOnCanvasDelegateHandle)
145 Вызывает VisualLoggerCanvasRenderer.Reset()
147 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
148 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.RemoveAll(this)
149 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
151 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.RemoveAll(this)
152 Вызывает FLogVisualizer::Get().GetEvents().OnLogLineSelectionChanged.Unbind()
153 Вызывает FLogVisualizer::Get().GetEvents().OnKeyboardEvent.Unbind()
155 Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
156 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
157 Вызывает GEngine->OnActorMoved().RemoveAll(this)
159 Вызывает FVisualLoggerDatabase::Get().Reset()
```

<a id="sym-954217"></a>

## SVisualLogger::Construct

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 165 · function

```
void SVisualLogger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 165–386

```
167 Записывает в bPausedLogger значение false
168 Записывает в bGotHistogramData значение false
169 Записывает в bAutoScrollToLastItem значение false
170 Записывает в bAutoScrollingToLastItem значение false
172 Вызывает FLogVisualizer::Get().SetCurrentVisualizer(SharedThis(this))
175 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddRaw(this, &SVisualLogger::OnFiltersChanged)
176 Записывает в FLogVisualizer::Get().GetEvents().OnLogLineSelectionChanged значение FOnLogLineSelectionChanged::CreateSP(this, &SVisualLogger::OnLogLineSelectionChanged)
177 Записывает в FLogVisualizer::Get().GetEvents().OnKeyboardEvent значение FOnKeyboardEvent::CreateSP(this, &SVisualLogger::OnKeyboardRedirection)
178 Записывает в FLogVisualizer::Get().GetTimeSliderController().Get()->GetTimeSliderArgs().OnScrubPositionChanged значение FVisualLoggerTimeSliderArgs::FOnScrubPositionChanged::CreateSP(this, &SVisualLogger::OnScrubPositionChanged)
180 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &SVisualLogger::OnObjectSelectionChanged)
181 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.AddRaw(this, &SVisualLogger::OnNewItemHandler)
182 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddRaw(this, &SVisualLogger::OnItemsSelectionChanged)
184 Записывает в LastUsedWorld значение FVisualLoggerEditorInterface::Get()->GetWorld()
185 Вызывает CollectFilterVolumes()
186 Вызывает ProcessFilterVolumes()
188 Ветка препроцессора — #if WITH_EDITOR
189   Записывает в PostWorldInitializationHandle значение FWorldDelegates::OnPostWorldInitialization.AddLambda([this](UWorld*, const UWorld::InitializationValues) { UWorld* World = FVisualLoggerEditorInterface::Get()->GetWorld(); if (World != nullptr && World != LastUsedWorld) { OnNewWorld(World); } })
201   Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().AddLambda([this]() { UWorld* World = FVisualLoggerEditorInterface::Get()->GetWorld(); if (World != nullptr && World != LastUsedWorld) { OnNewWorld(World); } })
210   Вызывает GetMutableDefault<ULogVisualizerSettings>()->OnSettingChanged().AddRaw(this, &SVisualLogger::OnSettingsChanged)
213 Вызывает GEngine->OnWorldAdded().AddRaw(this, &SVisualLogger::OnNewWorld)
215 Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &SVisualLogger::OnLevelActorAdded)
216 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &SVisualLogger::OnLevelActorDeleted)
217 Вызывает GEngine->OnActorMoved().AddRaw(this, &SVisualLogger::OnActorMoved)
221 Объявляет — const FVisualLoggerCommands& Commands = FVisualLoggerCommands::Get();
222 Объявляет — FUICommandList& ActionList = *CommandList;
224 Объявляет — ULogVisualizerSettings* Settings = GetMutableDefault<ULogVisualizerSettings>();
225 Вызывает Settings->ConfigureVisLog()
226 Вызывает Settings->LoadPersistentData()
228 Вызывает ActionList.MapAction(Commands.StartRecording, FExecuteAction::CreateSP(this, &SVisualLogger::HandleStartRecordingCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleStartRecordingCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleStartRecordingCommandIsVisible))
229 Вызывает ActionList.MapAction(Commands.StopRecording, FExecuteAction::CreateSP(this, &SVisualLogger::HandleStopRecordingCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleStopRecordingCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleStopRecordingCommandIsVisible))
230 Вызывает ActionList.MapAction(Commands.Pause, FExecuteAction::CreateSP(this, &SVisualLogger::HandlePauseCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandlePauseCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandlePauseCommandIsVisible))
231 Вызывает ActionList.MapAction(Commands.Resume, FExecuteAction::CreateSP(this, &SVisualLogger::HandleResumeCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleResumeCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleResumeCommandIsVisible))
232 Вызывает ActionList.MapAction(Commands.LoadFromVLog, FExecuteAction::CreateSP(this, &SVisualLogger::HandleLoadCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleLoadCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleLoadCommandCanExecute))
233 Вызывает ActionList.MapAction(Commands.SaveToVLog, FExecuteAction::CreateSP(this, &SVisualLogger::HandleSaveCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute))
234 Вызывает ActionList.MapAction(Commands.SaveAllToVLog, FExecuteAction::CreateSP(this, &SVisualLogger::HandleSaveAllCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute))
235 Вызывает ActionList.MapAction(Commands.FreeCamera, FExecuteAction::CreateSP(this, &SVisualLogger::HandleCameraCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleCameraCommandCanExecute), FIsActionChecked::CreateSP(this, &SVisualLogger::HandleCameraCommandIsChecked), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleCameraCommandCanExecute))
240 Вызывает ActionList.MapAction(Commands.ToggleGraphs, FExecuteAction::CreateLambda([](){bool& bEnableGraphsVisualization = ULogVisualizerSessionSettings::StaticClass()->GetDefaultObject<ULogVisualizerSessionSettings>()->bEnableGraphsVisualization; bEnableGraphsVisualization = !bEnableGraphsVisualization; }), FCanExecuteAction::CreateLambda([this]()->bool{return FVisualLoggerGraphsDatabase::Get().ContainsHistogramGraphs(); }), FIsActionChecked::CreateLambda([]()->bool{return ULogVisualizerSessionSettings::StaticClass()->GetDefaultObject<ULogVisualizerSessionSettings>()->bEnableGraphsVisualization; }), FIsActionButtonVisible::CreateLambda([this]()->bool{return FVisualLoggerGraphsDatabase::Get().ContainsHistogramGraphs(); }))
245 Вызывает ActionList.MapAction(Commands.ResetData, FExecuteAction::CreateSP(this, &SVisualLogger::ResetData), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleSaveCommandCanExecute))
250 Вызывает ActionList.MapAction(Commands.Refresh, FExecuteAction::CreateSP(this, &SVisualLogger::HandleRefreshCommandExecute), FCanExecuteAction::CreateSP(this, &SVisualLogger::HandleRefreshCommandCanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SVisualLogger::HandleRefreshCommandCanExecute))
255 Вызывает ActionList.MapAction(Commands.AutoScroll, FExecuteAction::CreateSP(this, &SVisualLogger::HandleAutoScrollCommandExecute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SVisualLogger::HandleAutoScrollIsChecked), FIsActionButtonVisible())
263 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
264 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("VisualLoggerGroupName", "Visual Logger"));
266 Вызывает TabManager->RegisterTabSpawner(ToolbarTabId, FOnSpawnTab::CreateSP(this, &SVisualLogger::HandleTabManagerSpawnTab, ToolbarTabId)) .SetDisplayName(LOCTEXT("ToolbarTabTitle", "Toolbar")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "ToolbarTabIcon"))
271 Вызывает TabManager->RegisterTabSpawner(FiltersTabId, FOnSpawnTab::CreateSP(this, &SVisualLogger::HandleTabManagerSpawnTab, FiltersTabId)) .SetDisplayName(LOCTEXT("FiltersTabTitle", "Filters")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "FiltersTabIcon"))
276 Вызывает TabManager->RegisterTabSpawner(MainViewTabId, FOnSpawnTab::CreateSP(this, &SVisualLogger::HandleTabManagerSpawnTab, MainViewTabId)) .SetDisplayName(LOCTEXT("MainViewTabTitle", "MainView")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "MainViewTabIcon"))
281 Вызывает TabManager->RegisterTabSpawner(LogsListTabId, FOnSpawnTab::CreateSP(this, &SVisualLogger::HandleTabManagerSpawnTab, LogsListTabId)) .SetDisplayName(LOCTEXT("LogsListTabTitle", "LogsList")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "LogsListTabIcon"))
286 Вызывает TabManager->RegisterTabSpawner(StatusViewTabId, FOnSpawnTab::CreateSP(this, &SVisualLogger::HandleTabManagerSpawnTab, StatusViewTabId)) .SetDisplayName(LOCTEXT("StatusViewTabTitle", "StatusView")) .SetGroup(AppMenuGroup) .SetIcon(FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "StatusViewTabIcon"))
292 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("VisualLoggerLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(ToolbarTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->AddTab(FiltersTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->AddTab(MainViewTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.6f) ->Split ( FTabManager::NewStack() ->AddTab(StatusViewTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.3f) ) ->Split ( FTabManager::NewStack() ->AddTab(LogsListTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.7f) ) ) );
336 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateSP(this, &SVisualLogger::HandleTabManagerPersistLayout))
339 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
340 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SVisualLogger::FillWindowMenu, TabManager), "Window" )
347 Вызывает MenuBarBuilder.AddMenuEntry( LOCTEXT("SettingsMenuLabel", "Settings"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this](){ ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"); if (SettingsModule != nullptr) { SettingsModule->ShowViewer("Editor", "Advanced", "VisualLogger"); } } )), "Settings" )
365 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ] ]
380 Записывает в VisualLoggerCanvasRenderer значение MakeShareable(new FVisualLoggerCanvasRenderer())
382 Записывает в DrawOnCanvasDelegateHandle значение UDebugDrawService::Register(TEXT("VisLog"), FDebugDrawDelegate::CreateRaw(VisualLoggerCanvasRenderer.Get(), &FVisualLoggerCanvasRenderer::DrawOnCanvas))
385 Вызывает FVisualLoggerEditorInterface::Get()->GetHelperActor(LastUsedWorld.Get())
```

<a id="sym-954218"></a>

## SVisualLogger::Construct::__anoncb6495db0202

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 190 · function

```
SVisualLogger::Construct::__anoncb6495db0202(UWorld*, const UWorld::InitializationValues)
```

Лямбда AST · строки 190–196

```
189 Захват лямбды — [this]
191 Объявляет — UWorld* World = FVisualLoggerEditorInterface::Get()->GetWorld();
192 Если (World != nullptr && World != LastUsedWorld)
194   Вызывает OnNewWorld(World)
```

<a id="sym-954219"></a>

## SVisualLogger::Construct::__anoncb6495db0302

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 202 · function

```
SVisualLogger::Construct::__anoncb6495db0302()
```

Лямбда AST · строки 202–208

```
201 Захват лямбды — [this]
203 Объявляет — UWorld* World = FVisualLoggerEditorInterface::Get()->GetWorld();
204 Если (World != nullptr && World != LastUsedWorld)
206   Вызывает OnNewWorld(World)
```

<a id="sym-954220"></a>

## SVisualLogger::Construct::__anoncb6495db0402

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 241 · function

```
SVisualLogger::Construct::__anoncb6495db0402()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Объявляет — bool& bEnableGraphsVisualization = ULogVisualizerSessionSettings::StaticClass()->GetDefaultObject<ULogVisualizerSessionSettings>()->bEnableGraphsVisualization;
241 Записывает в bEnableGraphsVisualization значение !bEnableGraphsVisualization
```

<a id="sym-954221"></a>

## SVisualLogger::Construct::__anoncb6495db0502

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 242 · function

```
bool SVisualLogger::Construct::__anoncb6495db0502()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Возвращает FVisualLoggerGraphsDatabase::Get().ContainsHistogramGraphs()
```

<a id="sym-954222"></a>

## SVisualLogger::Construct::__anoncb6495db0602

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 243 · function

```
bool SVisualLogger::Construct::__anoncb6495db0602()
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Возвращает ULogVisualizerSessionSettings::StaticClass()->GetDefaultObject<ULogVisualizerSessionSettings>()->bEnableGraphsVisualization
```

<a id="sym-954223"></a>

## SVisualLogger::Construct::__anoncb6495db0702

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 244 · function

```
bool SVisualLogger::Construct::__anoncb6495db0702()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [this]
244 Возвращает FVisualLoggerGraphsDatabase::Get().ContainsHistogramGraphs()
```

<a id="sym-954224"></a>

## SVisualLogger::Construct::__anoncb6495db0802

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 353 · function

```
SVisualLogger::Construct::__anoncb6495db0802()
```

Лямбда AST · строки 353–359

```
353 Захват лямбды — [this]
354 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
355 Если (SettingsModule != nullptr)
357   Вызывает SettingsModule->ShowViewer("Editor", "Advanced", "VisualLogger")
```

<a id="sym-954225"></a>

## SVisualLogger::OnNewLogEntry

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 388 · function

```
void SVisualLogger::OnNewLogEntry(const FVisualLogDevice::FVisualLogEntryItem & Entry)
```

AST · строки 388–397

```
390 Если (bPausedLogger)
392   Вызывает OnPauseCacheForEntries.Add(Entry)
393   Завершает вызов без значения
396 Вызывает FVisualLoggerDatabase::Get().AddItem(Entry)
```

<a id="sym-954226"></a>

## SVisualLogger::HandleMajorTabPersistVisualState

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 399 · function

```
void SVisualLogger::HandleMajorTabPersistVisualState()
```

AST · строки 399–402

```
400 Пустое тело функции.
```

<a id="sym-954227"></a>

## SVisualLogger::HandleTabManagerPersistLayout

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 404 · function

```
void SVisualLogger::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

AST · строки 404–407

```
405 Пустое тело функции.
```

<a id="sym-954228"></a>

## SVisualLogger::FillWindowMenu

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 409 · function

```
void SVisualLogger::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 409–417

```
411 Если (!TabManager.IsValid())
413   Завершает вызов без значения
416 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-954229"></a>

## SVisualLogger::HandleTabManagerSpawnTab

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 419 · function

```
TSharedRef<SDockTab> SVisualLogger::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

AST · строки 419–457

```
421 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
422 Объявляет — bool AutoSizeTab = false;
424 Если (TabIdentifier == ToolbarTabId)
426   Записывает в TabWidget значение SNew(SVisualLoggerToolbar, CommandList)
427   Записывает в AutoSizeTab значение true
429 Иначе
429   Если (TabIdentifier == FiltersTabId)
431     Записывает в TabWidget значение SAssignNew(VisualLoggerFilters, SVisualLoggerFilters, CommandList)
432     Записывает в AutoSizeTab значение true
434   Иначе
434     Если (TabIdentifier == MainViewTabId)
436       Записывает в TabWidget значение SAssignNew(MainView, SVisualLoggerView, CommandList).OnFiltersSearchChanged(const_cast<SVisualLogger*>(this), &SVisualLogger::OnFiltersSearchChanged)
437       Записывает в AutoSizeTab значение false
439     Иначе
439       Если (TabIdentifier == LogsListTabId)
441         Записывает в TabWidget значение SAssignNew(LogsList, SVisualLoggerLogsList, CommandList)
442         Записывает в AutoSizeTab значение false
444       Иначе
444         Если (TabIdentifier == StatusViewTabId)
446           Записывает в TabWidget значение SAssignNew(StatusView, SVisualLoggerStatusView, CommandList)
447           Записывает в AutoSizeTab значение false
450 Вызывает check(TabWidget.IsValid())
451 Возвращает SNew(SVisualLoggerTab) .ShouldAutosize(AutoSizeTab) .TabRole(ETabRole::DocumentTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-954230"></a>

## SVisualLogger::HandleStartRecordingCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 459 · function

```
bool SVisualLogger::HandleStartRecordingCommandCanExecute() const
```

AST · строки 459–462

```
461 Возвращает !FVisualLogger::Get().IsRecording()
```

<a id="sym-954231"></a>

## SVisualLogger::HandleStartRecordingCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 465 · function

```
void SVisualLogger::HandleStartRecordingCommandExecute()
```

AST · строки 465–468

```
467 Вызывает FVisualLogger::Get().SetIsRecording(true)
```

<a id="sym-954232"></a>

## SVisualLogger::HandleStartRecordingCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 471 · function

```
bool SVisualLogger::HandleStartRecordingCommandIsVisible() const
```

AST · строки 471–474

```
473 Возвращает !FVisualLogger::Get().IsRecording()
```

<a id="sym-954233"></a>

## SVisualLogger::HandleStopRecordingCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 476 · function

```
bool SVisualLogger::HandleStopRecordingCommandCanExecute() const
```

AST · строки 476–479

```
478 Возвращает FVisualLogger::Get().IsRecording()
```

<a id="sym-954234"></a>

## SVisualLogger::HandleStopRecordingCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 482 · function

```
void SVisualLogger::HandleStopRecordingCommandExecute()
```

AST · строки 482–504

```
484 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
486 Ветка препроцессора — #if UE_DEBUG_RECORDING_USING_VLOG
487   Если (FParse::Param(FCommandLine::Get(), TEXT("LogNavOctree")) == true && GetDefault<ULogVisualizerSettings>()->bLogNavOctreeOnStop)
489     Вызывает FVisualLogger::NavigationDataDump(World, LogNavigation, ELogVerbosity::Log, FBox())
493 Вызывает FVisualLogger::Get().SetIsRecording(false)
495 Если (AVisualLoggerCameraController::IsEnabled(World))
497   Вызывает AVisualLoggerCameraController::DisableCamera(World)
500 Если (bPausedLogger)
502   Вызывает HandleResumeCommandExecute()
```

<a id="sym-954235"></a>

## SVisualLogger::HandleStopRecordingCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 507 · function

```
bool SVisualLogger::HandleStopRecordingCommandIsVisible() const
```

AST · строки 507–510

```
509 Возвращает FVisualLogger::Get().IsRecording()
```

<a id="sym-954236"></a>

## SVisualLogger::HandlePauseCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 512 · function

```
bool SVisualLogger::HandlePauseCommandCanExecute() const
```

Возвращает результат применения оператора ! к bPausedLogger.

AST · строки 512–515

```
514 Возвращает !bPausedLogger
```

<a id="sym-954237"></a>

## SVisualLogger::HandlePauseCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 517 · function

```
void SVisualLogger::HandlePauseCommandExecute()
```

AST · строки 517–532

```
519 Если (GetDefault<ULogVisualizerSettings>()->bUsePlayersOnlyForPause)
521   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
522   Перебор — for (const FWorldContext& Context : WorldContexts)
524     Если (Context.World() != nullptr)
526       Записывает в Context.World()->bPlayersOnlyPending значение true
531 Записывает в bPausedLogger значение true
```

<a id="sym-954238"></a>

## SVisualLogger::HandlePauseCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 534 · function

```
bool SVisualLogger::HandlePauseCommandIsVisible() const
```

Возвращает результат HandlePauseCommandCanExecute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает HandlePauseCommandCanExecute()
```

<a id="sym-954239"></a>

## SVisualLogger::HandleResumeCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 539 · function

```
bool SVisualLogger::HandleResumeCommandCanExecute() const
```

AST · строки 539–542

```
541 Возвращает bPausedLogger
```

<a id="sym-954240"></a>

## SVisualLogger::HandleResumeCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 544 · function

```
void SVisualLogger::HandleResumeCommandExecute()
```

AST · строки 544–566

```
546 Если (GetDefault<ULogVisualizerSettings>()->bUsePlayersOnlyForPause)
548   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
549   Перебор — for (const FWorldContext& Context : WorldContexts)
551     Если (Context.World() != nullptr)
553       Записывает в Context.World()->bPlayersOnly значение false
554       Записывает в Context.World()->bPlayersOnlyPending значение false
559 Записывает в bPausedLogger значение false
560 Перебор — for (const auto& CurrentEntry : OnPauseCacheForEntries)
562   Вызывает OnNewLogEntry(CurrentEntry)
564 Вызывает OnPauseCacheForEntries.Reset()
```

<a id="sym-954241"></a>

## SVisualLogger::HandleResumeCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 568 · function

```
bool SVisualLogger::HandleResumeCommandIsVisible() const
```

Возвращает результат HandleResumeCommandCanExecute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает HandleResumeCommandCanExecute()
```

<a id="sym-954242"></a>

## SVisualLogger::HandleCameraCommandIsChecked

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 573 · function

```
bool SVisualLogger::HandleCameraCommandIsChecked() const
```

AST · строки 573–577

```
575 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
576 Возвращает World && AVisualLoggerCameraController::IsEnabled(World)
```

<a id="sym-954243"></a>

## SVisualLogger::HandleCameraCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 579 · function

```
bool SVisualLogger::HandleCameraCommandCanExecute() const
```

AST · строки 579–583

```
581 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
582 Возвращает FVisualLogger::Get().IsRecording() && World && (World->bPlayersOnly || World->bPlayersOnlyPending) && World->IsPlayInEditor() && (GEditor && !GEditor->bIsSimulatingInEditor)
```

<a id="sym-954244"></a>

## SVisualLogger::HandleCameraCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 585 · function

```
void SVisualLogger::HandleCameraCommandExecute()
```

AST · строки 585–597

```
587 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
588 Если (AVisualLoggerCameraController::IsEnabled(World))
590   Вызывает AVisualLoggerCameraController::DisableCamera(World)
592 Иначе
595   Записывает в CameraController значение AVisualLoggerCameraController::EnableCamera(World)
```

<a id="sym-954245"></a>

## SVisualLogger::HandleRefreshCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 599 · function

```
bool SVisualLogger::HandleRefreshCommandCanExecute() const
```

AST · строки 599–603

```
601 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
602 Возвращает FVisualLogger::Get().IsRecording() && World && World->IsEditorWorld()
```

<a id="sym-954246"></a>

## SVisualLogger::HandleRefreshCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 605 · function

```
void SVisualLogger::HandleRefreshCommandExecute()
```

AST · строки 605–608

```
607 Вызывает FVisualLogger::Get().Flush()
```

<a id="sym-954247"></a>

## SVisualLogger::HandleLoadCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 610 · function

```
bool SVisualLogger::HandleLoadCommandCanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 610–613

```
612 Возвращает true
```

<a id="sym-954248"></a>

## SVisualLogger::HandleAutoScrollCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 615 · function

```
void SVisualLogger::HandleAutoScrollCommandExecute()
```

AST · строки 615–623

```
617 Записывает в bAutoScrollToLastItem значение !bAutoScrollToLastItem
618 Если (bAutoScrollToLastItem)
620   Объявляет — TGuardValue<bool> Guard(bAutoScrollingToLastItem, true);
621   Вызывает FLogVisualizer::Get().GotoLastItemAnyRow()
```

<a id="sym-954249"></a>

## SVisualLogger::HandleAutoScrollIsChecked

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 625 · function

```
bool SVisualLogger::HandleAutoScrollIsChecked() const
```

AST · строки 625–628

```
627 Возвращает bAutoScrollToLastItem
```

<a id="sym-954250"></a>

## SVisualLogger::HandleLoadCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 630 · function

```
void SVisualLogger::HandleLoadCommandExecute()
```

AST · строки 630–675

```
632 Объявляет — FArchive Ar;
633 Объявляет — TArray<FVisualLogDevice::FVisualLogEntryItem> RecordedLogs;
635 Объявляет — TArray<FString> OpenFilenames;
636 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
637 Объявляет — bool bOpened = false;
638 Если (DesktopPlatform)
640   Объявляет — const FString DefaultBrowsePath = FString::Printf(TEXT("%slogs/"), *FPaths::ProjectSavedDir());
642   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("OpenProjectBrowseTitle", "Open Project").ToString(), DefaultBrowsePath, TEXT(""), LogVisualizer::LoadFileTypes, EFileDialogFlags::None, OpenFilenames )
653 Если (bOpened && OpenFilenames.Num() > 0)
655   Вызывает OnNewWorld(GetWorldForGivenObject(nullptr))
656   Цикл — for (int FilenameIndex = 0; FilenameIndex < OpenFilenames.Num(); ++FilenameIndex)
658     Объявляет — FString CurrentFileName = OpenFilenames[FilenameIndex];
659     Объявляет — const bool bIsBinaryFile = CurrentFileName.Find(TEXT(".bvlog")) != INDEX_NONE;
660     Если (bIsBinaryFile)
662       Объявляет — FArchive* FileAr = IFileManager::Get().CreateFileReader(*CurrentFileName);
663       Вызывает FVisualLoggerHelpers::Serialize(*FileAr, RecordedLogs)
664       Вызывает FileAr->Close()
665       Операция — delete FileAr
666       Записывает в FileAr значение NULL
668       Перебор — for (FVisualLogDevice::FVisualLogEntryItem& CurrentItem : RecordedLogs)
670         Вызывает OnNewLogEntry(CurrentItem)
```

<a id="sym-954251"></a>

## SVisualLogger::HandleSaveCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 677 · function

```
bool SVisualLogger::HandleSaveCommandCanExecute() const
```

AST · строки 677–680

```
679 Возвращает FVisualLoggerDatabase::Get().NumberOfRows() > 0
```

<a id="sym-954252"></a>

## SVisualLogger::HandleSaveAllCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 682 · function

```
void SVisualLogger::HandleSaveAllCommandExecute()
```

Передаёт управление HandleSaveCommand с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает HandleSaveCommand(true)
```

<a id="sym-954253"></a>

## SVisualLogger::HandleSaveCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 687 · function

```
void SVisualLogger::HandleSaveCommandExecute()
```

Передаёт управление HandleSaveCommand с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает HandleSaveCommand(false)
```

<a id="sym-954254"></a>

## SVisualLogger::HandleSaveCommand

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 692 · function

```
void SVisualLogger::HandleSaveCommand(bool bSaveAllData)
```

AST · строки 692–756

```
694 Объявляет — TArray<FName> SelectedRows;
695 Если (!bSaveAllData)
697   Записывает в SelectedRows значение FVisualLoggerDatabase::Get().GetSelectedRows()
699 Иначе
701   Цикл — for (auto Iter(FVisualLoggerDatabase::Get().GetConstRowIterator()); Iter; ++Iter)
703     Вызывает SelectedRows.Add((*Iter).GetOwnerName())
707 Если (SelectedRows.Num())
710   Объявляет — TArray<FString> SaveFilenames;
711   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
712   Объявляет — bool bSaved = false;
713   Если (DesktopPlatform)
715     Объявляет — const FString DefaultBrowsePath = FString::Printf(TEXT("%slogs/"), *FPaths::ProjectSavedDir());
716     Записывает в bSaved значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("NewProjectBrowseTitle", "Choose a project location").ToString(), DefaultBrowsePath, TEXT(""), LogVisualizer::SaveFileTypes, EFileDialogFlags::None, SaveFilenames )
727   Если (bSaved)
729     Если (SaveFilenames.Num() > 0 && SaveFilenames[0].IsEmpty() == false)
731       Объявляет — TArray<FVisualLogDevice::FVisualLogEntryItem> FrameCache;
732       Перебор — for (const FName& CurrentName : SelectedRows)
734         Объявляет — FVisualLoggerDBRow& DataRow = FVisualLoggerDatabase::Get().GetRowByName(CurrentName);
735         Вызывает FrameCache.Append(DataRow.GetItems())
738       Если (FrameCache.Num())
740         Объявляет — FArchive* FileArchive = IFileManager::Get().CreateFileWriter(*SaveFilenames[0]);
741         Если (ensure(FileArchive))
743           Вызывает FVisualLoggerHelpers::Serialize(*FileArchive, FrameCache)
744           Вызывает FileArchive->Close()
745           Операция — delete FileArchive
746           Записывает в FileArchive значение NULL
748         Иначе
750           Вызывает UE_LOGF(LogVisualLogger, Error, "Failed to create file \"%ls\"", *SaveFilenames[0])
```

<a id="sym-954255"></a>

## SVisualLogger::ResetData

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 758 · function

```
void SVisualLogger::ResetData()
```

AST · строки 758–806

```
760 Записывает в bGotHistogramData значение false
761 Вызывает OnPauseCacheForEntries.Reset()
763 Вызывает FLogVisualizer::Get().Reset()
764 Вызывает FVisualLoggerDatabase::Get().Reset()
766 Вызывает FVisualLoggerFilters::Get().Reset()
768 Если (MainView.IsValid())
770   Вызывает MainView->ResetData()
773 Если (LogsList.IsValid())
775   Вызывает LogsList->ResetData()
778 Если (StatusView.IsValid())
780   Вызывает StatusView->ResetData()
783 Если (VisualLoggerCanvasRenderer.IsValid())
785   Вызывает VisualLoggerCanvasRenderer->ResetData()
788 Если (AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(LastUsedWorld.Get())))
790   Вызывает HelperActor->ResetRendering()
793 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
794 Цикл — for (auto Iterator = AllExtensions.CreateConstIterator(); Iterator; ++Iterator)
796   Объявляет — FVisualLogExtensionInterface* Extension = (*Iterator).Value;
797   Если (Extension != NULL)
799     Вызывает Extension->ResetData(FVisualLoggerEditorInterface::Get())
803 Записывает в FLogVisualizer::Get().GetEvents().OnLogLineSelectionChanged значение FOnLogLineSelectionChanged::CreateSP(this, &SVisualLogger::OnLogLineSelectionChanged)
804 Записывает в FLogVisualizer::Get().GetEvents().OnKeyboardEvent значение FOnKeyboardEvent::CreateSP(this, &SVisualLogger::OnKeyboardRedirection)
805 Записывает в FLogVisualizer::Get().GetTimeSliderController().Get()->GetTimeSliderArgs().OnScrubPositionChanged значение FVisualLoggerTimeSliderArgs::FOnScrubPositionChanged::CreateSP(this, &SVisualLogger::OnScrubPositionChanged)
```

<a id="sym-954256"></a>

## SVisualLogger::CollectFilterVolumes

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 808 · function

```
void SVisualLogger::CollectFilterVolumes()
```

AST · строки 808–816

```
810 Вызывает FilterVolumesInLastUsedWorld.Reset()
811 Цикл — for (TActorIterator<AActor> It(LastUsedWorld.Get(), AVisualLoggerFilterVolume::StaticClass()); It; ++It)
813   Объявляет — AVisualLoggerFilterVolume* Volume = Cast<AVisualLoggerFilterVolume>(*It);
814   Вызывает FilterVolumesInLastUsedWorld.Emplace(Volume)
```

<a id="sym-954257"></a>

## SVisualLogger::ProcessFilterVolumes

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 818 · function

```
void SVisualLogger::ProcessFilterVolumes()
```

AST · строки 818–828

```
820 Вызывает FilterBoxes.Reset(FilterVolumesInLastUsedWorld.Num())
821 Перебор — for (TWeakObjectPtr<const AVisualLoggerFilterVolume>& WeakVolume : FilterVolumesInLastUsedWorld)
823   Если (const AVisualLoggerFilterVolume* Volume = WeakVolume.Get())
825     Вызывает FilterBoxes.Add(Volume->GetBounds().GetBox())
```

<a id="sym-954258"></a>

## SVisualLogger::OnLevelActorAdded

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 830 · function

```
void SVisualLogger::OnLevelActorAdded(AActor * Actor)
```

AST · строки 830–838

```
832 Если (AVisualLoggerFilterVolume* Volume = Cast<AVisualLoggerFilterVolume>(Actor))
834   Вызывает FilterVolumesInLastUsedWorld.AddUnique(Volume)
835   Вызывает ProcessFilterVolumes()
836   Вызывает OnFiltersChanged()
```

<a id="sym-954259"></a>

## SVisualLogger::OnLevelActorDeleted

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 840 · function

```
void SVisualLogger::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 840–848

```
842 Если (AVisualLoggerFilterVolume* Volume = Cast<AVisualLoggerFilterVolume>(Actor))
844   Вызывает FilterVolumesInLastUsedWorld.Remove(Volume)
845   Вызывает ProcessFilterVolumes()
846   Вызывает OnFiltersChanged()
```

<a id="sym-954260"></a>

## SVisualLogger::OnActorMoved

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 850 · function

```
void SVisualLogger::OnActorMoved(AActor * Actor)
```

AST · строки 850–857

```
852 Если (AVisualLoggerFilterVolume* Volume = Cast<AVisualLoggerFilterVolume>(Actor))
854   Вызывает ProcessFilterVolumes()
855   Вызывает OnFiltersChanged()
```

<a id="sym-954261"></a>

## SVisualLogger::OnSettingsChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 859 · function

```
void SVisualLogger::OnSettingsChanged(FName PropertyName)
```

AST · строки 859–871

```
861 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULogVisualizerSettings, bUseFilterVolumes))
865   Вызывает OnFiltersChanged()
867 Иначе
867   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULogVisualizerSettings, bSearchInsideLogs))
869     Вызывает OnFiltersChanged()
```

<a id="sym-954262"></a>

## SVisualLogger::OnNewWorld

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 873 · function

```
void SVisualLogger::OnNewWorld(UWorld * NewWorld)
```

AST · строки 873–900

```
875 Записывает в LastUsedWorld значение NewWorld
878 Если (!IsValid(NewWorld) || (NewWorld->IsGameWorld() && GetDefault<ULogVisualizerSettings>()->bResetDataWithNewSession))
881   Вызывает ResetData()
884 Вызывает CollectFilterVolumes()
885 Вызывает ProcessFilterVolumes()
887 Объявляет — AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(LastUsedWorld.Get()));
888 Если (ensure(HelperActor != nullptr))
891   Вызывает HelperActor->ResetRendering()
892   Объявляет — const TArray<FName>& SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
893   Вызывает HelperActor->ObjectSelectionChanged(SelectedRows)
894   Перебор — for (auto& RowName : SelectedRows)
896     Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
897     Вызывает HelperActor->OnItemSelectionChanged(DBRow, DBRow.GetCurrentItemIndex())
```

<a id="sym-954263"></a>

## SVisualLogger::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 902 · function

```
void SVisualLogger::OnObjectSelectionChanged(const TArray<FName> & RowNames)
```

AST · строки 902–913

```
904 Объявляет — const double ScrubTime = FLogVisualizer::Get().GetTimeSliderController().Get()->GetTimeSliderArgs().ScrubPosition.Get();
905 Перебор — for (auto RowName : RowNames)
907   Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
908   Если (DBRow.GetCurrentItemIndex() == INDEX_NONE)
910     Вызывает DBRow.MoveTo(DBRow.GetClosestItem(ScrubTime, ScrubTime))
```

<a id="sym-954264"></a>

## SVisualLogger::OnItemsSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 915 · function

```
void SVisualLogger::OnItemsSelectionChanged(const FVisualLoggerDBRow & ChangedRow,int32 SelectedItemIndex)
```

AST · строки 915–926

```
917 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
918 Цикл — for (auto Iterator = AllExtensions.CreateConstIterator(); Iterator; ++Iterator)
920   Объявляет — FVisualLogExtensionInterface* Extension = (*Iterator).Value;
921   Если (Extension != NULL)
923     Вызывает Extension->OnItemsSelectionChanged(FVisualLoggerEditorInterface::Get())
```

<a id="sym-954265"></a>

## SVisualLogger::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 928 · function

```
void SVisualLogger::OnFiltersChanged()
```

AST · строки 928–990

```
930 Объявляет — const uint32 StartCycles = FPlatformTime::Cycles();
932 Объявляет — TArray<TFuture<void> > AllFutures;
933 Цикл — for (auto Iterator = FVisualLoggerDatabase::Get().GetRowIterator(); Iterator; ++Iterator)
935   Объявляет — FVisualLoggerDBRow* DBRow = &(*Iterator);
936   Вызывает AllFutures.Add( Async(EAsyncExecution::TaskGraph, [this, DBRow]() { const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow->GetItems(); for (int32 Index = 0; Index < Entries.Num(); ++Index) { UpdateVisibilityForEntry(*DBRow, Index); } } ))
948 Объявляет — bool bAllFuturesReady = false;
949 Тело цикла — do
951   Записывает в bAllFuturesReady значение true
952   Перебор — for (TFuture<void>& CurrentFuture : AllFutures)
954     Обновляет bAllFuturesReady операцией &= с CurrentFuture.IsReady()
955     Если (bAllFuturesReady == false)
957       Выходит из ближайшего цикла или switch — break;
960   Если (bAllFuturesReady == false)
962     Вызывает FPlatformProcess::Sleep(0.01f)
949 Условие продолжения — (bAllFuturesReady != true)
966 Цикл — for (auto Iterator = FVisualLoggerDatabase::Get().GetRowIterator(); Iterator; ++Iterator)
968   Объявляет — FVisualLoggerDBRow& DBRow = *Iterator;
969   Вызывает FVisualLoggerDatabase::Get().SetRowVisibility(DBRow.GetOwnerName(), DBRow.IsRowVisible())
972 Объявляет — const int32 BlockingCycles = int32(FPlatformTime::Cycles() - StartCycles);
974 Объявляет — const TArray<FName>& SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
975 Объявляет — const double ScrubTime = FLogVisualizer::Get().GetTimeSliderController()->GetTimeSliderArgs().ScrubPosition.Get();
977 Перебор — for (auto RowName : SelectedRows)
979   Объявляет — auto& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
980   Объявляет — const int32 ClosestItem = DBRow.GetClosestItem(ScrubTime, ScrubTime);
981   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Items = DBRow.GetItems();
982   Если (Items.IsValidIndex(ClosestItem) && Items[ClosestItem].Entry.TimeStamp <= ScrubTime)
984     Вызывает DBRow.MoveTo(ClosestItem)
989 Вызывает UE_LOGF(LogVisualLogger, Display, "SVisualLogger::OnFiltersChanged: %5.2fms", FPlatformTime::ToMilliseconds(BlockingCycles))
```

<a id="sym-954266"></a>

## SVisualLogger::OnFiltersChanged::__anoncb6495db0902

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 938 · function

```
SVisualLogger::OnFiltersChanged::__anoncb6495db0902()
```

Лямбда AST · строки 938–944

```
937 Захват лямбды — [this, DBRow]
939 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow->GetItems();
940 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
942   Вызывает UpdateVisibilityForEntry(*DBRow, Index)
```

<a id="sym-954267"></a>

## SVisualLogger::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 992 · function

```
void SVisualLogger::OnFiltersSearchChanged(const FText & Filter)
```

AST · строки 992–1052

```
994 Объявляет — const uint32 StartCycles = FPlatformTime::Cycles();
996 Вызывает FVisualLoggerFilters::Get().SetSearchString(Filter.ToString())
998 Объявляет — TArray<TFuture<void> > AllFutures;
999 Цикл — for (auto Iterator = FVisualLoggerDatabase::Get().GetRowIterator(); Iterator; ++Iterator)
1001   Объявляет — FVisualLoggerDBRow* DBRow = &(*Iterator);
1002   Вызывает AllFutures.Add( Async(EAsyncExecution::TaskGraph, [this, DBRow]() { const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow->GetItems(); for (int32 Index = 0; Index < Entries.Num(); ++Index) { UpdateVisibilityForEntry(*DBRow, Index); } } ) )
1015 Объявляет — bool bAllFuturesReady = false;
1016 Тело цикла — do
1018   Записывает в bAllFuturesReady значение true
1019   Перебор — for (TFuture<void>& CurrentFuture : AllFutures)
1021     Обновляет bAllFuturesReady операцией &= с CurrentFuture.IsReady()
1022     Если (bAllFuturesReady == false)
1024       Выходит из ближайшего цикла или switch — break;
1027   Если (bAllFuturesReady == false)
1029     Вызывает FPlatformProcess::Sleep(0.01f)
1016 Условие продолжения — (bAllFuturesReady != true)
1033 Цикл — for (auto Iterator = FVisualLoggerDatabase::Get().GetRowIterator(); Iterator; ++Iterator)
1035   Объявляет — FVisualLoggerDBRow& DBRow = *Iterator;
1036   Вызывает FVisualLoggerDatabase::Get().SetRowVisibility(DBRow.GetOwnerName(), DBRow.IsRowVisible())
1039 Если (LogsList.IsValid())
1042   Вызывает LogsList->OnFiltersSearchChanged(Filter)
1045 Если (VisualLoggerCanvasRenderer.IsValid())
1047   Вызывает VisualLoggerCanvasRenderer->DirtyCachedData()
1050 Объявляет — const int32 BlockingCycles = int32(FPlatformTime::Cycles() - StartCycles);
1051 Вызывает UE_LOGF(LogVisualLogger, Display, "SVisualLogger::OnFiltersSearchChanged: %5.2fms", FPlatformTime::ToMilliseconds(BlockingCycles))
```

<a id="sym-954268"></a>

## SVisualLogger::OnFiltersSearchChanged::__anoncb6495db0a02

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1004 · function

```
SVisualLogger::OnFiltersSearchChanged::__anoncb6495db0a02()
```

Лямбда AST · строки 1004–1010

```
1003 Захват лямбды — [this, DBRow]
1005 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow->GetItems();
1006 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
1008   Вызывает UpdateVisibilityForEntry(*DBRow, Index)
```

<a id="sym-954269"></a>

## SVisualLogger::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1054 · function

```
void SVisualLogger::OnNewItemHandler(const FVisualLoggerDBRow & DBRow,int32 ItemIndex)
```

AST · строки 1054–1068

```
1056 Вызывает UpdateVisibilityForEntry(DBRow, ItemIndex)
1061 Вызывает FVisualLoggerDatabase::Get().SetRowVisibility(DBRow.GetOwnerName(), DBRow.IsRowVisible())
1063 Если (bAutoScrollToLastItem)
1065   Объявляет — TGuardValue<bool> Guard(bAutoScrollingToLastItem, true);
1066   Вызывает FLogVisualizer::Get().GotoLastItemAnyRow()
```

<a id="sym-954270"></a>

## SVisualLogger::UpdateVisibilityForEntry

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1070 · function

```
void SVisualLogger::UpdateVisibilityForEntry(const FVisualLoggerDBRow & DBRow,int32 ItemIndex)
```

AST · строки 1070–1131

```
1072 Объявляет — const ULogVisualizerSettings* Settings = GetDefault<ULogVisualizerSettings>();
1073 Объявляет — const FVisualLogDevice::FVisualLogEntryItem& CurrentEntry = DBRow.GetItems()[ItemIndex];
1074 Объявляет — const FString SearchString = FVisualLoggerFilters::Get().GetSearchString();
1076 Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> OutCategories;
1077 Вызывает FVisualLoggerHelpers::GetCategories(CurrentEntry.Entry, OutCategories)
1079 Объявляет — bool bPassingFilter = false;
1081 Перебор — for (FVisualLoggerCategoryVerbosityPair& CategoryPair : OutCategories)
1083   Если (FVisualLoggerFilters::Get().ShouldDisplayCategory(CategoryPair.CategoryName, CategoryPair.Verbosity))
1085     Записывает в bPassingFilter значение true
1086     Выходит из ближайшего цикла или switch — break;
1090 Если (bPassingFilter && Settings->bUseFilterVolumes && FilterBoxes.Num() > 0 && CurrentEntry.Entry.bIsLocationValid)
1092   Объявляет — bool bIsInsideAnyFilterVolume = false;
1093   Перебор — for (const FBox& Box : FilterBoxes)
1095     Если (Box.IsInside(CurrentEntry.Entry.Location))
1097       Записывает в bIsInsideAnyFilterVolume значение true
1098       Выходит из ближайшего цикла или switch — break;
1102   Обновляет bPassingFilter операцией &= с bIsInsideAnyFilterVolume
1105 Если (bPassingFilter && Settings->bSearchInsideLogs && SearchString.Len() > 0)
1107   Записывает в bPassingFilter значение false
1108   Перебор — for (const FVisualLogLine& CurrentLine : CurrentEntry.Entry.LogLines)
1110     Если (CurrentLine.Line.Find(SearchString) != INDEX_NONE || CurrentLine.Category.ToString().Find(SearchString) != INDEX_NONE)
1112       Записывает в bPassingFilter значение true
1113       Выходит из ближайшего цикла или switch — break;
1117   Если (!bPassingFilter)
1119     Перебор — for (const FVisualLogEvent& CurrentEvent : CurrentEntry.Entry.Events)
1121       Если (CurrentEvent.Name.Find(SearchString) != INDEX_NONE)
1123         Записывает в bPassingFilter значение true
1124         Выходит из ближайшего цикла или switch — break;
1130 Вызывает FVisualLoggerDatabase::Get().GetRowByName(DBRow.GetOwnerName()).SetItemVisibility(ItemIndex, bPassingFilter)
```

<a id="sym-954271"></a>

## SVisualLogger::OnLogLineSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1133 · function

```
void SVisualLogger::OnLogLineSelectionChanged(TSharedPtr<struct FLogEntryItem> SelectedItem,int64 UserData,FName TagName)
```

AST · строки 1133–1144

```
1135 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
1136 Цикл — for (auto Iterator = AllExtensions.CreateConstIterator(); Iterator; ++Iterator)
1138   Объявляет — FVisualLogExtensionInterface* Extension = (*Iterator).Value;
1139   Если (Extension != NULL)
1141     Вызывает Extension->OnLogLineSelectionChanged(FVisualLoggerEditorInterface::Get(), SelectedItem, UserData)
```

<a id="sym-954272"></a>

## SVisualLogger::OnScrubPositionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1146 · function

```
void SVisualLogger::OnScrubPositionChanged(double NewScrubPosition,bool bScrubbing)
```

AST · строки 1146–1176

```
1148 Объявляет — const TArray<FName> &SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
1149 Объявляет — const double ScrubTime = FLogVisualizer::Get().GetTimeSliderController()->GetTimeSliderArgs().ScrubPosition.Get();
1150 Перебор — for (auto RowName : SelectedRows)
1152   Объявляет — auto& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
1153   Объявляет — const int32 ClosestItem = SelectedRows.Num() > 1 ? DBRow.GetClosestItem(NewScrubPosition, ScrubTime) : DBRow.GetClosestItem(NewScrubPosition);
1154   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Items = DBRow.GetItems();
1155   Если (Items.IsValidIndex(ClosestItem) && Items[ClosestItem].Entry.TimeStamp <= NewScrubPosition)
1157     Вызывает DBRow.MoveTo(ClosestItem)
1161 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
1162 Цикл — for (auto Iterator = AllExtensions.CreateConstIterator(); Iterator; ++Iterator)
1164   Объявляет — FVisualLogExtensionInterface* Extension = (*Iterator).Value;
1165   Если (Extension != NULL)
1167     Вызывает Extension->OnScrubPositionChanged(FVisualLoggerEditorInterface::Get(), NewScrubPosition, bScrubbing)
1172 Если (!bAutoScrollingToLastItem)
1174   Записывает в bAutoScrollToLastItem значение false
```

<a id="sym-954273"></a>

## SVisualLogger::OnKeyboardRedirection

Source/Developer/LogVisualizer/Private/SVisualLogger.cpp, строка 1178 · function

```
FReply SVisualLogger::OnKeyboardRedirection(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1178–1268

```
1180 Объявляет — FReply ReturnValue = FReply::Unhandled();
1182 Объявляет — const TArray<FName>& SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
1183 Если (SelectedRows.Num() == 0)
1185   Возвращает ReturnValue
1189 Объявляет — const FKey Key = InKeyEvent.GetKey();
1190 Если (Key == EKeys::Left || Key == EKeys::Right)
1192   Объявляет — const double ScrubTime = FLogVisualizer::Get().GetTimeSliderController()->GetTimeSliderArgs().ScrubPosition.Get();
1193   Объявляет — double NewTimeToSet = ScrubTime;
1194   Объявляет — double BestTimeDifference = MAX_dbl;
1196   Объявляет — const int32 MoveDist = InKeyEvent.IsLeftControlDown() ? InKeyEvent.IsLeftShiftDown() ? 20 : 10 : 1;
1197   Перебор — for (auto RowName : SelectedRows)
1199     Объявляет — const FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
1200     Объявляет — const int32 CurrentItemIndex = DBRow.GetCurrentItemIndex();
1201     Если (CurrentItemIndex == INDEX_NONE)
1203       Переходит к следующей итерации — continue;
1206     Если (Key == EKeys::Right)
1208       Объявляет — double TimeDifference = DBRow.GetCurrentItem().Entry.TimeStamp - ScrubTime;
1209       Если (TimeDifference > 0 && FMath::Abs(TimeDifference) < FMath::Abs(BestTimeDifference))
1211         Записывает в BestTimeDifference значение TimeDifference
1212         Записывает в NewTimeToSet значение DBRow.GetCurrentItem().Entry.TimeStamp
1215       Объявляет — const int32 NextItemIndex = FLogVisualizer::Get().GetNextItem(RowName, MoveDist);
1216       Записывает в TimeDifference значение DBRow.GetItems()[NextItemIndex].Entry.TimeStamp - ScrubTime
1217       Если (TimeDifference > 0 && FMath::Abs(TimeDifference) < FMath::Abs(BestTimeDifference))
1219         Записывает в BestTimeDifference значение TimeDifference
1220         Записывает в NewTimeToSet значение DBRow.GetItems()[NextItemIndex].Entry.TimeStamp
1223     Иначе
1223       Если (Key == EKeys::Left)
1225         Объявляет — double TimeDifference = DBRow.GetCurrentItem().Entry.TimeStamp - ScrubTime;
1226         Если (TimeDifference < 0 && FMath::Abs(TimeDifference) < FMath::Abs(BestTimeDifference))
1228           Записывает в BestTimeDifference значение TimeDifference
1229           Записывает в NewTimeToSet значение DBRow.GetCurrentItem().Entry.TimeStamp
1232         Объявляет — const int32 PrevItemIndex = FLogVisualizer::Get().GetPreviousItem(RowName, MoveDist);
1233         Записывает в TimeDifference значение DBRow.GetItems()[PrevItemIndex].Entry.TimeStamp - ScrubTime
1234         Если (TimeDifference < 0 && FMath::Abs(TimeDifference) > 0 && FMath::Abs(TimeDifference) < FMath::Abs(BestTimeDifference))
1236           Записывает в BestTimeDifference значение TimeDifference
1237           Записывает в NewTimeToSet значение DBRow.GetItems()[PrevItemIndex].Entry.TimeStamp
1242   Вызывает FLogVisualizer::Get().GetTimeSliderController()->CommitScrubPosition(NewTimeToSet, false)
1243   Записывает в ReturnValue значение FReply::Handled()
1246 Объявляет — FName OwnerName = SelectedRows[SelectedRows.Num() - 1];
1247 Объявляет — const FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(OwnerName);
1248 Если (DBRow.GetCurrentItemIndex() != INDEX_NONE)
1250   Если (Key == EKeys::Home)
1252     Вызывает FLogVisualizer::Get().GotoFirstItem(OwnerName)
1253     Записывает в ReturnValue значение FReply::Handled()
1255   Иначе
1255     Если (Key == EKeys::End)
1257       Вызывает FLogVisualizer::Get().GotoLastItem(OwnerName)
1258       Записывает в ReturnValue значение FReply::Handled()
1260     Иначе
1260       Если (Key == EKeys::Enter)
1262         Вызывает FLogVisualizer::Get().UpdateCameraPosition(OwnerName, DBRow.GetCurrentItemIndex())
1263         Записывает в ReturnValue значение FReply::Handled()
1267 Возвращает ReturnValue
```

<a id="sym-954274"></a>

## SVisualLogger::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 28 · function

```
SVisualLogger::SLATE_BEGIN_ARGS(SVisualLogger)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-954275"></a>

## SVisualLogger::SVisualLogger

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 36 · prototype

```
SVisualLogger::SVisualLogger()
```

[Разбор связанной реализации](symbols-0955.md#sym-954212)

Комментарий исходника

```
Default constructor.
```

<a id="sym-954276"></a>

## SVisualLogger::~SVisualLogger

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 37 · prototype

```
SVisualLogger::~SVisualLogger()
```

[Разбор связанной реализации](symbols-0955.md#sym-954216)

<a id="sym-954277"></a>

## SVisualLogger::Construct

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 48 · prototype

```
void SVisualLogger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0955.md#sym-954217)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
```

<a id="sym-954278"></a>

## SVisualLogger::HandleTabManagerSpawnTab

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 51 · prototype

```
TSharedRef<SDockTab> SVisualLogger::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954229)

<a id="sym-954279"></a>

## SVisualLogger::FillWindowMenu

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 52 · prototype

```
void SVisualLogger::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0955.md#sym-954228)

<a id="sym-954280"></a>

## SVisualLogger::HandleMajorTabPersistVisualState

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 55 · prototype

```
void SVisualLogger::HandleMajorTabPersistVisualState()
```

[Разбор связанной реализации](symbols-0955.md#sym-954226)

Комментарий исходника

```
Callback for for when the owner tab's visual state is being persisted.
```

<a id="sym-954281"></a>

## SVisualLogger::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 56 · function

```
bool SVisualLogger::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-954282"></a>

## SVisualLogger::OnNewLogEntry

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 58 · prototype

```
void SVisualLogger::OnNewLogEntry(const FVisualLogDevice::FVisualLogEntryItem & Entry)
```

[Разбор связанной реализации](symbols-0955.md#sym-954225)

<a id="sym-954283"></a>

## SVisualLogger::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 59 · prototype

```
void SVisualLogger::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954265)

<a id="sym-954284"></a>

## SVisualLogger::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 60 · prototype

```
void SVisualLogger::OnObjectSelectionChanged(const TArray<FName> & RowNames)
```

[Разбор связанной реализации](symbols-0955.md#sym-954263)

<a id="sym-954285"></a>

## SVisualLogger::OnItemsSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 61 · prototype

```
void SVisualLogger::OnItemsSelectionChanged(const FVisualLoggerDBRow &,int32)
```

[Разбор связанной реализации](symbols-0955.md#sym-954264)

<a id="sym-954286"></a>

## SVisualLogger::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 62 · prototype

```
void SVisualLogger::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954269)

<a id="sym-954287"></a>

## SVisualLogger::UpdateVisibilityForEntry

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 63 · prototype

```
void SVisualLogger::UpdateVisibilityForEntry(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954270)

<a id="sym-954288"></a>

## SVisualLogger::OnScrubPositionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 64 · prototype

```
void SVisualLogger::OnScrubPositionChanged(double NewScrubPosition,bool bScrubbing)
```

[Разбор связанной реализации](symbols-0955.md#sym-954272)

<a id="sym-954289"></a>

## SVisualLogger::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 66 · prototype

```
void SVisualLogger::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954267)

<a id="sym-954290"></a>

## SVisualLogger::OnLogLineSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 67 · prototype

```
void SVisualLogger::OnLogLineSelectionChanged(TSharedPtr<struct FLogEntryItem> SelectedItem,int64 UserData,FName TagName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954271)

<a id="sym-954291"></a>

## SVisualLogger::OnKeyboardRedirection

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 68 · prototype

```
FReply SVisualLogger::OnKeyboardRedirection(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954273)

<a id="sym-954292"></a>

## SVisualLogger::HandleStartRecordingCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 71 · prototype

```
bool SVisualLogger::HandleStartRecordingCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954230)

<a id="sym-954293"></a>

## SVisualLogger::HandleStartRecordingCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 72 · prototype

```
void SVisualLogger::HandleStartRecordingCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954231)

<a id="sym-954294"></a>

## SVisualLogger::HandleStartRecordingCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 73 · prototype

```
bool SVisualLogger::HandleStartRecordingCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954232)

<a id="sym-954295"></a>

## SVisualLogger::HandleStopRecordingCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 75 · prototype

```
bool SVisualLogger::HandleStopRecordingCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954233)

<a id="sym-954296"></a>

## SVisualLogger::HandleStopRecordingCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 76 · prototype

```
void SVisualLogger::HandleStopRecordingCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954234)

<a id="sym-954297"></a>

## SVisualLogger::HandleStopRecordingCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 77 · prototype

```
bool SVisualLogger::HandleStopRecordingCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954235)

<a id="sym-954298"></a>

## SVisualLogger::HandlePauseCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 79 · prototype

```
bool SVisualLogger::HandlePauseCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954236)

<a id="sym-954299"></a>

## SVisualLogger::HandlePauseCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 80 · prototype

```
void SVisualLogger::HandlePauseCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954237)

<a id="sym-954300"></a>

## SVisualLogger::HandlePauseCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 81 · prototype

```
bool SVisualLogger::HandlePauseCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954238)

<a id="sym-954301"></a>

## SVisualLogger::HandleResumeCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 83 · prototype

```
bool SVisualLogger::HandleResumeCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954239)

<a id="sym-954302"></a>

## SVisualLogger::HandleResumeCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 84 · prototype

```
void SVisualLogger::HandleResumeCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954240)

<a id="sym-954303"></a>

## SVisualLogger::HandleResumeCommandIsVisible

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 85 · prototype

```
bool SVisualLogger::HandleResumeCommandIsVisible() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954241)

<a id="sym-954304"></a>

## SVisualLogger::HandleLoadCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 87 · prototype

```
bool SVisualLogger::HandleLoadCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954247)

<a id="sym-954305"></a>

## SVisualLogger::HandleLoadCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 88 · prototype

```
void SVisualLogger::HandleLoadCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954250)

<a id="sym-954306"></a>

## SVisualLogger::HandleAutoScrollCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 90 · prototype

```
void SVisualLogger::HandleAutoScrollCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954248)

<a id="sym-954307"></a>

## SVisualLogger::HandleAutoScrollIsChecked

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 91 · prototype

```
bool SVisualLogger::HandleAutoScrollIsChecked() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954249)

<a id="sym-954308"></a>

## SVisualLogger::HandleSaveCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 93 · prototype

```
bool SVisualLogger::HandleSaveCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954251)

<a id="sym-954309"></a>

## SVisualLogger::HandleSaveCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 94 · prototype

```
void SVisualLogger::HandleSaveCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954253)

<a id="sym-954310"></a>

## SVisualLogger::HandleSaveAllCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 96 · prototype

```
void SVisualLogger::HandleSaveAllCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954252)

<a id="sym-954311"></a>

## SVisualLogger::HandleSaveCommand

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 98 · prototype

```
void SVisualLogger::HandleSaveCommand(bool bSaveAllData)
```

[Разбор связанной реализации](symbols-0955.md#sym-954254)

<a id="sym-954312"></a>

## SVisualLogger::HandleRefreshCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 100 · prototype

```
bool SVisualLogger::HandleRefreshCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954245)

<a id="sym-954313"></a>

## SVisualLogger::HandleRefreshCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 101 · prototype

```
void SVisualLogger::HandleRefreshCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954246)

<a id="sym-954314"></a>

## SVisualLogger::HandleCameraCommandCanExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 103 · prototype

```
bool SVisualLogger::HandleCameraCommandCanExecute() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954243)

<a id="sym-954315"></a>

## SVisualLogger::HandleCameraCommandExecute

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 104 · prototype

```
void SVisualLogger::HandleCameraCommandExecute()
```

[Разбор связанной реализации](symbols-0955.md#sym-954244)

<a id="sym-954316"></a>

## SVisualLogger::HandleCameraCommandIsChecked

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 105 · prototype

```
bool SVisualLogger::HandleCameraCommandIsChecked() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954242)

<a id="sym-954317"></a>

## SVisualLogger::GetVisualLoggerFilters

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 107 · function

```
TSharedPtr<SVisualLoggerFilters> SVisualLogger::GetVisualLoggerFilters()
```

AST · строки 107–107

```
107 Возвращает VisualLoggerFilters
```

<a id="sym-954318"></a>

## SVisualLogger::HandleTabManagerPersistLayout

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 108 · prototype

```
void SVisualLogger::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

[Разбор связанной реализации](symbols-0955.md#sym-954227)

<a id="sym-954319"></a>

## SVisualLogger::OnNewWorld

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 110 · prototype

```
void SVisualLogger::OnNewWorld(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0955.md#sym-954262)

<a id="sym-954320"></a>

## SVisualLogger::OnLevelActorAdded

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 112 · prototype

```
void SVisualLogger::OnLevelActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0955.md#sym-954258)

<a id="sym-954321"></a>

## SVisualLogger::OnLevelActorDeleted

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 113 · prototype

```
void SVisualLogger::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0955.md#sym-954259)

<a id="sym-954322"></a>

## SVisualLogger::OnActorMoved

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 114 · prototype

```
void SVisualLogger::OnActorMoved(AActor * Actor)
```

[Разбор связанной реализации](symbols-0955.md#sym-954260)

<a id="sym-954323"></a>

## SVisualLogger::OnSettingsChanged

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 116 · prototype

```
void SVisualLogger::OnSettingsChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954261)

<a id="sym-954324"></a>

## SVisualLogger::ResetData

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 118 · prototype

```
void SVisualLogger::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954255)

<a id="sym-954325"></a>

## SVisualLogger::CollectFilterVolumes

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 121 · prototype

```
void SVisualLogger::CollectFilterVolumes()
```

[Разбор связанной реализации](symbols-0955.md#sym-954256)

<a id="sym-954326"></a>

## SVisualLogger::ProcessFilterVolumes

Source/Developer/LogVisualizer/Private/SVisualLogger.h, строка 122 · prototype

```
void SVisualLogger::ProcessFilterVolumes()
```

[Разбор связанной реализации](symbols-0955.md#sym-954257)

<a id="sym-954327"></a>

## SVisualLoggerBaseWidget::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerBaseWidget.h, строка 16 · function

```
bool SVisualLoggerBaseWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-954328"></a>

## SVisualLoggerBaseWidget::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerBaseWidget.h, строка 17 · function

```
FReply SVisualLoggerBaseWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 17–20

```
19 Возвращает FLogVisualizer::Get().GetEvents().OnKeyboardEvent.Execute(MyGeometry, InKeyEvent)
```

<a id="sym-954329"></a>

## SVisualLoggerFilterCheckBox::SetOnFilterDoubleClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterCheckBox.h, строка 13 · function

```
void SVisualLoggerFilterCheckBox::SetOnFilterDoubleClicked(const FOnClicked & NewFilterDoubleClicked)
```

Выполняет присваивание OnFilterDoubleClicked из NewFilterDoubleClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в OnFilterDoubleClicked значение NewFilterDoubleClicked
```

<a id="sym-954330"></a>

## SVisualLoggerFilterCheckBox::SetOnFilterMiddleButtonClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterCheckBox.h, строка 18 · function

```
void SVisualLoggerFilterCheckBox::SetOnFilterMiddleButtonClicked(const FOnClicked & NewFilterMiddleButtonClicked)
```

Выполняет присваивание OnFilterMiddleButtonClicked из NewFilterMiddleButtonClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в OnFilterMiddleButtonClicked значение NewFilterMiddleButtonClicked
```

<a id="sym-954331"></a>

## SVisualLoggerFilterCheckBox::OnMouseButtonDoubleClick

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterCheckBox.h, строка 23 · function

```
FReply SVisualLoggerFilterCheckBox::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 23–33

```
25 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnFilterDoubleClicked.IsBound())
27   Возвращает OnFilterDoubleClicked.Execute()
29 Иначе
31   Возвращает SCheckBox::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-954332"></a>

## SVisualLoggerFilterCheckBox::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterCheckBox.h, строка 35 · function

```
FReply SVisualLoggerFilterCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 35–45

```
37 Если (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnFilterMiddleButtonClicked.IsBound())
39   Возвращает OnFilterMiddleButtonClicked.Execute()
41 Иначе
43   Возвращает SCheckBox::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-954333"></a>

## SVisualLoggerFilterWidget::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 15 · function

```
void SVisualLoggerFilterWidget::Construct(const FArguments & InArgs)
```

AST · строки 15–62

```
17 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
18 Записывает в OnRequestRemove значение InArgs._OnRequestRemove
19 Записывает в OnRequestEnableOnly значение InArgs._OnRequestEnableOnly
20 Записывает в OnRequestDisableAll значение InArgs._OnRequestDisableAll
21 Записывает в OnRequestRemoveAll значение InArgs._OnRequestRemoveAll
22 Записывает в FilterName значение InArgs._FilterName
23 Записывает в ColorCategory значение InArgs._ColorCategory
24 Записывает в BorderBackgroundColor значение FLinearColor(0.2f, 0.2f, 0.2f, 0.2f)
26 Записывает в LastVerbosity значение ELogVerbosity::NoLogging
27 Вызывает GetCaptionString()
29 Записывает в bWasEnabledLastTime значение !IsEnabled()
30 Вызывает GetTooltipString()
33 Записывает в FilterColor значение ColorCategory
35 Операция — ChildSlot [ SNew(SBorder) .Padding(2.f) .BorderBackgroundColor(this, &SVisualLoggerFilterWidget::GetBorderBackgroundColor) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ContentBrowser.FilterButtonBorder")) [ SAssignNew(ToggleButtonPtr, SVisualLoggerFilterCheckBox) .Style(FLogVisualizerStyle::Get(), "ContentBrowser.FilterButton") .ToolTipText(this, &SVisualLoggerFilterWidget::GetTooltipString) .Padding(this, &SVisualLoggerFilterWidget::GetFilterNamePadding) .IsChecked(this, &SVisualLoggerFilterWidget::IsChecked) .OnCheckStateChanged(this, &SVisualLoggerFilterWidget::FilterToggled) .OnGetMenuContent(this, &SVisualLoggerFilterWidget::GetRightClickMenuContent) .ForegroundColor(this, &SVisualLoggerFilterWidget::GetFilterForegroundColor) [ SNew(STextBlock) .ColorAndOpacity(this, &SVisualLoggerFilterWidget::GetFilterNameColorAndOpacity) .Text(this, &SVisualLoggerFilterWidget::GetCaptionString) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] ] ]
60 Вызывает ToggleButtonPtr->SetOnFilterDoubleClicked(FOnClicked::CreateSP(this, &SVisualLoggerFilterWidget::FilterDoubleClicked))
61 Вызывает ToggleButtonPtr->SetOnFilterMiddleButtonClicked(FOnClicked::CreateSP(this, &SVisualLoggerFilterWidget::FilterMiddleButtonClicked))
```

<a id="sym-954334"></a>

## SVisualLoggerFilterWidget::GetCaptionString

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 64 · function

```
FText SVisualLoggerFilterWidget::GetCaptionString() const
```

AST · строки 64–84

```
66 Объявляет — FString CaptionString;
67 Объявляет — FCategoryFilter& CategoryFilter = FVisualLoggerFilters::Get().GetCategoryByName(GetFilterNameAsString());
68 Если (CategoryFilter.LogVerbosity != LastVerbosity)
70   Объявляет — const FString VerbosityStr = ::ToString((ELogVerbosity::Type)CategoryFilter.LogVerbosity);
71   Если (CategoryFilter.LogVerbosity != ELogVerbosity::VeryVerbose)
73     Записывает в CaptionString значение FString::Printf(TEXT("%s [%s]"), *GetFilterNameAsString().Replace(TEXT("Log"), TEXT(""), ESearchCase::CaseSensitive), *VerbosityStr.Mid(0, 1))
75   Иначе
77     Записывает в CaptionString значение FString::Printf(TEXT("%s [VV]"), *GetFilterNameAsString().Replace(TEXT("Log"), TEXT(""), ESearchCase::CaseSensitive))
80   Записывает в CachedCaptionString значение FText::FromString(CaptionString)
81   Записывает в LastVerbosity значение (ELogVerbosity::Type)CategoryFilter.LogVerbosity
83 Возвращает CachedCaptionString
```

<a id="sym-954335"></a>

## SVisualLoggerFilterWidget::GetTooltipString

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 86 · function

```
FText SVisualLoggerFilterWidget::GetTooltipString() const
```

AST · строки 86–104

```
88 Если (bWasEnabledLastTime != IsEnabled())
90   Объявляет — FCategoryFilter& CategoryFilter = FVisualLoggerFilters::Get().GetCategoryByName(GetFilterNameAsString());
91   Объявляет — const FString VerbosityStr = ::ToString((ELogVerbosity::Type)CategoryFilter.LogVerbosity);
93   Записывает в CachedTooltipString значение FText::FromString( IsEnabled() ? FString::Printf(TEXT("Enabled '%s' category for '%s' verbosity and lower\nRight click to change verbosity"), *GetFilterNameAsString(), *VerbosityStr) : FString::Printf(TEXT("Disabled '%s' category"), *GetFilterNameAsString()) )
100   Записывает в bWasEnabledLastTime значение IsEnabled()
103 Возвращает CachedTooltipString
```

<a id="sym-954336"></a>

## SVisualLoggerFilterWidget::GetRightClickMenuContent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 106 · function

```
TSharedRef<SWidget> SVisualLoggerFilterWidget::GetRightClickMenuContent()
```

AST · строки 106–144

```
108 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
110 Если (IsEnabled())
112   Объявляет — FText FiletNameAsText = FText::FromString(GetFilterNameAsString());
113   Вызывает MenuBuilder.BeginSection("VerbositySelection", LOCTEXT("VerbositySelection", "Current verbosity selection"))
115   Цикл — for (int32 Index = ELogVerbosity::NoLogging + 1; Index <= ELogVerbosity::VeryVerbose; Index++)
117     Объявляет — const FString VerbosityStr = ::ToString((ELogVerbosity::Type)Index);
118     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("UseVerbosity", "Use: {0}"), FText::FromString(VerbosityStr)), LOCTEXT("UseVerbosityTooltip", "Apply verbosity to selected filter."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SVisualLoggerFilterWidget::SetVerbosityFilter, Index)) )
126   Вызывает MenuBuilder.EndSection()
128 Вызывает MenuBuilder.BeginSection("FilterAction", LOCTEXT("FilterAction", "Context actions"))
129 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableAllButThis", "Disable all but this"), LOCTEXT("HideAllButThisTooltip", "Disable all other categories"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SVisualLoggerFilterWidget::DisableAllButThis)) )
135 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableAll", "Enable all categories"), LOCTEXT("EnableAllTooltip", "Enable all categories"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SVisualLoggerFilterWidget::EnableAllCategories)) )
141 Вызывает MenuBuilder.EndSection()
143 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-954337"></a>

## SVisualLoggerFilterWidget::IsEnabled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 146 · function

```
bool SVisualLoggerFilterWidget::IsEnabled() const
```

AST · строки 146–150

```
148 Объявляет — const FCategoryFilter& CategoryFilter = FVisualLoggerFilters::Get().GetCategoryByName(GetFilterNameAsString());
149 Возвращает CategoryFilter.Enabled
```

<a id="sym-954338"></a>

## SVisualLoggerFilterWidget::SetEnabled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 152 · function

```
void SVisualLoggerFilterWidget::SetEnabled(const bool InEnabled)
```

AST · строки 152–160

```
154 Объявляет — FCategoryFilter& CategoryFilter = FVisualLoggerFilters::Get().GetCategoryByName(GetFilterNameAsString());
155 Если (InEnabled != CategoryFilter.Enabled)
157   Записывает в CategoryFilter.Enabled значение InEnabled
158   Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-954339"></a>

## SVisualLoggerFilterWidget::FilterToggled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 162 · function

```
void SVisualLoggerFilterWidget::FilterToggled(const ECheckBoxState NewState)
```

Передаёт управление SetEnabled с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает SetEnabled(NewState == ECheckBoxState::Checked)
```

<a id="sym-954340"></a>

## SVisualLoggerFilterWidget::SetVerbosityFilter

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 167 · function

```
void SVisualLoggerFilterWidget::SetVerbosityFilter(int32 SelectedVerbosityIndex)
```

AST · строки 167–172

```
169 Объявляет — FCategoryFilter& CategoryFilter = FVisualLoggerFilters::Get().GetCategoryByName(GetFilterNameAsString());
170 Записывает в CategoryFilter.LogVerbosity значение (ELogVerbosity::Type)SelectedVerbosityIndex
171 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-954341"></a>

## SVisualLoggerFilterWidget::DisableAllButThis

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 174 · function

```
void SVisualLoggerFilterWidget::DisableAllButThis()
```

AST · строки 174–178

```
176 Вызывает FVisualLoggerFilters::Get().DeactivateAllButThis(GetFilterNameAsString())
177 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-954342"></a>

## SVisualLoggerFilterWidget::EnableAllCategories

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.cpp, строка 180 · function

```
void SVisualLoggerFilterWidget::EnableAllCategories()
```

AST · строки 180–184

```
182 Вызывает FVisualLoggerFilters::Get().EnableAllCategories()
183 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-954343"></a>

## SVisualLoggerFilterWidget::DECLARE_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 20 · prototype

```
SVisualLoggerFilterWidget::DECLARE_DELEGATE_OneParam(FOnFilterRequest,const TSharedRef<SVisualLoggerFilterWidget> &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFilterRequest,const TSharedRef<SVisualLoggerFilterWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954344"></a>

## SVisualLoggerFilterWidget::DECLARE_DELEGATE

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 21 · prototype

```
SVisualLoggerFilterWidget::DECLARE_DELEGATE(FOnSimpleRequest)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSimpleRequest). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-954345"></a>

## SVisualLoggerFilterWidget::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 23 · function

```
SVisualLoggerFilterWidget::SLATE_BEGIN_ARGS(SVisualLoggerFilterWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-954346"></a>

## SVisualLoggerFilterWidget::SLATE_ARGUMENT

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 25 · prototype

```
SVisualLoggerFilterWidget::SLATE_ARGUMENT(FName,FilterName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If this is an front end filter, this is the filter object
```

<a id="sym-954347"></a>

## SVisualLoggerFilterWidget::GetCaptionString

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 44 · prototype

```
FText SVisualLoggerFilterWidget::GetCaptionString() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954334)

Комментарий исходника

```
Caption String getter
```

<a id="sym-954348"></a>

## SVisualLoggerFilterWidget::GetTooltipString

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 46 · prototype

```
FText SVisualLoggerFilterWidget::GetTooltipString() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954335)

Комментарий исходника

```
Tool Tip string getter
```

<a id="sym-954349"></a>

## SVisualLoggerFilterWidget::SetEnabled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 49 · prototype

```
void SVisualLoggerFilterWidget::SetEnabled(bool InEnabled)
```

[Разбор связанной реализации](symbols-0955.md#sym-954338)

Комментарий исходника

```
Sets whether or not this filter is applied to the combined filter
```

<a id="sym-954350"></a>

## SVisualLoggerFilterWidget::IsEnabled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 52 · prototype

```
bool SVisualLoggerFilterWidget::IsEnabled() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954337)

Комментарий исходника

```
Returns true if this filter contributes to the combined filter
```

<a id="sym-954351"></a>

## SVisualLoggerFilterWidget::GetFilterName

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 54 · function

```
FName SVisualLoggerFilterWidget::GetFilterName() const
```

AST · строки 54–54

```
54 Возвращает FilterName
```

<a id="sym-954352"></a>

## SVisualLoggerFilterWidget::GetFilterNameAsString

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 57 · function

```
FString SVisualLoggerFilterWidget::GetFilterNameAsString() const
```

AST · строки 57–66

```
59 Объявляет — static const FString UnknownFilter(TEXT("UnknownFilter"));
60 Если (FilterName != NAME_None)
62   Возвращает FilterName.ToString()
65 Возвращает UnknownFilter
```

<a id="sym-954353"></a>

## SVisualLoggerFilterWidget::SetBorderBackgroundColor

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 68 · function

```
void SVisualLoggerFilterWidget::SetBorderBackgroundColor(FLinearColor InColor)
```

Выполняет присваивание BorderBackgroundColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в BorderBackgroundColor значение InColor
```

<a id="sym-954354"></a>

## SVisualLoggerFilterWidget::FilterToggled

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 72 · prototype

```
void SVisualLoggerFilterWidget::FilterToggled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0955.md#sym-954339)

Комментарий исходника

```
Handler for when the filter checkbox is clicked
```

<a id="sym-954355"></a>

## SVisualLoggerFilterWidget::FilterDoubleClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 75 · function

```
FReply SVisualLoggerFilterWidget::FilterDoubleClicked()
```

AST · строки 75–82

```
78 Вызывает OnRequestDisableAll.ExecuteIfBound()
79 Вызывает SetEnabled(true)
81 Возвращает FReply::Handled()
```

<a id="sym-954356"></a>

## SVisualLoggerFilterWidget::FilterMiddleButtonClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 85 · function

```
FReply SVisualLoggerFilterWidget::FilterMiddleButtonClicked()
```

AST · строки 85–89

```
87 Вызывает RemoveFilter()
88 Возвращает FReply::Handled()
```

<a id="sym-954357"></a>

## SVisualLoggerFilterWidget::GetRightClickMenuContent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 92 · prototype

```
TSharedRef<SWidget> SVisualLoggerFilterWidget::GetRightClickMenuContent()
```

[Разбор связанной реализации](symbols-0955.md#sym-954336)

Комментарий исходника

```
Handler to create a right click menu
```

<a id="sym-954358"></a>

## SVisualLoggerFilterWidget::SetVerbosityFilter

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 95 · prototype

```
void SVisualLoggerFilterWidget::SetVerbosityFilter(int32 SelectedVerbosityIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954340)

Комментарий исходника

```
Removes this filter from the filter list
```

<a id="sym-954359"></a>

## SVisualLoggerFilterWidget::DisableAllButThis

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 97 · prototype

```
void SVisualLoggerFilterWidget::DisableAllButThis()
```

[Разбор связанной реализации](symbols-0955.md#sym-954341)

<a id="sym-954360"></a>

## SVisualLoggerFilterWidget::EnableAllCategories

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 99 · prototype

```
void SVisualLoggerFilterWidget::EnableAllCategories()
```

[Разбор связанной реализации](symbols-0955.md#sym-954342)

<a id="sym-954361"></a>

## SVisualLoggerFilterWidget::RemoveFilter

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 101 · function

```
void SVisualLoggerFilterWidget::RemoveFilter()
```

AST · строки 101–105

```
103 Объявляет — TSharedRef<SVisualLoggerFilterWidget> Self = SharedThis(this);
104 Вызывает OnRequestRemove.ExecuteIfBound(Self)
```

<a id="sym-954362"></a>

## SVisualLoggerFilterWidget::EnableOnly

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 108 · function

```
void SVisualLoggerFilterWidget::EnableOnly()
```

AST · строки 108–112

```
110 Объявляет — TSharedRef<SVisualLoggerFilterWidget> Self = SharedThis(this);
111 Вызывает OnRequestEnableOnly.ExecuteIfBound(Self)
```

<a id="sym-954363"></a>

## SVisualLoggerFilterWidget::DisableAllFilters

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 115 · function

```
void SVisualLoggerFilterWidget::DisableAllFilters()
```

Передаёт управление OnRequestDisableAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает OnRequestDisableAll.ExecuteIfBound()
```

<a id="sym-954364"></a>

## SVisualLoggerFilterWidget::RemoveAllFilters

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 118 · function

```
void SVisualLoggerFilterWidget::RemoveAllFilters()
```

Передаёт управление OnRequestRemoveAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает OnRequestRemoveAll.ExecuteIfBound()
```

<a id="sym-954365"></a>

## SVisualLoggerFilterWidget::IsChecked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 121 · function

```
ECheckBoxState SVisualLoggerFilterWidget::IsChecked() const
```

AST · строки 121–121

```
121 Возвращает IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-954366"></a>

## SVisualLoggerFilterWidget::GetFilterForegroundColor

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 124 · function

```
FSlateColor SVisualLoggerFilterWidget::GetFilterForegroundColor() const
```

AST · строки 124–124

```
124 Возвращает IsChecked() == ECheckBoxState::Checked ? FilterColor : FLinearColor::White
```

<a id="sym-954367"></a>

## SVisualLoggerFilterWidget::GetFilterNamePadding

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 127 · function

```
FMargin SVisualLoggerFilterWidget::GetFilterNamePadding() const
```

AST · строки 127–127

```
127 Возвращает ToggleButtonPtr->IsPressed() ? FMargin(3, 2, 4, 0) : FMargin(3, 1, 4, 1)
```

<a id="sym-954368"></a>

## SVisualLoggerFilterWidget::GetFilterNameColorAndOpacity

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 130 · function

```
FSlateColor SVisualLoggerFilterWidget::GetFilterNameColorAndOpacity() const
```

AST · строки 130–135

```
132 Объявляет — const float DimFactor = 0.875f;
133 Объявляет — constexpr FLinearColor UncheckedColor(0.35f, 0.35f, 0.35f);
134 Возвращает IsChecked() == ECheckBoxState::Checked ? (IsHovered() ? ColorCategory * DimFactor : ColorCategory) : (IsHovered() ? UncheckedColor : UncheckedColor * DimFactor)
```

<a id="sym-954369"></a>

## SVisualLoggerFilterWidget::GetBorderBackgroundColor

Source/Developer/LogVisualizer/Private/SVisualLoggerFilterWidget.h, строка 137 · function

```
FSlateColor SVisualLoggerFilterWidget::GetBorderBackgroundColor() const
```

AST · строки 137–140

```
139 Возвращает BorderBackgroundColor
```

<a id="sym-954370"></a>

## SVisualLoggerFilters::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 30 · function

```
void SVisualLoggerFilters::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 30–89

```
32 Операция — ChildSlot [ SAssignNew(FilterBox, SWrapBox) .UseAllottedSize(true) ]
38 Записывает в GraphsFilterCombo значение SNew(SComboButton) .ComboButtonStyle(FLogVisualizerStyle::Get(), "Filters.Style") .ForegroundColor(FLinearColor::White) .ContentPadding(0.f) .OnGetMenuContent(this, &SVisualLoggerFilters::MakeGraphsFilterMenu) .ToolTipText(LOCTEXT("AddFilterToolTip", "Add an asset filter.")) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(STextBlock) .TextStyle(FLogVisualizerStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("GraphFilters", "Graph Filters")) ]
55 Операция — FilterBox->AddSlot() .Padding(3, 3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0)) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility_Lambda([this]()->EVisibility{ return this->GraphsSearchString.Len() > 0 ? EVisibility::Visible : EVisibility::Hidden; }) .Image(FLogVisualizerStyle::Get().GetBrush("Filters.FilterIcon")) ] + SHorizontalBox::Slot() .Padding(FMargin(0)) [ GraphsFilterCombo.ToSharedRef() ] ]
76 Перебор — for (auto& CurrentCategory : FVisualLoggerFilters::Get().Categories)
78   Вызывает AddFilterCategory(CurrentCategory.CategoryName, (ELogVerbosity::Type)CurrentCategory.LogVerbosity, false)
81 Вызывает GraphsFilterCombo->SetVisibility(CachedDatasPerGraph.Num() ? EVisibility::Visible : EVisibility::Collapsed)
83 Вызывает FVisualLoggerFilters::Get().OnFilterCategoryAdded.AddRaw(this, &SVisualLoggerFilters::OnFilterCategoryAdded)
84 Вызывает FVisualLoggerFilters::Get().OnFilterCategoryRemoved.AddRaw(this, &SVisualLoggerFilters::OnFilterCategoryRemoved)
85 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddRaw(this, &SVisualLoggerFilters::OnItemsSelectionChanged)
87 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphAddedEvent.AddRaw(this, &SVisualLoggerFilters::OnGraphAddedEvent)
88 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphDataNameAddedEvent.AddRaw(this, &SVisualLoggerFilters::OnGraphDataNameAddedEvent)
```

<a id="sym-954371"></a>

## SVisualLoggerFilters::Construct::__anone90405140102

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 66 · function

```
EVisibility SVisualLoggerFilters::Construct::__anone90405140102()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Возвращает this->GraphsSearchString.Len() > 0 ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-954372"></a>

## SVisualLoggerFilters::~SVisualLoggerFilters

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 91 · function

```
SVisualLoggerFilters::~SVisualLoggerFilters()
```

AST · строки 91–99

```
93 Вызывает FVisualLoggerFilters::Get().OnFilterCategoryAdded.RemoveAll(this)
94 Вызывает FVisualLoggerFilters::Get().OnFilterCategoryRemoved.RemoveAll(this)
95 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
97 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphAddedEvent.RemoveAll(this)
98 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphDataNameAddedEvent.RemoveAll(this)
```

<a id="sym-954373"></a>

## SVisualLoggerFilters::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 101 · function

```
void SVisualLoggerFilters::ResetData()
```

AST · строки 101–112

```
103 Перебор — for (auto& CurrentFilter : Filters)
105   Вызывает FilterBox->RemoveSlot(CurrentFilter)
107 Вызывает Filters.Reset()
108 Вызывает CachedDatasPerGraph.Reset()
110 Вызывает GraphsSearchString.Reset()
111 Вызывает CachedGraphFilters.Reset()
```

<a id="sym-954374"></a>

## SVisualLoggerFilters::GraphSubmenuVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 114 · function

```
bool SVisualLoggerFilters::GraphSubmenuVisibility(const FName MenuName)
```

AST · строки 114–134

```
116 Если (GraphsSearchString.Len() == 0)
118   Возвращает true
121 Если (CachedDatasPerGraph.Contains(MenuName))
123   Объявляет — const TArray<FName>& DataNames = CachedDatasPerGraph[MenuName];
124   Перебор — for (const FName& CurrentData : DataNames)
126     Если (CurrentData.ToString().Find(GraphsSearchString) != INDEX_NONE)
128       Возвращает true
133 Возвращает false
```

<a id="sym-954375"></a>

## SVisualLoggerFilters::OnGraphAddedEvent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 136 · function

```
void SVisualLoggerFilters::OnGraphAddedEvent(const FName & OwnerName,const FName & GraphName)
```

Передаёт управление CachedDatasPerGraph.FindOrAdd с аргументами GraphName. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает CachedDatasPerGraph.FindOrAdd(GraphName)
```

<a id="sym-954376"></a>

## SVisualLoggerFilters::OnGraphDataNameAddedEvent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 141 · function

```
void SVisualLoggerFilters::OnGraphDataNameAddedEvent(const FName & OwnerName,const FName & GraphName,const FName & DataName)
```

AST · строки 141–144

```
143 Вызывает CachedDatasPerGraph.FindOrAdd(GraphName).AddUnique(DataName)
```

<a id="sym-954377"></a>

## SVisualLoggerFilters::MakeGraphsFilterMenu

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 146 · function

```
TSharedRef<SWidget> SVisualLoggerFilters::MakeGraphsFilterMenu()
```

AST · строки 146–215

```
148 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
150 Вызывает MenuBuilder.BeginSection(TEXT("Graphs"))
152 Объявляет — TSharedRef<SSearchBox> FiltersSearchBox = SNew(SSearchBox) .InitialText(FText::FromString(GraphsSearchString)) .HintText(LOCTEXT("GraphsFilterSearchHint", "Quick find")) .OnTextChanged(this, &SVisualLoggerFilters::OnSearchChanged);
157 Вызывает MenuBuilder.AddWidget(FiltersSearchBox, FText::GetEmpty())
159 Если (CachedDatasPerGraph.Num() > 0)
161   Цикл — for (auto Iter(CachedDatasPerGraph.CreateConstIterator()); Iter; ++Iter)
163     Если (Iter.Value().Num() == 0)
165       Переходит к следующей итерации — continue;
167     Объявляет — const FName GraphName = Iter.Key();
169     Объявляет — bool bHighlightName = false;
170     Объявляет — const TArray<FName> SelectedOwners = FVisualLoggerDatabase::Get().GetSelectedRows();
171     Перебор — for (FName CurrentOwner : SelectedOwners)
173       Обновляет bHighlightName операцией |= с FVisualLoggerGraphsDatabase::Get().ContainsGraphByName(CurrentOwner, GraphName)
174       Если (bHighlightName)
176         Выходит из ближайшего цикла или switch — break;
180     Объявляет — const FText& LabelText = bHighlightName ? FText::FromString(FString::Printf(TEXT("* %s"), *GraphName.ToString())) : FText::FromString(FString::Printf(TEXT("  %s"), *GraphName.ToString()));
181     Вызывает MenuBuilder.AddSubMenu( LabelText, FText::Format(LOCTEXT("FilterByTooltipPrefix", "Filter by {0}"), LabelText), FNewMenuDelegate::CreateSP(this, &SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph, GraphName), FUIAction( FExecuteAction::CreateSP(this, &SVisualLoggerFilters::GraphFilterCategoryClicked, GraphName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SVisualLoggerFilters::IsGraphFilterCategoryInUse, GraphName), FIsActionButtonVisible::CreateLambda([this, GraphName]()->bool{return GraphSubmenuVisibility(GraphName); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
197 Вызывает MenuBuilder.EndSection()
200 Объявляет — FDisplayMetrics DisplayMetrics;
201 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
203 Объявляет — const FVector2D DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
207 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplaySize.Y * 0.9) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-954378"></a>

## SVisualLoggerFilters::MakeGraphsFilterMenu::__anone90405140202

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 189 · function

```
bool SVisualLoggerFilters::MakeGraphsFilterMenu::__anone90405140202()
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this, GraphName]
189 Возвращает GraphSubmenuVisibility(GraphName)
```

<a id="sym-954379"></a>

## SVisualLoggerFilters::GraphFilterCategoryClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 217 · function

```
void SVisualLoggerFilters::GraphFilterCategoryClicked(FName GraphName)
```

AST · строки 217–229

```
219 Объявляет — const bool bNewSet = !IsGraphFilterCategoryInUse(GraphName);
221 Цикл — for (auto Iter(CachedDatasPerGraph[GraphName].CreateConstIterator()); Iter; ++Iter)
223   Объявляет — const FName& DataName = *Iter;
224   Вызывает FVisualLoggerFilters::Get().DisableGraphData(GraphName, DataName, !bNewSet)
227 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.Broadcast()
228 Вызывает InvalidateCanvas()
```

<a id="sym-954380"></a>

## SVisualLoggerFilters::IsGraphFilterCategoryInUse

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 231 · function

```
bool SVisualLoggerFilters::IsGraphFilterCategoryInUse(FName GraphName) const
```

AST · строки 231–242

```
233 Объявляет — bool bInUse = false;
235 Цикл — for (auto Iter(CachedDatasPerGraph[GraphName].CreateConstIterator()); Iter; ++Iter)
237   Объявляет — const FName& DataName = *Iter;
238   Обновляет bInUse операцией |= с FVisualLoggerFilters::Get().IsGraphDataDisabled(GraphName, DataName) == false
241 Возвращает bInUse
```

<a id="sym-954381"></a>

## SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 245 · function

```
void SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph(FMenuBuilder & MenuBuilder,FName GraphName) const
```

AST · строки 245–264

```
247 Цикл — for (auto Iter(CachedDatasPerGraph[GraphName].CreateConstIterator()); Iter; ++Iter)
249   Объявляет — const FName& DataName = *Iter;
250   Объявляет — const FText& LabelText = FText::FromString(DataName.ToString());
251   Вызывает MenuBuilder.AddMenuEntry( LabelText, FText::Format(LOCTEXT("FilterByTooltipPrefix", "Filter by {0}"), LabelText), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(const_cast<SVisualLoggerFilters*>(this), &SVisualLoggerFilters::FilterByTypeClicked, GraphName, DataName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SVisualLoggerFilters::IsAssetTypeActionsInUse, GraphName, DataName), FIsActionButtonVisible::CreateLambda([this, LabelText]()->bool{return this->GraphsSearchString.Len() == 0 || LabelText.ToString().Find(this->GraphsSearchString) != INDEX_NONE; })), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-954382"></a>

## SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph::__anone90405140302

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 259 · function

```
bool SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph::__anone90405140302()
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this, LabelText]
259 Возвращает this->GraphsSearchString.Len() == 0 || LabelText.ToString().Find(this->GraphsSearchString) != INDEX_NONE
```

<a id="sym-954383"></a>

## SVisualLoggerFilters::FilterByTypeClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 266 · function

```
void SVisualLoggerFilters::FilterByTypeClicked(FName GraphName,FName DataName)
```

AST · строки 266–272

```
268 Объявляет — const bool bIsGraphDataDisabled = FVisualLoggerFilters::Get().IsGraphDataDisabled(GraphName, DataName);
269 Вызывает FVisualLoggerFilters::Get().DisableGraphData(GraphName, DataName, !bIsGraphDataDisabled)
270 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.Broadcast()
271 Вызывает InvalidateCanvas()
```

<a id="sym-954384"></a>

## SVisualLoggerFilters::IsAssetTypeActionsInUse

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 274 · function

```
bool SVisualLoggerFilters::IsAssetTypeActionsInUse(FName GraphName,FName DataName) const
```

AST · строки 274–277

```
276 Возвращает FVisualLoggerFilters::Get().IsGraphDataDisabled(GraphName, DataName) == false
```

<a id="sym-954385"></a>

## SVisualLoggerFilters::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 279 · function

```
void SVisualLoggerFilters::OnSearchChanged(const FText & Filter)
```

AST · строки 279–283

```
281 Записывает в GraphsSearchString значение Filter.ToString()
282 Вызывает InvalidateCanvas()
```

<a id="sym-954386"></a>

## SVisualLoggerFilters::InvalidateCanvas

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 285 · function

```
void SVisualLoggerFilters::InvalidateCanvas()
```

AST · строки 285–300

```
287 Ветка препроцессора — #if WITH_EDITOR
288   Объявляет — UEditorEngine *EEngine = Cast<UEditorEngine>(GEngine);
289   Если (GIsEditor && EEngine != NULL)
291     Перебор — for (FEditorViewportClient* ViewportClient : EEngine->GetAllViewportClients())
293       Если (ViewportClient)
295         Вызывает ViewportClient->Invalidate()
```

<a id="sym-954387"></a>

## SVisualLoggerFilters::GetCategoryIndex

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 302 · function

```
uint32 SVisualLoggerFilters::GetCategoryIndex(const FString & InFilterName) const
```

AST · строки 302–315

```
304 Объявляет — uint32 CategoryIndex = 0;
305 Перебор — for (auto& CurrentFilter : Filters)
307   Если (CurrentFilter->GetFilterNameAsString() == InFilterName)
309     Возвращает CategoryIndex
311   Операция — CategoryIndex++
314 Возвращает INDEX_NONE
```

<a id="sym-954388"></a>

## SVisualLoggerFilters::AddFilterCategory

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 317 · function

```
void SVisualLoggerFilters::AddFilterCategory(FString InName,ELogVerbosity::Type InVerbosity,bool bMarkAsInUse)
```

AST · строки 317–367

```
319 Объявляет — int32 CharIndex = INDEX_NONE;
320 Если (InName.FindChar('$', CharIndex) == true)
322   Объявляет — TArray<FString> GroupAndName;
323   Вызывает InName.ParseIntoArray(GroupAndName, TEXT("$"), true)
324   Если (ensure(GroupAndName.Num() == 2))
326     Вызывает CachedGraphFilters.FindOrAdd(*GroupAndName[0]).AddUnique(GroupAndName[1])
327     Вызывает CachedDatasPerGraph.FindOrAdd(*GroupAndName[0]).AddUnique(*GroupAndName[1])
330 Иначе
332   Перебор — for (TSharedRef<SVisualLoggerFilterWidget>& CurrentFilter : Filters)
334     Если (CurrentFilter->GetFilterNameAsString() == InName)
336       Завершает вызов без значения
340   Объявляет — const FLinearColor Color = FLogVisualizer::Get().GetColorForCategory(InName);
341   Объявляет — TSharedRef<SVisualLoggerFilterWidget> NewFilter = SNew(SVisualLoggerFilterWidget) .FilterName(*InName) .ColorCategory(Color) .OnFilterChanged(SVisualLoggerFilterWidget::FOnSimpleRequest::CreateRaw(this, &SVisualLoggerFilters::OnFiltersChanged));
347   Вызывает Filters.Add(NewFilter)
348   Операция — FilterBox->AddSlot() .Padding(2, 2) [ NewFilter ]
355 Если (bMarkAsInUse)
357   Объявляет — FVisualLoggerFilters& PresistentFilters = FVisualLoggerFilters::Get();
358   Цикл — for (int32 Index = PresistentFilters.Categories.Num() - 1; Index >= 0; --Index)
360     Объявляет — FCategoryFilter& Category = PresistentFilters.Categories[Index];
361     Если (Category.CategoryName == InName)
363       Записывает в Category.bIsInUse значение true
```

<a id="sym-954389"></a>

## SVisualLoggerFilters::OnFilterCategoryAdded

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 369 · function

```
void SVisualLoggerFilters::OnFilterCategoryAdded(FString InName,ELogVerbosity::Type InVerbosity)
```

AST · строки 369–373

```
371 Вызывает AddFilterCategory(InName, InVerbosity, false)
372 Вызывает GraphsFilterCombo->SetVisibility(CachedGraphFilters.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-954390"></a>

## SVisualLoggerFilters::OnFilterCategoryRemoved

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 375 · function

```
void SVisualLoggerFilters::OnFilterCategoryRemoved(FString InName)
```

AST · строки 375–395

```
377 Объявляет — int32 CharIndex = INDEX_NONE;
378 Если (InName.FindChar('$', CharIndex) == true)
381   Вызывает ensureMsgf(0, TEXT("Removing filter not implemented yet"))
383 Иначе
385   Перебор — for (TSharedRef<SVisualLoggerFilterWidget> CurrentFilter : Filters)
387     Если (CurrentFilter->GetFilterNameAsString() == InName)
389       Вызывает FilterBox->RemoveSlot(CurrentFilter)
390       Вызывает Filters.Remove(CurrentFilter)
391       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-954391"></a>

## SVisualLoggerFilters::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 397 · function

```
void SVisualLoggerFilters::OnFiltersChanged()
```

AST · строки 397–409

```
399 Объявляет — TArray<FString> EnabledFilters;
400 Перебор — for (TSharedRef<SVisualLoggerFilterWidget> CurrentFilter : Filters)
402   Если (CurrentFilter->IsEnabled())
404     Вызывает EnabledFilters.AddUnique(CurrentFilter->GetFilterName().ToString())
408 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.Broadcast()
```

<a id="sym-954392"></a>

## SVisualLoggerFilters::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 411 · function

```
void SVisualLoggerFilters::OnFiltersSearchChanged(const FText & Filter)
```

AST · строки 411–414

```
412 Пустое тело функции.
```

<a id="sym-954393"></a>

## SVisualLoggerFilters::OnItemsSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.cpp, строка 416 · function

```
void SVisualLoggerFilters::OnItemsSelectionChanged(const FVisualLoggerDBRow & ChangedRow,int32 SelectedItemIndex)
```

AST · строки 416–441

```
418 Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> Categories;
419 Объявляет — const TArray<FName>& SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
420 Перебор — for (auto& RowName : SelectedRows)
422   Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
423   Если (DBRow.GetCurrentItemIndex() != INDEX_NONE)
425     Вызывает FVisualLoggerHelpers::GetCategories(DBRow.GetCurrentItem().Entry, Categories)
429 Цикл — for (int32 Index = 0; Index < Filters.Num(); ++Index)
431   Объявляет — SVisualLoggerFilterWidget& Filter = Filters[Index].Get();
432   Вызывает Filter.SetBorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.1f))
433   Перебор — for (const FVisualLoggerCategoryVerbosityPair& Category : Categories)
435     Если (Filter.GetFilterName() == Category.CategoryName)
437       Вызывает Filter.SetBorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.45f))
```

<a id="sym-954394"></a>

## SVisualLoggerFilters::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 25 · function

```
SVisualLoggerFilters::SLATE_BEGIN_ARGS(SVisualLoggerFilters)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-954395"></a>

## SVisualLoggerFilters::~SVisualLoggerFilters

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 28 · prototype

```
SLATE_END_ARGS () SVisualLoggerFilters::~SVisualLoggerFilters()
```

Реализация для этой записи пока не установлена.

<a id="sym-954396"></a>

## SVisualLoggerFilters::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 29 · prototype

```
void SVisualLoggerFilters::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0955.md#sym-954370)

<a id="sym-954397"></a>

## SVisualLoggerFilters::GetCategoryIndex

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 31 · prototype

```
uint32 SVisualLoggerFilters::GetCategoryIndex(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954387)

<a id="sym-954398"></a>

## SVisualLoggerFilters::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 32 · prototype

```
void SVisualLoggerFilters::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954392)

<a id="sym-954399"></a>

## SVisualLoggerFilters::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 33 · prototype

```
void SVisualLoggerFilters::OnSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954385)

<a id="sym-954400"></a>

## SVisualLoggerFilters::GraphSubmenuVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 34 · prototype

```
bool SVisualLoggerFilters::GraphSubmenuVisibility(const FName MenuName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954374)

<a id="sym-954401"></a>

## SVisualLoggerFilters::FilterByTypeClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 35 · prototype

```
void SVisualLoggerFilters::FilterByTypeClicked(FName InGraphName,FName InDataName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954383)

<a id="sym-954402"></a>

## SVisualLoggerFilters::IsAssetTypeActionsInUse

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 36 · prototype

```
bool SVisualLoggerFilters::IsAssetTypeActionsInUse(FName InGraphName,FName InDataName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954384)

<a id="sym-954403"></a>

## SVisualLoggerFilters::InvalidateCanvas

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 37 · prototype

```
void SVisualLoggerFilters::InvalidateCanvas()
```

[Разбор связанной реализации](symbols-0955.md#sym-954386)

<a id="sym-954404"></a>

## SVisualLoggerFilters::GraphFilterCategoryClicked

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 38 · prototype

```
void SVisualLoggerFilters::GraphFilterCategoryClicked(FName MenuCategory)
```

[Разбор связанной реализации](symbols-0955.md#sym-954379)

<a id="sym-954405"></a>

## SVisualLoggerFilters::IsGraphFilterCategoryInUse

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 39 · prototype

```
bool SVisualLoggerFilters::IsGraphFilterCategoryInUse(FName MenuCategory) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954380)

<a id="sym-954406"></a>

## SVisualLoggerFilters::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 40 · prototype

```
void SVisualLoggerFilters::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954391)

<a id="sym-954407"></a>

## SVisualLoggerFilters::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 41 · prototype

```
void SVisualLoggerFilters::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954373)

<a id="sym-954408"></a>

## SVisualLoggerFilters::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 42 · prototype

```
void SVisualLoggerFilters::OnItemSelectionChanged(const struct FVisualLogEntry & EntryItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-954409"></a>

## SVisualLoggerFilters::MakeGraphsFilterMenu

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 44 · prototype

```
TSharedRef<SWidget> SVisualLoggerFilters::MakeGraphsFilterMenu()
```

[Разбор связанной реализации](symbols-0955.md#sym-954377)

<a id="sym-954410"></a>

## SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 45 · prototype

```
void SVisualLoggerFilters::CreateFiltersMenuCategoryForGraph(FMenuBuilder & MenuBuilder,FName MenuCategory) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954381)

<a id="sym-954411"></a>

## SVisualLoggerFilters::HasFilters

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 46 · function

```
bool SVisualLoggerFilters::HasFilters()
```

AST · строки 46–46

```
46 Возвращает Filters.Num() || CachedGraphFilters.Num()
```

<a id="sym-954412"></a>

## SVisualLoggerFilters::AddFilterCategory

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 51 · prototype

```
void SVisualLoggerFilters::AddFilterCategory(FString,ELogVerbosity::Type,bool bMarkAsInUse)
```

[Разбор связанной реализации](symbols-0955.md#sym-954388)

<a id="sym-954413"></a>

## SVisualLoggerFilters::OnFilterCategoryAdded

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 52 · prototype

```
void SVisualLoggerFilters::OnFilterCategoryAdded(FString,ELogVerbosity::Type)
```

[Разбор связанной реализации](symbols-0955.md#sym-954389)

<a id="sym-954414"></a>

## SVisualLoggerFilters::OnFilterCategoryRemoved

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 53 · prototype

```
void SVisualLoggerFilters::OnFilterCategoryRemoved(FString)
```

[Разбор связанной реализации](symbols-0955.md#sym-954390)

<a id="sym-954415"></a>

## SVisualLoggerFilters::OnItemsSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 54 · prototype

```
void SVisualLoggerFilters::OnItemsSelectionChanged(const FVisualLoggerDBRow & ChangedRow,int32 SelectedItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954393)

<a id="sym-954416"></a>

## SVisualLoggerFilters::OnGraphAddedEvent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 56 · prototype

```
void SVisualLoggerFilters::OnGraphAddedEvent(const FName & OwnerName,const FName & GraphName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954375)

<a id="sym-954417"></a>

## SVisualLoggerFilters::OnGraphDataNameAddedEvent

Source/Developer/LogVisualizer/Private/SVisualLoggerFilters.h, строка 57 · prototype

```
void SVisualLoggerFilters::OnGraphDataNameAddedEvent(const FName & OwnerName,const FName & GraphName,const FName & DataName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954376)

<a id="sym-954418"></a>

## SVisualLoggerLogsList::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 31 · function

```
void SVisualLoggerLogsList::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 31–60

```
33 Операция — ChildSlot [ SAssignNew(LogsLinesWidget, SListView<TSharedPtr<FLogEntryItem> >) .ListItemsSource(&CachedLogEntryLines) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SVisualLoggerLogsList::LogEntryLineSelectionChanged) .OnGenerateRow(this, &SVisualLoggerLogsList::LogEntryLinesGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SVisualLoggerTableRow::ColumnId_CategoryLabel) .FillWidth(0.1f) .DefaultLabel(LOCTEXT("VLoggerCategoryLabel", "Category")) + SHeaderRow::Column(SVisualLoggerTableRow::ColumnId_VerbosityLabel) .FillWidth(0.1f) .DefaultLabel(LOCTEXT("VLoggerVerbosityLabel", "Verbosity")) + SHeaderRow::Column(SVisualLoggerTableRow::ColumnId_LogLabel) .FillWidth(0.8f) .DefaultLabel(LOCTEXT("VLoggerLogLabel", "Log")) ) ]
57 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddRaw(this, &SVisualLoggerLogsList::OnItemSelectionChanged)
58 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &SVisualLoggerLogsList::ObjectSelectionChanged)
59 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddRaw(this, &SVisualLoggerLogsList::OnFiltersChanged)
```

<a id="sym-954419"></a>

## SVisualLoggerLogsList::~SVisualLoggerLogsList

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 62 · function

```
SVisualLoggerLogsList::~SVisualLoggerLogsList()
```

AST · строки 62–67

```
64 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
65 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
66 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.RemoveAll(this)
```

<a id="sym-954420"></a>

## SVisualLoggerLogsList::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 69 · function

```
FReply SVisualLoggerLogsList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 69–88

```
71 Если (InKeyEvent.GetKey() == EKeys::C && (InKeyEvent.IsLeftCommandDown() || InKeyEvent.IsLeftControlDown()))
73   Объявляет — FString ClipboardString;
74   Перебор — for (const TSharedPtr<struct FLogEntryItem>& CurrentItem : LogsLinesWidget->GetSelectedItems())
76     Если (CurrentItem->Category.Len() > 0)
77       Обновляет ClipboardString операцией += с CurrentItem->Category + FString(TEXT(" (")) + FString(::ToString(CurrentItem->Verbosity)) + FString(TEXT(") ")) + CurrentItem->Line
78     Иначе
79       Обновляет ClipboardString операцией += с CurrentItem->Line
81     Обновляет ClipboardString операцией += с TEXT("\n")
83   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
84   Возвращает FReply::Handled()
87 Возвращает SVisualLoggerBaseWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-954421"></a>

## SVisualLoggerLogsList::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 90 · function

```
void SVisualLoggerLogsList::OnFiltersChanged()
```

AST · строки 90–94

```
92 Вызывает RegenerateLogEntries()
93 Вызывает LogsLinesWidget->RequestListRefresh()
```

<a id="sym-954422"></a>

## SVisualLoggerLogsList::LogEntryLinesGenerateRow

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 96 · function

```
TSharedRef<ITableRow> SVisualLoggerLogsList::LogEntryLinesGenerateRow(TSharedPtr<FLogEntryItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 96–103

```
98 Возвращает SNew(SVisualLoggerTableRow, OwnerTable, Item) .FilterText_Lambda([] { return GetDefault<ULogVisualizerSettings>()->bSearchInsideLogs ? FText::FromString(FVisualLoggerFilters::Get().GetSearchString()) : FText::GetEmpty(); })
```

<a id="sym-954423"></a>

## SVisualLoggerLogsList::LogEntryLinesGenerateRow::__anon044f504c0102

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 100 · function

```
SVisualLoggerLogsList::LogEntryLinesGenerateRow::__anon044f504c0102
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает GetDefault<ULogVisualizerSettings>()->bSearchInsideLogs ? FText::FromString(FVisualLoggerFilters::Get().GetSearchString()) : FText::GetEmpty()
```

<a id="sym-954424"></a>

## SVisualLoggerLogsList::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 105 · function

```
void SVisualLoggerLogsList::OnFiltersSearchChanged(const FText & Filter)
```

Передаёт управление OnFiltersChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает OnFiltersChanged()
```

<a id="sym-954425"></a>

## SVisualLoggerLogsList::LogEntryLineSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 110 · function

```
void SVisualLoggerLogsList::LogEntryLineSelectionChanged(TSharedPtr<FLogEntryItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 110–120

```
112 Если (SelectedItem.IsValid() == true)
114   Вызывает FLogVisualizer::Get().GetEvents().OnLogLineSelectionChanged.ExecuteIfBound(SelectedItem, SelectedItem->UserData, SelectedItem->TagName)
116 Иначе
118   Вызывает FLogVisualizer::Get().GetEvents().OnLogLineSelectionChanged.ExecuteIfBound(SelectedItem, 0, NAME_None)
```

<a id="sym-954426"></a>

## SVisualLoggerLogsList::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 122 · function

```
void SVisualLoggerLogsList::ObjectSelectionChanged(const TArray<FName> &)
```

AST · строки 122–126

```
124 Вызывает RegenerateLogEntries()
125 Вызывает LogsLinesWidget->RequestListRefresh()
```

<a id="sym-954427"></a>

## SVisualLoggerLogsList::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 128 · function

```
void SVisualLoggerLogsList::ResetData()
```

AST · строки 128–132

```
130 Вызывает CachedLogEntryLines.Reset()
131 Вызывает LogsLinesWidget->RequestListRefresh()
```

<a id="sym-954428"></a>

## SVisualLoggerLogsList::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 134 · function

```
void SVisualLoggerLogsList::OnItemSelectionChanged(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

Передаёт управление RegenerateLogEntries без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает RegenerateLogEntries()
```

<a id="sym-954429"></a>

## SVisualLoggerLogsList::RegenerateLogEntries

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 139 · function

```
void SVisualLoggerLogsList::RegenerateLogEntries()
```

AST · строки 139–178

```
141 Вызывает CachedLogEntryLines.Reset()
143 Объявляет — const TArray<FName> SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
144 Перебор — for (const FName CurrentRow : SelectedRows)
146   Если (FVisualLoggerDatabase::Get().IsRowVisible(CurrentRow) == false)
148     Переходит к следующей итерации — continue;
151   Объявляет — const FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(CurrentRow);
152   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = FVisualLoggerDatabase::Get().GetRowByName(CurrentRow).GetItems();
154   Объявляет — int32 BestItemIndex = INDEX_NONE;
155   Объявляет — double BestDistance = MAX_dbl;
156   Цикл — for (int32 Index = 0; Index < Entries.Num(); Index++)
158     Объявляет — auto& CurrentEntryItem = Entries[Index];
159     Если (DBRow.IsItemVisible(Index) == false)
161       Переходит к следующей итерации — continue;
164     Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> OutCategories;
165     Объявляет — const double CurrentDist = DBRow.GetCurrentItemIndex() == INDEX_NONE ? 0. : FMath::Abs(CurrentEntryItem.Entry.TimeStamp - DBRow.GetCurrentItem().Entry.TimeStamp);
166     Если (CurrentDist < BestDistance)
168       Записывает в BestDistance значение CurrentDist
169       Записывает в BestItemIndex значение Index
173   Если (Entries.IsValidIndex(BestItemIndex))
175     Вызывает GenerateLogs(Entries[BestItemIndex], SelectedRows.Num() > 1)
```

<a id="sym-954430"></a>

## SVisualLoggerLogsList::GenerateLogs

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.cpp, строка 180 · function

```
void SVisualLoggerLogsList::GenerateLogs(const FVisualLogDevice::FVisualLogEntryItem & LogEntry,bool bGenerateHeader)
```

AST · строки 180–251

```
182 Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> OutCategories;
183 Вызывает FVisualLoggerHelpers::GetCategories(LogEntry.Entry, OutCategories)
184 Объявляет — bool bHasDisplayedCategory = false;
185 Перебор — for (const FVisualLoggerCategoryVerbosityPair& CurrentCategory : OutCategories)
187   Если (FVisualLoggerFilters::Get().ShouldDisplayCategory(CurrentCategory.CategoryName, CurrentCategory.Verbosity))
189     Записывает в bHasDisplayedCategory значение true
190     Выходит из ближайшего цикла или switch — break;
194 Если (!bHasDisplayedCategory)
196   Завершает вызов без значения
199 Если (bGenerateHeader)
201   Объявляет — FLogEntryItem EntryItem;
202   Записывает в EntryItem.Category значение FString()
203   Записывает в EntryItem.CategoryColor значение FLinearColor::Black
204   Записывает в EntryItem.Verbosity значение ELogVerbosity::VeryVerbose
205   Записывает в EntryItem.Line значение LogEntry.OwnerName.ToString()
206   Записывает в EntryItem.UserData значение 0
207   Записывает в EntryItem.TagName значение NAME_None
208   Вызывает CachedLogEntryLines.Add(MakeShareable(new FLogEntryItem(EntryItem)))
211 Объявляет — const FVisualLogLine* LogLine = LogEntry.Entry.LogLines.GetData();
212 Объявляет — const bool bSearchInsideLogs = GetDefault<ULogVisualizerSettings>()->bSearchInsideLogs;
213 Цикл — for (int LineIndex = 0; LineIndex < LogEntry.Entry.LogLines.Num(); ++LineIndex, ++LogLine)
215   Если (FVisualLoggerFilters::Get().ShouldDisplayLine(*LogLine, bSearchInsideLogs))
217     Объявляет — FLogEntryItem EntryItem;
218     Записывает в EntryItem.Category значение LogLine->Category.ToString()
219     Записывает в EntryItem.CategoryColor значение FLogVisualizer::Get().GetColorForCategory(LogLine->Category.ToString())
220     Записывает в EntryItem.Verbosity значение LogLine->Verbosity
221     Записывает в EntryItem.Line значение LogLine->Line
222     Записывает в EntryItem.UserData значение LogLine->UserData
223     Записывает в EntryItem.TagName значение LogLine->TagName
225     Вызывает CachedLogEntryLines.Add(MakeShareable(new FLogEntryItem(EntryItem)))
229 Перебор — for (auto& Event : LogEntry.Entry.Events)
231   Если (FVisualLoggerFilters::Get().ShouldDisplayCategoryByString(Event.Name, Event.Verbosity))
233     Объявляет — FLogEntryItem EntryItem;
234     Записывает в EntryItem.Category значение Event.Name
235     Записывает в EntryItem.CategoryColor значение FLogVisualizer::Get().GetColorForCategory(*EntryItem.Category)
236     Записывает в EntryItem.Verbosity значение Event.Verbosity
237     Записывает в EntryItem.Line значение FString::Printf(TEXT("Registered event: '%s' (%d times)%s"), *Event.Name, Event.Counter, Event.EventTags.Num() ? TEXT("\n") : TEXT(""))
238     Перебор — for (auto& EventTag : Event.EventTags)
240       Обновляет EntryItem.Line операцией += с FString::Printf(TEXT("%d times for tag: '%s'\n"), EventTag.Value, *EventTag.Key.ToString())
242     Записывает в EntryItem.UserData значение Event.UserData
243     Записывает в EntryItem.TagName значение Event.TagName
245     Вызывает CachedLogEntryLines.Add(MakeShareable(new FLogEntryItem(EntryItem)))
250 Вызывает LogsLinesWidget->RequestListRefresh()
```

<a id="sym-954431"></a>

## SVisualLoggerLogsList::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 22 · function

```
SVisualLoggerLogsList::SLATE_BEGIN_ARGS(SVisualLoggerLogsList)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-954432"></a>

## SVisualLoggerLogsList::SLATE_END_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 23 · prototype

```
SVisualLoggerLogsList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-954433"></a>

## SVisualLoggerLogsList::~SVisualLoggerLogsList

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 26 · prototype

```
SVisualLoggerLogsList::~SVisualLoggerLogsList()
```

[Разбор связанной реализации](symbols-0955.md#sym-954419)

<a id="sym-954434"></a>

## SVisualLoggerLogsList::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 28 · prototype

```
FReply SVisualLoggerLogsList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954420)

<a id="sym-954435"></a>

## SVisualLoggerLogsList::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 30 · prototype

```
void SVisualLoggerLogsList::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954427)

<a id="sym-954436"></a>

## SVisualLoggerLogsList::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 31 · prototype

```
void SVisualLoggerLogsList::ObjectSelectionChanged(const TArray<FName> & Selection)
```

[Разбор связанной реализации](symbols-0955.md#sym-954426)

<a id="sym-954437"></a>

## SVisualLoggerLogsList::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 32 · prototype

```
void SVisualLoggerLogsList::OnItemSelectionChanged(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954428)

<a id="sym-954438"></a>

## SVisualLoggerLogsList::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 33 · prototype

```
void SVisualLoggerLogsList::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954421)

<a id="sym-954439"></a>

## SVisualLoggerLogsList::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 34 · prototype

```
void SVisualLoggerLogsList::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954424)

<a id="sym-954440"></a>

## SVisualLoggerLogsList::RegenerateLogEntries

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 37 · prototype

```
void SVisualLoggerLogsList::RegenerateLogEntries()
```

[Разбор связанной реализации](symbols-0955.md#sym-954429)

<a id="sym-954441"></a>

## SVisualLoggerLogsList::GenerateLogs

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 38 · prototype

```
void SVisualLoggerLogsList::GenerateLogs(const FVisualLogDevice::FVisualLogEntryItem & EntryItem,bool bGenerateHeader)
```

[Разбор связанной реализации](symbols-0955.md#sym-954430)

<a id="sym-954442"></a>

## SVisualLoggerLogsList::LogEntryLineSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 39 · prototype

```
void SVisualLoggerLogsList::LogEntryLineSelectionChanged(TSharedPtr<FLogEntryItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0955.md#sym-954425)

<a id="sym-954443"></a>

## SVisualLoggerLogsList::LogEntryLinesGenerateRow

Source/Developer/LogVisualizer/Private/SVisualLoggerLogsList.h, строка 40 · prototype

```
TSharedRef<ITableRow> SVisualLoggerLogsList::LogEntryLinesGenerateRow(TSharedPtr<struct FLogEntryItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0955.md#sym-954422)

<a id="sym-954444"></a>

## SVisualLoggerReport::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.cpp, строка 14 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SVisualLoggerReport::Construct(const FArguments & InArgs,TArray<TSharedPtr<class SLogVisualizerTimeline>> & InSelectedItems,TSharedPtr<class SVisualLoggerView> VisualLoggerView)
```

AST · строки 14–72

```
16 Записывает в SelectedItems значение InSelectedItems
17 Вызывает GenerateReportText()
19 Объявляет — TArray< TSharedRef< ITextDecorator > > CustomDecorators;
20 Перебор — for (auto& CurrentEvent : CollectedEvents)
22   Вызывает CustomDecorators.Add(SRichTextBlock::HyperlinkDecorator(CurrentEvent, FSlateHyperlinkRun::FOnClick::CreateLambda( [this, VisualLoggerView](const FSlateHyperlinkRun::FMetadata& Metadata){ VisualLoggerView->SetSearchString(FText::FromString(Metadata[TEXT("id")])); } )))
27 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FLogVisualizerStyle::Get().GetBrush("RichText.Background")).HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SScrollBox) + SScrollBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).VAlign(VAlign_Center).Padding(15, 15) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().MaxWidth(300) [ SNew(SSearchBox) .OnTextChanged( FOnTextChanged::CreateLambda( [this](FText NewText){ InteractiveRichText->SetHighlightText(NewText); })) ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(5.0f) .BorderImage(FAppStyle::Get().GetBrush("BoxShadow")) [ SNew(SBorder).Padding(2.f).HAlign(HAlign_Left) .BorderImage(FLogVisualizerStyle::Get().GetBrush("RichText.Background")) [ SAssignNew(InteractiveRichText, SRichTextBlock) .Text(ReportText) .TextStyle(FLogVisualizerStyle::Get(), "RichText.Text") .DecoratorStyleSet(&FLogVisualizerStyle::Get()) .Justification(ETextJustify::Left) .Margin(FMargin(20)) .Decorators(CustomDecorators) ] ] ] ] ] ]
```

<a id="sym-954445"></a>

## SVisualLoggerReport::Construct::__anon85877b970102

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.cpp, строка 23 · function

```
SVisualLoggerReport::Construct::__anon85877b970102(const FSlateHyperlinkRun::FMetadata& Metadata)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [this, VisualLoggerView]
23 Вызывает VisualLoggerView->SetSearchString(FText::FromString(Metadata[TEXT("id")]))
```

<a id="sym-954446"></a>

## SVisualLoggerReport::Construct::__anon85877b970202

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.cpp, строка 44 · function

```
SVisualLoggerReport::Construct::__anon85877b970202(FText NewText)
```

Лямбда AST · строки 44–46

```
44 Захват лямбды — [this]
45 Вызывает InteractiveRichText->SetHighlightText(NewText)
```

<a id="sym-954447"></a>

## SVisualLoggerReport::~SVisualLoggerReport

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.cpp, строка 75 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SVisualLoggerReport::~SVisualLoggerReport()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-954448"></a>

## SVisualLoggerReport::GenerateReportText

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.cpp, строка 79 · function

```
void SVisualLoggerReport::GenerateReportText()
```

AST · строки 79–184

```
81 Объявляет — FString OutString;
82 Объявляет — TArray<FVisualLogEvent> GlobalEventsStats;
83 Объявляет — TMap<FString, TArray<FString> > EventToObjectsMap;
86 Вызывает OutString.Append(TEXT("<RichText.HeaderText1>Report Details</>\n"))
87 Перебор — for (TSharedPtr<class SLogVisualizerTimeline> LogItem : SelectedItems)
89   Объявляет — TArray<FVisualLogEvent> AllEvents;
91   Перебор — for (const FVisualLogDevice::FVisualLogEntryItem& CurrentEntry : LogItem->GetEntries())
93     Перебор — for (const FVisualLogEvent& Event : CurrentEntry.Entry.Events)
95       Объявляет — int32 Index = AllEvents.Find(FVisualLogEvent(Event));
96       Если (Index != INDEX_NONE)
98         Перебор — for (auto& CurrentEventTag : Event.EventTags)
100           Если (AllEvents[Index].EventTags.Contains(CurrentEventTag.Key))
102             Обновляет AllEvents[Index].EventTags[CurrentEventTag.Key] операцией += с CurrentEventTag.Value
104           Иначе
106             Вызывает AllEvents[Index].EventTags.Add(CurrentEventTag.Key, CurrentEventTag.Value)
109         Операция — AllEvents[Index].Counter++
111       Иначе
113         Вызывает AllEvents.Add(Event)
118   Объявляет — bool bPrintNextLine = false;
120   Если (AllEvents.Num() > 0)
122     Вызывает OutString.Append(FString::Printf(TEXT("    <RichText.HeaderText2>%s</>"), *LogItem->GetName().ToString()))
124   Перебор — for (auto& CurrentEvent : AllEvents)
126     Перебор — for (auto& CurrentEventTag : CurrentEvent.EventTags)
128       Вызывает OutString.Append(FString::Printf(TEXT(" \n        \u2022  <a id=\"%s\" style=\"RichText.Hyperlink\">%s</>  with <RichText.TextBold>%s</> tag occurred    <RichText.TextBold>%d times</>"), *CurrentEvent.Name, *CurrentEvent.Name, *CurrentEventTag.Key.ToString(), CurrentEventTag.Value))
130     Вызывает OutString.Append(FString::Printf(TEXT("\n        \u2022  <a id=\"%s\" style=\"RichText.Hyperlink\">%s</> occurred <RichText.TextBold>%d times</>"), *CurrentEvent.Name, *CurrentEvent.Name, CurrentEvent.Counter))
132     Объявляет — bool bJustAdded = false;
133     Объявляет — int32 Index = GlobalEventsStats.Find(FVisualLogEvent(CurrentEvent));
134     Если (Index != INDEX_NONE)
136       Обновляет GlobalEventsStats[Index].Counter операцией += с CurrentEvent.Counter
137       Вызывает EventToObjectsMap[CurrentEvent.Name].AddUnique(LogItem->GetName().ToString())
139     Иначе
141       Записывает в bJustAdded значение true
142       Вызывает GlobalEventsStats.Add(CurrentEvent)
143       Вызывает EventToObjectsMap.FindOrAdd(CurrentEvent.Name).Add(LogItem->GetName().ToString())
146     Записывает в Index значение GlobalEventsStats.Find(FVisualLogEvent(CurrentEvent))
147     Перебор — for (auto& CurrentEventTag : CurrentEvent.EventTags)
149       Если (!bJustAdded)
151         Обновляет GlobalEventsStats[Index].EventTags.FindOrAdd(CurrentEventTag.Key) операцией += с CurrentEventTag.Value
154       Если (EventToObjectsMap.Contains(CurrentEvent.Name + CurrentEventTag.Key.ToString()))
156         Вызывает EventToObjectsMap[CurrentEvent.Name + CurrentEventTag.Key.ToString()].AddUnique(LogItem->GetName().ToString())
158       Иначе
160         Вызывает EventToObjectsMap.FindOrAdd(CurrentEvent.Name + CurrentEventTag.Key.ToString()).AddUnique(LogItem->GetName().ToString())
163     Вызывает OutString.Append(TEXT("\n"))
165   Вызывает OutString.Append(TEXT("\n"))
168 Вызывает OutString.Append(TEXT("\n\n<RichText.HeaderText1>Report Summary</>\n"))
170 Вызывает CollectedEvents.Reset()
171 Перебор — for (auto& CurrentEvent : GlobalEventsStats)
173   Вызывает CollectedEvents.Add(*CurrentEvent.Name)
174   Вызывает OutString.Append(FString::Printf(TEXT("    <a id=\"%s\" style=\"RichText.Hyperlink\">%s</>  occurred <RichText.TextBold>%d times</> by %d owners (%s)\n"), *CurrentEvent.Name, *CurrentEvent.Name, CurrentEvent.Counter, EventToObjectsMap.Contains(CurrentEvent.Name) ? EventToObjectsMap[CurrentEvent.Name].Num() : 0, *CurrentEvent.UserFriendlyDesc))
175   Перебор — for (auto& CurrentEventTag : CurrentEvent.EventTags)
177     Объявляет — const int32 ObjectsNumber = EventToObjectsMap.Contains(CurrentEvent.Name + CurrentEventTag.Key.ToString()) ? EventToObjectsMap[CurrentEvent.Name + CurrentEventTag.Key.ToString()].Num() : 0;
178     Вызывает OutString.Append(FString::Printf(TEXT("        \u2022  %s to <RichText.TextBold>%s</> tag occurred <RichText.TextBold>%d times</> by %d owners (average %.2f times each)\n"), *CurrentEvent.Name, *CurrentEventTag.Key.ToString(), CurrentEventTag.Value, ObjectsNumber, ObjectsNumber > 0 ? float(CurrentEventTag.Value) / ObjectsNumber : -1))
180   Вызывает OutString.Append(TEXT("\n"))
183 Записывает в ReportText значение FText::FromString(OutString)
```

<a id="sym-954449"></a>

## SVisualLoggerReport::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.h, строка 18 · function

```
SVisualLoggerReport::SLATE_BEGIN_ARGS(SVisualLoggerReport)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-954450"></a>

## SVisualLoggerReport::SLATE_END_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.h, строка 20 · prototype

```
SVisualLoggerReport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-954451"></a>

## SVisualLoggerReport::~SVisualLoggerReport

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.h, строка 24 · prototype

```
SVisualLoggerReport::~SVisualLoggerReport()
```

Реализация для этой записи пока не установлена.

<a id="sym-954452"></a>

## SVisualLoggerReport::GenerateReportText

Source/Developer/LogVisualizer/Private/SVisualLoggerReport.h, строка 27 · prototype

```
void SVisualLoggerReport::GenerateReportText()
```

[Разбор связанной реализации](symbols-0955.md#sym-954448)

<a id="sym-954453"></a>

## SVisualLoggerSectionOverlay::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.cpp, строка 7 · function

```
int32 SVisualLoggerSectionOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 7–12

```
9 Вызывает TimeSliderController->OnPaintSectionView( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, ShouldBeEnabled( bParentEnabled ), bDisplayTickLines.Get(), bDisplayScrubPosition.Get() )
11 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
```

<a id="sym-954454"></a>

## SVisualLoggerSectionOverlay::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.cpp, строка 15 · function

```
FReply SVisualLoggerSectionOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseButtonDown с аргументами *this, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
```

<a id="sym-954455"></a>

## SVisualLoggerSectionOverlay::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.cpp, строка 21 · function

```
FReply SVisualLoggerSectionOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseButtonUp с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TimeSliderController->OnMouseButtonUp( *this, MyGeometry, MouseEvent )
```

<a id="sym-954456"></a>

## SVisualLoggerSectionOverlay::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.cpp, строка 27 · function

```
FReply SVisualLoggerSectionOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseMove с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TimeSliderController->OnMouseMove( *this, MyGeometry, MouseEvent )
```

<a id="sym-954457"></a>

## SVisualLoggerSectionOverlay::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.cpp, строка 33 · function

```
FReply SVisualLoggerSectionOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 33–40

```
35 Если (MouseEvent.IsLeftShiftDown() || MouseEvent.IsLeftControlDown())
37   Возвращает TimeSliderController->OnMouseWheel(*this, MyGeometry, MouseEvent)
39 Возвращает FReply::Unhandled()
```

<a id="sym-954458"></a>

## SVisualLoggerSectionOverlay::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 21 · function

```
SVisualLoggerSectionOverlay::SLATE_BEGIN_ARGS(SVisualLoggerSectionOverlay)
```

AST · строки 21–24

```
22 Инициализирует — : _DisplayTickLines( true ) , _DisplayScrubPosition( false )
24 Пустое тело функции.
```

<a id="sym-954459"></a>

## SVisualLoggerSectionOverlay::SLATE_ATTRIBUTE

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 25 · function

```
SVisualLoggerSectionOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 25–35

```
32 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
33 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
34 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-954460"></a>

## SVisualLoggerSectionOverlay::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 39 · prototype

```
int32 SVisualLoggerSectionOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954453)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-954461"></a>

## SVisualLoggerSectionOverlay::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 40 · prototype

```
FReply SVisualLoggerSectionOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954454)

<a id="sym-954462"></a>

## SVisualLoggerSectionOverlay::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 41 · prototype

```
FReply SVisualLoggerSectionOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954455)

<a id="sym-954463"></a>

## SVisualLoggerSectionOverlay::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 42 · prototype

```
FReply SVisualLoggerSectionOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954456)

<a id="sym-954464"></a>

## SVisualLoggerSectionOverlay::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerSectionOverlay.h, строка 43 · prototype

```
FReply SVisualLoggerSectionOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954457)

<a id="sym-954465"></a>

## FLogStatusItem::FLogStatusItem

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 17 · function

```
FLogStatusItem::FLogStatusItem()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-954466"></a>

## FLogStatusItem::FLogStatusItem

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 18 · function

```
FLogStatusItem::FLogStatusItem(const FString & InItemText)
```

AST · строки 18–18

```
18 Инициализирует — : ItemText(InItemText)
18 Пустое тело функции.
```

<a id="sym-954467"></a>

## FLogStatusItem::FLogStatusItem

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 19 · function

```
FLogStatusItem::FLogStatusItem(const FString & InItemText,const FString & InValueText)
```

AST · строки 19–19

```
19 Инициализирует — : ItemText(InItemText), ValueText(InValueText)
19 Пустое тело функции.
```

<a id="sym-954468"></a>

## SVisualLoggerStatusView::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 22 · function

```
void SVisualLoggerStatusView::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 22–46

```
24 Операция — ChildSlot [ SNew(SBorder) .Padding(1.f) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(StatusItemsView, STreeView<TSharedPtr<FLogStatusItem> >) .TreeItemsSource(&StatusItems) .OnGenerateRow(this, &SVisualLoggerStatusView::HandleGenerateLogStatus) .OnGetChildren(this, &SVisualLoggerStatusView::OnLogStatusGetChildren) .OnExpansionChanged(this, &SVisualLoggerStatusView::OnExpansionChanged) .SelectionMode(ESelectionMode::None) .Visibility(EVisibility::Visible) ] ] ]
44 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &SVisualLoggerStatusView::OnObjectSelectionChanged)
45 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddRaw(this, &SVisualLoggerStatusView::OnItemSelectionChanged)
```

<a id="sym-954469"></a>

## SVisualLoggerStatusView::~SVisualLoggerStatusView

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 48 · function

```
SVisualLoggerStatusView::~SVisualLoggerStatusView()
```

AST · строки 48–52

```
50 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
51 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
```

<a id="sym-954470"></a>

## SVisualLoggerStatusView::OnExpansionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 54 · function

```
void SVisualLoggerStatusView::OnExpansionChanged(TSharedPtr<FLogStatusItem> Item,bool bIsExpanded)
```

AST · строки 54–64

```
56 Если (bIsExpanded)
58   Вызывает ExpandedCategories.AddUnique(Item->ItemText)
60 Иначе
62   Вызывает ExpandedCategories.RemoveSwap(Item->ItemText)
```

<a id="sym-954471"></a>

## GenerateChildren

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 66 · function

```
void GenerateChildren(TSharedPtr<FLogStatusItem> StatusItem,const FVisualLogStatusCategory LogCategory)
```

AST · строки 66–84

```
68 Цикл — for (int32 LineIndex = 0; LineIndex < LogCategory.Data.Num(); LineIndex++)
70   Объявляет — FString KeyDesc, ValueDesc;
71   Объявляет — const bool bHasValue = LogCategory.GetDesc(LineIndex, KeyDesc, ValueDesc);
72   Если (bHasValue)
74     Вызывает StatusItem->Children.Add(MakeShareable(new FLogStatusItem(KeyDesc, ValueDesc)))
78 Перебор — for (const FVisualLogStatusCategory& Child : LogCategory.Children)
80   Объявляет — TSharedPtr<FLogStatusItem> ChildCategory = MakeShareable(new FLogStatusItem(Child.Category));
81   Вызывает StatusItem->Children.Add(ChildCategory)
82   Вызывает GenerateChildren(ChildCategory, Child)
```

<a id="sym-954472"></a>

## SVisualLoggerStatusView::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 86 · function

```
void SVisualLoggerStatusView::ResetData()
```

AST · строки 86–90

```
88 Вызывает StatusItems.Empty()
89 Вызывает StatusItemsView->RequestTreeRefresh()
```

<a id="sym-954473"></a>

## SVisualLoggerStatusView::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 92 · function

```
void SVisualLoggerStatusView::OnObjectSelectionChanged(const TArray<FName> & SelectedItems)
```

AST · строки 92–98

```
94 Если (SelectedItems.Num() == 0)
96   Вызывает ResetData()
```

<a id="sym-954474"></a>

## SVisualLoggerStatusView::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 100 · function

```
void SVisualLoggerStatusView::OnItemSelectionChanged(const FVisualLoggerDBRow & ChangedDBRow,int32 ItemIndex)
```

AST · строки 100–160

```
102 Вызывает StatusItems.Empty()
103 Вызывает StatusItemsView->RequestTreeRefresh()
105 Объявляет — const TArray<FName>& SelectedRows = FVisualLoggerDatabase::Get().GetSelectedRows();
106 Перебор — for (auto RowName : SelectedRows)
108   Объявляет — const FVisualLoggerDBRow& CurrentDBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
109   Если (FVisualLoggerDatabase::Get().IsRowVisible(RowName) == false || CurrentDBRow.GetCurrentItemIndex() == INDEX_NONE)
111     Переходит к следующей итерации — continue;
114   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = CurrentDBRow.GetItems();
140   Вызывает GenerateStatusData(CurrentDBRow.GetCurrentItem(), SelectedRows.Num() > 1)
145 Объявляет — TUniqueFunction<void(TConstArrayView<TSharedPtr<FLogStatusItem>>)> ExpandCategoriesRecursively;
146 Записывает в ExpandCategoriesRecursively значение [&](TConstArrayView< TSharedPtr<FLogStatusItem> > LogStatusItems) { for (const TSharedPtr<FLogStatusItem>& StatusItem : LogStatusItems) { if (ExpandedCategories.Contains(StatusItem->ItemText)) { StatusItemsView->SetItemExpansion(StatusItem, true); ExpandCategoriesRecursively(StatusItem->Children); } } }
158 Вызывает ExpandCategoriesRecursively(StatusItems)
```

<a id="sym-954475"></a>

## SVisualLoggerStatusView::OnItemSelectionChanged::__anon829314fa0102

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 147 · function

```
SVisualLoggerStatusView::OnItemSelectionChanged::__anon829314fa0102(TConstArrayView< TSharedPtr<FLogStatusItem> > LogStatusItems)
```

Лямбда AST · строки 147–156

```
146 Захват лямбды — [&]
148 Перебор — for (const TSharedPtr<FLogStatusItem>& StatusItem : LogStatusItems)
150   Если (ExpandedCategories.Contains(StatusItem->ItemText))
152     Вызывает StatusItemsView->SetItemExpansion(StatusItem, true)
153     Вызывает ExpandCategoriesRecursively(StatusItem->Children)
```

<a id="sym-954476"></a>

## SVisualLoggerStatusView::GenerateStatusData

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 162 · function

```
void SVisualLoggerStatusView::GenerateStatusData(const FVisualLogDevice::FVisualLogEntryItem & LogEntry,bool bAddHeader)
```

AST · строки 162–206

```
164 Если (bAddHeader)
166   Объявляет — FLogStatusItem* HeaderItem = new FLogStatusItem();
167   Записывает в HeaderItem->HeaderText значение FString::Printf(TEXT("%s at WorldTime: %.2lfs"), *LogEntry.OwnerName.ToString(), LogEntry.Entry.WorldTimeStamp)
168   Вызывает StatusItems.Add(MakeShareable(HeaderItem))
170 Иначе
172   Объявляет — FString TimestampDesc = FString::Printf(TEXT("%.2lfs"), LogEntry.Entry.WorldTimeStamp);
173   Вызывает StatusItems.Add(MakeShareable(new FLogStatusItem(LOCTEXT("VisLogTimestamp", "WorldTime").ToString(), TimestampDesc)))
176 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < LogEntry.Entry.Status.Num(); CategoryIndex++)
178   Если (LogEntry.Entry.Status[CategoryIndex].Data.Num() <= 0 && LogEntry.Entry.Status[CategoryIndex].Children.Num() == 0)
180     Переходит к следующей итерации — continue;
183   Объявляет — TSharedRef<FLogStatusItem> StatusItem = MakeShareable(new FLogStatusItem(LogEntry.Entry.Status[CategoryIndex].Category));
184   Цикл — for (int32 LineIndex = 0; LineIndex < LogEntry.Entry.Status[CategoryIndex].Data.Num(); LineIndex++)
186     Объявляет — FString KeyDesc, ValueDesc;
187     Объявляет — const bool bHasValue = LogEntry.Entry.Status[CategoryIndex].GetDesc(LineIndex, KeyDesc, ValueDesc);
188     Если (bHasValue)
190       Объявляет — TSharedPtr< FLogStatusItem > NewItem = MakeShareable(new FLogStatusItem(KeyDesc, ValueDesc));
191       Вызывает StatusItem->Children.Add(NewItem)
195   Перебор — for (const FVisualLogStatusCategory& Child : LogEntry.Entry.Status[CategoryIndex].Children)
197     Объявляет — TSharedPtr<FLogStatusItem> ChildCategory = MakeShareable(new FLogStatusItem(Child.Category));
198     Вызывает StatusItem->Children.Add(ChildCategory)
199     Вызывает GenerateChildren(ChildCategory, Child)
202   Вызывает StatusItems.Add(StatusItem)
205 Вызывает StatusItemsView->RequestTreeRefresh()
```

<a id="sym-954477"></a>

## SVisualLoggerStatusView::OnLogStatusGetChildren

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 208 · function

```
void SVisualLoggerStatusView::OnLogStatusGetChildren(TSharedPtr<FLogStatusItem> InItem,TArray<TSharedPtr<FLogStatusItem>> & OutItems)
```

Выполняет присваивание OutItems из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в OutItems значение InItem->Children
```

<a id="sym-954478"></a>

## SVisualLoggerStatusView::HandleGenerateLogStatus

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.cpp, строка 213 · function

```
TSharedRef<ITableRow> SVisualLoggerStatusView::HandleGenerateLogStatus(TSharedPtr<FLogStatusItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 213–258

```
215 Если (InItem->HeaderText.Len() > 0)
217   Возвращает SNew(STableRow<TSharedPtr<FLogStatusItem> >, OwnerTable) .Style(&FLogVisualizerStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.DarkRow")) [ SNew(STextBlock) .Text(FText::FromString(InItem->HeaderText)) .ColorAndOpacity(FColorList::LightGrey) ]
226 Если (InItem->Children.Num() > 0)
228   Возвращает SNew(STableRow<TSharedPtr<FLogStatusItem> >, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(InItem->ItemText)) ]
235 Объявляет — FString TooltipText = FString::Printf(TEXT("%s: %s"), *InItem->ItemText, *InItem->ValueText);
236 Возвращает SNew(STableRow<TSharedPtr<FLogStatusItem> >, OwnerTable) [ SNew(SBorder) .BorderImage(FLogVisualizerStyle::Get().GetBrush("NoBorder")) .ToolTipText(FText::FromString(TooltipText)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(InItem->ItemText)) .ColorAndOpacity(FColorList::Aquamarine) ] + SHorizontalBox::Slot() .Padding(4.0f, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->ValueText)) ] ] ]
```

<a id="sym-954479"></a>

## SVisualLoggerStatusView::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 20 · function

```
SVisualLoggerStatusView::SLATE_BEGIN_ARGS(SVisualLoggerStatusView)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-954480"></a>

## SVisualLoggerStatusView::SLATE_END_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 21 · prototype

```
SVisualLoggerStatusView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-954481"></a>

## SVisualLoggerStatusView::~SVisualLoggerStatusView

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 23 · prototype

```
SVisualLoggerStatusView::~SVisualLoggerStatusView()
```

[Разбор связанной реализации](symbols-0955.md#sym-954469)

<a id="sym-954482"></a>

## SVisualLoggerStatusView::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 24 · prototype

```
void SVisualLoggerStatusView::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0955.md#sym-954468)

<a id="sym-954483"></a>

## SVisualLoggerStatusView::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 25 · prototype

```
void SVisualLoggerStatusView::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954472)

<a id="sym-954484"></a>

## SVisualLoggerStatusView::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 28 · prototype

```
void SVisualLoggerStatusView::OnObjectSelectionChanged(const TArray<FName> & SelectedRows)
```

[Разбор связанной реализации](symbols-0955.md#sym-954473)

<a id="sym-954485"></a>

## SVisualLoggerStatusView::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 29 · prototype

```
void SVisualLoggerStatusView::OnItemSelectionChanged(const FVisualLoggerDBRow & DBRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954474)

<a id="sym-954486"></a>

## SVisualLoggerStatusView::GenerateStatusData

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 30 · prototype

```
void SVisualLoggerStatusView::GenerateStatusData(const FVisualLogDevice::FVisualLogEntryItem &,bool bAddHeader)
```

[Разбор связанной реализации](symbols-0955.md#sym-954476)

<a id="sym-954487"></a>

## SVisualLoggerStatusView::HandleGenerateLogStatus

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 32 · prototype

```
TSharedRef<ITableRow> SVisualLoggerStatusView::HandleGenerateLogStatus(TSharedPtr<struct FLogStatusItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0955.md#sym-954478)

<a id="sym-954488"></a>

## SVisualLoggerStatusView::OnLogStatusGetChildren

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 33 · prototype

```
void SVisualLoggerStatusView::OnLogStatusGetChildren(TSharedPtr<struct FLogStatusItem> InItem,TArray<TSharedPtr<FLogStatusItem>> & OutItems)
```

[Разбор связанной реализации](symbols-0955.md#sym-954477)

<a id="sym-954489"></a>

## SVisualLoggerStatusView::OnExpansionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerStatusView.h, строка 34 · prototype

```
void SVisualLoggerStatusView::OnExpansionChanged(TSharedPtr<FLogStatusItem> Item,bool)
```

[Разбор связанной реализации](symbols-0955.md#sym-954470)

<a id="sym-954490"></a>

## SVisualLoggerTab::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerTab.h, строка 16 · function

```
bool SVisualLoggerTab::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-954491"></a>

## SVisualLoggerTab::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTab.h, строка 17 · function

```
FReply SVisualLoggerTab::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 17–20

```
19 Возвращает FLogVisualizer::Get().GetEvents().OnKeyboardEvent.Execute(MyGeometry, InKeyEvent)
```

<a id="sym-954492"></a>

## SVisualLoggerTimeSlider::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 9 · function

```
void SVisualLoggerTimeSlider::Construct(const SVisualLoggerTimeSlider::FArguments & InArgs,TSharedRef<FVisualLoggerTimeSliderController> InTimeSliderController)
```

AST · строки 9–13

```
11 Записывает в TimeSliderController значение InTimeSliderController
12 Записывает в bMirrorLabels значение InArgs._MirrorLabels
```

<a id="sym-954493"></a>

## SVisualLoggerTimeSlider::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 15 · function

```
int32 SVisualLoggerTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 15–20

```
17 Объявляет — int32 NewLayer = TimeSliderController->OnPaintTimeSlider( bMirrorLabels, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
19 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-954494"></a>

## SVisualLoggerTimeSlider::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 22 · function

```
FReply SVisualLoggerTimeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseButtonDown с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TimeSliderController->OnMouseButtonDown( *this, MyGeometry, MouseEvent )
```

<a id="sym-954495"></a>

## SVisualLoggerTimeSlider::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 27 · function

```
FReply SVisualLoggerTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseButtonUp с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TimeSliderController->OnMouseButtonUp( *this, MyGeometry, MouseEvent )
```

<a id="sym-954496"></a>

## SVisualLoggerTimeSlider::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 32 · function

```
FReply SVisualLoggerTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseMove с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TimeSliderController->OnMouseMove( *this, MyGeometry, MouseEvent )
```

<a id="sym-954497"></a>

## SVisualLoggerTimeSlider::ComputeDesiredSize

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 37 · function

```
FVector2D SVisualLoggerTimeSlider::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 100, 22. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FVector2D(100, 22)
```

<a id="sym-954498"></a>

## SVisualLoggerTimeSlider::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.cpp, строка 42 · function

```
FReply SVisualLoggerTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseWheel с аргументами  *this, MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TimeSliderController->OnMouseWheel( *this, MyGeometry, MouseEvent )
```

<a id="sym-954499"></a>

## SVisualLoggerTimeSlider::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 18 · function

```
SVisualLoggerTimeSlider::SLATE_BEGIN_ARGS(SVisualLoggerTimeSlider)
```

AST · строки 18–20

```
19 Инициализирует — : _MirrorLabels( false )
20 Пустое тело функции.
```

<a id="sym-954500"></a>

## SVisualLoggerTimeSlider::SLATE_ARGUMENT

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 22 · prototype

```
SVisualLoggerTimeSlider::SLATE_ARGUMENT(bool,MirrorLabels)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If we should mirror the labels on the timeline
```

<a id="sym-954501"></a>

## SVisualLoggerTimeSlider::ComputeDesiredSize

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 35 · prototype

```
FVector2D SVisualLoggerTimeSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954497)

Комментарий исходника

```
SWidget interface
```

<a id="sym-954502"></a>

## SVisualLoggerTimeSlider::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 36 · prototype

```
int32 SVisualLoggerTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954493)

<a id="sym-954503"></a>

## SVisualLoggerTimeSlider::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 37 · prototype

```
FReply SVisualLoggerTimeSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954494)

<a id="sym-954504"></a>

## SVisualLoggerTimeSlider::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 38 · prototype

```
FReply SVisualLoggerTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954495)

<a id="sym-954505"></a>

## SVisualLoggerTimeSlider::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 39 · prototype

```
FReply SVisualLoggerTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954496)

<a id="sym-954506"></a>

## SVisualLoggerTimeSlider::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeSlider.h, строка 40 · prototype

```
FReply SVisualLoggerTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954498)

<a id="sym-954507"></a>

## STimelineLabelAnchor::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 22 · function

```
void STimelineLabelAnchor::Construct(const FArguments & InArgs,TSharedPtr<class SLogVisualizerTimeline> InTimelineOwner)
```

AST · строки 22–26

```
24 Вызывает SMenuAnchor::Construct(InArgs)
25 Записывает в TimelineOwner значение InTimelineOwner
```

<a id="sym-954508"></a>

## STimelineLabelAnchor::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 30 · prototype

```
FReply STimelineLabelAnchor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954509)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-954509"></a>

## STimelineLabelAnchor::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 34 · function

```
FReply STimelineLabelAnchor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 34–42

```
36 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && TimelineOwner.IsValid() && TimelineOwner.Pin()->IsSelected())
38   Вызывает SetIsOpen(!IsOpen())
39   Возвращает FReply::Handled()
41 Возвращает FReply::Unhandled()
```

<a id="sym-954510"></a>

## SLogVisualizerTimeline::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 44 · function

```
FReply SLogVisualizerTimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 44–49

```
46 Вызывает Owner->ChangeSelection(SharedThis(this), MouseEvent)
48 Возвращает FReply::Unhandled()
```

<a id="sym-954511"></a>

## SLogVisualizerTimeline::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 51 · function

```
FReply SLogVisualizerTimeline::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 51–60

```
53 Объявляет — FReply ReturnValue = FReply::Unhandled();
54 Если (IsSelected() == false)
56   Возвращает ReturnValue
59 Возвращает FLogVisualizer::Get().GetEvents().OnKeyboardEvent.Execute(MyGeometry, InKeyEvent)
```

<a id="sym-954512"></a>

## SLogVisualizerTimeline::IsSelected

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 62 · function

```
bool SLogVisualizerTimeline::IsSelected() const
```

AST · строки 62–66

```
65 Возвращает FVisualLoggerDatabase::Get().IsRowSelected(GetName())
```

<a id="sym-954513"></a>

## SLogVisualizerTimeline::UpdateVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 68 · function

```
void SLogVisualizerTimeline::UpdateVisibility()
```

AST · строки 68–97

```
70 Объявляет — const ULogVisualizerSettings* Settings = GetDefault<ULogVisualizerSettings>();
72 Объявляет — const FName RowName = GetName();
73 Если (FVisualLoggerDatabase::Get().ContainsRowByName(RowName))
75   Объявляет — FVisualLoggerDBRow& DataRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
76   Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DataRow.GetItems();
78   Объявляет — const bool bJustIgnore = Settings->bIgnoreTrivialLogs && Entries.Num() <= Settings->TrivialLogsThreshold;
79   Объявляет — const bool bVisibleByOwnerClasses = FVisualLoggerFilters::Get().MatchObjectName(OwnerClassName.ToString());
80   Объявляет — const bool bHiddenBySearchFilter = (SearchFilter.Len() > 0 && OwnerName.ToString().Find(SearchFilter) == INDEX_NONE);
81   Объявляет — const bool bIsCollapsed = bJustIgnore || DataRow.GetNumberOfHiddenItems() == Entries.Num() || bHiddenBySearchFilter;
82   Вызывает DataRow.SetHiddenBySearchFilter(bHiddenBySearchFilter)
83   Объявляет — const bool bIsHidden = bIsCollapsed || !bVisibleByOwnerClasses;
84   Вызывает SetVisibility(bIsHidden ? EVisibility::Collapsed : EVisibility::Visible)
85   Если (bIsCollapsed)
87     Вызывает Owner->SetSelectionState(SharedThis(this), false, false)
90   Вызывает FVisualLoggerDatabase::Get().SetRowVisibility(RowName, !bIsHidden)
92 Иначе
94   Вызывает Owner->SetSelectionState(SharedThis(this), false, false)
95   Вызывает FVisualLoggerDatabase::Get().SetRowVisibility(RowName, false)
```

<a id="sym-954514"></a>

## SLogVisualizerTimeline::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 99 · function

```
void SLogVisualizerTimeline::OnFiltersSearchChanged(const FText & Filter)
```

Передаёт управление OnFiltersChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает OnFiltersChanged()
```

<a id="sym-954515"></a>

## SLogVisualizerTimeline::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 104 · function

```
void SLogVisualizerTimeline::OnFiltersChanged()
```

Передаёт управление UpdateVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает UpdateVisibility()
```

<a id="sym-954516"></a>

## SLogVisualizerTimeline::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 109 · function

```
void SLogVisualizerTimeline::OnSearchChanged(const FText & Filter)
```

AST · строки 109–113

```
111 Записывает в SearchFilter значение Filter.ToString()
112 Вызывает UpdateVisibility()
```

<a id="sym-954517"></a>

## SLogVisualizerTimeline::HandleLogVisualizerSettingChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 115 · function

```
void SLogVisualizerTimeline::HandleLogVisualizerSettingChanged(FName InName)
```

Передаёт управление UpdateVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает UpdateVisibility()
```

<a id="sym-954518"></a>

## SLogVisualizerTimeline::GetEntries

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 120 · function

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & SLogVisualizerTimeline::GetEntries()
```

Границы Ctags · строки 120–124

```
122 Объявляет — FVisualLoggerDBRow& DataRow = FVisualLoggerDatabase::Get().GetRowByName(GetName());
123 Возвращает DataRow.GetItems()
```

<a id="sym-954519"></a>

## SLogVisualizerTimeline::AddEntry

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 126 · function

```
void SLogVisualizerTimeline::AddEntry(const FVisualLogDevice::FVisualLogEntryItem & Entry)
```

Передаёт управление UpdateVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает UpdateVisibility()
```

<a id="sym-954520"></a>

## SLogVisualizerTimeline::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 131 · function

```
void SLogVisualizerTimeline::Construct(const FArguments & InArgs,TSharedPtr<FVisualLoggerTimeSliderController> InTimeSliderController,TSharedPtr<SVisualLoggerTimelinesContainer> InContainer,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName)
```

AST · строки 131–207

```
134 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
136 Записывает в Owner значение InContainer
137 Записывает в OwnerName значение InOwnerName
138 Записывает в OwnerDisplayName значение InOwnerDisplayName
139 Записывает в OwnerClassName значение InOwnerClassName
141 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 4, 0, 0)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda([=] { return FLogVisualizer::Get().GetAnimationOutlinerFillPercentage(); }))) [ SAssignNew(PopupAnchor, STimelineLabelAnchor, SharedThis(this)) .OnGetMenuContent(OnGetMenuContent) [ SNew(SBorder) .HAlign(HAlign_Fill) .Padding(FMargin(0, 0, 4, 0)) .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(this, &SLogVisualizerTimeline::GetBorder) .Padding(FMargin(4, 0, 2, 0)) [ SNew(SVerticalBox) .ToolTip( SNew(SToolTip) .Text(FText::FromName(OwnerName)) ) + SVerticalBox::Slot() .Padding(FMargin(0, 0, 0, 0)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(FText::FromName(OwnerDisplayName)) .ShadowOffset(FVector2D(1.f, 1.f)) ] + SVerticalBox::Slot() .Padding(FMargin(0, 0, 0, 0)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(FText::FromName(OwnerClassName)) .TextStyle(FLogVisualizerStyle::Get(), TEXT("Sequencer.ClassName")) ] ] ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(0, 4, 0, 0)) .HAlign(HAlign_Left) [ SNew(SBox) .Padding(FMargin(0, 0, 0, 0)) .HAlign(HAlign_Left) [ // Search box for searching through the outliner SAssignNew(TimelineBar, SVisualLoggerTimelineBar, InTimeSliderController, SharedThis(this)) ] ] ]
204 Вызывает GetMutableDefault<ULogVisualizerSettings>()->OnSettingChanged().AddRaw(this, &SLogVisualizerTimeline::HandleLogVisualizerSettingChanged)
205 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.AddRaw(this, &SLogVisualizerTimeline::OnNewItemHandler)
206 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &SLogVisualizerTimeline::OnRowSelectionChanged)
```

<a id="sym-954521"></a>

## SLogVisualizerTimeline::Construct::__anona0b095f20102

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 148 · function

```
SLogVisualizerTimeline::Construct::__anona0b095f20102
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [=]
148 Возвращает FLogVisualizer::Get().GetAnimationOutlinerFillPercentage()
```

<a id="sym-954522"></a>

## SLogVisualizerTimeline::~SLogVisualizerTimeline

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 209 · function

```
SLogVisualizerTimeline::~SLogVisualizerTimeline()
```

AST · строки 209–214

```
211 Вызывает GetMutableDefault<ULogVisualizerSettings>()->OnSettingChanged().RemoveAll(this)
212 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.RemoveAll(this)
213 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
```

<a id="sym-954523"></a>

## SLogVisualizerTimeline::OnRowSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 216 · function

```
void SLogVisualizerTimeline::OnRowSelectionChanged(const TArray<FName> & RowNames)
```

AST · строки 216–222

```
218 Если (RowNames.Num() > 0)
220   Объявляет — const FName RowName = RowNames[RowNames.Num() - 1];
```

<a id="sym-954524"></a>

## SLogVisualizerTimeline::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 224 · function

```
void SLogVisualizerTimeline::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

AST · строки 224–231

```
226 Объявляет — const FVisualLogDevice::FVisualLogEntryItem& Entry = BDRow.GetItems()[ItemIndex];
227 Если (GetName() == Entry.OwnerName)
229   Вызывает AddEntry(Entry)
```

<a id="sym-954525"></a>

## SLogVisualizerTimeline::GetBorder

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 233 · function

```
const FSlateBrush * SLogVisualizerTimeline::GetBorder() const
```

AST · строки 233–243

```
235 Если (IsSelected())
237   Возвращает FLogVisualizerStyle::Get().GetBrush("ToolBar.Button.Hovered")
239 Иначе
241   Возвращает FLogVisualizerStyle::Get().GetBrush("ToolBar.Button.Normal")
```

<a id="sym-954526"></a>

## SLogVisualizerTimeline::Goto

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 246 · function

```
void SLogVisualizerTimeline::Goto(float ScrubPosition)
```

AST · строки 246–249

```
247 Пустое тело функции.
```

<a id="sym-954527"></a>

## SLogVisualizerTimeline::GotoNextItem

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 252 · function

```
void SLogVisualizerTimeline::GotoNextItem()
```

AST · строки 252–255

```
254 Вызывает FLogVisualizer::Get().GotoNextItem(GetName())
```

<a id="sym-954528"></a>

## SLogVisualizerTimeline::GotoPreviousItem

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 258 · function

```
void SLogVisualizerTimeline::GotoPreviousItem()
```

AST · строки 258–261

```
260 Вызывает FLogVisualizer::Get().GotoPreviousItem(GetName())
```

<a id="sym-954529"></a>

## SLogVisualizerTimeline::MoveCursorByDistance

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.cpp, строка 264 · function

```
void SLogVisualizerTimeline::MoveCursorByDistance(int32 Distance)
```

AST · строки 264–274

```
266 Если (Distance > 0)
268   Вызывает FLogVisualizer::Get().GotoNextItem(GetName(), FMath::Abs(Distance))
270 Иначе
272   Вызывает FLogVisualizer::Get().GotoPreviousItem(GetName(), FMath::Abs(Distance))
```

<a id="sym-954530"></a>

## SLogVisualizerTimeline::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 27 · function

```
SLogVisualizerTimeline::SLATE_BEGIN_ARGS(SLogVisualizerTimeline)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-954531"></a>

## SLogVisualizerTimeline::SLATE_EVENT

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 28 · prototype

```
SLogVisualizerTimeline::SLATE_EVENT(FOnGetContent,OnGetMenuContent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-954532"></a>

## SLogVisualizerTimeline::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 31 · prototype

```
FReply SLogVisualizerTimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954510)

<a id="sym-954533"></a>

## SLogVisualizerTimeline::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 32 · prototype

```
FReply SLogVisualizerTimeline::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954511)

<a id="sym-954534"></a>

## SLogVisualizerTimeline::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 33 · function

```
bool SLogVisualizerTimeline::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-954535"></a>

## SLogVisualizerTimeline::OnQueryShowFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 35 · function

```
TOptional<bool> SLogVisualizerTimeline::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 35–38

```
37 Возвращает TOptional<bool>(false)
```

<a id="sym-954536"></a>

## SLogVisualizerTimeline::~SLogVisualizerTimeline

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 41 · prototype

```
SLogVisualizerTimeline::~SLogVisualizerTimeline()
```

[Разбор связанной реализации](symbols-0955.md#sym-954522)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-954537"></a>

## SLogVisualizerTimeline::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 42 · prototype

```
void SLogVisualizerTimeline::Construct(const FArguments & InArgs,TSharedPtr<class FVisualLoggerTimeSliderController> InTimeSliderController,TSharedPtr<class SVisualLoggerTimelinesContainer> InContainer,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954520)

<a id="sym-954538"></a>

## SLogVisualizerTimeline::IsSelected

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 44 · prototype

```
bool SLogVisualizerTimeline::IsSelected() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954512)

<a id="sym-954539"></a>

## SLogVisualizerTimeline::GetBorder

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 45 · prototype

```
const FSlateBrush * SLogVisualizerTimeline::GetBorder() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954525)

<a id="sym-954540"></a>

## SLogVisualizerTimeline::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 47 · prototype

```
void SLogVisualizerTimeline::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954515)

<a id="sym-954541"></a>

## SLogVisualizerTimeline::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 48 · prototype

```
void SLogVisualizerTimeline::OnSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954516)

<a id="sym-954542"></a>

## SLogVisualizerTimeline::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 49 · prototype

```
void SLogVisualizerTimeline::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954514)

<a id="sym-954543"></a>

## SLogVisualizerTimeline::UpdateVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 50 · prototype

```
void SLogVisualizerTimeline::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0955.md#sym-954513)

<a id="sym-954544"></a>

## SLogVisualizerTimeline::AddEntry

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 52 · prototype

```
void SLogVisualizerTimeline::AddEntry(const FVisualLogDevice::FVisualLogEntryItem & Entry)
```

[Разбор связанной реализации](symbols-0955.md#sym-954519)

<a id="sym-954545"></a>

## SLogVisualizerTimeline::GetEntries

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 53 · prototype

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & SLogVisualizerTimeline::GetEntries()
```

[Разбор связанной реализации](symbols-0955.md#sym-954518)

<a id="sym-954546"></a>

## SLogVisualizerTimeline::GetName

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 54 · function

```
FName SLogVisualizerTimeline::GetName() const
```

AST · строки 54–54

```
54 Возвращает OwnerName
```

<a id="sym-954547"></a>

## SLogVisualizerTimeline::GetOwnerClassName

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 55 · function

```
FName SLogVisualizerTimeline::GetOwnerClassName() const
```

AST · строки 55–55

```
55 Возвращает OwnerClassName
```

<a id="sym-954548"></a>

## SLogVisualizerTimeline::HandleLogVisualizerSettingChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 56 · prototype

```
void SLogVisualizerTimeline::HandleLogVisualizerSettingChanged(FName Name)
```

[Разбор связанной реализации](symbols-0955.md#sym-954517)

<a id="sym-954549"></a>

## SLogVisualizerTimeline::GetOwner

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 57 · function

```
TSharedPtr<class SVisualLoggerTimelinesContainer> SLogVisualizerTimeline::GetOwner()
```

AST · строки 57–57

```
57 Возвращает Owner
```

<a id="sym-954550"></a>

## SLogVisualizerTimeline::Goto

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 60 · prototype

```
void SLogVisualizerTimeline::Goto(float ScrubPosition)
```

[Разбор связанной реализации](symbols-0955.md#sym-954526)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954551"></a>

## SLogVisualizerTimeline::GotoNextItem

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 62 · prototype

```
void SLogVisualizerTimeline::GotoNextItem()
```

[Разбор связанной реализации](symbols-0955.md#sym-954527)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954552"></a>

## SLogVisualizerTimeline::GotoPreviousItem

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 64 · prototype

```
void SLogVisualizerTimeline::GotoPreviousItem()
```

[Разбор связанной реализации](symbols-0955.md#sym-954528)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954553"></a>

## SLogVisualizerTimeline::MoveCursorByDistance

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 66 · prototype

```
void SLogVisualizerTimeline::MoveCursorByDistance(int32 Distance)
```

[Разбор связанной реализации](symbols-0955.md#sym-954529)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954554"></a>

## SLogVisualizerTimeline::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 69 · prototype

```
void SLogVisualizerTimeline::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954524)

<a id="sym-954555"></a>

## SLogVisualizerTimeline::OnRowSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimeline.h, строка 70 · prototype

```
void SLogVisualizerTimeline::OnRowSelectionChanged(const TArray<FName> & RowNames)
```

[Разбор связанной реализации](symbols-0955.md#sym-954523)

<a id="sym-954556"></a>

## SVisualLoggerTimelineBar::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 14 · function

```
FReply SVisualLoggerTimelineBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 14–34

```
16 Вызывает TimelineOwner.Pin()->OnMouseButtonDown(MyGeometry, MouseEvent)
17 Объявляет — FReply Reply = TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent);
18 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
21 Если (Reply.IsEventHandled() && bHandleLeftMouseButton)
23   Объявляет — FName RowName = TimelineOwner.Pin()->GetName();
24   Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
25   Объявляет — const double ScrubPosition = TimeSliderController->GetTimeSliderArgs().ScrubPosition.Get();
26   Объявляет — const int32 ClosestItem = DBRow.GetClosestItem(ScrubPosition);
27   Объявляет — const auto& Items = DBRow.GetItems();
28   Если (Items.IsValidIndex(ClosestItem))
30     Вызывает TimeSliderController->CommitScrubPosition(Items[ClosestItem].Entry.TimeStamp, false)
33 Возвращает Reply
```

<a id="sym-954557"></a>

## SVisualLoggerTimelineBar::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 36 · function

```
FReply SVisualLoggerTimelineBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 36–57

```
38 Вызывает TimelineOwner.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent)
41 Объявляет — FReply Reply = TimeSliderController->OnMouseButtonUp(*this, MyGeometry, MouseEvent);
42 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
44 Если (Reply.IsEventHandled() && bHandleLeftMouseButton)
46   Объявляет — FName RowName = TimelineOwner.Pin()->GetName();
47   Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
48   Объявляет — const double ScrubPosition = TimeSliderController->GetTimeSliderArgs().ScrubPosition.Get();
49   Объявляет — const int32 ClosestItem = DBRow.GetClosestItem(ScrubPosition);
50   Объявляет — const auto& Items = DBRow.GetItems();
51   Если (Items.IsValidIndex(ClosestItem))
53     Вызывает TimeSliderController->CommitScrubPosition(Items[ClosestItem].Entry.TimeStamp, false)
56 Возвращает Reply
```

<a id="sym-954558"></a>

## SVisualLoggerTimelineBar::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 59 · function

```
FReply SVisualLoggerTimelineBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 59–117

```
61 Объявляет — FName RowName = TimelineOwner.Pin()->GetName();
62 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
64 Объявляет — const double ClosestMouseTime = TimeSliderController->GetTimeAtCursorPosition(MyGeometry, MouseEvent);
66 Объявляет — const int32 NewItemIndex = DBRow.GetClosestItem(ClosestMouseTime);
67 Объявляет — const auto& Items = DBRow.GetItems();
69 Если (NewItemIndex != MouseMoveClosestItemIndex || bToolTipUpdateRequested)
72   Записывает в bToolTipUpdateRequested значение false
73   Записывает в MouseMoveClosestItemIndex значение NewItemIndex
75   Объявляет — FString TooltipBuilder;
76   Если (Items.IsValidIndex(MouseMoveClosestItemIndex))
78     Объявляет — const FVisualLogEntry& CurrentEntry = Items[MouseMoveClosestItemIndex].Entry;
80     Записывает в TooltipBuilder значение FString::Printf(TEXT("Time: %.2lf WorldTime: %.2lf"), CurrentEntry.TimeStamp, CurrentEntry.WorldTimeStamp)
82     Объявляет — int32 DebugShapesWithoutTextCount = 0;
83     Перебор — for (const FVisualLogShapeElement& Shape : CurrentEntry.ElementsToDraw)
85       Если (FVisualLoggerFilters::Get().ShouldDisplayCategory(Shape.Category, Shape.Verbosity))
87         Если (Shape.Description.IsEmpty())
89           Операция — DebugShapesWithoutTextCount++
91         Иначе
93           Обновляет TooltipBuilder операцией += с FString::Printf(TEXT("\n(shape) %s[%s]: %s"), *Shape.Category.ToString(), ::ToString(Shape.Verbosity), *Shape.Description)
98     Если (DebugShapesWithoutTextCount > 0)
100       Обновляет TooltipBuilder операцией += с FString::Printf(TEXT("\n%d shape(s) without description"), DebugShapesWithoutTextCount)
103     Объявляет — const bool bSearchInsideLogs = GetDefault<ULogVisualizerSettings>()->bSearchInsideLogs;
104     Перебор — for (const FVisualLogLine& Line : CurrentEntry.LogLines)
106       Если (FVisualLoggerFilters::Get().ShouldDisplayLine(Line, bSearchInsideLogs))
108         Обновляет TooltipBuilder операцией += с FString::Printf(TEXT("\n(log) %s: %s"), ::ToString(Line.Verbosity), *Line.Line)
113   Вызывает SetToolTipText(FText::AsCultureInvariant(TooltipBuilder))
116 Возвращает TimeSliderController->OnMouseMove(*this, MyGeometry, MouseEvent)
```

<a id="sym-954559"></a>

## SVisualLoggerTimelineBar::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 119 · function

```
FReply SVisualLoggerTimelineBar::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 119–127

```
121 Если (MouseEvent.IsLeftControlDown() || MouseEvent.IsLeftShiftDown())
123   Возвращает TimeSliderController->OnMouseWheel(*this, MyGeometry, MouseEvent)
126 Возвращает FReply::Unhandled()
```

<a id="sym-954560"></a>

## SVisualLoggerTimelineBar::OnMouseButtonDoubleClick

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 129 · function

```
FReply SVisualLoggerTimelineBar::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 129–141

```
131 Объявляет — FName RowName = TimelineOwner.Pin()->GetName();
132 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
133 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
134 Если (World && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
136   Вызывает FLogVisualizer::Get().UpdateCameraPosition(RowName, DBRow.GetCurrentItemIndex())
137   Возвращает FReply::Handled()
140 Возвращает FReply::Unhandled()
```

<a id="sym-954561"></a>

## SVisualLoggerTimelineBar::~SVisualLoggerTimelineBar

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 143 · function

```
SVisualLoggerTimelineBar::~SVisualLoggerTimelineBar()
```

AST · строки 143–146

```
145 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.Remove(OnFiltersChangedDelegateHandle)
```

<a id="sym-954562"></a>

## SVisualLoggerTimelineBar::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 148 · function

```
void SVisualLoggerTimelineBar::Construct(const FArguments & InArgs,TSharedPtr<FVisualLoggerTimeSliderController> InTimeSliderController,TSharedPtr<SLogVisualizerTimeline> InTimelineOwner)
```

AST · строки 148–162

```
150 Записывает в TimeSliderController значение InTimeSliderController
151 Записывает в TimelineOwner значение InTimelineOwner
153 Объявляет — TRange<double> LocalViewRange = TimeSliderController->GetTimeSliderArgs().ViewRange.Get();
155 Записывает в MouseMoveClosestItemIndex значение INDEX_NONE
158 Записывает в OnFiltersChangedDelegateHandle значение FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddSPLambda(this, [&bToolTipUpdateRequested = bToolTipUpdateRequested] { bToolTipUpdateRequested = true; })
```

<a id="sym-954563"></a>

## SVisualLoggerTimelineBar::Construct::__anon73cd4a870102

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 159 · function

```
SVisualLoggerTimelineBar::Construct::__anon73cd4a870102
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&bToolTipUpdateRequested = bToolTipUpdateRequested]
160 Записывает в bToolTipUpdateRequested значение true
```

<a id="sym-954564"></a>

## SVisualLoggerTimelineBar::ComputeDesiredSize

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 164 · function

```
FVector2D SVisualLoggerTimelineBar::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 5000.0f, 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FVector2D(5000.0f, 20.0f)
```

<a id="sym-954565"></a>

## SVisualLoggerTimelineBar::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.cpp, строка 169 · function

```
int32 SVisualLoggerTimelineBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 169–357

```
172 Объявляет — int32 RetLayerId = LayerId;
174 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
175 Вызывает ArrangeChildren(AllottedGeometry, ArrangedChildren)
177 Объявляет — TRange<double> LocalViewRange = TimeSliderController->GetTimeSliderArgs().ViewRange.Get();
178 Объявляет — double LocalScrubPosition = TimeSliderController->GetTimeSliderArgs().ScrubPosition.Get();
180 Объявляет — double ViewRange = LocalViewRange.Size<double>();
181 Объявляет — double PixelsPerInput = ViewRange > 0. ? AllottedGeometry.GetLocalSize().X / ViewRange : 0.;
184 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), FLogVisualizerStyle::Get().GetBrush("Sequencer.SectionArea.Background"), ESlateDrawEffect::None, TimelineOwner.Pin()->IsSelected() ? FLinearColor(.2f, .2f, .2f, 0.5f) : FLinearColor(.1f, .1f, .1f, 0.5f) )
193 Объявляет — const FSlateBrush* FillImage = FLogVisualizerStyle::Get().GetBrush("LogVisualizer.LogBar.EntryDefault");
194 Объявляет — static const FColor CurrentTimeColor(140, 255, 255, 255);
195 Объявляет — static const FColor ErrorTimeColor(255, 0, 0, 255);
196 Объявляет — static const FColor WarningTimeColor(255, 255, 0, 255);
197 Объявляет — static const FColor SelectedBarColor(255, 255, 255, 255);
198 Объявляет — const FSlateBrush* SelectedFillImage = FLogVisualizerStyle::Get().GetBrush("LogVisualizer.LogBar.Selected");
200 Объявляет — const ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
202 Объявляет — TArray<double> ErrorTimes;
203 Объявляет — TArray<double> WarningTimes;
204 Объявляет — int32 EntryIndex = 0;
206 Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(TimelineOwner.Pin()->GetName());
207 Объявляет — auto &Entries = DBRow.GetItems();
208 Цикл с условием — while (EntryIndex < Entries.Num())
210   Объявляет — const FVisualLogEntry& Entry = Entries[EntryIndex].Entry;
211   Если (Entry.TimeStamp < LocalViewRange.GetLowerBoundValue() || Entry.TimeStamp > LocalViewRange.GetUpperBoundValue())
213     Операция — EntryIndex++
214     Переходит к следующей итерации — continue;
217   Если (DBRow.IsItemVisible(EntryIndex)==false)
219     Операция — EntryIndex++
220     Переходит к следующей итерации — continue;
224   Объявляет — const double StartPos = (Entry.TimeStamp - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput - 2;
225   Объявляет — double EndPos = (Entry.TimeStamp - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput + 2;
226   Объявляет — int32 StartIndex = EntryIndex;
227   Объявляет — const bool bSearchInsideLogs = GetDefault<ULogVisualizerSettings>()->bSearchInsideLogs;
228   Цикл — for (; StartIndex < Entries.Num(); ++StartIndex)
230     Объявляет — const FVisualLogEntry& CurrentEntry = Entries[StartIndex].Entry;
231     Если (CurrentEntry.TimeStamp < LocalViewRange.GetLowerBoundValue() || CurrentEntry.TimeStamp > LocalViewRange.GetUpperBoundValue())
233       Выходит из ближайшего цикла или switch — break;
236     Если (DBRow.IsItemVisible(StartIndex) == false)
238       Переходит к следующей итерации — continue;
241     Объявляет — const TArray<FVisualLogLine>& LogLines = CurrentEntry.LogLines;
242     Объявляет — bool bAddedWarning = false;
243     Объявляет — bool bAddedError = false;
244     Перебор — for (const FVisualLogLine& CurrentLine : LogLines)
246       Если (CurrentLine.Verbosity <= ELogVerbosity::Error && !bAddedError && FVisualLoggerFilters::Get().ShouldDisplayLine(CurrentLine, bSearchInsideLogs))
250         Вызывает ErrorTimes.AddUnique(CurrentEntry.TimeStamp)
251         Записывает в bAddedError значение true
253       Иначе
253         Если (CurrentLine.Verbosity == ELogVerbosity::Warning && !bAddedWarning && FVisualLoggerFilters::Get().ShouldDisplayLine(CurrentLine, bSearchInsideLogs))
257           Вызывает WarningTimes.AddUnique(CurrentEntry.TimeStamp)
258           Записывает в bAddedWarning значение true
260       Если (bAddedError && bAddedWarning)
262         Выходит из ближайшего цикла или switch — break;
266     Объявляет — const double CurrentStartPos = (CurrentEntry.TimeStamp - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput - 2;
267     Если (CurrentStartPos > EndPos)
269       Выходит из ближайшего цикла или switch — break;
271     Записывает в EndPos значение (CurrentEntry.TimeStamp - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput + 2
274   Если (EndPos - StartPos > 0)
276     Объявляет — const float BarWidth = (EndPos - StartPos);
277     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId, AllottedGeometry.ToPaintGeometry( FVector2f(BarWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(StartPos, 0.0f))), FillImage, DrawEffects, CurrentTimeColor )
288   Записывает в EntryIndex значение StartIndex
291 Объявляет — constexpr double NoSelectionTime = -1;
292 Объявляет — double SelectedTime = NoSelectionTime;
293 Если (TimelineOwner.Pin()->IsSelected() && DBRow.GetCurrentItemIndex() != INDEX_NONE)
295   Объявляет — const FVisualLogDevice::FVisualLogEntryItem& HighlightedItemEntry = DBRow.GetCurrentItem();
296   Записывает в SelectedTime значение HighlightedItemEntry.Entry.TimeStamp
299 Если (WarningTimes.Num())
301   Операция — RetLayerId++
304 Перебор — for (const double CurrentTime : WarningTimes)
306   Объявляет — const double LinePos = (CurrentTime - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput;
307   Объявляет — const float BoxWidth = SelectedTime == CurrentTime ? 10.f : 6.f;
308   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId, AllottedGeometry.ToPaintGeometry( FVector2f(BoxWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LinePos - (0.5f * BoxWidth), 0.0f))), FillImage, DrawEffects, WarningTimeColor )
320 Если (ErrorTimes.Num())
322   Операция — RetLayerId++
325 Перебор — for (const double CurrentTime : ErrorTimes)
327   Объявляет — const double LinePos = (CurrentTime - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput;
328   Объявляет — const float BoxWidth = SelectedTime == CurrentTime ? 10.f : 6.f;
329   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId, AllottedGeometry.ToPaintGeometry( FVector2f(BoxWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LinePos - (0.5f * BoxWidth), 0.0f))), FillImage, DrawEffects, ErrorTimeColor )
341 Если (SelectedTime != NoSelectionTime)
343   Объявляет — const double LinePos = (SelectedTime - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput;
344   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++RetLayerId, AllottedGeometry.ToPaintGeometry( FVector2f(4, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LinePos - 2, 0.0f))), SelectedFillImage, ESlateDrawEffect::None, SelectedBarColor )
356 Возвращает RetLayerId
```

<a id="sym-954566"></a>

## SVisualLoggerTimelineBar::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 24 · function

```
SVisualLoggerTimelineBar::SLATE_BEGIN_ARGS(SVisualLoggerTimelineBar)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-954567"></a>

## SVisualLoggerTimelineBar::SLATE_END_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 25 · prototype

```
SVisualLoggerTimelineBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-954568"></a>

## SVisualLoggerTimelineBar::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 29 · prototype

```
FReply SVisualLoggerTimelineBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954556)

<a id="sym-954569"></a>

## SVisualLoggerTimelineBar::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 30 · prototype

```
FReply SVisualLoggerTimelineBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954557)

<a id="sym-954570"></a>

## SVisualLoggerTimelineBar::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 31 · prototype

```
FReply SVisualLoggerTimelineBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954558)

<a id="sym-954571"></a>

## SVisualLoggerTimelineBar::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 32 · prototype

```
FReply SVisualLoggerTimelineBar::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954559)

<a id="sym-954572"></a>

## SVisualLoggerTimelineBar::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 34 · function

```
bool SVisualLoggerTimelineBar::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-954573"></a>

## SVisualLoggerTimelineBar::~SVisualLoggerTimelineBar

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 36 · prototype

```
SVisualLoggerTimelineBar::~SVisualLoggerTimelineBar()
```

[Разбор связанной реализации](symbols-0955.md#sym-954561)

<a id="sym-954574"></a>

## SVisualLoggerTimelineBar::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 37 · prototype

```
void SVisualLoggerTimelineBar::Construct(const FArguments & InArgs,TSharedPtr<FVisualLoggerTimeSliderController> InTimeSliderController,TSharedPtr<class SLogVisualizerTimeline> TimelineOwner)
```

[Разбор связанной реализации](symbols-0955.md#sym-954562)

<a id="sym-954575"></a>

## SVisualLoggerTimelineBar::OnPaint

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 38 · prototype

```
int32 SVisualLoggerTimelineBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954565)

<a id="sym-954576"></a>

## SVisualLoggerTimelineBar::ComputeDesiredSize

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelineBar.h, строка 39 · prototype

```
FVector2D SVisualLoggerTimelineBar::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954564)

<a id="sym-954577"></a>

## SVisualLoggerTimelinesContainer::GetRightClickMenuContent

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 16 · function

```
TSharedRef<SWidget> SVisualLoggerTimelinesContainer::GetRightClickMenuContent()
```

AST · строки 16–45

```
18 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
19 Вызывает MenuBuilder.BeginSection("VisualLogReports", LOCTEXT("VisualLogReports", "VisualLog Reports"))
21 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GenerateReport", "Generate  Report"), LOCTEXT("GenerateReportTooltip", "Generate report from Visual Log events."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SVisualLoggerTimelinesContainer::GenerateReport)) )
28 Вызывает MenuBuilder.EndSection()
30 Объявляет — FDisplayMetrics DisplayMetrics;
31 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
33 Объявляет — const FVector2D DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
37 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplaySize.Y * 0.9) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-954578"></a>

## SVisualLoggerTimelinesContainer::SetSelectionState

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 47 · function

```
void SVisualLoggerTimelinesContainer::SetSelectionState(TSharedPtr<SLogVisualizerTimeline> AffectedNode,bool bSelect,bool bDeselectOtherNodes)
```

AST · строки 47–59

```
49 Объявляет — const FName RowName = AffectedNode->GetName();
50 Объявляет — const bool bIsSelected = FVisualLoggerDatabase::Get().IsRowSelected(RowName);
51 Если (bSelect && (!bIsSelected || bDeselectOtherNodes))
53   Вызывает FVisualLoggerDatabase::Get().SelectRow(RowName, bDeselectOtherNodes)
55 Иначе
55   Если (!bSelect && bIsSelected && AffectedNode.IsValid())
57     Вызывает FVisualLoggerDatabase::Get().DeselectRow(RowName)
```

<a id="sym-954579"></a>

## SVisualLoggerTimelinesContainer::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 62 · function

```
void SVisualLoggerTimelinesContainer::OnObjectSelectionChanged(const TArray<FName> & RowNames)
```

AST · строки 62–77

```
64 Вызывает CachedSelectedTimelines.Reset()
65 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
67   Если (RowNames.Find(Timeline->GetName()) != INDEX_NONE)
69     Вызывает CachedSelectedTimelines.Add(Timeline)
73 Если (CachedSelectedTimelines.Num() >= 1)
75   Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(CachedSelectedTimelines[CachedSelectedTimelines.Num()-1].Get()), EFocusCause::Navigation)
```

<a id="sym-954580"></a>

## SVisualLoggerTimelinesContainer::IsNodeSelected

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 79 · function

```
bool SVisualLoggerTimelinesContainer::IsNodeSelected(TSharedPtr<SLogVisualizerTimeline> Node) const
```

AST · строки 79–82

```
81 Возвращает FVisualLoggerDatabase::Get().IsRowSelected(Node->GetName())
```

<a id="sym-954581"></a>

## SVisualLoggerTimelinesContainer::ChangeSelection

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 84 · function

```
void SVisualLoggerTimelinesContainer::ChangeSelection(TSharedPtr<SLogVisualizerTimeline> InTimeline,const FPointerEvent & MouseEvent)
```

AST · строки 84–130

```
86 Если (MouseEvent.IsLeftShiftDown() == false)
88   Если (MouseEvent.IsLeftControlDown())
90     Вызывает SetSelectionState(InTimeline, !InTimeline->IsSelected(), false)
92   Иначе
94     Вызывает SetSelectionState(InTimeline, true, true)
97 Иначе
99   Если (CachedSelectedTimelines.Num() == 0 && TimelineItems.Num())
101     Вызывает SetSelectionState(TimelineItems[0], true, true)
104   Объявляет — TSharedPtr<SLogVisualizerTimeline> LastSelected = CachedSelectedTimelines.Num() ? CachedSelectedTimelines[CachedSelectedTimelines.Num() - 1] : nullptr;
105   Если (LastSelected.IsValid())
107     Объявляет — bool bStartedSelection = false;
108     Перебор — for (TSharedPtr<SLogVisualizerTimeline>& TimelineItem : TimelineItems)
110       Если (TimelineItem == LastSelected || InTimeline == TimelineItem)
112         Если (!bStartedSelection)
114           Записывает в bStartedSelection значение true
116         Иначе
118           Записывает в bStartedSelection значение false
119           Выходит из ближайшего цикла или switch — break;
122       Если (bStartedSelection)
124         Вызывает SetSelectionState(TimelineItem, true, false)
128   Вызывает SetSelectionState(InTimeline, true, false)
```

<a id="sym-954582"></a>

## SVisualLoggerTimelinesContainer::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 132 · function

```
FReply SVisualLoggerTimelinesContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 132–139

```
134 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
136   Возвращает TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
138 Возвращает FReply::Unhandled()
```

<a id="sym-954583"></a>

## SVisualLoggerTimelinesContainer::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 141 · function

```
FReply SVisualLoggerTimelinesContainer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 141–148

```
143 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
145   Возвращает TimeSliderController->OnMouseButtonUp(*this, MyGeometry, MouseEvent)
147 Возвращает FReply::Unhandled()
```

<a id="sym-954584"></a>

## SVisualLoggerTimelinesContainer::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 150 · function

```
FReply SVisualLoggerTimelinesContainer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 150–157

```
152 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
154   Возвращает TimeSliderController->OnMouseMove(*this, MyGeometry, MouseEvent)
156 Возвращает FReply::Unhandled()
```

<a id="sym-954585"></a>

## SVisualLoggerTimelinesContainer::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 159 · function

```
FReply SVisualLoggerTimelinesContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 159–245

```
161 Если (InKeyEvent.GetKey() == EKeys::A && InKeyEvent.IsLeftControlDown())
163   Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
165     Вызывает SetSelectionState(Timeline, true, false)
168   Возвращает FReply::Handled()
170 Иначе
170   Если (InKeyEvent.GetKey() == EKeys::Platform_Delete && CachedSelectedTimelines.Num() > 0)
172     Объявляет — TWeakPtr<SLogVisualizerTimeline> NotSelectedOne;
173     Перебор — for (TSharedPtr<SLogVisualizerTimeline>& CurrentNode : CachedSelectedTimelines)
175       Объявляет — TSharedPtr<SLogVisualizerTimeline> LastSelected = CachedSelectedTimelines[CachedSelectedTimelines.Num() - 1];
176       Объявляет — bool bFoundSelectedOne = false;
178       Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
180         Если (IsNodeSelected(Timeline) == false)
182           Записывает в NotSelectedOne значение Timeline
184         Если (LastSelected == Timeline)
186           Если (bFoundSelectedOne && NotSelectedOne.IsValid())
188             Выходит из ближайшего цикла или switch — break;
190           Записывает в bFoundSelectedOne значение true
193       Вызывает FVisualLoggerDatabase::Get().RemoveRow(CurrentNode->GetName())
194       Вызывает TimelineItems.Remove(CurrentNode)
195       Вызывает ContainingBorder->RemoveSlot(CurrentNode.ToSharedRef())
198     Если (NotSelectedOne.IsValid())
200       Вызывает SetSelectionState(NotSelectedOne.Pin(), true, true)
203     Возвращает FReply::Handled()
205   Иначе
205     Если (InKeyEvent.GetKey() == EKeys::Up || InKeyEvent.GetKey() == EKeys::Down)
207       Объявляет — TSharedPtr<SLogVisualizerTimeline> PreviousTimeline;
208       Объявляет — TSharedPtr<SLogVisualizerTimeline> LastSelected = CachedSelectedTimelines[CachedSelectedTimelines.Num() - 1];
209       Цикл — for (int32 Index = 0; Index < TimelineItems.Num(); ++Index)
211         Объявляет — auto& CurrentItem = TimelineItems[Index];
212         Если (LastSelected == CurrentItem)
214           Если (InKeyEvent.GetKey() == EKeys::Up && PreviousTimeline.IsValid())
216             Вызывает SetSelectionState(PreviousTimeline, true, true)
218           Иначе
218             Если (InKeyEvent.GetKey() == EKeys::Down)
221               Если (TimelineItems.IsValidIndex(Index + 1))
223                 Цикл — for (int32 i = Index + 1; i < TimelineItems.Num(); ++i)
225                   Если (TimelineItems[i]->GetVisibility() == EVisibility::Visible)
227                     Вызывает SetSelectionState(TimelineItems[i], true, true)
228                     Выходит из ближайшего цикла или switch — break;
233           Выходит из ближайшего цикла или switch — break;
236         Если (CurrentItem->GetVisibility() == EVisibility::Visible)
238           Записывает в PreviousTimeline значение CurrentItem
241       Возвращает FReply::Handled()
244 Возвращает FReply::Unhandled()
```

<a id="sym-954586"></a>

## SVisualLoggerTimelinesContainer::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 247 · function

```
void SVisualLoggerTimelinesContainer::ResetData()
```

AST · строки 247–266

```
249 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
251   Вызывает ContainingBorder->RemoveSlot(Timeline.ToSharedRef())
252   Вызывает Timeline.Reset()
254 Вызывает TimelineItems.Reset()
256 Перебор — for (auto& CurrentItem : CachedSelectedTimelines)
258   Вызывает CurrentItem.Reset()
260 Вызывает CachedSelectedTimelines.Reset()
262 Записывает в CachedMinTime значение MAX_dbl
263 Записывает в CachedMaxTime значение 0.
264 Вызывает TimeSliderController->SetClampRange(0, 5)
265 Вызывает TimeSliderController->SetTimeRange(0, 5)
```

<a id="sym-954587"></a>

## SVisualLoggerTimelinesContainer::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 268 · function

```
void SVisualLoggerTimelinesContainer::Construct(const FArguments & InArgs,TSharedRef<SVisualLoggerView> InVisualLoggerView,TSharedRef<FVisualLoggerTimeSliderController> InTimeSliderController)
```

AST · строки 268–291

```
270 Записывает в TimeSliderController значение InTimeSliderController
271 Записывает в VisualLoggerView значение InVisualLoggerView
273 Операция — ChildSlot [ SNew(SBorder) .Padding(0) .VAlign(VAlign_Top) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ContainingBorder, SVerticalBox) ] ]
284 Записывает в CachedMinTime значение MAX_dbl
285 Записывает в CachedMaxTime значение 0.
287 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewRow.AddRaw(this, &SVisualLoggerTimelinesContainer::OnNewRowHandler)
288 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.AddRaw(this, &SVisualLoggerTimelinesContainer::OnNewItemHandler)
289 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &SVisualLoggerTimelinesContainer::OnObjectSelectionChanged)
290 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowChangedVisibility.AddRaw(this, &SVisualLoggerTimelinesContainer::OnRowChangedVisibility)
```

<a id="sym-954588"></a>

## SVisualLoggerTimelinesContainer::~SVisualLoggerTimelinesContainer

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 293 · function

```
SVisualLoggerTimelinesContainer::~SVisualLoggerTimelinesContainer()
```

AST · строки 293–299

```
295 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewRow.RemoveAll(this)
296 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnNewItem.RemoveAll(this)
297 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
298 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowChangedVisibility.RemoveAll(this)
```

<a id="sym-954589"></a>

## SVisualLoggerTimelinesContainer::OnNewRowHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 301 · function

```
void SVisualLoggerTimelinesContainer::OnNewRowHandler(const FVisualLoggerDBRow & DBRow)
```

AST · строки 301–314

```
303 Объявляет — TSharedPtr<SLogVisualizerTimeline> NewTimeline;
305 Операция — ContainingBorder->AddSlot() [ SAssignNew(NewTimeline, SLogVisualizerTimeline, TimeSliderController, SharedThis(this), DBRow.GetOwnerName(), DBRow.GetOwnerDisplayName(), DBRow.GetOwnerClassName()) .OnGetMenuContent(this, &SVisualLoggerTimelinesContainer::GetRightClickMenuContent) ]
311 Вызывает TimelineItems.Add(NewTimeline.ToSharedRef())
313 Вызывает NewTimeline->OnSearchChanged(CurrentSearchText)
```

<a id="sym-954590"></a>

## SVisualLoggerTimelinesContainer::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 316 · function

```
void SVisualLoggerTimelinesContainer::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

AST · строки 316–328

```
318 Объявляет — const FVisualLogDevice::FVisualLogEntryItem& Entry = BDRow.GetItems()[ItemIndex];
319 Записывает в CachedMinTime значение CachedMinTime < Entry.Entry.TimeStamp ? CachedMinTime : Entry.Entry.TimeStamp
320 Записывает в CachedMaxTime значение CachedMaxTime > Entry.Entry.TimeStamp ? CachedMaxTime : Entry.Entry.TimeStamp
322 Объявляет — TRange<double> LocalViewRange = TimeSliderController->GetTimeSliderArgs().ViewRange.Get();
323 Объявляет — TRange<double> ClampRange = TimeSliderController->GetTimeSliderArgs().ClampRange.Get();
324 Объявляет — double ZoomLevel = LocalViewRange.Size<double>() / ClampRange.Size<double>();
326 Записывает в TimeSliderController->GetTimeSliderArgs().ClampRange значение TRange<double>(CachedMinTime, CachedMaxTime + 0.1)
327 Записывает в TimeSliderController->GetTimeSliderArgs().ViewRange значение TimeSliderController->GetTimeSliderArgs().ClampRange
```

<a id="sym-954591"></a>

## SVisualLoggerTimelinesContainer::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 330 · function

```
void SVisualLoggerTimelinesContainer::OnSearchChanged(const FText & Filter)
```

AST · строки 330–337

```
332 Записывает в CurrentSearchText значение Filter
333 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
335   Вызывает Timeline->OnSearchChanged(Filter)
```

<a id="sym-954592"></a>

## SVisualLoggerTimelinesContainer::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 339 · function

```
void SVisualLoggerTimelinesContainer::OnFiltersChanged()
```

AST · строки 339–345

```
341 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
343   Вызывает Timeline->OnFiltersChanged()
```

<a id="sym-954593"></a>

## SVisualLoggerTimelinesContainer::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 347 · function

```
void SVisualLoggerTimelinesContainer::OnFiltersSearchChanged(const FText & Filter)
```

AST · строки 347–353

```
349 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
351   Вызывает Timeline->OnFiltersSearchChanged(Filter)
```

<a id="sym-954594"></a>

## SVisualLoggerTimelinesContainer::GenerateReport

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 355 · function

```
void SVisualLoggerTimelinesContainer::GenerateReport()
```

AST · строки 355–365

```
357 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .ClientSize(FVector2f(720.f, 768.f)) .Title(NSLOCTEXT("LogVisualizerReport", "WindowTitle", "Log Visualizer Report")) [ SNew(SVisualLoggerReport, CachedSelectedTimelines, VisualLoggerView) ];
364 Вызывает FSlateApplication::Get().AddWindow(NewWindow)
```

<a id="sym-954595"></a>

## SVisualLoggerTimelinesContainer::OnRowChangedVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.cpp, строка 368 · function

```
void SVisualLoggerTimelinesContainer::OnRowChangedVisibility(const FName & InName)
```

AST · строки 368–379

```
370 Перебор — for (TSharedPtr<SLogVisualizerTimeline>& Timeline : TimelineItems)
372   Если (InName == Timeline->GetName())
374     Вызывает Timeline->SetVisibility(FVisualLoggerDatabase::Get().IsRowVisible(InName) ? EVisibility::Visible : EVisibility::Collapsed)
375     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-954596"></a>

## SVisualLoggerTimelinesContainer::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 23 · function

```
SVisualLoggerTimelinesContainer::SLATE_BEGIN_ARGS(SVisualLoggerTimelinesContainer)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-954597"></a>

## SVisualLoggerTimelinesContainer::~SVisualLoggerTimelinesContainer

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 26 · prototype

```
SLATE_END_ARGS () SVisualLoggerTimelinesContainer::~SVisualLoggerTimelinesContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-954598"></a>

## SVisualLoggerTimelinesContainer::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 28 · prototype

```
FReply SVisualLoggerTimelinesContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954582)

<a id="sym-954599"></a>

## SVisualLoggerTimelinesContainer::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 29 · prototype

```
FReply SVisualLoggerTimelinesContainer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954583)

<a id="sym-954600"></a>

## SVisualLoggerTimelinesContainer::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 30 · prototype

```
FReply SVisualLoggerTimelinesContainer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954584)

<a id="sym-954601"></a>

## SVisualLoggerTimelinesContainer::OnKeyDown

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 31 · prototype

```
FReply SVisualLoggerTimelinesContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954585)

<a id="sym-954602"></a>

## SVisualLoggerTimelinesContainer::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 34 · prototype

```
void SVisualLoggerTimelinesContainer::Construct(const FArguments & InArgs,TSharedRef<SVisualLoggerView>,TSharedRef<FVisualLoggerTimeSliderController> TimeSliderController)
```

[Разбор связанной реализации](symbols-0955.md#sym-954587)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-954603"></a>

## SVisualLoggerTimelinesContainer::GetRightClickMenuContent

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 35 · prototype

```
TSharedRef<SWidget> SVisualLoggerTimelinesContainer::GetRightClickMenuContent()
```

[Разбор связанной реализации](symbols-0955.md#sym-954577)

<a id="sym-954604"></a>

## SVisualLoggerTimelinesContainer::OnTimelineSelected

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 37 · prototype

```
void SVisualLoggerTimelinesContainer::OnTimelineSelected(TSharedPtr<STimelinesBar> Widget)
```

Реализация для этой записи пока не установлена.

<a id="sym-954605"></a>

## SVisualLoggerTimelinesContainer::ChangeSelection

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 38 · prototype

```
void SVisualLoggerTimelinesContainer::ChangeSelection(TSharedPtr<SLogVisualizerTimeline>,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954581)

<a id="sym-954606"></a>

## SVisualLoggerTimelinesContainer::SupportsKeyboardFocus

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 39 · function

```
bool SVisualLoggerTimelinesContainer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-954607"></a>

## SVisualLoggerTimelinesContainer::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 41 · prototype

```
void SVisualLoggerTimelinesContainer::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954592)

<a id="sym-954608"></a>

## SVisualLoggerTimelinesContainer::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 42 · prototype

```
void SVisualLoggerTimelinesContainer::OnSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954591)

<a id="sym-954609"></a>

## SVisualLoggerTimelinesContainer::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 43 · prototype

```
void SVisualLoggerTimelinesContainer::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954593)

<a id="sym-954610"></a>

## SVisualLoggerTimelinesContainer::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 45 · prototype

```
void SVisualLoggerTimelinesContainer::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954586)

<a id="sym-954611"></a>

## SVisualLoggerTimelinesContainer::GenerateReport

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 47 · prototype

```
void SVisualLoggerTimelinesContainer::GenerateReport()
```

[Разбор связанной реализации](symbols-0955.md#sym-954594)

<a id="sym-954612"></a>

## SVisualLoggerTimelinesContainer::SetSelectionState

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 56 · prototype

```
void SVisualLoggerTimelinesContainer::SetSelectionState(TSharedPtr<SLogVisualizerTimeline> AffectedNode,bool bSelect,bool bDeselectOtherNodes=true)
```

[Разбор связанной реализации](symbols-0955.md#sym-954578)

Комментарий исходника

```
Selects a node in the tree

@param AffectedNode			The node to select
@param bSelect				Whether or not to select
@param bDeselectOtherNodes	Whether or not to deselect all other nodes
```

<a id="sym-954613"></a>

## SVisualLoggerTimelinesContainer::GetSelectedNodes

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 61 · function

```
const TArray<TSharedPtr<SLogVisualizerTimeline>> & SVisualLoggerTimelinesContainer::GetSelectedNodes() const
```

Границы Ctags · строки 61–61

```
61 Возвращает CachedSelectedTimelines
```

<a id="sym-954614"></a>

## SVisualLoggerTimelinesContainer::GetAllNodes

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 63 · function

```
const TArray<TSharedPtr<SLogVisualizerTimeline>> & SVisualLoggerTimelinesContainer::GetAllNodes() const
```

Границы Ctags · строки 63–63

```
63 Возвращает TimelineItems
```

<a id="sym-954615"></a>

## SVisualLoggerTimelinesContainer::IsNodeSelected

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 71 · prototype

```
bool SVisualLoggerTimelinesContainer::IsNodeSelected(TSharedPtr<SLogVisualizerTimeline> Node) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954580)

Комментарий исходника

```
Returns whether or not a node is selected

@param Node	The node to check for selection
@return true if the node is selected
```

<a id="sym-954616"></a>

## SVisualLoggerTimelinesContainer::OnNewRowHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 74 · prototype

```
void SVisualLoggerTimelinesContainer::OnNewRowHandler(const FVisualLoggerDBRow & DBRow)
```

[Разбор связанной реализации](symbols-0955.md#sym-954589)

<a id="sym-954617"></a>

## SVisualLoggerTimelinesContainer::OnNewItemHandler

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 75 · prototype

```
void SVisualLoggerTimelinesContainer::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954590)

<a id="sym-954618"></a>

## SVisualLoggerTimelinesContainer::OnObjectSelectionChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 76 · prototype

```
void SVisualLoggerTimelinesContainer::OnObjectSelectionChanged(const TArray<FName> & RowNames)
```

[Разбор связанной реализации](symbols-0955.md#sym-954579)

<a id="sym-954619"></a>

## SVisualLoggerTimelinesContainer::OnRowChangedVisibility

Source/Developer/LogVisualizer/Private/SVisualLoggerTimelinesContainer.h, строка 77 · prototype

```
void SVisualLoggerTimelinesContainer::OnRowChangedVisibility(const FName &)
```

[Разбор связанной реализации](symbols-0955.md#sym-954595)

<a id="sym-954620"></a>

## SVisualLoggerToolbar::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.cpp, строка 19 · function

```
void SVisualLoggerToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 19–25

```
21 Операция — ChildSlot [ MakeToolbar(InCommandList) ]
```

<a id="sym-954621"></a>

## SVisualLoggerToolbar::MakeToolbar

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.cpp, строка 30 · function

```
TSharedRef<SWidget> SVisualLoggerToolbar::MakeToolbar(const TSharedRef<FUICommandList> & CommandList)
```

AST · строки 30–58

```
32 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None);
34 Вызывает ToolBarBuilder.BeginSection("Debugger")
36 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().StartRecording, NAME_None, LOCTEXT("StartLogger", "Start"), LOCTEXT("StartDebuggerTooltip", "Starts recording and collecting visual logs"), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Record")))
37 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().StopRecording, NAME_None, LOCTEXT("StopLogger", "Stop"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Stop")))
38 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().Pause, NAME_None, LOCTEXT("PauseLogger", "Pause"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Pause")))
39 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().Resume, NAME_None, LOCTEXT("ResumeLogger", "Resume"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Resume")))
41 Вызывает ToolBarBuilder.AddSeparator()
42 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().LoadFromVLog, NAME_None, LOCTEXT("Load", "Load"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Load")))
43 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().SaveToVLog, NAME_None, LOCTEXT("SaveLogs", "Save"), LOCTEXT("SaveLogsTooltip", "Save selected logs/rows to file."), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Save")))
44 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().SaveAllToVLog, NAME_None, LOCTEXT("SaveAllLogs", "Save All"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.SaveAll")))
46 Вызывает ToolBarBuilder.AddSeparator()
47 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().FreeCamera, NAME_None, LOCTEXT("FreeCamera", "Camera"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Camera")))
48 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().ResetData, NAME_None, LOCTEXT("ResetData", "Clear"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Remove")))
49 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().ToggleGraphs, NAME_None, LOCTEXT("ToggleGraphs", "Graphs"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), TEXT("Toolbar.Graphs")))
50 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().Refresh, NAME_None, LOCTEXT("ForceRefresh", "Refresh"), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"))
51 Вызывает ToolBarBuilder.AddToolBarButton(FVisualLoggerCommands::Get().AutoScroll, NAME_None, LOCTEXT("AutoScroll", "Auto-Scroll"), TAttribute<FText>(), FSlateIcon(FLogVisualizerStyle::Get().GetStyleSetName(), "Toolbar.AutoScroll"))
53 Вызывает ToolBarBuilder.AddSeparator()
54 Вызывает ToolBarBuilder.AddToolBarWidget(MakeClippingDistanceWidget(), LOCTEXT("FarClippingDistance", "Far Clipping Distance"), /*InTutorialHighlightName = */NAME_None, /*bInSearchable = */true, LOCTEXT("FarClipDistanceTooltip", "Max distance after which visual log items will stop being rendered (ignored if <=0). This can help performance/visibility in situations where lots of visual logs are displayed on screen."))
57 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-954622"></a>

## SVisualLoggerToolbar::MakeClippingDistanceWidget

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.cpp, строка 60 · function

```
TSharedRef<SWidget> SVisualLoggerToolbar::MakeClippingDistanceWidget()
```

AST · строки 60–84

```
62 Возвращает SNew(SSpinBox<double>) .MinValue(0.0) .Delta(10.0f) .MinDesiredWidth(70.0f) .Justification(ETextJustify::Center) .Value_Lambda([]() { AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(FLogVisualizer::Get().GetWorld())); if (ensure(HelperActor != nullptr)) { return HelperActor->GetFarClippingDistance(); } return 0.0; }) .OnValueChanged_Lambda([](double Value) { AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(FLogVisualizer::Get().GetWorld())); if (ensure(HelperActor != nullptr)) { HelperActor->SetFarClippingDistance(Value); } })
```

<a id="sym-954623"></a>

## SVisualLoggerToolbar::MakeClippingDistanceWidget::__anon39137fee0102

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.cpp, строка 68 · function

```
SVisualLoggerToolbar::MakeClippingDistanceWidget::__anon39137fee0102()
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — []
69 Объявляет — AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(FLogVisualizer::Get().GetWorld()));
70 Если (ensure(HelperActor != nullptr))
72   Возвращает HelperActor->GetFarClippingDistance()
74 Возвращает 0.0
```

<a id="sym-954624"></a>

## SVisualLoggerToolbar::MakeClippingDistanceWidget::__anon39137fee0202

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.cpp, строка 77 · function

```
SVisualLoggerToolbar::MakeClippingDistanceWidget::__anon39137fee0202(double Value)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — []
78 Объявляет — AVisualLoggerRenderingActor* HelperActor = Cast<AVisualLoggerRenderingActor>(FVisualLoggerEditorInterface::Get()->GetHelperActor(FLogVisualizer::Get().GetWorld()));
79 Если (ensure(HelperActor != nullptr))
81   Вызывает HelperActor->SetFarClippingDistance(Value)
```

<a id="sym-954625"></a>

## SVisualLoggerToolbar::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.h, строка 20 · function

```
SVisualLoggerToolbar::SLATE_BEGIN_ARGS(SVisualLoggerToolbar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-954626"></a>

## SVisualLoggerToolbar::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.h, строка 32 · prototype

```
void SVisualLoggerToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0955.md#sym-954620)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InStyle The visual style to use for this widget.
@param InCommandList The command list to bind to.
```

<a id="sym-954627"></a>

## SVisualLoggerToolbar::MakeToolbar

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.h, строка 42 · prototype

```
TSharedRef<SWidget> SVisualLoggerToolbar::MakeToolbar(const TSharedRef<FUICommandList> & CommandList)
```

[Разбор связанной реализации](symbols-0955.md#sym-954621)

Комментарий исходника

```
Creates the toolbar widget.

@param CommandList The command list to use for the toolbar buttons.
@return The toolbar widget.
```

<a id="sym-954628"></a>

## SVisualLoggerToolbar::MakeClippingDistanceWidget

Source/Developer/LogVisualizer/Private/SVisualLoggerToolbar.h, строка 44 · prototype

```
TSharedRef<SWidget> SVisualLoggerToolbar::MakeClippingDistanceWidget()
```

[Разбор связанной реализации](symbols-0955.md#sym-954622)

<a id="sym-954629"></a>

## SInputCatcherOverlay::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 25 · function

```
void SInputCatcherOverlay::Construct(const FArguments & InArgs,TSharedRef<class FVisualLoggerTimeSliderController> InTimeSliderController)
```

AST · строки 25–29

```
27 Вызывает SOverlay::Construct(InArgs)
28 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-954630"></a>

## SInputCatcherOverlay::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 35 · prototype

```
FReply SInputCatcherOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954634)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-954631"></a>

## SInputCatcherOverlay::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 36 · prototype

```
FReply SInputCatcherOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954635)

<a id="sym-954632"></a>

## SInputCatcherOverlay::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 37 · prototype

```
FReply SInputCatcherOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954636)

<a id="sym-954633"></a>

## SInputCatcherOverlay::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 38 · prototype

```
FReply SInputCatcherOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954637)

<a id="sym-954634"></a>

## SInputCatcherOverlay::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 43 · function

```
FReply SInputCatcherOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 43–50

```
45 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
47   Возвращает TimeSliderController->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
49 Возвращает FReply::Unhandled()
```

<a id="sym-954635"></a>

## SInputCatcherOverlay::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 52 · function

```
FReply SInputCatcherOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 52–59

```
54 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
56   Возвращает TimeSliderController->OnMouseButtonUp(*this, MyGeometry, MouseEvent)
58 Возвращает FReply::Unhandled()
```

<a id="sym-954636"></a>

## SInputCatcherOverlay::OnMouseMove

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 61 · function

```
FReply SInputCatcherOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TimeSliderController->OnMouseMove с аргументами *this, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает TimeSliderController->OnMouseMove(*this, MyGeometry, MouseEvent)
```

<a id="sym-954637"></a>

## SInputCatcherOverlay::OnMouseWheel

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 66 · function

```
FReply SInputCatcherOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 66–73

```
68 Если (MouseEvent.IsLeftShiftDown() || MouseEvent.IsLeftControlDown())
70   Возвращает TimeSliderController->OnMouseWheel(*this, MyGeometry, MouseEvent)
72 Возвращает FReply::Unhandled()
```

<a id="sym-954638"></a>

## SVisualLoggerView::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 75 · function

```
void SVisualLoggerView::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST с фрагментами · строки 75–273

```
77 Записывает в AnimationOutlinerFillPercentage значение .25f
79 Объявляет — TSharedRef<SScrollBar> ZoomScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Horizontal) .Thickness(FVector2D(6.0f, 6.0f));
83 Вызывает ZoomScrollBar->SetState(0.0f, 1.0f)
84 Вызывает FLogVisualizer::Get().GetTimeSliderController()->SetExternalScrollbar(ZoomScrollBar)
87 Объявляет — const bool bMirrorLabels = true;
88 Объявляет — TSharedRef<SVisualLoggerTimeSlider> TopTimeSlider = SNew(SVisualLoggerTimeSlider, FLogVisualizer::Get().GetTimeSliderController().ToSharedRef()).MirrorLabels(bMirrorLabels);
89 Объявляет — TSharedRef<SVisualLoggerTimeSlider> BottomTimeSlider = SNew(SVisualLoggerTimeSlider, FLogVisualizer::Get().GetTimeSliderController().ToSharedRef()).MirrorLabels(bMirrorLabels);
91 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(6.0f, 6.0f));
96 Объявляет — const ULogVisualizerSettings* Settings = GetDefault<ULogVisualizerSettings>();
98 Операция — ChildSlot [ SNew(SBorder) .Padding(2.f) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchSplitter, SSplitter) .Orientation(Orient_Horizontal) .OnSplitterFinishedResizing(this, &SVisualLoggerView::OnSearchSplitterResized) + SSplitter::Slot() .Value(0.25) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0)) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility_Lambda([]()->EVisibility{ return FVisualLoggerFilters::Get().GetSelectedObjects().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(FLogVisualizerStyle::Get().GetBrush("Filters.FilterIcon")) ] + SHorizontalBox::Slot() .Padding(FMargin(0)) .HAlign(HAlign_Right) .AutoWidth() [ SAssignNew(ClassesComboButton, SComboButton) .Visibility_Lambda([this]()->EVisibility{ return TimelinesContainer.IsValid() && (TimelinesContainer->GetAllNodes().Num() > 1 || FVisualLoggerFilters::Get().GetSelectedObjects().Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed; }) .ComboButtonStyle(FLogVisualizerStyle::Get(), "Filters.Style") .ForegroundColor(FLinearColor::White) .ContentPadding(0.f) .OnGetMenuContent(this, &SVisualLoggerView::MakeClassesFilterMenu) .ToolTipText(LOCTEXT("SetFilterByClasses", "Select classes to show")) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(STextBlock) .TextStyle(FLogVisualizerStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("FilterClasses", "Classes")) ] ] + SHorizontalBox::Slot() .Padding(FMargin(0)) .HAlign(HAlign_Fill) .FillWidth(1) [ SNew(SBox) .Padding(FMargin(0, 0, 4, 0)) [ // Search box for searching through the outliner SNew(SSearchBox) .OnTextChanged(this, &SVisualLoggerView::OnSearchChanged) ] ] ] + SSplitter::Slot() .Value(0.75) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ #if 0 //top time slider disabled to test idea with filter's search box SNew(SBorder) .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) [ TopTimeSlider ] #else SNew(SBox) .Padding(FMargin(0, 0, 4, 0)) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(InArgs._OnFiltersSearchChanged) .HintText_Lambda([Settings]()->FText{return Settings->bSearchInsideLogs ? LOCTEXT("DataFiltersSearchHint", "Log Data Search") : LOCTEXT("CategoryFiltersSearchHint", "Log Category Search"); }) ] #endif ] ] ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SInputCatcherOverlay, FLogVisualizer::Get().GetTimeSliderController().ToSharedRef()) + SOverlay::Slot() [ MakeSectionOverlay(FLogVisualizer::Get().GetTimeSliderController().ToSharedRef(), InArgs._ViewRange, InArgs._ScrubPosition, false) ] + SOverlay::Slot() [ SAssignNew(ScrollBox, SScrollBox) .ExternalScrollbar(ScrollBar) + SScrollBox::Slot() [ SAssignNew(TimelinesContainer, SVisualLoggerTimelinesContainer, SharedThis(this), FLogVisualizer::Get().GetTimeSliderController().ToSharedRef()) ] ] + SOverlay::Slot() [ MakeSectionOverlay(FLogVisualizer::Get().GetTimeSliderController().ToSharedRef(), InArgs._ViewRange, InArgs._ScrubPosition, true) ] + SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(TAttribute<float>(this, &SVisualLoggerView::GetAnimationOutlinerFillPercentage)) [ // Take up space but display nothing. This is required so that all areas dependent on time align correctly SNullWidget::NullWidget ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ ZoomScrollBar ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(TAttribute<float>(this, &SVisualLoggerView::GetAnimationOutlinerFillPercentage)) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .FillWidth(1.0f) [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .BorderImage(FLogVisualizerStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) [ BottomTimeSlider ] ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ ScrollBar ] ] ]
261 Вызывает SearchBox->SetText(FText::FromString(FVisualLoggerFilters::Get().GetSearchString()))
262 Вызывает FLogVisualizer::Get().GetEvents().GetAnimationOutlinerFillPercentageFunc.BindLambda( [this]()->float{ SSplitter::FSlot const& LeftSplitterSlot = SearchSplitter->SlotAt(0); SSplitter::FSlot const& RightSplitterSlot = SearchSplitter->SlotAt(1); return LeftSplitterSlot.GetSizeValue() / RightSplitterSlot.GetSizeValue(); })
270 Вызывает OnSearchSplitterResized()
272 Записывает в OnFiltersChangedDelegateHandle значение FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddSP(this, &SVisualLoggerView::OnFiltersChanged)
```

<a id="sym-954639"></a>

## SVisualLoggerView::Construct::__anon143995160102

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 127 · function

```
EVisibility SVisualLoggerView::Construct::__anon143995160102()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает FVisualLoggerFilters::Get().GetSelectedObjects().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-954640"></a>

## SVisualLoggerView::Construct::__anon143995160202

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 136 · function

```
EVisibility SVisualLoggerView::Construct::__anon143995160202()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает TimelinesContainer.IsValid() && (TimelinesContainer->GetAllNodes().Num() > 1 || FVisualLoggerFilters::Get().GetSelectedObjects().Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-954641"></a>

## SVisualLoggerView::Construct::__anon143995160302

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 185 · function

```
FText SVisualLoggerView::Construct::__anon143995160302()
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — [Settings]
185 Возвращает Settings->bSearchInsideLogs ? LOCTEXT("DataFiltersSearchHint", "Log Data Search") : LOCTEXT("CategoryFiltersSearchHint", "Log Category Search")
```

<a id="sym-954642"></a>

## SVisualLoggerView::Construct::__anon143995160402

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 263 · function

```
float SVisualLoggerView::Construct::__anon143995160402()
```

Лямбда AST · строки 263–268

```
263 Захват лямбды — [this]
264 Объявляет — SSplitter::FSlot const& LeftSplitterSlot = SearchSplitter->SlotAt(0);
265 Объявляет — SSplitter::FSlot const& RightSplitterSlot = SearchSplitter->SlotAt(1);
267 Возвращает LeftSplitterSlot.GetSizeValue() / RightSplitterSlot.GetSizeValue()
```

<a id="sym-954643"></a>

## SVisualLoggerView::~SVisualLoggerView

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 275 · function

```
SVisualLoggerView::~SVisualLoggerView()
```

AST · строки 275–279

```
277 Вызывает FLogVisualizer::Get().GetEvents().GetAnimationOutlinerFillPercentageFunc.Unbind()
278 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.Remove(OnFiltersChangedDelegateHandle)
```

<a id="sym-954644"></a>

## SVisualLoggerView::SetAnimationOutlinerFillPercentage

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 281 · function

```
void SVisualLoggerView::SetAnimationOutlinerFillPercentage(float FillPercentage)
```

Выполняет присваивание AnimationOutlinerFillPercentage из FillPercentage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в AnimationOutlinerFillPercentage значение FillPercentage
```

<a id="sym-954645"></a>

## SVisualLoggerView::SetSearchString

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 286 · function

```
void SVisualLoggerView::SetSearchString(FText SearchString)
```

AST · строки 286–292

```
288 Если (SearchBox.IsValid())
290   Вызывает SearchBox->SetText(SearchString)
```

<a id="sym-954646"></a>

## SVisualLoggerView::OnSearchSplitterResized

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 295 · function

```
void SVisualLoggerView::OnSearchSplitterResized()
```

AST · строки 295–304

```
297 Объявляет — SSplitter::FSlot const& LeftSplitterSlot = SearchSplitter->SlotAt(0);
298 Объявляет — SSplitter::FSlot const& RightSplitterSlot = SearchSplitter->SlotAt(1);
300 Объявляет — const float NewAnimationOutlinerFillPercentage = LeftSplitterSlot.GetSizeValue() / RightSplitterSlot.GetSizeValue();
301 Вызывает SetAnimationOutlinerFillPercentage(NewAnimationOutlinerFillPercentage)
303 Вызывает FLogVisualizer::Get().SetAnimationOutlinerFillPercentage(NewAnimationOutlinerFillPercentage)
```

<a id="sym-954647"></a>

## SVisualLoggerView::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 306 · function

```
void SVisualLoggerView::OnSearchChanged(const FText & Filter)
```

Передаёт управление TimelinesContainer->OnSearchChanged с аргументами Filter. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает TimelinesContainer->OnSearchChanged(Filter)
```

<a id="sym-954648"></a>

## SVisualLoggerView::MakeSectionOverlay

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 311 · function

```
TSharedRef<SWidget> SVisualLoggerView::MakeSectionOverlay(TSharedRef<FVisualLoggerTimeSliderController> TimeSliderController,const TAttribute<TRange<float>> & ViewRange,const TAttribute<float> & ScrubPosition,bool bTopOverlay)
```

AST · строки 311–329

```
313 Возвращает SNew(SHorizontalBox) .Visibility(EVisibility::HitTestInvisible) + SHorizontalBox::Slot() .FillWidth(TAttribute<float>(this, &SVisualLoggerView::GetAnimationOutlinerFillPercentage)) [ // Take up space but display nothing. This is required so that all areas dependent on time align correctly SNullWidget::NullWidget ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVisualLoggerSectionOverlay, TimeSliderController) .DisplayScrubPosition(bTopOverlay) .DisplayTickLines(!bTopOverlay) ]
```

<a id="sym-954649"></a>

## SVisualLoggerView::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 331 · function

```
void SVisualLoggerView::ResetData()
```

Передаёт управление TimelinesContainer->ResetData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает TimelinesContainer->ResetData()
```

<a id="sym-954650"></a>

## SVisualLoggerView::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 336 · function

```
void SVisualLoggerView::OnFiltersChanged()
```

Передаёт управление TimelinesContainer->OnFiltersChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает TimelinesContainer->OnFiltersChanged()
```

<a id="sym-954651"></a>

## SVisualLoggerView::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 341 · function

```
void SVisualLoggerView::OnFiltersSearchChanged(const FText & Filter)
```

Передаёт управление TimelinesContainer->OnFiltersSearchChanged с аргументами Filter. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает TimelinesContainer->OnFiltersSearchChanged(Filter)
```

<a id="sym-954652"></a>

## SVisualLoggerView::OnCursorQuery

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 346 · function

```
FCursorReply SVisualLoggerView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 346–353

```
348 Если (FLogVisualizer::Get().GetTimeSliderController()->IsPanning())
350   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
352 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-954653"></a>

## SVisualLoggerView::MakeClassesFilterMenu

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 355 · function

```
TSharedRef<SWidget> SVisualLoggerView::MakeClassesFilterMenu()
```

AST · строки 355–452

```
357 Объявляет — const TArray< TSharedPtr<class SLogVisualizerTimeline> >& AllTimelines = TimelinesContainer->GetAllNodes();
359 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
361 Объявляет — TArray<FString> UniqueClasses;
362 Вызывает MenuBuilder.BeginSection(TEXT("Graphs"))
363 Перебор — for (TSharedPtr<class SLogVisualizerTimeline> CurrentTimeline : AllTimelines)
365   Объявляет — FString OwnerClassName = CurrentTimeline->GetOwnerClassName().ToString();
366   Если (UniqueClasses.Find(OwnerClassName) == INDEX_NONE)
368     Объявляет — FText LabelText = FText::FromString(OwnerClassName);
369     Вызывает MenuBuilder.AddMenuEntry( LabelText, FText::Format(LOCTEXT("FilterByClassPrefix", "Toggle {0} class"), LabelText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, OwnerClassName]() { if (FVisualLoggerFilters::Get().MatchObjectName(OwnerClassName) && FVisualLoggerFilters::Get().GetSelectedObjects().Num() != 0) { FVisualLoggerFilters::Get().RemoveObjectFromSelection(OwnerClassName); } else { FVisualLoggerFilters::Get().SelectObject(OwnerClassName); } OnChangedClassesFilter(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([OwnerClassName]()->bool { return FVisualLoggerFilters::Get().GetSelectedObjects().Find(OwnerClassName) != INDEX_NONE; }), FIsActionButtonVisible()), NAME_None, EUserInterfaceActionType::ToggleButton )
396     Вызывает UniqueClasses.AddUnique(OwnerClassName)
400 Перебор — for (const FString& SelectedObj : FVisualLoggerFilters::Get().GetSelectedObjects())
402   Если (UniqueClasses.Find(SelectedObj) == INDEX_NONE)
404     Объявляет — FText LabelText = FText::FromString(SelectedObj);
405     Вызывает MenuBuilder.AddMenuEntry( LabelText, FText::Format(LOCTEXT("FilterByClassPrefix", "Toggle {0} class"), LabelText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedObj]() { if (FVisualLoggerFilters::Get().MatchObjectName(SelectedObj) && FVisualLoggerFilters::Get().GetSelectedObjects().Num() != 0) { FVisualLoggerFilters::Get().RemoveObjectFromSelection(SelectedObj); } else { FVisualLoggerFilters::Get().SelectObject(SelectedObj); } OnChangedClassesFilter(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([SelectedObj]()->bool { return FVisualLoggerFilters::Get().GetSelectedObjects().Find(SelectedObj) != INDEX_NONE; }), FIsActionButtonVisible()), NAME_None, EUserInterfaceActionType::ToggleButton )
432     Вызывает UniqueClasses.AddUnique(SelectedObj)
435 Вызывает MenuBuilder.EndSection()
438 Объявляет — FDisplayMetrics DisplayMetrics;
439 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
441 Объявляет — const FVector2D DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
445 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(DisplaySize.Y * 0.9) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-954654"></a>

## SVisualLoggerView::MakeClassesFilterMenu::__anon143995160502

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 375 · function

```
SVisualLoggerView::MakeClassesFilterMenu::__anon143995160502()
```

Лямбда AST · строки 375–386

```
374 Захват лямбды — [this, OwnerClassName]
376 Если (FVisualLoggerFilters::Get().MatchObjectName(OwnerClassName) && FVisualLoggerFilters::Get().GetSelectedObjects().Num() != 0)
378   Вызывает FVisualLoggerFilters::Get().RemoveObjectFromSelection(OwnerClassName)
380 Иначе
382   Вызывает FVisualLoggerFilters::Get().SelectObject(OwnerClassName)
385 Вызывает OnChangedClassesFilter()
```

<a id="sym-954655"></a>

## SVisualLoggerView::MakeClassesFilterMenu::__anon143995160602

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 389 · function

```
bool SVisualLoggerView::MakeClassesFilterMenu::__anon143995160602()
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [OwnerClassName]
390 Возвращает FVisualLoggerFilters::Get().GetSelectedObjects().Find(OwnerClassName) != INDEX_NONE
```

<a id="sym-954656"></a>

## SVisualLoggerView::MakeClassesFilterMenu::__anon143995160702

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 411 · function

```
SVisualLoggerView::MakeClassesFilterMenu::__anon143995160702()
```

Лямбда AST · строки 411–422

```
410 Захват лямбды — [this, SelectedObj]
412 Если (FVisualLoggerFilters::Get().MatchObjectName(SelectedObj) && FVisualLoggerFilters::Get().GetSelectedObjects().Num() != 0)
414   Вызывает FVisualLoggerFilters::Get().RemoveObjectFromSelection(SelectedObj)
416 Иначе
418   Вызывает FVisualLoggerFilters::Get().SelectObject(SelectedObj)
421 Вызывает OnChangedClassesFilter()
```

<a id="sym-954657"></a>

## SVisualLoggerView::MakeClassesFilterMenu::__anon143995160802

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 425 · function

```
bool SVisualLoggerView::MakeClassesFilterMenu::__anon143995160802()
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [SelectedObj]
426 Возвращает FVisualLoggerFilters::Get().GetSelectedObjects().Find(SelectedObj) != INDEX_NONE
```

<a id="sym-954658"></a>

## SVisualLoggerView::OnChangedClassesFilter

Source/Developer/LogVisualizer/Private/SVisualLoggerView.cpp, строка 454 · function

```
void SVisualLoggerView::OnChangedClassesFilter()
```

AST · строки 454–461

```
456 Вызывает GetMutableDefault<ULogVisualizerSettings>()->SaveConfig()
457 Перебор — for (auto CurrentItem : TimelinesContainer->GetAllNodes())
459   Вызывает CurrentItem->UpdateVisibility()
```

<a id="sym-954659"></a>

## SVisualLoggerView::SLATE_BEGIN_ARGS

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 21 · function

```
SVisualLoggerView::SLATE_BEGIN_ARGS(SVisualLoggerView)
```

AST · строки 21–24

```
22 Инициализирует — : _ViewRange(TRange<float>(0.0f, 5.0f)) , _ScrubPosition(1.0f)
24 Пустое тело функции.
```

<a id="sym-954660"></a>

## SVisualLoggerView::SLATE_ATTRIBUTE

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 26 · prototype

```
SVisualLoggerView::SLATE_ATTRIBUTE(TRange<float>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current view range (seconds)
```

<a id="sym-954661"></a>

## SVisualLoggerView::~SVisualLoggerView

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 32 · prototype

```
SVisualLoggerView::~SVisualLoggerView()
```

[Разбор связанной реализации](symbols-0955.md#sym-954643)

<a id="sym-954662"></a>

## SVisualLoggerView::Construct

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 33 · prototype

```
void SVisualLoggerView::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0955.md#sym-954638)

<a id="sym-954663"></a>

## SVisualLoggerView::GetAnimationOutlinerFillPercentage

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 34 · function

```
float SVisualLoggerView::GetAnimationOutlinerFillPercentage() const
```

AST · строки 34–39

```
35 Объявляет — SSplitter::FSlot const& LeftSplitterSlot = SearchSplitter->SlotAt(0);
36 Объявляет — SSplitter::FSlot const& RightSplitterSlot = SearchSplitter->SlotAt(1);
38 Возвращает LeftSplitterSlot.GetSizeValue()/ RightSplitterSlot.GetSizeValue()
```

<a id="sym-954664"></a>

## SVisualLoggerView::SetAnimationOutlinerFillPercentage

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 40 · prototype

```
void SVisualLoggerView::SetAnimationOutlinerFillPercentage(float FillPercentage)
```

[Разбор связанной реализации](symbols-0955.md#sym-954644)

<a id="sym-954665"></a>

## SVisualLoggerView::MakeSectionOverlay

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 42 · prototype

```
TSharedRef<SWidget> SVisualLoggerView::MakeSectionOverlay(TSharedRef<class FVisualLoggerTimeSliderController> TimeSliderController,const TAttribute<TRange<float>> & ViewRange,const TAttribute<float> & ScrubPosition,bool bTopOverlay)
```

[Разбор связанной реализации](symbols-0955.md#sym-954648)

<a id="sym-954666"></a>

## SVisualLoggerView::SetSearchString

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 43 · prototype

```
void SVisualLoggerView::SetSearchString(FText SearchString)
```

[Разбор связанной реализации](symbols-0955.md#sym-954645)

<a id="sym-954667"></a>

## SVisualLoggerView::OnFiltersChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 45 · prototype

```
void SVisualLoggerView::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954650)

<a id="sym-954668"></a>

## SVisualLoggerView::OnSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 46 · prototype

```
void SVisualLoggerView::OnSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954647)

<a id="sym-954669"></a>

## SVisualLoggerView::OnFiltersSearchChanged

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 47 · prototype

```
void SVisualLoggerView::OnFiltersSearchChanged(const FText & Filter)
```

[Разбор связанной реализации](symbols-0955.md#sym-954651)

<a id="sym-954670"></a>

## SVisualLoggerView::OnSearchSplitterResized

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 48 · prototype

```
void SVisualLoggerView::OnSearchSplitterResized()
```

[Разбор связанной реализации](symbols-0955.md#sym-954646)

<a id="sym-954671"></a>

## SVisualLoggerView::OnChangedClassesFilter

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 49 · prototype

```
void SVisualLoggerView::OnChangedClassesFilter()
```

[Разбор связанной реализации](symbols-0955.md#sym-954658)

<a id="sym-954672"></a>

## SVisualLoggerView::OnCursorQuery

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 51 · prototype

```
FCursorReply SVisualLoggerView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954652)

<a id="sym-954673"></a>

## SVisualLoggerView::MakeClassesFilterMenu

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 52 · prototype

```
TSharedRef<SWidget> SVisualLoggerView::MakeClassesFilterMenu()
```

[Разбор связанной реализации](symbols-0955.md#sym-954653)

<a id="sym-954674"></a>

## SVisualLoggerView::ResetData

Source/Developer/LogVisualizer/Private/SVisualLoggerView.h, строка 53 · prototype

```
void SVisualLoggerView::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954649)

<a id="sym-954675"></a>

## AVisualLoggerCameraController::AVisualLoggerCameraController

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 20 · function

```
AVisualLoggerCameraController::AVisualLoggerCameraController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в SpeedScale значение 1.5f
```

<a id="sym-954676"></a>

## AVisualLoggerCameraController::SetupInputComponent

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 26 · function

```
void AVisualLoggerCameraController::SetupInputComponent()
```

AST · строки 26–41

```
28 Вызывает Super::SetupInputComponent()
30 Объявляет — static bool bBindingsAdded = false;
31 Если (!bBindingsAdded)
33   Записывает в bBindingsAdded значение true
35   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("LogCamera_NextEntry", EKeys::LeftMouseButton, true))
36   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("LogCamera_PrevEntry", EKeys::RightMouseButton, true))
39 Вызывает InputComponent->BindAction("LogCamera_NextEntry", IE_Pressed, this, &AVisualLoggerCameraController::ShowNextEntry)
40 Вызывает InputComponent->BindAction("LogCamera_PrevEntry", IE_Pressed, this, &AVisualLoggerCameraController::ShowPrevEntry)
```

<a id="sym-954677"></a>

## AVisualLoggerCameraController::ShowNextEntry

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 43 · function

```
void AVisualLoggerCameraController::ShowNextEntry()
```

Передаёт управление OnIterateLogEntries.ExecuteIfBound с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnIterateLogEntries.ExecuteIfBound(1)
```

<a id="sym-954678"></a>

## AVisualLoggerCameraController::ShowPrevEntry

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 48 · function

```
void AVisualLoggerCameraController::ShowPrevEntry()
```

Передаёт управление OnIterateLogEntries.ExecuteIfBound с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnIterateLogEntries.ExecuteIfBound(-1)
```

<a id="sym-954679"></a>

## AVisualLoggerCameraController::PostInitializeComponents

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 53 · function

```
void AVisualLoggerCameraController::PostInitializeComponents()
```

AST · строки 53–71

```
55 Вызывает Super::PostInitializeComponents()
58 Если ( MyHUD != nullptr )
60   Вызывает MyHUD->Destroy()
62 Объявляет — FActorSpawnParameters SpawnInfo;
63 Записывает в SpawnInfo.Owner значение this
64 Записывает в SpawnInfo.Instigator значение GetInstigator()
65 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
66 Записывает в MyHUD значение GetWorld()->SpawnActor<AVisualLoggerHUD>(SpawnInfo)
69 Записывает в InputYawScale_DEPRECATED значение 2.5f
70 Записывает в InputPitchScale_DEPRECATED значение -1.75f
```

<a id="sym-954680"></a>

## AVisualLoggerCameraController::EnableCamera

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 74 · function

```
AVisualLoggerCameraController * AVisualLoggerCameraController::EnableCamera(UWorld * InWorld)
```

AST · строки 74–115

```
76 Объявляет — APlayerController* PC = UGameplayStatics::GetPlayerController(InWorld, 0);
77 Если (PC == nullptr || PC->Player == nullptr || PC->IsLocalPlayerController() == false || PC->GetWorld() == nullptr)
80   Возвращает nullptr
83 Если (Instance.IsValid() == false)
89   Объявляет — FActorSpawnParameters SpawnInfo;
90   Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
91   Записывает в SpawnInfo.Owner значение PC->GetWorldSettings()
92   Записывает в SpawnInfo.Instigator значение PC->GetInstigator()
93   Записывает в Instance значение InWorld->SpawnActor<AVisualLoggerCameraController>( SpawnInfo )
94   Записывает в Instance->Player значение PC->Player
97 Если (Instance.IsValid())
99   Если (Instance.Get() != PC)
102     Вызывает Instance->OnActivate(PC)
105     Вызывает PC->Player->SwitchController( Instance.Get() )
107     Вызывает Instance->ChangeState(NAME_Default)
108     Вызывает Instance->ChangeState(NAME_Spectating)
111   Возвращает Instance.Get()
114 Возвращает nullptr
```

<a id="sym-954681"></a>

## AVisualLoggerCameraController::DisableCamera

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 117 · function

```
void AVisualLoggerCameraController::DisableCamera(UWorld * InWorld)
```

AST · строки 117–131

```
119 Вызывает check(InWorld)
120 Цикл — for (FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
122   Объявляет — AVisualLoggerCameraController* VLogCam = Cast<AVisualLoggerCameraController>(Iterator->Get());
123   Если (VLogCam && VLogCam->OriginalPlayer && VLogCam->OriginalControllerRef)
125     Вызывает VLogCam->OriginalPlayer->SwitchController(VLogCam->OriginalControllerRef)
126     Вызывает VLogCam->OnDeactivate(VLogCam->OriginalControllerRef)
127     Вызывает InWorld->DestroyActor(VLogCam, false, false)
128     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-954682"></a>

## AVisualLoggerCameraController::IsEnabled

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 133 · function

```
bool AVisualLoggerCameraController::IsEnabled(UWorld * InWorld)
```

AST · строки 133–148

```
135 Если (InWorld != nullptr)
137   Цикл — for (FConstPlayerControllerIterator Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
139     Объявляет — AVisualLoggerCameraController* VLogCam = Cast<AVisualLoggerCameraController>(Iterator->Get());
140     Если (VLogCam && VLogCam->OriginalControllerRef && VLogCam->OriginalPlayer)
142       Возвращает true
147 Возвращает false
```

<a id="sym-954683"></a>

## AVisualLoggerCameraController::Select

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.cpp, строка 150 · function

```
void AVisualLoggerCameraController::Select(FHitResult const & Hit)
```

AST · строки 150–159

```
152 Вызывает Super::Select(Hit)
154 Если (SelectedActor != PickedActor)
156   Записывает в PickedActor значение SelectedActor
157   Вызывает OnActorSelected.ExecuteIfBound(SelectedActor.Get())
```

<a id="sym-954684"></a>

## AVisualLoggerCameraController::DECLARE_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 15 · prototype

```
AVisualLoggerCameraController::DECLARE_DELEGATE_OneParam(FActorSelectedDelegate,class AActor *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorSelectedDelegate,class AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954685"></a>

## AVisualLoggerCameraController::DECLARE_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 16 · prototype

```
AVisualLoggerCameraController::DECLARE_DELEGATE_OneParam(FLogEntryIterationDelegate,int32)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FLogEntryIterationDelegate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954686"></a>

## AVisualLoggerCameraController::PostInitializeComponents

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 23 · prototype

```
void AVisualLoggerCameraController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0955.md#sym-954679)

<a id="sym-954687"></a>

## AVisualLoggerCameraController::EnableCamera

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 25 · prototype

```
AVisualLoggerCameraController * AVisualLoggerCameraController::EnableCamera(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0955.md#sym-954680)

<a id="sym-954688"></a>

## AVisualLoggerCameraController::DisableCamera

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 26 · prototype

```
void AVisualLoggerCameraController::DisableCamera(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0955.md#sym-954681)

<a id="sym-954689"></a>

## AVisualLoggerCameraController::IsEnabled

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 27 · prototype

```
bool AVisualLoggerCameraController::IsEnabled(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0955.md#sym-954682)

<a id="sym-954690"></a>

## AVisualLoggerCameraController::Select

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 29 · prototype

```
void AVisualLoggerCameraController::Select(FHitResult const & Hit)
```

[Разбор связанной реализации](symbols-0955.md#sym-954683)

<a id="sym-954691"></a>

## AVisualLoggerCameraController::ShowNextEntry

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 31 · prototype

```
void AVisualLoggerCameraController::ShowNextEntry()
```

[Разбор связанной реализации](symbols-0955.md#sym-954677)

<a id="sym-954692"></a>

## AVisualLoggerCameraController::ShowPrevEntry

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 32 · prototype

```
void AVisualLoggerCameraController::ShowPrevEntry()
```

[Разбор связанной реализации](symbols-0955.md#sym-954678)

<a id="sym-954693"></a>

## AVisualLoggerCameraController::SetupInputComponent

Source/Developer/LogVisualizer/Private/VisualLoggerCameraController.h, строка 40 · prototype

```
void AVisualLoggerCameraController::SetupInputComponent()
```

[Разбор связанной реализации](symbols-0955.md#sym-954676)

<a id="sym-954694"></a>

## LogVisualizer::PointInFrustum

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 23 · function

```
bool LogVisualizer::PointInFrustum(UCanvas * Canvas,const FVector & Location)
```

Возвращает результат Canvas->SceneView->ViewFrustum.IntersectBox с аргументами Location, FVector::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Canvas->SceneView->ViewFrustum.IntersectBox(Location, FVector::ZeroVector)
```

<a id="sym-954695"></a>

## LogVisualizer::DrawText

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 28 · function

```
void LogVisualizer::DrawText(UCanvas * Canvas,UFont * Font,const FString & TextToDraw,const FVector & WorldLocation)
```

AST · строки 28–35

```
30 Если (PointInFrustum(Canvas, WorldLocation))
32   Объявляет — const FVector3f ScreenLocation = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(Canvas, WorldLocation);
33   Вызывает Canvas->DrawText(Font, *TextToDraw, ScreenLocation.X, ScreenLocation.Y)
```

<a id="sym-954696"></a>

## LogVisualizer::DrawTextCentered

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 37 · function

```
void LogVisualizer::DrawTextCentered(UCanvas * Canvas,UFont * Font,const FString & TextToDraw,const FVector & WorldLocation)
```

AST · строки 37–47

```
39 Если (PointInFrustum(Canvas, WorldLocation))
41   Объявляет — const FVector3f ScreenLocation = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(Canvas, WorldLocation);
42   Объявляет — float TextXL = 0.f;
43   Объявляет — float TextYL = 0.f;
44   Вызывает Canvas->StrLen(Font, TextToDraw, TextXL, TextYL)
45   Вызывает Canvas->DrawText(Font, *TextToDraw, ScreenLocation.X - TextXL / 2.0f, ScreenLocation.Y - TextYL / 2.0f)
```

<a id="sym-954697"></a>

## LogVisualizer::DrawTextShadowed

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 49 · function

```
void LogVisualizer::DrawTextShadowed(UCanvas * Canvas,UFont * Font,const FString & TextToDraw,const FVector & WorldLocation)
```

AST · строки 49–62

```
51 Если (PointInFrustum(Canvas, WorldLocation))
53   Объявляет — const FVector3f ScreenLocation = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(Canvas, WorldLocation);
54   Объявляет — float TextXL = 0.f;
55   Объявляет — float TextYL = 0.f;
56   Вызывает Canvas->StrLen(Font, TextToDraw, TextXL, TextYL)
57   Вызывает Canvas->SetDrawColor(FColor::Black)
58   Вызывает Canvas->DrawText(Font, *TextToDraw, 1 + ScreenLocation.X - TextXL / 2.0f, 1 + ScreenLocation.Y - TextYL / 2.0f)
59   Вызывает Canvas->SetDrawColor(FColor::White)
60   Вызывает Canvas->DrawText(Font, *TextToDraw, ScreenLocation.X - TextXL / 2.0f, ScreenLocation.Y - TextYL / 2.0f)
```

<a id="sym-954698"></a>

## FVisualLoggerCanvasRenderer::FVisualLoggerCanvasRenderer

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 65 · function

```
FVisualLoggerCanvasRenderer::FVisualLoggerCanvasRenderer()
```

AST · строки 65–71

```
66 Инициализирует — : bDirtyData(true)
68 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddRaw(this, &FVisualLoggerCanvasRenderer::DirtyCachedData)
69 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddRaw(this, &FVisualLoggerCanvasRenderer::ObjectSelectionChanged)
70 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddRaw(this, &FVisualLoggerCanvasRenderer::OnItemSelectionChanged)
```

<a id="sym-954699"></a>

## FVisualLoggerCanvasRenderer::~FVisualLoggerCanvasRenderer

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 73 · function

```
FVisualLoggerCanvasRenderer::~FVisualLoggerCanvasRenderer()
```

AST · строки 73–78

```
75 Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.RemoveAll(this)
76 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
77 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
```

<a id="sym-954700"></a>

## FVisualLoggerCanvasRenderer::ResetData

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 80 · function

```
void FVisualLoggerCanvasRenderer::ResetData()
```

AST · строки 80–84

```
82 Записывает в SelectedEntry значение FVisualLogEntry()
83 Вызывает DirtyCachedData()
```

<a id="sym-954701"></a>

## FVisualLoggerCanvasRenderer::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 86 · function

```
void FVisualLoggerCanvasRenderer::OnItemSelectionChanged(const FVisualLoggerDBRow & ChangedRow,int32 SelectedItemIndex)
```

AST · строки 86–90

```
88 Записывает в SelectedEntry значение ChangedRow.GetCurrentItemIndex() != INDEX_NONE ? ChangedRow.GetCurrentItem().Entry : FVisualLogEntry()
89 Вызывает DirtyCachedData()
```

<a id="sym-954702"></a>

## FVisualLoggerCanvasRenderer::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 92 · function

```
void FVisualLoggerCanvasRenderer::ObjectSelectionChanged(const TArray<FName> & RowNames)
```

Передаёт управление DirtyCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает DirtyCachedData()
```

<a id="sym-954703"></a>

## FVisualLoggerCanvasRenderer::DrawOnCanvas

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 97 · function

```
void FVisualLoggerCanvasRenderer::DrawOnCanvas(class UCanvas * Canvas,class APlayerController *)
```

AST · строки 97–201

```
99 Если (GEngine == NULL)
101   Завершает вызов без значения
104 Объявляет — UWorld* World = FLogVisualizer::Get().GetWorld();
105 Если (World == NULL)
107   Завершает вызов без значения
110 Объявляет — UFont* Font = GEngine->GetSmallFont();
111 Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::GetEmpty(), Font, FLinearColor::White);
113 Объявляет — const FString TimeStampString = FString::Printf(TEXT("%.2f"), SelectedEntry.TimeStamp);
114 Вызывает LogVisualizer::DrawTextShadowed(Canvas, Font, TimeStampString, SelectedEntry.Location)
116 Если (bDirtyData && FLogVisualizer::Get().GetTimeSliderController().IsValid())
118   Объявляет — const FVisualLoggerTimeSliderArgs& TimeSliderArgs = FLogVisualizer::Get().GetTimeSliderController()->GetTimeSliderArgs();
119   Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
120   Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
121   Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
122   Объявляет — const double LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
123   Объявляет — const double WindowHalfWidth = LocalSequenceLength * TimeSliderArgs.CursorSize.Get() * 0.5;
124   Объявляет — const FVector2D TimeStampWindow(SelectedEntry.TimeStamp - WindowHalfWidth, SelectedEntry.TimeStamp + WindowHalfWidth);
126   Вызывает CollectedGraphs.Reset()
127   Объявляет — const TArray<FName>& RowNames = FVisualLoggerDatabase::Get().GetSelectedRows();
128   Перебор — for (auto RowName : RowNames)
130     Если (FVisualLoggerDatabase::Get().IsRowVisible(RowName) == false)
132       Переходит к следующей итерации — continue;
135     Объявляет — const TArray<FVisualLoggerGraph>& AllGraphs = FVisualLoggerGraphsDatabase::Get().GetGraphsByOwnerName(RowName);
136     Перебор — for (const FVisualLoggerGraph& CurrentGraph : AllGraphs)
138       Объявляет — const FName GraphName = CurrentGraph.GetGraphName();
139       Объявляет — const FName OwnerName = CurrentGraph.GetOwnerName();
141       Если (FVisualLoggerGraphsDatabase::Get().IsGraphVisible(OwnerName, GraphName) == false)
143         Переходит к следующей итерации — continue;
146       Цикл — for (auto DataIt(CurrentGraph.GetConstDataIterator()); DataIt; ++DataIt)
148         Объявляет — const FVisualLoggerGraphData& GraphData = *DataIt;
149         Объявляет — const bool bIsGraphDataDisabled = FVisualLoggerFilters::Get().IsGraphDataDisabled(GraphName, GraphData.DataName);
150         Если (bIsGraphDataDisabled)
152           Переходит к следующей итерации — continue;
155         Объявляет — const FName FullGraphName = *FString::Printf(TEXT("%s$%s"), *RowName.ToString(), *GraphName.ToString());
156         Объявляет — FGraphData &CollectedGraphData = CollectedGraphs.FindOrAdd(FullGraphName);
157         Объявляет — FGraphLineData &LineData = CollectedGraphData.GraphLines.FindOrAdd(GraphData.DataName);
158         Записывает в LineData.DataName значение GraphData.DataName
159         Записывает в LineData.Samples значение GraphData.Samples
160         Записывает в LineData.LeftExtreme значение FVector2D::ZeroVector
161         Записывает в LineData.RightExtreme значение FVector2D::ZeroVector
163         Объявляет — int32 LeftSideOutsideIndex = INDEX_NONE;
164         Объявляет — int32 RightSideOutsideIndex = INDEX_NONE;
165         Цикл — for (int32 SampleIndex = 0; SampleIndex < GraphData.Samples.Num(); SampleIndex++)
167           Объявляет — const FVector2D& SampleValue = GraphData.Samples[SampleIndex];
168           Записывает в CollectedGraphData.Min.X значение FMath::Min(CollectedGraphData.Min.X, SampleValue.X)
169           Записывает в CollectedGraphData.Min.Y значение FMath::Min(CollectedGraphData.Min.Y, SampleValue.Y)
171           Записывает в CollectedGraphData.Max.X значение FMath::Max(CollectedGraphData.Max.X, SampleValue.X)
172           Записывает в CollectedGraphData.Max.Y значение FMath::Max(CollectedGraphData.Max.Y, SampleValue.Y)
174           Объявляет — const double CurrentTimeStamp = GraphData.TimeStamps[SampleIndex];
175           Если (CurrentTimeStamp < TimeStampWindow.X)
177             Записывает в LineData.LeftExtreme значение SampleValue
179           Иначе
179             Если (CurrentTimeStamp > TimeStampWindow.Y)
181               Записывает в LineData.RightExtreme значение SampleValue
182               Выходит из ближайшего цикла или switch — break;
188   Записывает в bDirtyData значение false
191 Если (ULogVisualizerSessionSettings::StaticClass()->GetDefaultObject<ULogVisualizerSessionSettings>()->bEnableGraphsVisualization)
193   Вызывает DrawHistogramGraphs(Canvas, NULL)
196 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& Extensions = FVisualLogger::Get().GetAllExtensions();
197 Перебор — for (const auto& CurrentExtension : Extensions)
199   Вызывает CurrentExtension.Value->DrawData(FVisualLoggerEditorInterface::Get(), Canvas)
```

<a id="sym-954704"></a>

## FVisualLoggerCanvasRenderer::DrawHistogramGraphs

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.cpp, строка 203 · function

```
void FVisualLoggerCanvasRenderer::DrawHistogramGraphs(class UCanvas * Canvas,class APlayerController *)
```

AST · строки 203–340

```
205 Если (FLogVisualizer::Get().GetTimeSliderController().IsValid() == false)
207   Завершает вызов без значения
210 Объявляет — const float GoldenRatioConjugate = 0.618033988749895f;
211 Если (CollectedGraphs.Num() > 0)
213   Объявляет — const FVisualLoggerTimeSliderArgs& TimeSliderArgs = FLogVisualizer::Get().GetTimeSliderController()->GetTimeSliderArgs();
214   Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
215   Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
216   Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
217   Объявляет — const double LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
218   Объявляет — const double WindowHalfWidth = LocalSequenceLength * TimeSliderArgs.CursorSize.Get() * 0.5f;
219   Объявляет — const FVector2D TimeStampWindow(SelectedEntry.TimeStamp - WindowHalfWidth, SelectedEntry.TimeStamp + WindowHalfWidth);
221   Объявляет — const FColor GraphsBackgroundColor = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>()->GraphsBackgroundColor;
222   Объявляет — const int NumberOfGraphs = CollectedGraphs.Num();
223   Объявляет — const int32 NumberOfColumns = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(NumberOfGraphs)));
224   Объявляет — int32 NumberOfRows = FMath::FloorToInt((float)NumberOfGraphs / (float)NumberOfColumns);
225   Если (NumberOfGraphs - NumberOfRows * NumberOfColumns > 0)
227     Обновляет NumberOfRows операцией += с 1
230   Объявляет — const int32 MaxNumberOfGraphs = FMath::Max(NumberOfRows, NumberOfColumns);
231   Объявляет — const float GraphWidth = 0.8f / NumberOfColumns;
232   Объявляет — const float GraphHeight = 0.8f / NumberOfRows;
234   Объявляет — const float XGraphSpacing = 0.2f / (MaxNumberOfGraphs + 1);
235   Объявляет — const float YGraphSpacing = 0.2f / (MaxNumberOfGraphs + 1);
237   Объявляет — const float StartX = XGraphSpacing;
238   Объявляет — float StartY = 0.5f + (0.5f * NumberOfRows - 1) * (GraphHeight + YGraphSpacing);
240   Объявляет — float CurrentX = StartX;
241   Объявляет — float CurrentY = StartY;
242   Объявляет — int32 GraphIndex = 0;
243   Объявляет — int32 CurrentColumn = 0;
244   Объявляет — int32 CurrentRow = 0;
245   Объявляет — bool bDrawExtremesOnGraphs = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>()->bDrawExtremesOnGraphs;
246   Объявляет — const bool bConstrainGraphToLocalMinMax = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>()->bConstrainGraphToLocalMinMax;
247   Цикл — for (auto It(CollectedGraphs.CreateIterator()); It; ++It)
249     Объявляет — TWeakObjectPtr<UReporterGraph> HistogramGraph = Canvas->GetReporterGraph();
250     Если (!HistogramGraph.IsValid())
252       Выходит из ближайшего цикла или switch — break;
254     Вызывает HistogramGraph->SetNumGraphLines(It->Value.GraphLines.Num())
255     Объявляет — int32 LineIndex = 0;
256     Объявляет — UFont* Font = GEngine->GetSmallFont();
257     Объявляет — int32 MaxStringSize = 0;
258     Объявляет — float Hue = 0;
260     Объявляет — auto& CategoriesForGraph = UsedGraphCategories.FindOrAdd(It->Key.ToString());
262     Вызывает It->Value.GraphLines.KeySort(FNameLexicalLess())
264     Если (bConstrainGraphToLocalMinMax)
266       Записывает в It->Value.Min.Y значение FLT_MAX
267       Записывает в It->Value.Max.Y значение -FLT_MAX
270     Цикл — for (auto LinesIt(It->Value.GraphLines.CreateConstIterator()); LinesIt; ++LinesIt)
272       Объявляет — const FString DataName = LinesIt->Value.DataName.ToString();
273       Объявляет — int32 CategoryIndex = CategoriesForGraph.Find(DataName);
274       Если (CategoryIndex == INDEX_NONE)
276         Записывает в CategoryIndex значение CategoriesForGraph.AddUnique(DataName)
278       Записывает в Hue значение CategoryIndex * GoldenRatioConjugate
279       Если (Hue > 1)
281         Обновляет Hue операцией -= с FMath::FloorToFloat(Hue)
284       Записывает в HistogramGraph->GetGraphLine(LineIndex)->Color значение FLinearColor::MakeFromHSV8(static_cast<uint8>(Hue * 255), 200, 244)
285       Записывает в HistogramGraph->GetGraphLine(LineIndex)->LineName значение DataName
286       Вызывает HistogramGraph->GetGraphLine(LineIndex)->Data.Append(LinesIt->Value.Samples)
287       Записывает в HistogramGraph->GetGraphLine(LineIndex)->LeftExtreme значение LinesIt->Value.LeftExtreme
288       Записывает в HistogramGraph->GetGraphLine(LineIndex)->RightExtreme значение LinesIt->Value.RightExtreme
290       Объявляет — int32 DummyY, StringSizeX;
291       Вызывает StringSize(Font, StringSizeX, DummyY, *LinesIt->Value.DataName.ToString())
292       Записывает в MaxStringSize значение StringSizeX > MaxStringSize ? StringSizeX : MaxStringSize
294       Операция — ++LineIndex
296       Если (bConstrainGraphToLocalMinMax)
298         Перебор — for (const FVector2D& SampleData : LinesIt->Value.Samples)
300           Если (SampleData.X >= TimeStampWindow.X && SampleData.X <= TimeStampWindow.Y)
302             Записывает в It->Value.Min.Y значение FMath::Min(It->Value.Min.Y, SampleData.Y)
303             Записывает в It->Value.Max.Y значение FMath::Max(It->Value.Max.Y, SampleData.Y)
309     Объявляет — FVector2D GraphSpaceSize;
310     Записывает в GraphSpaceSize.Y значение GraphSpaceSize.X = 0.8 / CollectedGraphs.Num()
312     Вызывает HistogramGraph->SetGraphScreenSize(CurrentX, CurrentX + GraphWidth, CurrentY, CurrentY + GraphHeight)
313     Обновляет CurrentX операцией += с GraphWidth + XGraphSpacing
314     Вызывает HistogramGraph->SetAxesMinMax(FVector2D(TimeStampWindow.X, It->Value.Min.Y), FVector2D(TimeStampWindow.Y, It->Value.Max.Y))
316     Вызывает HistogramGraph->DrawCursorOnGraph(true)
317     Вызывает HistogramGraph->UseTinyFont(CollectedGraphs.Num() >= 5)
318     Вызывает HistogramGraph->SetCursorLocation(FloatCastChecked<float>(SelectedEntry.TimeStamp, /* Precision */ 1./16.))
319     Вызывает HistogramGraph->SetNumThresholds(0)
320     Вызывает HistogramGraph->SetStyles(EGraphAxisStyle::Grid, EGraphDataStyle::Lines)
321     Вызывает HistogramGraph->SetBackgroundColor(GraphsBackgroundColor)
322     Вызывает HistogramGraph->SetLegendPosition(/*bShowHistogramLabelsOutside false ? ELegendPosition::Outside :*/ ELegendPosition::Inside)
323     Вызывает HistogramGraph->OffsetDataSets(/*bOffsetDataSet*/false)
324     Вызывает HistogramGraph->DrawExtremesOnGraph(bDrawExtremesOnGraphs)
325     Записывает в HistogramGraph->bVisible значение true
326     Вызывает HistogramGraph->Draw(Canvas)
328     Операция — ++GraphIndex
330     Если (++CurrentColumn >= NumberOfColumns)
332       Записывает в CurrentColumn значение 0
333       Операция — CurrentRow++
335       Записывает в CurrentX значение StartX
336       Обновляет CurrentY операцией -= с GraphHeight + YGraphSpacing
```

<a id="sym-954705"></a>

## FVisualLoggerCanvasRenderer::FGraphData::FGraphData

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 22 · function

```
FVisualLoggerCanvasRenderer::FGraphData::FGraphData()
```

AST · строки 22–22

```
22 Инициализирует — : Min(FVector2D(FLT_MAX, FLT_MAX)), Max(FVector2D(-FLT_MAX, -FLT_MAX))
22 Пустое тело функции.
```

<a id="sym-954706"></a>

## FVisualLoggerCanvasRenderer::FVisualLoggerCanvasRenderer

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 31 · prototype

```
FVisualLoggerCanvasRenderer::FVisualLoggerCanvasRenderer()
```

[Разбор связанной реализации](symbols-0955.md#sym-954698)

<a id="sym-954707"></a>

## FVisualLoggerCanvasRenderer::~FVisualLoggerCanvasRenderer

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 32 · prototype

```
FVisualLoggerCanvasRenderer::~FVisualLoggerCanvasRenderer()
```

[Разбор связанной реализации](symbols-0955.md#sym-954699)

<a id="sym-954708"></a>

## FVisualLoggerCanvasRenderer::DrawOnCanvas

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 34 · prototype

```
void FVisualLoggerCanvasRenderer::DrawOnCanvas(class UCanvas * Canvas,class APlayerController *)
```

[Разбор связанной реализации](symbols-0955.md#sym-954703)

<a id="sym-954709"></a>

## FVisualLoggerCanvasRenderer::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 35 · prototype

```
void FVisualLoggerCanvasRenderer::OnItemSelectionChanged(const FVisualLoggerDBRow & ChangedRow,int32 SelectedItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954701)

<a id="sym-954710"></a>

## FVisualLoggerCanvasRenderer::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 36 · prototype

```
void FVisualLoggerCanvasRenderer::ObjectSelectionChanged(const TArray<FName> & RowNames)
```

[Разбор связанной реализации](symbols-0955.md#sym-954702)

<a id="sym-954711"></a>

## FVisualLoggerCanvasRenderer::DirtyCachedData

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 37 · function

```
void FVisualLoggerCanvasRenderer::DirtyCachedData()
```

Выполняет присваивание bDirtyData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bDirtyData значение true
```

<a id="sym-954712"></a>

## FVisualLoggerCanvasRenderer::ResetData

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 38 · prototype

```
void FVisualLoggerCanvasRenderer::ResetData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954700)

<a id="sym-954713"></a>

## FVisualLoggerCanvasRenderer::DrawHistogramGraphs

Source/Developer/LogVisualizer/Private/VisualLoggerCanvasRenderer.h, строка 41 · prototype

```
void FVisualLoggerCanvasRenderer::DrawHistogramGraphs(class UCanvas * Canvas,class APlayerController *)
```

[Разбор связанной реализации](symbols-0955.md#sym-954704)

<a id="sym-954714"></a>

## FVisualLoggerCommands::FVisualLoggerCommands

Source/Developer/LogVisualizer/Private/VisualLoggerCommands.h, строка 16 · function

```
FVisualLoggerCommands::FVisualLoggerCommands()
```

AST · строки 16–18

```
17 Инициализирует — : TCommands<FVisualLoggerCommands>("VisualLogger", NSLOCTEXT("Contexts", "VisualLogger", "Visual Logger"), NAME_None, "LogVisualizerStyle")
18 Пустое тело функции.
```

<a id="sym-954715"></a>

## FVisualLoggerCommands::RegisterCommands

Source/Developer/LogVisualizer/Private/VisualLoggerCommands.h, строка 24 · function

```
void FVisualLoggerCommands::RegisterCommands()
```

AST · строки 24–39

```
26 Вызывает UI_COMMAND(StartRecording, "Start", "Start the debugger", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(StopRecording, "Stop", "Step over the current message", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(Pause, "Pause", "Stop the debugger", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(Resume, "Resume", "Resume", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(FreeCamera, "FreeCamera", "Enable free camera", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(LoadFromVLog, "Load", "Load external vlogs", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(SaveToVLog, "Save", "Save selected data to vlog file", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(SaveAllToVLog, "SaveAll", "Save all to vlog file", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(ToggleGraphs, "ToggleGraphs", "Toggle graphs visualization on/off", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(ResetData, "Clear", "Clear all data", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(Refresh, "Refresh", "Refresh UI from memory buffer", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(AutoScroll, "AutoScroll", "Maintains the cursor on the last recorded event", EUserInterfaceActionType::ToggleButton, FInputChord())
38 Вызывает UI_COMMAND(HideEmpty, "HideEmpty", "Hide logs without text information", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-954716"></a>

## FVisualLoggerDBRow::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 16 · function

```
void FVisualLoggerDBRow::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

AST · строки 16–23

```
18 Объявляет — const int32 ItemIndex = Items.Add(NewItem);
19 Объявляет — const int32 HiddenIndex = HiddenItems.Add(false);
20 Вызывает checkf(ItemIndex == HiddenIndex, TEXT("Items and HiddenItems should have matching indices."))
22 Вызывает DBEvents.OnNewItem.Broadcast(*this, ItemIndex)
```

<a id="sym-954717"></a>

## FVisualLoggerDBRow::MoveTo

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 25 · function

```
void FVisualLoggerDBRow::MoveTo(int32 Index)
```

AST · строки 25–33

```
27 Объявляет — const int32 OldItemIndex = CurrentItemIndex;
28 Записывает в CurrentItemIndex значение Items.IsValidIndex(Index) ? Index : INDEX_NONE
29 Если (OldItemIndex != CurrentItemIndex)
31   Вызывает DBEvents.OnItemSelectionChanged.Broadcast(*this, CurrentItemIndex)
```

<a id="sym-954718"></a>

## FVisualLoggerDBRow::GetCurrentItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 35 · function

```
const FVisualLogDevice::FVisualLogEntryItem & FVisualLoggerDBRow::GetCurrentItem() const
```

Границы Ctags · строки 35–39

```
37 Вызывает check(Items.IsValidIndex(CurrentItemIndex))
38 Возвращает Items[CurrentItemIndex]
```

<a id="sym-954719"></a>

## FVisualLoggerDBRow::SetItemVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 41 · function

```
void FVisualLoggerDBRow::SetItemVisibility(int32 ItemIndex,bool IsVisible)
```

AST · строки 41–50

```
43 Объявляет — const bool IsHidden = !IsVisible;
44 Если (HiddenItems[ItemIndex] != IsHidden)
46   Записывает в HiddenItems[ItemIndex] значение IsHidden
47   Обновляет NumHiddenItems операцией += с IsHidden ? 1 : -1
48   Вызывает check(NumHiddenItems >= 0)
```

<a id="sym-954720"></a>

## FVisualLoggerDBRow::GetClosestItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 52 · function

```
int32 FVisualLoggerDBRow::GetClosestItem(double Time) const
```

AST · строки 52–80

```
54 Объявляет — int32 BestItemIndex = INDEX_NONE;
55 Объявляет — double BestDistance = MAX_dbl;
56 Цикл — for (int32 Index = 0; Index < Items.Num(); Index++)
58   Объявляет — auto& CurrentEntryItem = Items[Index];
60   Если (IsItemVisible(Index) == false)
62     Переходит к следующей итерации — continue;
64   Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> OutCategories;
65   Объявляет — const double CurrentDist = FMath::Abs(Time - CurrentEntryItem.Entry.TimeStamp);
66   Если (CurrentDist < BestDistance)
68     Записывает в BestDistance значение CurrentDist
69     Записывает в BestItemIndex значение Index
73 Объявляет — const double CurrentDist = Items.IsValidIndex(CurrentItemIndex) && IsItemVisible(CurrentItemIndex) ? FMath::Abs(Time - Items[CurrentItemIndex].Entry.TimeStamp) : MAX_dbl;
74 Если (BestItemIndex != INDEX_NONE && CurrentDist > BestDistance)
76   Возвращает BestItemIndex
79 Возвращает CurrentItemIndex
```

<a id="sym-954721"></a>

## FVisualLoggerDBRow::GetClosestItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 82 · function

```
int32 FVisualLoggerDBRow::GetClosestItem(double Time,double ScrubTime) const
```

AST · строки 82–114

```
84 Объявляет — int32 BestItemIndex = INDEX_NONE;
85 Объявляет — double BestDistance = MAX_dbl;
86 Цикл — for (int32 Index = 0; Index < Items.Num(); Index++)
88   Объявляет — auto& CurrentEntryItem = Items[Index];
90   Если (CurrentEntryItem.Entry.TimeStamp > ScrubTime)
92     Выходит из ближайшего цикла или switch — break;
95   Если (IsItemVisible(Index) == false)
97     Переходит к следующей итерации — continue;
99   Объявляет — TArray<FVisualLoggerCategoryVerbosityPair> OutCategories;
100   Объявляет — const double CurrentDist = FMath::Abs(CurrentEntryItem.Entry.TimeStamp - Time);
101   Если (CurrentDist < BestDistance && CurrentEntryItem.Entry.TimeStamp <= Time)
103     Записывает в BestDistance значение CurrentDist
104     Записывает в BestItemIndex значение Index
108 Если (BestItemIndex != INDEX_NONE)
110   Возвращает BestItemIndex
113 Возвращает CurrentItemIndex
```

<a id="sym-954722"></a>

## FVisualLoggerDatabase::Get

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 116 · function

```
FVisualLoggerDatabase & FVisualLoggerDatabase::Get()
```

Границы Ctags · строки 116–119

```
118 Возвращает *StaticInstance
```

<a id="sym-954723"></a>

## FVisualLoggerDatabase::Initialize

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 121 · function

```
void FVisualLoggerDatabase::Initialize()
```

AST · строки 121–125

```
123 Записывает в StaticInstance значение MakeShareable(new FVisualLoggerDatabase)
124 Вызывает FVisualLoggerGraphsDatabase::Initialize()
```

<a id="sym-954724"></a>

## FVisualLoggerDatabase::Shutdown

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 127 · function

```
void FVisualLoggerDatabase::Shutdown()
```

AST · строки 127–131

```
129 Вызывает FVisualLoggerGraphsDatabase::Shutdown()
130 Вызывает StaticInstance.Reset()
```

<a id="sym-954725"></a>

## FVisualLoggerDatabase::Reset

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 133 · function

```
void FVisualLoggerDatabase::Reset()
```

AST · строки 133–140

```
135 Вызывает Rows.Reset()
136 Вызывает RowNameToIndex.Reset()
137 Вызывает SelectedRows.Reset()
138 Вызывает HiddenRows.Reset()
139 Вызывает FVisualLoggerGraphsDatabase::Get().Reset()
```

<a id="sym-954726"></a>

## FVisualLoggerDatabase::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 142 · function

```
void FVisualLoggerDatabase::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

AST · строки 142–169

```
144 Объявляет — const bool bCreateNew = RowNameToIndex.Contains(NewItem.OwnerName) == false;
145 Объявляет — int32 RowIndex = INDEX_NONE;
146 Объявляет — FVisualLoggerDBRow* CurrentRow = nullptr;
148 Если (bCreateNew)
150   Записывает в RowIndex значение Rows.Add(FVisualLoggerDBRow(DBEvents, NewItem.OwnerName, NewItem.OwnerDisplayName, NewItem.OwnerClassName))
151   Вызывает RowNameToIndex.Add(NewItem.OwnerName, RowIndex)
152   Записывает в CurrentRow значение &Rows[RowIndex]
153   Вызывает DBEvents.OnNewRow.Broadcast(*CurrentRow)
155 Иначе
157   Записывает в RowIndex значение RowNameToIndex[NewItem.OwnerName]
158   Если (ensure(Rows.IsValidIndex(RowIndex)))
160     Записывает в CurrentRow значение &Rows[RowIndex]
164 Если (CurrentRow)
166   Вызывает CurrentRow->AddItem(NewItem)
167   Вызывает FVisualLoggerGraphsDatabase::Get().AddItem(NewItem)
```

<a id="sym-954727"></a>

## FVisualLoggerDatabase::ContainsRowByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 171 · function

```
bool FVisualLoggerDatabase::ContainsRowByName(FName InName)
```

Возвращает результат RowNameToIndex.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает RowNameToIndex.Contains(InName)
```

<a id="sym-954728"></a>

## FVisualLoggerDatabase::GetRowByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 176 · function

```
FVisualLoggerDBRow & FVisualLoggerDatabase::GetRowByName(FName InName)
```

Границы Ctags · строки 176–182

```
178 Объявляет — const int32* Idx = RowNameToIndex.Find(InName);
179 Вызывает check(Idx)
181 Возвращает Rows[*Idx]
```

<a id="sym-954729"></a>

## FVisualLoggerDatabase::SelectRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 184 · function

```
void FVisualLoggerDatabase::SelectRow(FName InName,bool bDeselectOtherNodes)
```

AST · строки 184–216

```
186 Объявляет — const bool bAlreadySelected = SelectedRows.Find(InName) != INDEX_NONE;
187 Если (bAlreadySelected && (!bDeselectOtherNodes || SelectedRows.Num() == 1))
189   Завершает вызов без значения
192 Если (bDeselectOtherNodes)
194   Перебор — for (auto CurrentName : SelectedRows)
196     Если (CurrentName != InName)
198       Объявляет — FVisualLoggerDBRow& DBRow = GetRowByName(CurrentName);
199       Вызывает DBRow.MoveTo(INDEX_NONE)
202   Вызывает SelectedRows.Reset()
203   Если (bAlreadySelected)
205     Вызывает SelectedRows.AddUnique(InName)
206     Вызывает DBEvents.OnRowSelectionChanged.Broadcast(SelectedRows)
207     Завершает вызов без значения
211 Если (!bAlreadySelected)
213   Вызывает SelectedRows.AddUnique(InName)
214   Вызывает DBEvents.OnRowSelectionChanged.Broadcast(SelectedRows)
```

<a id="sym-954730"></a>

## FVisualLoggerDatabase::DeselectRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 218 · function

```
void FVisualLoggerDatabase::DeselectRow(FName InName)
```

AST · строки 218–229

```
220 Объявляет — const bool bSelected = SelectedRows.Find(InName) != INDEX_NONE;
221 Если (bSelected)
223   Объявляет — FVisualLoggerDBRow& DBRow = GetRowByName(InName);
224   Вызывает DBRow.MoveTo(INDEX_NONE)
226   Вызывает SelectedRows.RemoveSingleSwap(InName, EAllowShrinking::No)
227   Вызывает DBEvents.OnRowSelectionChanged.Broadcast(SelectedRows)
```

<a id="sym-954731"></a>

## FVisualLoggerDatabase::GetSelectedRows

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 231 · function

```
const TArray<FName> & FVisualLoggerDatabase::GetSelectedRows() const
```

Границы Ctags · строки 231–234

```
233 Возвращает SelectedRows
```

<a id="sym-954732"></a>

## FVisualLoggerDatabase::SetRowVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 236 · function

```
void FVisualLoggerDatabase::SetRowVisibility(FName RowName,bool SetAsVisible)
```

AST · строки 236–252

```
238 Объявляет — const bool IsVisible = HiddenRows.Find(RowName) == INDEX_NONE;
239 Если (IsVisible != SetAsVisible)
241   Если (SetAsVisible)
243     Вызывает HiddenRows.RemoveSingleSwap(RowName)
245   Иначе
247     Вызывает HiddenRows.AddUnique(RowName)
250   Вызывает DBEvents.OnRowChangedVisibility.Broadcast(RowName)
```

<a id="sym-954733"></a>

## FVisualLoggerDatabase::RemoveRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 254 · function

```
void FVisualLoggerDatabase::RemoveRow(FName RowName)
```

AST · строки 254–273

```
256 Если (SelectedRows.Find(RowName) != INDEX_NONE)
258   Вызывает SelectedRows.RemoveSwap(RowName)
260 Если (HiddenRows.Find(RowName) != INDEX_NONE)
262   Вызывает HiddenRows.RemoveSwap(RowName)
264 Если (RowNameToIndex.Contains(RowName))
266   Объявляет — const int32 RemovedIndex = RowNameToIndex.FindAndRemoveChecked(RowName);
267   Вызывает Rows.RemoveAtSwap(RemovedIndex, EAllowShrinking::No)
268   Если (Rows.IsValidIndex(RemovedIndex))
270     Записывает в RowNameToIndex[Rows[RemovedIndex].GetOwnerName()] значение RemovedIndex
```

<a id="sym-954734"></a>

## FVisualLoggerGraph::IsDataVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 279 · function

```
bool FVisualLoggerGraph::IsDataVisible(FName DataName) const
```

AST · строки 279–282

```
281 Возвращает HiddenGraphs.Contains(DataName) == false
```

<a id="sym-954735"></a>

## FVisualLoggerGraph::SetDataVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 284 · function

```
void FVisualLoggerGraph::SetDataVisibility(FName DataName,bool IsVisible)
```

AST · строки 284–294

```
286 Если (IsVisible)
288   Вызывает HiddenGraphs.Remove(DataName)
290 Иначе
292   Вызывает HiddenGraphs.AddUnique(DataName)
```

<a id="sym-954736"></a>

## FVisualLoggerGraph::FindOrAddDataByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 296 · function

```
FVisualLoggerGraphData & FVisualLoggerGraph::FindOrAddDataByName(FName DataName)
```

Границы Ctags · строки 296–308

```
298 Если (DataNameToIndex.Contains(DataName))
300   Возвращает DataGraphs[DataNameToIndex[DataName]]
303 Объявляет — const int32 Index = DataGraphs.Add(FVisualLoggerGraphData(DataName));
304 Вызывает DataNameToIndex.Add(DataName, Index)
305 Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphDataNameAddedEvent.Broadcast(OwnerName, GraphName, DataName)
307 Возвращает DataGraphs[Index]
```

<a id="sym-954737"></a>

## FVisualLoggerGraphsDatabase::Get

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 314 · function

```
FVisualLoggerGraphsDatabase & FVisualLoggerGraphsDatabase::Get()
```

Границы Ctags · строки 314–317

```
316 Возвращает *StaticInstance
```

<a id="sym-954738"></a>

## FVisualLoggerGraphsDatabase::Initialize

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 319 · function

```
void FVisualLoggerGraphsDatabase::Initialize()
```

AST · строки 319–322

```
321 Записывает в StaticInstance значение MakeShareable(new FVisualLoggerGraphsDatabase)
```

<a id="sym-954739"></a>

## FVisualLoggerGraphsDatabase::Shutdown

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 324 · function

```
void FVisualLoggerGraphsDatabase::Shutdown()
```

Передаёт управление StaticInstance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает StaticInstance.Reset()
```

<a id="sym-954740"></a>

## FVisualLoggerGraphsDatabase::Reset

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 329 · function

```
void FVisualLoggerGraphsDatabase::Reset()
```

AST · строки 329–333

```
331 Вызывает OwnerNameToGraphs.Reset()
332 Вызывает HiddenGraphs.Reset()
```

<a id="sym-954741"></a>

## FVisualLoggerGraphsDatabase::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 335 · function

```
void FVisualLoggerGraphsDatabase::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

AST · строки 335–366

```
337 Объявляет — FVisualLoggerGraphHelper* GraphHelperPtr = OwnerNameToGraphs.Find(NewItem.OwnerName);
338 Если (!GraphHelperPtr)
340   Записывает в GraphHelperPtr значение &OwnerNameToGraphs.Add(NewItem.OwnerName)
342 Объявляет — FVisualLoggerGraphHelper& GraphHelper = *GraphHelperPtr;
344 Перебор — for (const FVisualLogHistogramSample& HistogramSample : NewItem.Entry.HistogramSamples)
346   Объявляет — int32 GraphIndex = INDEX_NONE;
347   Если (GraphHelper.GraphNameToIndex.Contains(HistogramSample.GraphName) == false)
349     Объявляет — FVisualLoggerGraph Graph(NewItem.OwnerName);
350     Вызывает Graph.SetGraphName(HistogramSample.GraphName)
351     Записывает в GraphIndex значение GraphHelper.AllGraphs.Add(Graph)
352     Вызывает GraphHelper.GraphNameToIndex.Add(HistogramSample.GraphName, GraphIndex)
354     Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphAddedEvent.Broadcast(NewItem.OwnerName, HistogramSample.GraphName)
356   Иначе
358     Записывает в GraphIndex значение GraphHelper.GraphNameToIndex[HistogramSample.GraphName]
361   Вызывает check(GraphIndex != INDEX_NONE)
362   Объявляет — FVisualLoggerGraphData& GraphData = GraphHelper.AllGraphs[GraphIndex].FindOrAddDataByName(HistogramSample.DataName);
363   Вызывает GraphData.Samples.Add(HistogramSample.SampleValue)
364   Вызывает GraphData.TimeStamps.Add(NewItem.Entry.TimeStamp)
```

<a id="sym-954742"></a>

## FVisualLoggerGraphsDatabase::IsGraphVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 368 · function

```
bool FVisualLoggerGraphsDatabase::IsGraphVisible(FName OwnerName,FName GraphName)
```

AST · строки 368–371

```
370 Возвращает HiddenGraphs.Find(*(OwnerName.ToString() + TEXT("$") + GraphName.ToString())) == INDEX_NONE
```

<a id="sym-954743"></a>

## FVisualLoggerGraphsDatabase::SetGraphVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 373 · function

```
void FVisualLoggerGraphsDatabase::SetGraphVisibility(FName OwnerName,FName GraphName,bool SetAsVisible)
```

AST · строки 373–390

```
375 Объявляет — const FName FullName = *(OwnerName.ToString() + TEXT("$") + GraphName.ToString());
376 Объявляет — const bool IsVisible = HiddenGraphs.Find(FullName) == INDEX_NONE;
377 Если (IsVisible != SetAsVisible)
379   Если (SetAsVisible)
381     Вызывает HiddenGraphs.RemoveSingleSwap(FullName)
383   Иначе
385     Вызывает HiddenGraphs.Add(FullName)
388   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnGraphChangedVisibilityEvent.Broadcast(GraphName)
```

<a id="sym-954744"></a>

## FVisualLoggerGraphsDatabase::ContainsGraphByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 392 · function

```
bool FVisualLoggerGraphsDatabase::ContainsGraphByName(FName OwnerName,FName GraphName)
```

AST · строки 392–396

```
394 Объявляет — const FVisualLoggerGraphHelper& GraphHelper = OwnerNameToGraphs.FindOrAdd(OwnerName);
395 Возвращает GraphHelper.GraphNameToIndex.Contains(GraphName)
```

<a id="sym-954745"></a>

## FVisualLoggerGraphsDatabase::GetGraphByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 398 · function

```
FVisualLoggerGraph & FVisualLoggerGraphsDatabase::GetGraphByName(FName OwnerName,FName GraphName)
```

Границы Ctags · строки 398–406

```
400 Объявляет — FVisualLoggerGraphHelper& GraphHelper = OwnerNameToGraphs.FindOrAdd(OwnerName);
401 Объявляет — const bool bContainsRow = GraphHelper.GraphNameToIndex.Contains(GraphName);
402 Вызывает check(bContainsRow)
404 Объявляет — const int32 GraphIndex = GraphHelper.GraphNameToIndex[GraphName];
405 Возвращает GraphHelper.AllGraphs[GraphIndex]
```

<a id="sym-954746"></a>

## FVisualLoggerGraphsDatabase::GetGraphsByOwnerName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 408 · function

```
const TArray<FVisualLoggerGraph> & FVisualLoggerGraphsDatabase::GetGraphsByOwnerName(FName OwnerName)
```

Границы Ctags · строки 408–412

```
410 Объявляет — const FVisualLoggerGraphHelper& GraphHelper = OwnerNameToGraphs.FindOrAdd(OwnerName);
411 Возвращает GraphHelper.AllGraphs
```

<a id="sym-954747"></a>

## FVisualLoggerEditorInterface::GetRowClassName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 417 · function

```
const FName & FVisualLoggerEditorInterface::GetRowClassName(FName RowName) const
```

Границы Ctags · строки 417–420

```
419 Возвращает FVisualLoggerDatabase::Get().GetRowByName(RowName).GetOwnerClassName()
```

<a id="sym-954748"></a>

## FVisualLoggerEditorInterface::GetSelectedItemIndex

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 422 · function

```
int32 FVisualLoggerEditorInterface::GetSelectedItemIndex(FName RowName) const
```

AST · строки 422–425

```
424 Возвращает FVisualLoggerDatabase::Get().GetRowByName(RowName).GetCurrentItemIndex()
```

<a id="sym-954749"></a>

## FVisualLoggerEditorInterface::GetRowItems

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 427 · function

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & FVisualLoggerEditorInterface::GetRowItems(FName RowName)
```

Границы Ctags · строки 427–430

```
429 Возвращает FVisualLoggerDatabase::Get().GetRowByName(RowName).GetItems()
```

<a id="sym-954750"></a>

## FVisualLoggerEditorInterface::GetSelectedItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 432 · function

```
const FVisualLogDevice::FVisualLogEntryItem & FVisualLoggerEditorInterface::GetSelectedItem(FName RowName) const
```

Границы Ctags · строки 432–435

```
434 Возвращает FVisualLoggerDatabase::Get().GetRowByName(RowName).GetCurrentItem()
```

<a id="sym-954751"></a>

## FVisualLoggerEditorInterface::GetSelectedRows

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 437 · function

```
const TArray<FName> & FVisualLoggerEditorInterface::GetSelectedRows() const
```

Границы Ctags · строки 437–440

```
439 Возвращает FVisualLoggerDatabase::Get().GetSelectedRows()
```

<a id="sym-954752"></a>

## FVisualLoggerEditorInterface::IsRowVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 442 · function

```
bool FVisualLoggerEditorInterface::IsRowVisible(FName RowName) const
```

AST · строки 442–445

```
444 Возвращает FVisualLoggerDatabase::Get().IsRowVisible(RowName)
```

<a id="sym-954753"></a>

## FVisualLoggerEditorInterface::GetWorld

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 447 · function

```
UWorld * FVisualLoggerEditorInterface::GetWorld() const
```

AST · строки 447–450

```
449 Возвращает FLogVisualizer::Get().GetWorld()
```

<a id="sym-954754"></a>

## FVisualLoggerEditorInterface::IsItemVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 452 · function

```
bool FVisualLoggerEditorInterface::IsItemVisible(FName RowName,int32 ItemIndex) const
```

AST · строки 452–455

```
454 Возвращает FVisualLoggerDatabase::Get().GetRowByName(RowName).IsItemVisible(ItemIndex)
```

<a id="sym-954755"></a>

## FVisualLoggerEditorInterface::GetHelperActor

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 457 · function

```
AActor * FVisualLoggerEditorInterface::GetHelperActor(UWorld * InWorld) const
```

AST · строки 457–482

```
459 Объявляет — UWorld* World = InWorld ? InWorld : GetWorld();
460 Если (World == nullptr)
462   Возвращает nullptr
465 Если (TActorIterator<AVisualLoggerRenderingActor> It(World); It)
467   Возвращает *It
470 Объявляет — FActorSpawnParameters SpawnInfo;
471 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
474 Записывает в SpawnInfo.bAllowDuringConstructionScript значение true
476 Ветка препроцессора — #if WITH_EDITOR
478   Записывает в SpawnInfo.bHideFromSceneOutliner значение true
481 Возвращает World->SpawnActor<AVisualLoggerRenderingActor>(SpawnInfo)
```

<a id="sym-954756"></a>

## FVisualLoggerEditorInterface::MatchCategoryFilters

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.cpp, строка 484 · function

```
bool FVisualLoggerEditorInterface::MatchCategoryFilters(const FString & String,ELogVerbosity::Type Verbosity)
```

AST · строки 484–487

```
486 Возвращает FVisualLoggerFilters::Get().ShouldDisplayCategoryByString(String, Verbosity)
```

<a id="sym-954757"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 14 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FItemSelectionChangedEvent,const FVisualLoggerDBRow &,int32)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FItemSelectionChangedEvent,const FVisualLoggerDBRow &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-954758"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 15 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FNewItemEvent,const FVisualLoggerDBRow &,int32)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FNewItemEvent,const FVisualLoggerDBRow &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-954759"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 16 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FNewRowEvent,const FVisualLoggerDBRow &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FNewRowEvent,const FVisualLoggerDBRow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954760"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 17 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRowSelectionChangedEvent,const TArray<FName> &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRowSelectionChangedEvent,const TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954761"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 18 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRowChangedVisibilityEvent,const FName &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRowChangedVisibilityEvent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954762"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 19 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRowRemovedEvent,const FName &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRowRemovedEvent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954763"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 21 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphChangedVisibilityEvent,const FName &)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphChangedVisibilityEvent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954764"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 22 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGraphAddedEvent,const FName &,const FName &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphAddedEvent,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-954765"></a>

## FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 23 · prototype

```
FVisualLoggerDBEvents::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnGraphDataNameAddedEvent,const FName &,const FName &,const FName &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphDataNameAddedEvent,const FName &,const FName &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-954766"></a>

## FVisualLoggerDBRow::FVisualLoggerDBRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 40 · function

```
FVisualLoggerDBRow::FVisualLoggerDBRow(FVisualLoggerDBEvents & InEvents,const FName & InOwnerName,const FName & InOwnerDisplayName,const FName & InOwnerClassName)
```

AST · строки 40–45

```
41 Инициализирует — : DBEvents(InEvents) , OwnerName(InOwnerName) , OwnerDisplayName(InOwnerDisplayName) , OwnerClassName(InOwnerClassName)
45 Пустое тело функции.
```

<a id="sym-954767"></a>

## FVisualLoggerDBRow::GetOwnerName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 47 · function

```
const FName & FVisualLoggerDBRow::GetOwnerName() const
```

Границы Ctags · строки 47–47

```
47 Возвращает OwnerName
```

<a id="sym-954768"></a>

## FVisualLoggerDBRow::GetOwnerDisplayName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 48 · function

```
const FName & FVisualLoggerDBRow::GetOwnerDisplayName() const
```

Границы Ctags · строки 48–48

```
48 Возвращает OwnerDisplayName
```

<a id="sym-954769"></a>

## FVisualLoggerDBRow::GetOwnerClassName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 49 · function

```
const FName & FVisualLoggerDBRow::GetOwnerClassName() const
```

Границы Ctags · строки 49–49

```
49 Возвращает OwnerClassName
```

<a id="sym-954770"></a>

## FVisualLoggerDBRow::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 51 · prototype

```
void FVisualLoggerDBRow::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

[Разбор связанной реализации](symbols-0955.md#sym-954716)

<a id="sym-954771"></a>

## FVisualLoggerDBRow::GetItems

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 52 · function

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & FVisualLoggerDBRow::GetItems() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Items
```

<a id="sym-954772"></a>

## FVisualLoggerDBRow::MoveTo

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 54 · prototype

```
void FVisualLoggerDBRow::MoveTo(int32 Index)
```

[Разбор связанной реализации](symbols-0955.md#sym-954717)

<a id="sym-954773"></a>

## FVisualLoggerDBRow::GetCurrentItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 55 · prototype

```
const FVisualLogDevice::FVisualLogEntryItem & FVisualLoggerDBRow::GetCurrentItem() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954718)

<a id="sym-954774"></a>

## FVisualLoggerDBRow::GetCurrentItemIndex

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 56 · function

```
int32 FVisualLoggerDBRow::GetCurrentItemIndex() const
```

AST · строки 56–56

```
56 Возвращает CurrentItemIndex
```

<a id="sym-954775"></a>

## FVisualLoggerDBRow::IsRowVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 58 · function

```
bool FVisualLoggerDBRow::IsRowVisible() const
```

AST · строки 58–62

```
60 Возвращает !bHiddenBySearchFilter && GetNumberOfHiddenItems() != GetItems().Num()
```

<a id="sym-954776"></a>

## FVisualLoggerDBRow::SetItemVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 63 · prototype

```
void FVisualLoggerDBRow::SetItemVisibility(int32 ItemIndex,bool IsVisible)
```

[Разбор связанной реализации](symbols-0955.md#sym-954719)

<a id="sym-954777"></a>

## FVisualLoggerDBRow::IsItemVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 64 · function

```
bool FVisualLoggerDBRow::IsItemVisible(int32 ItemIndex) const
```

AST · строки 64–64

```
64 Возвращает HiddenItems[ItemIndex] == false
```

<a id="sym-954778"></a>

## FVisualLoggerDBRow::GetNumberOfHiddenItems

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 65 · function

```
int32 FVisualLoggerDBRow::GetNumberOfHiddenItems() const
```

AST · строки 65–65

```
65 Возвращает NumHiddenItems
```

<a id="sym-954779"></a>

## FVisualLoggerDBRow::SetHiddenBySearchFilter

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 66 · function

```
void FVisualLoggerDBRow::SetHiddenBySearchFilter(const bool bInHiddenBySearchFilter)
```

Выполняет присваивание bHiddenBySearchFilter из bInHiddenBySearchFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bHiddenBySearchFilter значение bInHiddenBySearchFilter
```

<a id="sym-954780"></a>

## FVisualLoggerDBRow::GetClosestItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 72 · prototype

```
int32 FVisualLoggerDBRow::GetClosestItem(double Time) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954720)

<a id="sym-954781"></a>

## FVisualLoggerDBRow::GetClosestItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 73 · prototype

```
int32 FVisualLoggerDBRow::GetClosestItem(double Time,double ScrubTime) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954721)

<a id="sym-954782"></a>

## FVisualLoggerDatabase::Get

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 93 · prototype

```
FVisualLoggerDatabase & FVisualLoggerDatabase::Get()
```

[Разбор связанной реализации](symbols-0955.md#sym-954722)

<a id="sym-954783"></a>

## FVisualLoggerDatabase::Initialize

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 94 · prototype

```
void FVisualLoggerDatabase::Initialize()
```

[Разбор связанной реализации](symbols-0955.md#sym-954723)

<a id="sym-954784"></a>

## FVisualLoggerDatabase::Shutdown

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 95 · prototype

```
void FVisualLoggerDatabase::Shutdown()
```

[Разбор связанной реализации](symbols-0955.md#sym-954724)

<a id="sym-954785"></a>

## FVisualLoggerDatabase::Reset

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 97 · prototype

```
void FVisualLoggerDatabase::Reset()
```

[Разбор связанной реализации](symbols-0955.md#sym-954725)

<a id="sym-954786"></a>

## FVisualLoggerDatabase::GetEvents

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 98 · function

```
FVisualLoggerDBEvents & FVisualLoggerDatabase::GetEvents()
```

Границы Ctags · строки 98–98

```
98 Возвращает DBEvents
```

<a id="sym-954787"></a>

## FVisualLoggerDatabase::NumberOfRows

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 100 · function

```
int32 FVisualLoggerDatabase::NumberOfRows()
```

Возвращает результат Rows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает Rows.Num()
```

<a id="sym-954788"></a>

## FVisualLoggerDatabase::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 101 · prototype

```
void FVisualLoggerDatabase::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

[Разбор связанной реализации](symbols-0955.md#sym-954726)

<a id="sym-954789"></a>

## FVisualLoggerDatabase::GetConstRowIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 102 · function

```
FConstRowIterator FVisualLoggerDatabase::GetConstRowIterator() const
```

Возвращает результат Rows.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Rows.CreateConstIterator()
```

<a id="sym-954790"></a>

## FVisualLoggerDatabase::GetRowIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 103 · function

```
FRowIterator FVisualLoggerDatabase::GetRowIterator()
```

Возвращает результат Rows.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает Rows.CreateIterator()
```

<a id="sym-954791"></a>

## FVisualLoggerDatabase::ContainsRowByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 105 · prototype

```
bool FVisualLoggerDatabase::ContainsRowByName(FName InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954727)

<a id="sym-954792"></a>

## FVisualLoggerDatabase::GetRowByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 106 · prototype

```
FVisualLoggerDBRow & FVisualLoggerDatabase::GetRowByName(FName InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954728)

<a id="sym-954793"></a>

## FVisualLoggerDatabase::SelectRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 108 · prototype

```
void FVisualLoggerDatabase::SelectRow(FName InName,bool bDeselectOtherNodes=false)
```

[Разбор связанной реализации](symbols-0955.md#sym-954729)

<a id="sym-954794"></a>

## FVisualLoggerDatabase::DeselectRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 109 · prototype

```
void FVisualLoggerDatabase::DeselectRow(FName InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954730)

<a id="sym-954795"></a>

## FVisualLoggerDatabase::IsRowSelected

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 110 · function

```
bool FVisualLoggerDatabase::IsRowSelected(FName InName) const
```

AST · строки 110–110

```
110 Возвращает SelectedRows.Find(InName) != INDEX_NONE
```

<a id="sym-954796"></a>

## FVisualLoggerDatabase::GetSelectedRows

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 111 · prototype

```
const TArray<FName> & FVisualLoggerDatabase::GetSelectedRows() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954731)

<a id="sym-954797"></a>

## FVisualLoggerDatabase::IsRowVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 113 · function

```
bool FVisualLoggerDatabase::IsRowVisible(FName RowName) const
```

AST · строки 113–113

```
113 Возвращает HiddenRows.Find(RowName) == INDEX_NONE
```

<a id="sym-954798"></a>

## FVisualLoggerDatabase::SetRowVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 114 · prototype

```
void FVisualLoggerDatabase::SetRowVisibility(FName RowName,bool IsVisible)
```

[Разбор связанной реализации](symbols-0955.md#sym-954732)

<a id="sym-954799"></a>

## FVisualLoggerDatabase::RemoveRow

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 116 · prototype

```
void FVisualLoggerDatabase::RemoveRow(FName RowName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954733)

<a id="sym-954800"></a>

## FVisualLoggerGraphData::FVisualLoggerGraphData

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 137 · function

```
FVisualLoggerGraphData::FVisualLoggerGraphData(FName InDataName)
```

AST · строки 137–137

```
137 Инициализирует — : DataName(InDataName)
137 Пустое тело функции.
```

<a id="sym-954801"></a>

## FVisualLoggerGraph::FVisualLoggerGraph

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 145 · function

```
FVisualLoggerGraph::FVisualLoggerGraph(FName InOwnerName)
```

AST · строки 145–145

```
145 Инициализирует — : OwnerName(InOwnerName)
145 Пустое тело функции.
```

<a id="sym-954802"></a>

## FVisualLoggerGraph::GetOwnerName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 147 · function

```
FName FVisualLoggerGraph::GetOwnerName() const
```

AST · строки 147–147

```
147 Возвращает OwnerName
```

<a id="sym-954803"></a>

## FVisualLoggerGraph::GetGraphName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 148 · function

```
FName FVisualLoggerGraph::GetGraphName() const
```

AST · строки 148–148

```
148 Возвращает GraphName
```

<a id="sym-954804"></a>

## FVisualLoggerGraph::SetGraphName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 149 · function

```
void FVisualLoggerGraph::SetGraphName(FName InGraphName)
```

Выполняет присваивание GraphName из InGraphName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в GraphName значение InGraphName
```

<a id="sym-954805"></a>

## FVisualLoggerGraph::IsDataVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 151 · prototype

```
bool FVisualLoggerGraph::IsDataVisible(FName DataName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954734)

<a id="sym-954806"></a>

## FVisualLoggerGraph::SetDataVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 152 · prototype

```
void FVisualLoggerGraph::SetDataVisibility(FName DataName,bool IsVisible)
```

[Разбор связанной реализации](symbols-0955.md#sym-954735)

<a id="sym-954807"></a>

## FVisualLoggerGraph::ContainsDataByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 154 · function

```
bool FVisualLoggerGraph::ContainsDataByName(FName DataName) const
```

Возвращает результат DataNameToIndex.Contains с аргументами DataName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает DataNameToIndex.Contains(DataName)
```

<a id="sym-954808"></a>

## FVisualLoggerGraph::FindOrAddDataByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 155 · prototype

```
FVisualLoggerGraphData & FVisualLoggerGraph::FindOrAddDataByName(FName DataName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954736)

<a id="sym-954809"></a>

## FVisualLoggerGraph::GetConstDataIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 157 · function

```
FConstDataIterator FVisualLoggerGraph::GetConstDataIterator() const
```

Возвращает результат DataGraphs.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает DataGraphs.CreateConstIterator()
```

<a id="sym-954810"></a>

## FVisualLoggerGraph::GetDataIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 158 · function

```
FDataIterator FVisualLoggerGraph::GetDataIterator()
```

Возвращает результат DataGraphs.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает DataGraphs.CreateIterator()
```

<a id="sym-954811"></a>

## FVisualLoggerGraphsDatabase::Get

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 184 · prototype

```
FVisualLoggerGraphsDatabase & FVisualLoggerGraphsDatabase::Get()
```

[Разбор связанной реализации](symbols-0955.md#sym-954737)

<a id="sym-954812"></a>

## FVisualLoggerGraphsDatabase::Initialize

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 185 · prototype

```
void FVisualLoggerGraphsDatabase::Initialize()
```

[Разбор связанной реализации](symbols-0955.md#sym-954738)

<a id="sym-954813"></a>

## FVisualLoggerGraphsDatabase::Shutdown

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 186 · prototype

```
void FVisualLoggerGraphsDatabase::Shutdown()
```

[Разбор связанной реализации](symbols-0955.md#sym-954739)

<a id="sym-954814"></a>

## FVisualLoggerGraphsDatabase::Reset

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 187 · prototype

```
void FVisualLoggerGraphsDatabase::Reset()
```

[Разбор связанной реализации](symbols-0955.md#sym-954740)

<a id="sym-954815"></a>

## FVisualLoggerGraphsDatabase::AddItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 189 · prototype

```
void FVisualLoggerGraphsDatabase::AddItem(const FVisualLogDevice::FVisualLogEntryItem & NewItem)
```

[Разбор связанной реализации](symbols-0955.md#sym-954741)

<a id="sym-954816"></a>

## FVisualLoggerGraphsDatabase::IsGraphVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 191 · prototype

```
bool FVisualLoggerGraphsDatabase::IsGraphVisible(FName OwnerName,FName GraphName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954742)

<a id="sym-954817"></a>

## FVisualLoggerGraphsDatabase::SetGraphVisibility

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 192 · prototype

```
void FVisualLoggerGraphsDatabase::SetGraphVisibility(FName OwnerName,FName GraphName,bool IsVisible)
```

[Разбор связанной реализации](symbols-0955.md#sym-954743)

<a id="sym-954818"></a>

## FVisualLoggerGraphsDatabase::ContainsGraphByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 194 · prototype

```
bool FVisualLoggerGraphsDatabase::ContainsGraphByName(FName OwnerName,FName GraphName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954744)

<a id="sym-954819"></a>

## FVisualLoggerGraphsDatabase::GetGraphByName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 195 · prototype

```
FVisualLoggerGraph & FVisualLoggerGraphsDatabase::GetGraphByName(FName OwnerName,FName GraphName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954745)

<a id="sym-954820"></a>

## FVisualLoggerGraphsDatabase::ContainsHistogramGraphs

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 196 · function

```
bool FVisualLoggerGraphsDatabase::ContainsHistogramGraphs() const
```

AST · строки 196–196

```
196 Возвращает OwnerNameToGraphs.Num() > 0
```

<a id="sym-954821"></a>

## FVisualLoggerGraphsDatabase::GetGraphsByOwnerName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 198 · prototype

```
const TArray<FVisualLoggerGraph> & FVisualLoggerGraphsDatabase::GetGraphsByOwnerName(FName OwnerName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954746)

<a id="sym-954822"></a>

## FVisualLoggerGraphsDatabase::GetConstGraphsIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 200 · function

```
FConstGraphIterator FVisualLoggerGraphsDatabase::GetConstGraphsIterator(FName OwnerName)
```

AST · строки 200–200

```
200 Возвращает OwnerNameToGraphs.FindOrAdd(OwnerName).AllGraphs.CreateConstIterator()
```

<a id="sym-954823"></a>

## FVisualLoggerGraphsDatabase::GetGraphsIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 201 · function

```
FGraphIterator FVisualLoggerGraphsDatabase::GetGraphsIterator(FName OwnerName)
```

AST · строки 201–201

```
201 Возвращает OwnerNameToGraphs.FindOrAdd(OwnerName).AllGraphs.CreateIterator()
```

<a id="sym-954824"></a>

## FVisualLoggerGraphsDatabase::GetConstOwnersIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 203 · function

```
FConstOwnersIterator FVisualLoggerGraphsDatabase::GetConstOwnersIterator()
```

Возвращает результат OwnerNameToGraphs.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает OwnerNameToGraphs.CreateConstIterator()
```

<a id="sym-954825"></a>

## FVisualLoggerGraphsDatabase::GetOwnersIterator

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 204 · function

```
FOwnersIterator FVisualLoggerGraphsDatabase::GetOwnersIterator()
```

Возвращает результат OwnerNameToGraphs.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает OwnerNameToGraphs.CreateIterator()
```

<a id="sym-954826"></a>

## FVisualLoggerEditorInterface::Get

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 216 · function

```
IVisualLoggerEditorInterface * FVisualLoggerEditorInterface::Get()
```

AST · строки 216–216

```
216 Объявляет — static FVisualLoggerEditorInterface EditorInterface;
216 Возвращает &EditorInterface
```

<a id="sym-954827"></a>

## FVisualLoggerEditorInterface::GetRowClassName

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 218 · prototype

```
const FName & FVisualLoggerEditorInterface::GetRowClassName(FName RowName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954747)

<a id="sym-954828"></a>

## FVisualLoggerEditorInterface::GetSelectedItemIndex

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 219 · prototype

```
int32 FVisualLoggerEditorInterface::GetSelectedItemIndex(FName RowName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954748)

<a id="sym-954829"></a>

## FVisualLoggerEditorInterface::GetRowItems

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 220 · prototype

```
const TArray<FVisualLogDevice::FVisualLogEntryItem> & FVisualLoggerEditorInterface::GetRowItems(FName RowName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954749)

<a id="sym-954830"></a>

## FVisualLoggerEditorInterface::GetSelectedItem

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 221 · prototype

```
const FVisualLogDevice::FVisualLogEntryItem & FVisualLoggerEditorInterface::GetSelectedItem(FName RowName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954750)

<a id="sym-954831"></a>

## FVisualLoggerEditorInterface::GetSelectedRows

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 223 · prototype

```
const TArray<FName> & FVisualLoggerEditorInterface::GetSelectedRows() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954751)

<a id="sym-954832"></a>

## FVisualLoggerEditorInterface::IsRowVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 224 · prototype

```
bool FVisualLoggerEditorInterface::IsRowVisible(FName RowName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954752)

<a id="sym-954833"></a>

## FVisualLoggerEditorInterface::IsItemVisible

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 225 · prototype

```
bool FVisualLoggerEditorInterface::IsItemVisible(FName RowName,int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954754)

<a id="sym-954834"></a>

## FVisualLoggerEditorInterface::GetWorld

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 226 · prototype

```
UWorld * FVisualLoggerEditorInterface::GetWorld() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954753)

<a id="sym-954835"></a>

## FVisualLoggerEditorInterface::GetHelperActor

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 227 · prototype

```
AActor * FVisualLoggerEditorInterface::GetHelperActor(UWorld * InWorld=nullptr) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954755)

<a id="sym-954836"></a>

## FVisualLoggerEditorInterface::MatchCategoryFilters

Source/Developer/LogVisualizer/Private/VisualLoggerDatabase.h, строка 229 · prototype

```
bool FVisualLoggerEditorInterface::MatchCategoryFilters(const FString & String,ELogVerbosity::Type Verbosity=ELogVerbosity::All)
```

[Разбор связанной реализации](symbols-0955.md#sym-954756)

<a id="sym-954837"></a>

## AVisualLoggerHUD::AVisualLoggerHUD

Source/Developer/LogVisualizer/Private/VisualLoggerHUD.cpp, строка 19 · function

```
AVisualLoggerHUD::AVisualLoggerHUD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Вызывает SetHidden(false)
24 Записывает в TextRenderInfo.bEnableShadow значение true
```

<a id="sym-954838"></a>

## AVisualLoggerHUD::DisplayMaterials

Source/Developer/LogVisualizer/Private/VisualLoggerHUD.cpp, строка 27 · function

```
bool AVisualLoggerHUD::DisplayMaterials(float X,float & Y,float DY,UMeshComponent * MeshComp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-954839"></a>

## AVisualLoggerHUD::PostRender

Source/Developer/LogVisualizer/Private/VisualLoggerHUD.cpp, строка 32 · function

```
void AVisualLoggerHUD::PostRender()
```

AST · строки 32–75

```
34 Объявляет — static const FColor TextColor(200, 200, 128, 255);
36 Вызывает Super::Super::PostRender()
38 Если (bShowHUD)
40   Объявляет — AVisualLoggerCameraController* DebugCamController = Cast<AVisualLoggerCameraController>(PlayerOwner);
41   Если ( DebugCamController != NULL )
43     Объявляет — FCanvasTextItem TextItem( FVector2D::ZeroVector, FText::GetEmpty(), GEngine->GetSmallFont(), TextColor);
44     Записывает в TextItem.FontRenderInfo значение TextRenderInfo
45     Объявляет — float X = Canvas->SizeX * 0.025f+1;
46     Объявляет — float Y = Canvas->SizeX * 0.025f+1;
48     Объявляет — FVector const CamLoc = DebugCamController->PlayerCameraManager->GetCameraLocation();
49     Объявляет — FRotator const CamRot = DebugCamController->PlayerCameraManager->GetCameraRotation();
51     Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true, this);
52     Объявляет — FHitResult Hit;
53     Объявляет — bool bHit = GetWorld()->LineTraceSingleByChannel(Hit, CamLoc, CamRot.Vector() * 100000.f + CamLoc, ECC_Pawn, TraceParams);
54     Если ( bHit )
56       Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Under cursor: '%s'"), *Hit.HitObjectHandle.GetName()))
57       Вызывает Canvas->DrawItem( TextItem, X, Y )
59       Вызывает DrawDebugLine( GetWorld(), Hit.Location, Hit.Location+Hit.Normal*30.f, FColor::White )
61     Иначе
63       Записывает в TextItem.Text значение LOCTEXT("NotActorUnderCursor", "Not actor under cursor" )
65     Вызывает Canvas->DrawItem( TextItem, X, Y )
66     Обновляет Y операцией += с static_cast<float>(TextItem.DrawnSize.Y)
68     Если (DebugCamController->PickedActor.IsValid())
70       Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("Selected: '%s'"), *DebugCamController->PickedActor->GetName()))
71       Вызывает Canvas->DrawItem( TextItem, X, Y )
```

<a id="sym-954840"></a>

## AVisualLoggerHUD::DisplayMaterials

Source/Developer/LogVisualizer/Private/VisualLoggerHUD.h, строка 20 · prototype

```
bool AVisualLoggerHUD::DisplayMaterials(float X,float & Y,float DY,UMeshComponent * MeshComp)
```

[Разбор связанной реализации](symbols-0955.md#sym-954838)

<a id="sym-954841"></a>

## AVisualLoggerHUD::PostRender

Source/Developer/LogVisualizer/Private/VisualLoggerHUD.h, строка 23 · prototype

```
void AVisualLoggerHUD::PostRender()
```

[Разбор связанной реализации](symbols-0955.md#sym-954839)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-954842"></a>

## AVisualLoggerRenderingActor::AVisualLoggerRenderingActor

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 12 · function

```
AVisualLoggerRenderingActor::AVisualLoggerRenderingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–27

```
13 Инициализирует — : Super(ObjectInitializer)
15 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
17   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.AddUObject(this, &AVisualLoggerRenderingActor::OnItemSelectionChanged)
18   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.AddUObject(this, &AVisualLoggerRenderingActor::ObjectSelectionChanged)
19   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowChangedVisibility.AddUObject(this, &AVisualLoggerRenderingActor::ObjectVisibilityChanged)
21   Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.AddUObject(this, &AVisualLoggerRenderingActor::OnFiltersChanged)
24 Ветка препроцессора — #if VLOG_TEST_DEBUG_RENDERING
25   Вызывает AddDebugRendering()
```

<a id="sym-954843"></a>

## AVisualLoggerRenderingActor::~AVisualLoggerRenderingActor

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 29 · function

```
AVisualLoggerRenderingActor::~AVisualLoggerRenderingActor()
```

AST · строки 29–38

```
31 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
33   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnItemSelectionChanged.RemoveAll(this)
34   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowSelectionChanged.RemoveAll(this)
35   Вызывает FVisualLoggerDatabase::Get().GetEvents().OnRowChangedVisibility.RemoveAll(this)
36   Вызывает FLogVisualizer::Get().GetEvents().OnFiltersChanged.RemoveAll(this)
```

<a id="sym-954844"></a>

## AVisualLoggerRenderingActor::ObjectVisibilityChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 40 · function

```
void AVisualLoggerRenderingActor::ObjectVisibilityChanged(const FName & RowName)
```

AST · строки 40–60

```
42 Если (DebugShapesPerRow.Contains(RowName) == false)
44   Завершает вызов без значения
47 Объявляет — FTimelineDebugShapes& ShapesCache = DebugShapesPerRow[RowName];
48 Вызывает ShapesCache.Reset()
50 Если (FVisualLoggerDatabase::Get().IsRowVisible(RowName))
52   Объявляет — const FVisualLoggerDBRow &DBRow = FVisualLoggerDatabase::Get().GetRowByName(RowName);
53   Если (DBRow.GetCurrentItemIndex() != INDEX_NONE)
55     Вызывает GetDebugShapes(DBRow.GetItems()[DBRow.GetCurrentItemIndex()].Entry, true, ShapesCache)
59 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-954845"></a>

## AVisualLoggerRenderingActor::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 62 · function

```
void AVisualLoggerRenderingActor::ObjectSelectionChanged(const TArray<FName> & Selection)
```

AST · строки 62–97

```
64 Если (Selection.Num() > 0)
66   Перебор — for (auto CurrentName : Selection)
68     Если (DebugShapesPerRow.Contains(CurrentName) == false)
70       Вызывает DebugShapesPerRow.Add(CurrentName)
71       Объявляет — FVisualLoggerDBRow &DBRow = FVisualLoggerDatabase::Get().GetRowByName(CurrentName);
72       Объявляет — FTimelineDebugShapes& ShapesCache = DebugShapesPerRow[CurrentName];
73       Перебор — for (const auto &CurrentEntry : DBRow.GetItems())
75         Если (CurrentEntry.Entry.Location != FVector::ZeroVector)
77           Вызывает ShapesCache.LogEntriesPath.Add(CurrentEntry.Entry.Location)
83   Цикл — for (TMap<FName, FTimelineDebugShapes>::TIterator It(DebugShapesPerRow); It; ++It)
85     Если (Selection.Find(It->Key) == INDEX_NONE)
87       Вызывает It.RemoveCurrent()
91 Иначе
93   Вызывает DebugShapesPerRow.Reset()
95 Записывает в CachedRowSelection значение Selection
96 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-954846"></a>

## AVisualLoggerRenderingActor::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 99 · function

```
void AVisualLoggerRenderingActor::OnItemSelectionChanged(const FVisualLoggerDBRow & DBRow,const int32 ItemIndex)
```

AST · строки 99–126

```
101 Объявляет — const FName RowName = DBRow.GetOwnerName();
103 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
104 Перебор — for (auto& Extension : AllExtensions)
106   Вызывает Extension.Value->DrawData(FVisualLoggerEditorInterface::Get(), nullptr)
109 Если (DebugShapesPerRow.Contains(RowName) == false)
111   Завершает вызов без значения
114 Если (FVisualLoggerDatabase::Get().IsRowVisible(RowName) == false || DBRow.GetItems().IsValidIndex(ItemIndex) == false)
116   Завершает вызов без значения
119 Объявляет — FTimelineDebugShapes& ShapesCache = DebugShapesPerRow[RowName];
120 Вызывает ShapesCache.Reset()
121 Объявляет — const TArray<FVisualLogDevice::FVisualLogEntryItem>& Entries = DBRow.GetItems();
122 Объявляет — const int32 CurrentItemIndex = DBRow.GetCurrentItemIndex();
123 Вызывает GetDebugShapes(Entries[CurrentItemIndex].Entry, true, ShapesCache)
125 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-954847"></a>

## AVisualLoggerRenderingActor::ResetRendering

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 128 · function

```
void AVisualLoggerRenderingActor::ResetRendering()
```

AST · строки 128–133

```
130 Вызывает CachedRowSelection.Reset()
131 Вызывает DebugShapesPerRow.Reset()
132 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-954848"></a>

## AVisualLoggerRenderingActor::OnFiltersChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 135 · function

```
void AVisualLoggerRenderingActor::OnFiltersChanged()
```

AST · строки 135–156

```
137 Объявляет — const TMap<FName, FVisualLogExtensionInterface*>& AllExtensions = FVisualLogger::Get().GetAllExtensions();
138 Перебор — for (auto& Extension : AllExtensions)
140   Вызывает Extension.Value->DrawData(FVisualLoggerEditorInterface::Get(), nullptr)
143 Вызывает DebugShapesPerRow.Reset()
144 Объявляет — const TArray<FName>& RowNames = FVisualLoggerDatabase::Get().GetSelectedRows();
145 Перебор — for (FName CurrentName : RowNames)
147   Объявляет — FVisualLoggerDBRow& DBRow = FVisualLoggerDatabase::Get().GetRowByName(CurrentName);
148   Объявляет — FTimelineDebugShapes& ShapesCache = DebugShapesPerRow.FindOrAdd(CurrentName);
149   Вызывает ShapesCache.Reset()
150   Если (DBRow.GetCurrentItemIndex() != INDEX_NONE)
152     Вызывает GetDebugShapes(DBRow.GetCurrentItem().Entry, true, ShapesCache)
155 Вызывает MarkComponentsRenderStateDirty()
```

<a id="sym-954849"></a>

## AVisualLoggerRenderingActor::AddDebugRendering

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 159 · function

```
void AVisualLoggerRenderingActor::AddDebugRendering()
```

AST · строки 159–205

```
161 Объявляет — const float Thickness = 2;
164 Объявляет — const FVector BoxExtent(100, 100, 100);
165 Объявляет — const FBox Box(FVector(128), FVector(300));
166 Вызывает TestDebugShapes.Boxes.Add(FDebugRenderSceneProxy::FDebugBox(Box, FColor::Red))
167 Объявляет — FTransform Trans;
168 Вызывает Trans.SetRotation(FQuat::MakeFromEuler(FVector(0.1, 0.2, 1.2)))
169 Вызывает TestDebugShapes.Boxes.Add(FDebugRenderSceneProxy::FDebugBox(Box, FColor::Red, Trans))
172 Объявляет — const FVector Orgin = FVector(400,0,128);
173 Объявляет — const FVector Direction = FVector(0,0,1);
174 Объявляет — const float Length = 300;
176 Объявляет — FVector YAxis, ZAxis;
177 Вызывает Direction.FindBestAxisVectors(YAxis, ZAxis)
178 Вызывает TestDebugShapes.Cones.Add(FDebugRenderSceneProxy::FCone(FScaleMatrix(FVector(Length)) * FMatrix(Direction, YAxis, ZAxis, Orgin), 30, 30, FColor::Blue))
181 Объявляет — const FVector Start = FVector(700, 0, 128);
182 Объявляет — const FVector End = FVector(700, 0, 128+300);
183 Объявляет — const float Radius = 200;
184 Объявляет — const float HalfHeight = 150;
185 Вызывает TestDebugShapes.Cylinders.Add(FDebugRenderSceneProxy::FWireCylinder(Start + FVector(0, 0, HalfHeight), (End - Start).GetSafeNormal(), Radius, HalfHeight, FColor::Magenta))
189 Объявляет — const FVector Base = FVector(1000, 0, 128);
190 Объявляет — const float HalfHeight = 150;
191 Объявляет — const float Radius = 50;
192 Объявляет — const FQuat Rotation = FQuat::Identity;
194 Объявляет — const FMatrix Axes = FQuatRotationTranslationMatrix(Rotation, FVector::ZeroVector);
195 Объявляет — const FVector XAxis = Axes.GetScaledAxis(EAxis::X);
196 Объявляет — const FVector YAxis = Axes.GetScaledAxis(EAxis::Y);
197 Объявляет — const FVector ZAxis = Axes.GetScaledAxis(EAxis::Z);
199 Вызывает TestDebugShapes.Capsules.Add(FDebugRenderSceneProxy::FCapsule(Base, Radius, XAxis, YAxis, ZAxis, HalfHeight, FColor::Yellow))
202 Объявляет — const float Radius = 50;
203 Вызывает TestDebugShapes.Points.Add(FDebugRenderSceneProxy::FSphere(10, FVector(1300, 0, 128), FColor::White))
```

<a id="sym-954850"></a>

## AVisualLoggerRenderingActor::IterateDebugShapes

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 208 · function

```
void AVisualLoggerRenderingActor::IterateDebugShapes(const TFunction<void (const AVisualLoggerRenderingActorBase::FTimelineDebugShapes & Shapes)> Callback)
```

AST · строки 208–218

```
210 Перебор — for (auto& CurrentShapes : DebugShapesPerRow)
212   Вызывает Callback(CurrentShapes.Value)
215 Ветка препроцессора — #if VLOG_TEST_DEBUG_RENDERING
216   Вызывает Callback(TestDebugShapes)
```

<a id="sym-954851"></a>

## AVisualLoggerRenderingActor::MatchCategoryFilters

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.cpp, строка 220 · function

```
bool AVisualLoggerRenderingActor::MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

AST · строки 220–223

```
222 Возвращает FVisualLoggerFilters::Get().ShouldDisplayCategory(CategoryName, Verbosity)
```

<a id="sym-954852"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChanged,class AActor *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,class AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954853"></a>

## AVisualLoggerRenderingActor::~AVisualLoggerRenderingActor

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 27 · prototype

```
UE_API AVisualLoggerRenderingActor::~AVisualLoggerRenderingActor()
```

[Разбор связанной реализации](symbols-0955.md#sym-954843)

<a id="sym-954854"></a>

## AVisualLoggerRenderingActor::ResetRendering

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 28 · prototype

```
UE_API void AVisualLoggerRenderingActor::ResetRendering()
```

[Разбор связанной реализации](symbols-0955.md#sym-954847)

<a id="sym-954855"></a>

## AVisualLoggerRenderingActor::ObjectVisibilityChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 29 · prototype

```
UE_API void AVisualLoggerRenderingActor::ObjectVisibilityChanged(const FName & RowName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954844)

<a id="sym-954856"></a>

## AVisualLoggerRenderingActor::ObjectSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 30 · prototype

```
UE_API void AVisualLoggerRenderingActor::ObjectSelectionChanged(const TArray<FName> & Selection)
```

[Разбор связанной реализации](symbols-0955.md#sym-954845)

<a id="sym-954857"></a>

## AVisualLoggerRenderingActor::OnItemSelectionChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 31 · prototype

```
UE_API void AVisualLoggerRenderingActor::OnItemSelectionChanged(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954846)

<a id="sym-954858"></a>

## AVisualLoggerRenderingActor::IterateDebugShapes

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 33 · prototype

```
UE_API void AVisualLoggerRenderingActor::IterateDebugShapes(TFunction<void (const FTimelineDebugShapes &)> Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-954859"></a>

## AVisualLoggerRenderingActor::MatchCategoryFilters

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 34 · prototype

```
UE_API bool AVisualLoggerRenderingActor::MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954851)

<a id="sym-954860"></a>

## AVisualLoggerRenderingActor::OnFiltersChanged

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 36 · prototype

```
UE_API void AVisualLoggerRenderingActor::OnFiltersChanged()
```

[Разбор связанной реализации](symbols-0955.md#sym-954848)

<a id="sym-954861"></a>

## AVisualLoggerRenderingActor::AddDebugRendering

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActor.h, строка 42 · prototype

```
UE_API void AVisualLoggerRenderingActor::AddDebugRendering()
```

[Разбор связанной реализации](symbols-0955.md#sym-954849)

<a id="sym-954862"></a>

## FVisualLoggerSceneProxy::GetTypeHash

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 25 · function

```
SIZE_T FVisualLoggerSceneProxy::GetTypeHash() const
```

AST · строки 25–29

```
27 Объявляет — static size_t UniquePointer;
28 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-954863"></a>

## FVisualLoggerSceneProxy::FVisualLoggerSceneProxy

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 31 · function

```
FVisualLoggerSceneProxy::FVisualLoggerSceneProxy(const UVisualLoggerRenderingComponent * InComponent)
```

AST · строки 31–39

```
32 Инициализирует — : FDebugRenderSceneProxy(InComponent)
34 Записывает в DrawType значение SolidAndWireMeshes
35 Записывает в ViewFlagName значение TEXT("VisLog")
36 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*ViewFlagName))
37 Записывает в bWantsSelectionOutline значение false
38 Записывает в FarClippingDistance значение InComponent->GetFarClippingDistance()
```

<a id="sym-954864"></a>

## FVisualLoggerSceneProxy::GetViewRelevance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 41 · function

```
FPrimitiveViewRelevance FVisualLoggerSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 41–49

```
43 Объявляет — FPrimitiveViewRelevance Result;
44 Записывает в Result.bDrawRelevance значение IsShown(View)
45 Записывает в Result.bDynamicRelevance значение true
47 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = IsShown(View) && GIsEditor
48 Возвращает Result
```

<a id="sym-954865"></a>

## FVisualLoggerSceneProxy::GetMemoryFootprint

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 51 · function

```
uint32 FVisualLoggerSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 51–51

```
51 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-954866"></a>

## UVisualLoggerRenderingComponent::UVisualLoggerRenderingComponent

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 54 · function

```
UVisualLoggerRenderingComponent::UVisualLoggerRenderingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–57

```
55 Инициализирует — : Super(ObjectInitializer)
56 Пустое тело функции.
```

<a id="sym-954867"></a>

## UVisualLoggerRenderingComponent::SetFarClippingDistance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 59 · function

```
void UVisualLoggerRenderingComponent::SetFarClippingDistance(double Distance)
```

AST · строки 59–66

```
61 Если (FarClippingDistance != Distance)
63   Записывает в FarClippingDistance значение Distance
64   Вызывает MarkRenderStateDirty()
```

<a id="sym-954868"></a>

## UVisualLoggerRenderingComponent::CreateDebugSceneProxy

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 69 · function

```
FDebugRenderSceneProxy * UVisualLoggerRenderingComponent::CreateDebugSceneProxy()
```

AST · строки 69–97

```
71 Объявляет — AVisualLoggerRenderingActorBase* RenderingActor = Cast<AVisualLoggerRenderingActorBase>(GetOuter());
72 Если (RenderingActor == nullptr)
74   Возвращает nullptr
77 Объявляет — ULogVisualizerSettings *Settings = ULogVisualizerSettings::StaticClass()->GetDefaultObject<ULogVisualizerSettings>();
78 Объявляет — FVisualLoggerSceneProxy *VLogSceneProxy = new FVisualLoggerSceneProxy(this);
79 Записывает в VLogSceneProxy->SolidMeshMaterial значение Settings->GetDebugMeshMaterial()
81 Вызывает RenderingActor->IterateDebugShapes([VLogSceneProxy] (const AVisualLoggerRenderingActorBase::FTimelineDebugShapes& Shapes) { VLogSceneProxy->Spheres.Append(Shapes.Points); VLogSceneProxy->Lines.Append(Shapes.Lines); VLogSceneProxy->Circles.Append(Shapes.Circles); VLogSceneProxy->Boxes.Append(Shapes.Boxes); VLogSceneProxy->Meshes.Append(Shapes.Meshes); VLogSceneProxy->Cones.Append(Shapes.Cones); VLogSceneProxy->Texts.Append(Shapes.Texts); VLogSceneProxy->Cylinders.Append(Shapes.Cylinders); VLogSceneProxy->ArrowLines.Append(Shapes.Arrows); VLogSceneProxy->Capsules.Append(Shapes.Capsules); VLogSceneProxy->CoordinateSystems.Append(Shapes.CoordinateSystems); })
96 Возвращает VLogSceneProxy
```

<a id="sym-954869"></a>

## UVisualLoggerRenderingComponent::CreateDebugSceneProxy::__anon305d55ba0102

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 82 · function

```
UVisualLoggerRenderingComponent::CreateDebugSceneProxy::__anon305d55ba0102(const AVisualLoggerRenderingActorBase::FTimelineDebugShapes& Shapes)
```

Лямбда AST · строки 82–94

```
81 Захват лямбды — [VLogSceneProxy]
83 Вызывает VLogSceneProxy->Spheres.Append(Shapes.Points)
84 Вызывает VLogSceneProxy->Lines.Append(Shapes.Lines)
85 Вызывает VLogSceneProxy->Circles.Append(Shapes.Circles)
86 Вызывает VLogSceneProxy->Boxes.Append(Shapes.Boxes)
87 Вызывает VLogSceneProxy->Meshes.Append(Shapes.Meshes)
88 Вызывает VLogSceneProxy->Cones.Append(Shapes.Cones)
89 Вызывает VLogSceneProxy->Texts.Append(Shapes.Texts)
90 Вызывает VLogSceneProxy->Cylinders.Append(Shapes.Cylinders)
91 Вызывает VLogSceneProxy->ArrowLines.Append(Shapes.Arrows)
92 Вызывает VLogSceneProxy->Capsules.Append(Shapes.Capsules)
93 Вызывает VLogSceneProxy->CoordinateSystems.Append(Shapes.CoordinateSystems)
```

<a id="sym-954870"></a>

## UVisualLoggerRenderingComponent::CalcBounds

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 99 · function

```
FBoxSphereBounds UVisualLoggerRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 99–107

```
101 Объявляет — FBox MyBounds;
102 Вызывает MyBounds.Init()
104 Записывает в MyBounds значение FBox(FVector(-HALF_WORLD_MAX, -HALF_WORLD_MAX, -HALF_WORLD_MAX), FVector(HALF_WORLD_MAX, HALF_WORLD_MAX, HALF_WORLD_MAX))
106 Возвращает MyBounds
```

<a id="sym-954871"></a>

## AVisualLoggerRenderingActorBase::AVisualLoggerRenderingActorBase

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 109 · function

```
AVisualLoggerRenderingActorBase::AVisualLoggerRenderingActorBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 109–116

```
110 Инициализирует — : Super(ObjectInitializer)
112 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
113 Записывает в RootComponent значение SceneComponent
115 Записывает в RenderingComponent значение CreateDefaultSubobject<UVisualLoggerRenderingComponent>(TEXT("RenderingComponent"))
```

<a id="sym-954872"></a>

## AVisualLoggerRenderingActorBase::~AVisualLoggerRenderingActorBase

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 118 · function

```
AVisualLoggerRenderingActorBase::~AVisualLoggerRenderingActorBase()
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-954873"></a>

## AVisualLoggerRenderingActorBase::SetFarClippingDistance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 122 · function

```
void AVisualLoggerRenderingActorBase::SetFarClippingDistance(double Distance)
```

AST · строки 122–128

```
124 Если (RenderingComponent != nullptr)
126   Вызывает RenderingComponent->SetFarClippingDistance(Distance)
```

<a id="sym-954874"></a>

## AVisualLoggerRenderingActorBase::GetFarClippingDistance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 130 · function

```
double AVisualLoggerRenderingActorBase::GetFarClippingDistance() const
```

AST · строки 130–133

```
132 Возвращает (RenderingComponent != nullptr) ? RenderingComponent->GetFarClippingDistance() : 0.0
```

<a id="sym-954875"></a>

## __anon305d55ba0211::IsPolygonWindingCorrect

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 137 · function

```
bool __anon305d55ba0211::IsPolygonWindingCorrect(const TArray<FVector> & Verts)
```

AST · строки 137–148

```
140 Если (Verts.Num() >= 3)
142   Объявляет — const FVector SurfaceNormal = FVector::CrossProduct(Verts[1] - Verts[0], Verts[2] - Verts[0]);
143   Объявляет — const double TestDot = FVector::DotProduct(SurfaceNormal, FVector::UpVector);
144   Возвращает TestDot > 0.
147 Возвращает false
```

<a id="sym-954876"></a>

## __anon305d55ba0211::GetPolygonMesh

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 150 · function

```
void __anon305d55ba0211::GetPolygonMesh(const FVisualLogShapeElement * ElementToDraw,FDebugRenderSceneProxy::FMesh & TestMesh,const FVector3f & VertexOffset=FVector3f::ZeroVector)
```

AST · строки 150–195

```
152 Записывает в TestMesh.Color значение ElementToDraw->GetFColor()
154 Объявляет — FClipSMPolygon InPoly(ElementToDraw->Points.Num());
155 Записывает в InPoly.FaceNormal значение FVector::UpVector
157 Объявляет — const bool bHasCorrectWinding = IsPolygonWindingCorrect(ElementToDraw->Points);
158 Если (bHasCorrectWinding)
160   Цикл — for (int32 Index = 0; Index < ElementToDraw->Points.Num(); Index++)
162     Объявляет — FClipSMVertex v1;
163     Записывает в v1.Pos значение (FVector3f)ElementToDraw->Points[Index]
164     Вызывает InPoly.Vertices.Add(v1)
167 Иначе
169   Цикл — for (int32 Index = ElementToDraw->Points.Num() - 1; Index >= 0; Index--)
171     Объявляет — FClipSMVertex v1;
172     Записывает в v1.Pos значение (FVector3f)ElementToDraw->Points[Index]
173     Вызывает InPoly.Vertices.Add(v1)
177 Объявляет — TArray<FClipSMTriangle> OutTris;
179 Объявляет — const bool bTriangulated = FGeomTools::TriangulatePoly(OutTris, InPoly, false);
180 Если (bTriangulated)
182   Объявляет — int32 LastIndex = 0;
184   Вызывает FGeomTools::RemoveRedundantTriangles(OutTris)
185   Перебор — for (const auto& CurrentTri : OutTris)
187     Вызывает TestMesh.Vertices.Add(FDynamicMeshVertex(CurrentTri.Vertices[0].Pos + VertexOffset))
188     Вызывает TestMesh.Vertices.Add(FDynamicMeshVertex(CurrentTri.Vertices[1].Pos + VertexOffset))
189     Вызывает TestMesh.Vertices.Add(FDynamicMeshVertex(CurrentTri.Vertices[2].Pos + VertexOffset))
190     Вызывает TestMesh.Indices.Add(LastIndex++)
191     Вызывает TestMesh.Indices.Add(LastIndex++)
192     Вызывает TestMesh.Indices.Add(LastIndex++)
```

<a id="sym-954877"></a>

## AVisualLoggerRenderingActorBase::GetDebugShapes

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 198 · function

```
void AVisualLoggerRenderingActorBase::GetDebugShapes(const FVisualLogEntry & InEntry,bool bAddEntryLocationPointer,AVisualLoggerRenderingActorBase::FTimelineDebugShapes & DebugShapes)
```

AST · строки 198–592

```
200 Объявляет — const FVisualLogEntry* Entry = &InEntry;
201 Объявляет — const FVisualLogShapeElement* ElementToDraw = Entry->ElementsToDraw.GetData();
202 Объявляет — const int32 ElementsCount = Entry->ElementsToDraw.Num();
204 Если (bAddEntryLocationPointer)
206   Объявляет — constexpr float Length = 100;
207   Объявляет — const FVector DirectionNorm = FVector::UpVector;
208   Объявляет — FVector YAxis, ZAxis;
209   Вызывает DirectionNorm.FindBestAxisVectors(YAxis, ZAxis)
210   Вызывает DebugShapes.Cones.Add(FDebugRenderSceneProxy::FCone(FScaleMatrix(FVector(Length)) * FMatrix(DirectionNorm, YAxis, ZAxis, Entry->Location), 5, 5, FColor::Red))
213 Если (DebugShapes.LogEntriesPath.Num())
215   Объявляет — FVector Location = DebugShapes.LogEntriesPath[0];
216   Цикл — for (int32 Index = 1; Index < DebugShapes.LogEntriesPath.Num(); ++Index)
218     Объявляет — const FVector CurrentLocation = DebugShapes.LogEntriesPath[Index];
219     Вызывает DebugShapes.Lines.Add(FDebugRenderSceneProxy::FDebugLine(Location, CurrentLocation, FColor(160, 160, 240), 2.0))
220     Записывает в Location значение CurrentLocation
224 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementsCount; ++ElementIndex, ++ElementToDraw)
226   Если (!MatchCategoryFilters(ElementToDraw->Category, ElementToDraw->Verbosity))
228     Переходит к следующей итерации — continue;
231   Объявляет — const FVector3f CorridorOffset = (FVector3f)FDebugDrawing::NavOffset * 1.25f;
232   Объявляет — const FColor Color = ElementToDraw->GetFColor();
233   Объявляет — const EVisualLoggerShapeElement ElementType = ElementToDraw->GetType();
235   Объявляет — const FDebugRenderSceneProxy::EDrawType DrawTypeOverride = ( (ElementType == EVisualLoggerShapeElement::WireBox) || (ElementType == EVisualLoggerShapeElement::WireSphere) || (ElementType == EVisualLoggerShapeElement::WireCapsule) || (ElementType == EVisualLoggerShapeElement::WireCone) || (ElementType == EVisualLoggerShapeElement::WireCylinder) || (ElementType == EVisualLoggerShapeElement::WireCircle)) ? FDebugRenderSceneProxy::EDrawType::WireMesh : FDebugRenderSceneProxy::EDrawType::Invalid;
243   Выбор ветви — switch (ElementType)
245     Ветка EVisualLoggerShapeElement::SinglePoint
246     Ветка EVisualLoggerShapeElement::Sphere
247     Ветка EVisualLoggerShapeElement::WireSphere
249       Объявляет — const float Radius = float(ElementToDraw->Radius);
250       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
251       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
253       Цикл — for (int32 Index = 0; Index < NumPoints; ++Index)
255         Объявляет — const FVector& Point = ElementToDraw->Points[Index];
256         Вызывает DebugShapes.Points.Add(FDebugRenderSceneProxy::FSphere(Radius, Point, Color, DrawTypeOverride))
257         Если (bDrawLabel)
259           Объявляет — const FString PrintString = NumPoints == 1 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index);
260           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, Point, Color.WithAlpha(255)))
264       Выходит из ближайшего цикла или switch — break;
265     Ветка EVisualLoggerShapeElement::Polygon
267       Объявляет — FDebugRenderSceneProxy::FMesh TestMesh;
268       Вызывает GetPolygonMesh(ElementToDraw, TestMesh, CorridorOffset)
269       Вызывает DebugShapes.Meshes.Add(TestMesh)
271       Цикл — for (int32 VIdx = 0; VIdx < ElementToDraw->Points.Num(); VIdx++)
273         Вызывает DebugShapes.Lines.Add(FDebugRenderSceneProxy::FDebugLine( ElementToDraw->Points[VIdx] + (FVector)CorridorOffset, ElementToDraw->Points[(VIdx + 1) % ElementToDraw->Points.Num()] + (FVector)CorridorOffset, FColor::Cyan, 2) )
281       Выходит из ближайшего цикла или switch — break;
282     Ветка EVisualLoggerShapeElement::Mesh
284       Операция — struct FHeaderData { int32 VerticesNum, FacesNum; FHeaderData(const FVector& InVector) : VerticesNum(static_cast<int32>(InVector.X)), FacesNum(static_cast<int32>(InVector.Y)) {} }
289       Объявляет — const FHeaderData HeaderData(ElementToDraw->Points[0]);
291       Объявляет — FDebugRenderSceneProxy::FMesh TestMesh;
292       Записывает в TestMesh.Color значение ElementToDraw->GetFColor()
293       Объявляет — int32 StartIndex = 1;
294       Объявляет — int32 EndIndex = StartIndex + HeaderData.VerticesNum;
295       Цикл — for (int32 VIdx = StartIndex; VIdx < EndIndex; VIdx++)
297         Объявляет — const FVector& CurrentPoint = ElementToDraw->Points[VIdx];
298         Вызывает TestMesh.Vertices.Add(FVector3f(CurrentPoint))
299         Обновляет TestMesh.Box операцией += с CurrentPoint
303       Записывает в StartIndex значение EndIndex
304       Записывает в EndIndex значение StartIndex + HeaderData.FacesNum
305       Цикл — for (int32 VIdx = StartIndex; VIdx < EndIndex; VIdx++)
307         Объявляет — const FVector &CurrentFace = ElementToDraw->Points[VIdx];
308         Вызывает TestMesh.Indices.Add(static_cast<uint32>(CurrentFace.X))
309         Вызывает TestMesh.Indices.Add(static_cast<uint32>(CurrentFace.Y))
310         Вызывает TestMesh.Indices.Add(static_cast<uint32>(CurrentFace.Z))
312       Вызывает DebugShapes.Meshes.Add(TestMesh)
314       Выходит из ближайшего цикла или switch — break;
315     Ветка EVisualLoggerShapeElement::Segment
317       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
318       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
319       Объявляет — const FVector* Location = ElementToDraw->Points.GetData();
320       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
322       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, Location += 2)
324         Вызывает DebugShapes.Lines.Add(FDebugRenderSceneProxy::FDebugLine(*Location, *(Location + 1), Color, Thickness))
326         Если (bDrawLabel)
328           Объявляет — const FString PrintString = NumPoints == 2 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index / 2);
329           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, (*Location + (*(Location + 1) - *Location) / 2), Color.WithAlpha(255)))
333       Выходит из ближайшего цикла или switch — break;
334     Ветка EVisualLoggerShapeElement::Path
336       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
337       Объявляет — FVector Location = ElementToDraw->Points[0];
338       Цикл — for (int32 Index = 1; Index < ElementToDraw->Points.Num(); ++Index)
340         Объявляет — const FVector CurrentLocation = ElementToDraw->Points[Index];
341         Вызывает DebugShapes.Lines.Add(FDebugRenderSceneProxy::FDebugLine(Location, CurrentLocation, Color, Thickness))
342         Записывает в Location значение CurrentLocation
345       Выходит из ближайшего цикла или switch — break;
346     Ветка EVisualLoggerShapeElement::Box
347     Ветка EVisualLoggerShapeElement::WireBox
349       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
350       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
351       Объявляет — const FVector* BoxExtent = ElementToDraw->Points.GetData();
352       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
354       Объявляет — FTransform Transform(ElementToDraw->TransformationMatrix);
355       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, BoxExtent += 2)
357         Объявляет — const FBox Box = FBox(*BoxExtent, *(BoxExtent + 1));
358         Вызывает DebugShapes.Boxes.Add(FDebugRenderSceneProxy::FDebugBox(Box, Color, Transform, DrawTypeOverride, Thickness))
360         Если (bDrawLabel)
362           Объявляет — const FString PrintString = NumPoints == 2 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index / 2);
363           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, Transform.TransformPosition(Box.GetCenter()), Color.WithAlpha(255)))
367       Выходит из ближайшего цикла или switch — break;
368     Ветка EVisualLoggerShapeElement::Cone
369     Ветка EVisualLoggerShapeElement::WireCone
371       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
372       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
373       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
375         Объявляет — const FVector Origin = ElementToDraw->Points[Index];
376         Объявляет — const FVector Direction = ElementToDraw->Points[Index + 1].GetSafeNormal();
377         Объявляет — const FVector Angles = ElementToDraw->Points[Index + 2];
378         Объявляет — const double Length = Angles.X;
380         Объявляет — FVector YAxis, ZAxis;
381         Вызывает Direction.FindBestAxisVectors(YAxis, ZAxis)
382         Вызывает DebugShapes.Cones.Add(FDebugRenderSceneProxy::FCone(FScaleMatrix(FVector(Length)) * FMatrix(Direction, YAxis, ZAxis, Origin), static_cast<float>(Angles.Y), static_cast<float>(Angles.Z), Color, DrawTypeOverride, Thickness))
385         Если (bDrawLabel)
387           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(ElementToDraw->Description, Origin, Color.WithAlpha(255)))
391       Выходит из ближайшего цикла или switch — break;
392     Ветка EVisualLoggerShapeElement::Cylinder
393     Ветка EVisualLoggerShapeElement::WireCylinder
395       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
396       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
397       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
399         Объявляет — const FVector Start = ElementToDraw->Points[Index];
400         Объявляет — const FVector End = ElementToDraw->Points[Index + 1];
401         Объявляет — const FVector OtherData = ElementToDraw->Points[Index + 2];
402         Объявляет — const float HalfHeight = FloatCastChecked<float>(0.5 * (End - Start).Size(), UE::LWC::DefaultFloatPrecision);
403         Объявляет — const FVector Center = 0.5 * (Start + End);
404         Вызывает DebugShapes.Cylinders.Add(FDebugRenderSceneProxy::FWireCylinder(Center , (End - Start).GetSafeNormal() , static_cast<float>(OtherData.X) , HalfHeight, Color, DrawTypeOverride, Thickness))
408         Если (bDrawLabel)
410           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(ElementToDraw->Description, Center, Color.WithAlpha(255)))
414       Выходит из ближайшего цикла или switch — break;
415     Ветка EVisualLoggerShapeElement::Capsule
416     Ветка EVisualLoggerShapeElement::WireCapsule
418       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
419       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
420       Цикл — for (int32 Index = 0; Index + 2 < ElementToDraw->Points.Num(); Index += 3)
422         Объявляет — const FVector Base = ElementToDraw->Points[Index + 0];
423         Объявляет — const FVector FirstData = ElementToDraw->Points[Index + 1];
424         Объявляет — const FVector SecondData = ElementToDraw->Points[Index + 2];
425         Объявляет — const float HalfHeight = static_cast<float>(FirstData.X);
426         Объявляет — const float Radius = static_cast<float>(FirstData.Y);
427         Объявляет — const FQuat Rotation = FQuat(FirstData.Z, SecondData.X, SecondData.Y, SecondData.Z);
429         Объявляет — const FMatrix Axes = FQuatRotationTranslationMatrix(Rotation, FVector::ZeroVector);
430         Объявляет — const FVector XAxis = Axes.GetScaledAxis(EAxis::X);
431         Объявляет — const FVector YAxis = Axes.GetScaledAxis(EAxis::Y);
432         Объявляет — const FVector ZAxis = Axes.GetScaledAxis(EAxis::Z);
434         Вызывает DebugShapes.Capsules.Add(FDebugRenderSceneProxy::FCapsule(Base, Radius, XAxis, YAxis, ZAxis, HalfHeight, Color, DrawTypeOverride, Thickness))
435         Если (bDrawLabel)
437           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(ElementToDraw->Description, Base + HalfHeight * FVector::UpVector, Color.WithAlpha(255)))
441       Выходит из ближайшего цикла или switch — break;
442     Ветка EVisualLoggerShapeElement::NavAreaMesh
444       Если (ElementToDraw->Points.Num() == 0)
446         Переходит к следующей итерации — continue;
449       Операция — struct FHeaderData { float MinZ, MaxZ; FHeaderData(const FVector& InVector) : MinZ(FloatCastChecked<float>(InVector.X, UE::LWC::DefaultFloatPrecision)), MaxZ(FloatCastChecked<float>(InVector.Y, UE::LWC::DefaultFloatPrecision)) {} }
454       Объявляет — const FHeaderData HeaderData(ElementToDraw->Points[0]);
456       Объявляет — TArray<FVector> AreaMeshPoints = ElementToDraw->Points;
457       Вызывает AreaMeshPoints.RemoveAt(0, EAllowShrinking::No)
458       Вызывает AreaMeshPoints.Add(ElementToDraw->Points[1])
459       Объявляет — TArray<FVector> Vertices;
460       Объявляет — TNavStatArray<FVector> Faces;
461       Объявляет — int32 CurrentIndex = 0;
462       Объявляет — FDebugRenderSceneProxy::FMesh TestMesh;
463       Записывает в TestMesh.Color значение ElementToDraw->GetFColor()
464       Вызывает TestMesh.Vertices.Reserve((AreaMeshPoints.Num() - 1) * 6)
465       Вызывает TestMesh.Indices.Reserve((AreaMeshPoints.Num() - 1) * 6)
467       Цикл — for (int32 PointIndex = 0; PointIndex < AreaMeshPoints.Num() - 1; PointIndex++)
469         Объявляет — FVector Point = AreaMeshPoints[PointIndex];
470         Объявляет — FVector NextPoint = AreaMeshPoints[PointIndex + 1];
474         Объявляет — FVector3f P1(UE::LWC::NarrowWorldPositionChecked(Point.X, Point.Y, HeaderData.MinZ));
475         Объявляет — FVector3f P2(UE::LWC::NarrowWorldPositionChecked(Point.X, Point.Y, HeaderData.MaxZ));
476         Объявляет — FVector3f P3(UE::LWC::NarrowWorldPositionChecked(NextPoint.X, NextPoint.Y, HeaderData.MinZ));
477         Объявляет — FVector3f P4(UE::LWC::NarrowWorldPositionChecked(NextPoint.X, NextPoint.Y, HeaderData.MaxZ));
479         Вызывает TestMesh.Vertices.Add(P1)
480         Вызывает TestMesh.Vertices.Add(P2)
481         Вызывает TestMesh.Vertices.Add(P3)
483         Вызывает TestMesh.Indices.Add(CurrentIndex++)
484         Вызывает TestMesh.Indices.Add(CurrentIndex++)
485         Вызывает TestMesh.Indices.Add(CurrentIndex++)
487         Вызывает TestMesh.Vertices.Add(P3)
488         Вызывает TestMesh.Vertices.Add(P2)
489         Вызывает TestMesh.Vertices.Add(P4)
491         Вызывает TestMesh.Indices.Add(CurrentIndex++)
492         Вызывает TestMesh.Indices.Add(CurrentIndex++)
493         Вызывает TestMesh.Indices.Add(CurrentIndex++)
495       Вызывает DebugShapes.Meshes.Add(TestMesh)
498       Объявляет — FDebugRenderSceneProxy::FMesh PolygonMesh;
499       Объявляет — FVisualLogShapeElement PolygonToDraw(EVisualLoggerShapeElement::Polygon);
500       Вызывает PolygonToDraw.SetColor(ElementToDraw->GetFColor())
501       Вызывает PolygonToDraw.Points.Reserve(AreaMeshPoints.Num())
502       Записывает в PolygonToDraw.Points значение AreaMeshPoints
503       Вызывает GetPolygonMesh(&PolygonToDraw, PolygonMesh, FVector3f(0., 0., HeaderData.MaxZ))
504       Вызывает DebugShapes.Meshes.Add(PolygonMesh)
507       Цикл — for (int32 VIdx = 0; VIdx < AreaMeshPoints.Num(); VIdx++)
509         Вызывает DebugShapes.Lines.Add(FDebugRenderSceneProxy::FDebugLine( AreaMeshPoints[VIdx] + FVector(0., 0., HeaderData.MaxZ), AreaMeshPoints[(VIdx + 1) % AreaMeshPoints.Num()] + FVector(0., 0., HeaderData.MaxZ), ElementToDraw->GetFColor(), 2) )
518       Выходит из ближайшего цикла или switch — break;
520     Ветка EVisualLoggerShapeElement::Arrow
522       Объявляет — const bool bDrawLabel = (ElementToDraw->Description.IsEmpty() == false);
523       Объявляет — const FVector* Location = ElementToDraw->Points.GetData();
524       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
525       Объявляет — const float Mag = float(ElementToDraw->Mag);
527       Цикл — for (int32 Index = 0; Index + 1 < NumPoints; Index += 2, Location += 2)
529         Вызывает DebugShapes.Arrows.Add(FDebugRenderSceneProxy::FArrowLine(*Location, *(Location + 1), Color, Mag))
531         Если (bDrawLabel)
533           Объявляет — const FString PrintString = NumPoints == 2 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index / 2);
534           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, (*Location + (*(Location + 1) - *Location) / 2), Color.WithAlpha(255)))
538       Выходит из ближайшего цикла или switch — break;
540     Ветка EVisualLoggerShapeElement::Circle
541     Ветка EVisualLoggerShapeElement::WireCircle
543       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
544       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
545       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
546       Цикл — for (int32 Index = 0; Index + 2 < NumPoints; Index += 3)
548         Объявляет — const FVector Center = ElementToDraw->Points[Index + 0];
549         Объявляет — const FVector UpAxis = ElementToDraw->Points[Index + 1];
550         Объявляет — const double Radius = ElementToDraw->Points[Index + 2].X;
552         Вызывает DebugShapes.Circles.Add(FDebugRenderSceneProxy::FCircle(Center, UpAxis.GetSafeNormal(), Radius, Color, DrawTypeOverride, Thickness))
554         Если (bDrawLabel)
556           Объявляет — const FString PrintString = NumPoints == 3 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index / 3);
557           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, Center, Color.WithAlpha(255)))
561       Выходит из ближайшего цикла или switch — break;
562     Ветка EVisualLoggerShapeElement::CoordinateSystem
564       Объявляет — const float Thickness = float(ElementToDraw->Thickness);
565       Объявляет — const bool bDrawLabel = ElementToDraw->Description.IsEmpty() == false;
566       Объявляет — const int32 NumPoints = ElementToDraw->Points.Num();
568       Цикл — for (int32 Index = 0; Index + 2 < NumPoints; Index += 3)
570         Объявляет — const FVector AxisLoc = ElementToDraw->Points[Index];
571         Объявляет — const FRotator AxisRot = ElementToDraw->Points[Index + 1].ToOrientationRotator();
572         Объявляет — const float Scale = ElementToDraw->Points[Index + 2].X;
574         Вызывает DebugShapes.CoordinateSystems.Add(FDebugRenderSceneProxy::FCoordinateSystem(AxisLoc, AxisRot, Scale, Color, Thickness))
576         Если (bDrawLabel)
578           Объявляет — const FString PrintString = NumPoints == 3 ? ElementToDraw->Description : FString::Printf(TEXT("%s_%d"), *ElementToDraw->Description, Index / 3);
579           Вызывает DebugShapes.Texts.Add(FDebugRenderSceneProxy::FText3d(PrintString, AxisLoc, Color.WithAlpha(255)))
583       Выходит из ближайшего цикла или switch — break;
584     Ветка EVisualLoggerShapeElement::Invalid
585       Вызывает UE_LOGF(LogVisual, Warning, "Invalid element type")
586       Выходит из ближайшего цикла или switch — break;
588     Ветка default
589       Вызывает UE_LOGF(LogVisual, Warning, "Unhandled element type: %d", int(ElementToDraw->GetType()))
```

<a id="sym-954878"></a>

## AVisualLoggerRenderingActorBase::GetDebugShapes::FHeaderData::FHeaderData

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 287 · function

```
AVisualLoggerRenderingActorBase::GetDebugShapes::FHeaderData::FHeaderData(const FVector & InVector)
```

AST · строки 287–287

```
287 Инициализирует — : VerticesNum(static_cast<int32>(InVector.X)), FacesNum(static_cast<int32>(InVector.Y))
287 Пустое тело функции.
```

<a id="sym-954879"></a>

## AVisualLoggerRenderingActorBase::GetDebugShapes::FHeaderData::FHeaderData

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingActorBase.cpp, строка 452 · function

```
AVisualLoggerRenderingActorBase::GetDebugShapes::FHeaderData::FHeaderData(const FVector & InVector)
```

AST · строки 452–452

```
452 Инициализирует — : MinZ(FloatCastChecked<float>(InVector.X, UE::LWC::DefaultFloatPrecision)), MaxZ(FloatCastChecked<float>(InVector.Y, UE::LWC::DefaultFloatPrecision))
452 Пустое тело функции.
```

<a id="sym-954880"></a>

## UVisualLoggerRenderingComponent::CreateDebugSceneProxy

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingComponent.h, строка 17 · prototype

```
FDebugRenderSceneProxy * UVisualLoggerRenderingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0955.md#sym-954868)

<a id="sym-954881"></a>

## UVisualLoggerRenderingComponent::CalcBounds

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingComponent.h, строка 18 · prototype

```
FBoxSphereBounds UVisualLoggerRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954870)

<a id="sym-954882"></a>

## UVisualLoggerRenderingComponent::SetFarClippingDistance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingComponent.h, строка 21 · prototype

```
void UVisualLoggerRenderingComponent::SetFarClippingDistance(double Distance)
```

[Разбор связанной реализации](symbols-0955.md#sym-954867)

Комментарий исходника

```
Allows to override the far clipping distance for all the log elements by this actor :
```

<a id="sym-954883"></a>

## UVisualLoggerRenderingComponent::GetFarClippingDistance

Source/Developer/LogVisualizer/Private/VisualLoggerRenderingComponent.h, строка 22 · function

```
double UVisualLoggerRenderingComponent::GetFarClippingDistance() const
```

AST · строки 22–22

```
22 Возвращает FarClippingDistance
```

<a id="sym-954884"></a>

## FVisualLoggerTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 33 · function

```
FVisualLoggerTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(TRange<double> InViewInput,const FVector2f & InWidgetSize)
```

AST · строки 33–40

```
35 Записывает в WidgetSize значение InWidgetSize
37 Записывает в ViewInput значение InViewInput
38 Записывает в ViewInputRange значение ViewInput.Size<double>()
39 Записывает в PixelsPerInput значение ViewInputRange > 0. ? ( WidgetSize.X / ViewInputRange ) : 0.
```

<a id="sym-954885"></a>

## FVisualLoggerTimeSliderController::FScrubRangeToScreen::LocalXToInput

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 43 · function

```
double FVisualLoggerTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 43–46

```
45 Возвращает (ScreenX/PixelsPerInput) + ViewInput.GetLowerBoundValue()
```

<a id="sym-954886"></a>

## FVisualLoggerTimeSliderController::FScrubRangeToScreen::InputToLocalX

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 49 · function

```
float FVisualLoggerTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 49–52

```
51 Возвращает static_cast<float>((Input - ViewInput.GetLowerBoundValue()) * PixelsPerInput)
```

<a id="sym-954887"></a>

## GetNextSpacing

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 61 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 61–73

```
63 Если (CurrentStep & 0x01)
66   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
68 Иначе
71   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-954888"></a>

## FVisualLoggerTimeSliderController::FVisualLoggerTimeSliderController

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 75 · function

```
FVisualLoggerTimeSliderController::FVisualLoggerTimeSliderController(const FVisualLoggerTimeSliderArgs & InArgs)
```

AST · строки 75–84

```
76 Инициализирует — : TimeSliderArgs( InArgs ) , DistanceDragged( 0. ) , bDraggingScrubber( false ) , bPanning( false )
81 Записывает в ScrubHandleUp значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.ScrubHandleUp" ) )
82 Записывает в ScrubHandleDown значение FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.ScrubHandleDown" ) )
83 Записывает в CursorBackground значение FAppStyle::GetBrush("Sequencer.SectionArea.Background")
```

<a id="sym-954889"></a>

## FVisualLoggerTimeSliderController::DetermineOptimalSpacing

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 86 · function

```
double FVisualLoggerTimeSliderController::DetermineOptimalSpacing(double InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

AST · строки 86–103

```
88 Если (InPixelsPerInput == 0.)
89   Возвращает MinTickSpacing
91 Объявляет — uint32 CurStep = 0;
94 Объявляет — double Spacing = MinTickSpacing;
96 Цикл с условием — while( Spacing * InPixelsPerInput < MinTick )
98   Записывает в Spacing значение MinTickSpacing * GetNextSpacing( CurStep )
99   Операция — CurStep++
102 Возвращает Spacing
```

<a id="sym-954890"></a>

## FVisualLoggerTimeSliderController::SetTimesliderArgs

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 105 · function

```
void FVisualLoggerTimeSliderController::SetTimesliderArgs(const FVisualLoggerTimeSliderArgs & InArgs)
```

Выполняет присваивание TimeSliderArgs из InArgs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в TimeSliderArgs значение InArgs
```

<a id="sym-954891"></a>

## FVisualLoggerTimeSliderController::DrawTicks

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 133 · function

```
void FVisualLoggerTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const struct FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 133–225

```
135 Объявляет — const double Spacing = DetermineOptimalSpacing( RangeToScreen.PixelsPerInput, ScrubConstants::MinPixelsPerDisplayTick, ScrubConstants::MinDisplayTickSpacing );
139 Объявляет — const int32 Divider = 10;
141 Объявляет — const int32 HalfDivider = Divider / 2;
143 Объявляет — int32 OffsetNum = IntCastChecked<int32>(FMath::FloorToInt(RangeToScreen.ViewInput.GetLowerBoundValue() / Spacing));
145 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
147 Объявляет — TArray<FVector2f> LinePoints;
148 Вызывает LinePoints.AddUninitialized(2)
150 Объявляет — double Seconds = 0;
151 Цикл с условием — while( (Seconds = OffsetNum*Spacing) < RangeToScreen.ViewInput.GetUpperBoundValue() )
154   Объявляет — const float XPos = RangeToScreen.InputToLocalX( Seconds );
155   Объявляет — uint32 AbsOffsetNum = FMath::Abs(OffsetNum);
157   Если ( AbsOffsetNum % Divider == 0 )
159     Объявляет — FVector2f Offset( XPos, InArgs.TickOffset );
160     Объявляет — FVector2f TickSize( 1.0f, InArgs.MajorTickHeight );
162     Записывает в LinePoints[0] значение FVector2f(1.0f,1.0f)
163     Записывает в LinePoints[1] значение TickSize
166     Объявляет — const bool bAntiAliasLines = false;
169     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, false )
179     Если ( !InArgs.bOnlyDrawMajorTicks )
181       Объявляет — FString FrameString = Spacing == ScrubConstants::MinDisplayTickSpacing ? FString::Printf( TEXT("%.3f"), Seconds ) : FString::Printf( TEXT("%.2f"), Seconds );
184       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
185       Объявляет — const FVector2f TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
186       Объявляет — const FVector2f TextOffset( XPos-(TextSize.X*0.5f), InArgs.bMirrorLabels ? TextSize.Y : FMath::Abs( InArgs.AllottedGeometry.GetLocalSize().Y - (InArgs.MajorTickHeight+TextSize.Y) ) );
188       Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer+1, InArgs.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor )
199   Иначе
199     Если ( !InArgs.bOnlyDrawMajorTicks )
202       Объявляет — const float MinorTickHeight = AbsOffsetNum % HalfDivider == 0 ? 7.0f : 4.0f;
204       Объявляет — FVector2f Offset(XPos, InArgs.bMirrorLabels ? 0.0f : FMath::Abs( InArgs.AllottedGeometry.GetLocalSize().Y - MinorTickHeight ) );
205       Объявляет — FVector2f TickSize(1, MinorTickHeight);
207       Записывает в LinePoints[0] значение FVector2f(1.0f,1.0f)
208       Записывает в LinePoints[1] значение TickSize
210       Объявляет — const bool bAntiAlias = false;
212       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAlias )
223   Операция — ++OffsetNum
```

<a id="sym-954892"></a>

## FVisualLoggerTimeSliderController::OnPaintTimeSlider

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 228 · function

```
int32 FVisualLoggerTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 228–305

```
230 Объявляет — const bool bEnabled = bParentEnabled;
231 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
233 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
234 Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
235 Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
236 Объявляет — const double LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
238 Объявляет — FVector2D Scale = FVector2D(1.0f,1.0f);
239 Если ( LocalSequenceLength > 0)
241   Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.GetLocalSize() );
243   Объявляет — const float MajorTickHeight = 9.f;
245   Объявляет — FDrawTickArgs Args;
246   Записывает в Args.AllottedGeometry значение AllottedGeometry
247   Записывает в Args.bMirrorLabels значение bMirrorLabels
248   Записывает в Args.bOnlyDrawMajorTicks значение false
249   Записывает в Args.TickColor значение FLinearColor::White
250   Записывает в Args.ClippingRect значение MyCullingRect
251   Записывает в Args.DrawEffects значение DrawEffects
252   Записывает в Args.StartLayer значение LayerId
253   Записывает в Args.TickOffset значение bMirrorLabels ? 0.f : FMath::Abs( AllottedGeometry.GetLocalSize().Y - MajorTickHeight )
254   Записывает в Args.MajorTickHeight значение MajorTickHeight
256   Вызывает DrawTicks( OutDrawElements, RangeToScreen, Args )
258   Объявляет — const float HandleSize = 13.0f;
259   Объявляет — float HalfSize = FMath::TruncToFloat(HandleSize/2.0f);
262   Объявляет — const float XPos = RangeToScreen.InputToLocalX( TimeSliderArgs.ScrubPosition.Get() );
265   Объявляет — const float CursorHalfSize = TimeSliderArgs.CursorSize.Get() * 0.5f;
266   Объявляет — const int32 CursorLayer = LayerId + 2;
267   Объявляет — const float CursorHalfLength = AllottedGeometry.GetLocalSize().X * CursorHalfSize;
268   Объявляет — FPaintGeometry CursorGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(2.f * CursorHalfLength, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(XPos - CursorHalfLength, 0.f)));
270   Объявляет — FLinearColor CursorColor = InWidgetStyle.GetColorAndOpacityTint();
271   Записывает в CursorColor.A значение CursorColor.A*0.08f
272   Обновляет CursorColor.B операцией *= с 0.1f
273   Обновляет CursorColor.G операцией *= с 0.2f
274   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, CursorLayer, CursorGeometry, CursorBackground, DrawEffects, CursorColor )
284   Объявляет — const int32 ArrowLayer = LayerId + 3;
285   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry( FVector2f( HandleSize, AllottedGeometry.GetLocalSize().Y ) , FSlateLayoutTransform(FVector2f( XPos-HalfSize, 0 )));
286   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
289   Записывает в ScrubColor.A значение ScrubColor.A*0.5f
290   Обновляет ScrubColor.B операцией *= с 0.1f
291   Обновляет ScrubColor.G операцией *= с 0.2f
292   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, bMirrorLabels ? ScrubHandleUp : ScrubHandleDown, DrawEffects, ScrubColor )
301   Возвращает ArrowLayer
304 Возвращает LayerId
```

<a id="sym-954893"></a>

## FVisualLoggerTimeSliderController::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 307 · function

```
FReply FVisualLoggerTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 307–330

```
309 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
310 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && TimeSliderArgs.AllowZoom;
312 Записывает в DistanceDragged значение 0.
314 Если ( bHandleLeftMouseButton )
317   Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.GetLocalSize());
318   Объявляет — const FVector2f CursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition());
319   Объявляет — const double NewValue = RangeToScreen.LocalXToInput(CursorPos.X);
321   Вызывает CommitScrubPosition(NewValue, /*bIsScrubbing=*/false)
322   Возвращает FReply::Handled().CaptureMouse( WidgetOwner.AsShared() ).PreventThrottling()
324 Иначе
324   Если ( bHandleRightMouseButton )
326     Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
329 Возвращает FReply::Unhandled()
```

<a id="sym-954894"></a>

## FVisualLoggerTimeSliderController::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 332 · function

```
FReply FVisualLoggerTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 332–369

```
334 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && WidgetOwner.HasMouseCapture();
335 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom;
337 Если ( bHandleRightMouseButton )
339   Если (!bPanning)
342     Возвращает FReply::Unhandled().ReleaseMouseCapture()
345   Записывает в bPanning значение false
346   Возвращает FReply::Handled().ReleaseMouseCapture()
348 Иначе
348   Если ( bHandleLeftMouseButton )
350     Если ( bDraggingScrubber )
352       Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
354     Иначе
356       Объявляет — const FScrubRangeToScreen RangeToScreen( TimeSliderArgs.ViewRange.Get(), MyGeometry.GetLocalSize() );
357       Объявляет — const FVector2f CursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition());
358       Объявляет — const double NewValue = RangeToScreen.LocalXToInput(CursorPos.X);
360       Вызывает CommitScrubPosition( NewValue, /*bIsScrubbing=*/false )
363     Записывает в bDraggingScrubber значение false
364     Возвращает FReply::Handled().ReleaseMouseCapture()
368 Возвращает FReply::Unhandled()
```

<a id="sym-954895"></a>

## FVisualLoggerTimeSliderController::GetTimeAtCursorPosition

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 371 · function

```
double FVisualLoggerTimeSliderController::GetTimeAtCursorPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 371–391

```
373 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.GetLocalSize());
374 Объявляет — const FVector2f CursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition());
375 Объявляет — double NewValue = RangeToScreen.LocalXToInput(CursorPos.X);
377 Объявляет — const double LocalClampMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
378 Объявляет — const double LocalClampMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
380 Если (NewValue < LocalClampMin)
382   Записывает в NewValue значение LocalClampMin
385 Если (NewValue > LocalClampMax)
387   Записывает в NewValue значение LocalClampMax
390 Возвращает NewValue
```

<a id="sym-954896"></a>

## FVisualLoggerTimeSliderController::OnMouseMove

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 393 · function

```
FReply FVisualLoggerTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 393–465

```
395 Если ( WidgetOwner.HasMouseCapture() )
397   Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
399     Если (!bPanning)
401       Обновляет DistanceDragged операцией += с FMath::Abs( MouseEvent.GetCursorDelta().X )
402       Если ( DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance() )
404         Вызывает FReply::Handled().CaptureMouse(WidgetOwner.AsShared()).UseHighPrecisionMouseMovement(WidgetOwner.AsShared())
405         Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
406         Записывает в bPanning значение true
409     Иначе
411       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
413       Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
414       Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
415       Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
417       Объявляет — FScrubRangeToScreen ScaleInfo( LocalViewRange, MyGeometry.GetLocalSize() );
418       Объявляет — FVector2f ScreenDelta = MouseEvent.GetCursorDelta();
419       Объявляет — FVector2D InputDelta;
420       Записывает в InputDelta.X значение ScreenDelta.X/ScaleInfo.PixelsPerInput
422       Объявляет — const TRange<double> NewViewRange = TRange<double>(LocalViewRangeMin - InputDelta.X, LocalViewRangeMax - InputDelta.X);
423       Объявляет — TRange<double> LocalClampRange = TimeSliderArgs.ClampRange.Get();
426       Если (LocalClampRange.Contains(NewViewRange))
428         Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(NewViewRange)
429         Если (Scrollbar.IsValid())
431           Объявляет — double InOffsetFraction = (NewViewRange.GetLowerBoundValue() - LocalClampRange.GetLowerBoundValue()) / LocalClampRange.Size<double>();
432           Объявляет — double InThumbSizeFraction = NewViewRange.Size<double>() / LocalClampRange.Size<double>();
433           Вызывает Scrollbar->SetState(static_cast<float>(InOffsetFraction), static_cast<float>(InThumbSizeFraction))
436         Если (!TimeSliderArgs.ViewRange.IsBound())
439           Вызывает TimeSliderArgs.ViewRange.Set(NewViewRange)
444   Иначе
444     Если (MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ))
446       Если ( !bDraggingScrubber )
448         Обновляет DistanceDragged операцией += с FMath::Abs( MouseEvent.GetCursorDelta().X )
449         Если ( DistanceDragged > 0. /*FSlateApplication::Get().GetDragTriggerDistance()*/ )
451           Записывает в bDraggingScrubber значение true
452           Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
455       Иначе
457         Объявляет — const double NewValue = GetTimeAtCursorPosition(MyGeometry, MouseEvent);
458         Вызывает CommitScrubPosition(NewValue, /*bIsScrubbing=*/true)
461   Возвращает FReply::Handled()
464 Возвращает FReply::Unhandled()
```

<a id="sym-954897"></a>

## FVisualLoggerTimeSliderController::CommitScrubPosition

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 467 · function

```
void FVisualLoggerTimeSliderController::CommitScrubPosition(double NewValue,bool bIsScrubbing)
```

AST · строки 467–487

```
470 Если ( !TimeSliderArgs.ScrubPosition.IsBound() )
472   Вызывает TimeSliderArgs.ScrubPosition.Set( NewValue )
475 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
476 Объявляет — const double RangeSize = LocalViewRange.Size<double>();
477 Если (NewValue < LocalViewRange.GetLowerBoundValue())
479   Вызывает SetTimeRange(NewValue, NewValue + RangeSize)
481 Иначе
481   Если (NewValue > LocalViewRange.GetUpperBoundValue())
483     Вызывает SetTimeRange(NewValue - RangeSize, NewValue)
486 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound( NewValue, bIsScrubbing )
```

<a id="sym-954898"></a>

## FVisualLoggerTimeSliderController::SetExternalScrollbar

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 489 · function

```
void FVisualLoggerTimeSliderController::SetExternalScrollbar(TSharedRef<SScrollBar> InScrollbar)
```

AST · строки 489–493

```
491 Записывает в Scrollbar значение InScrollbar
492 Вызывает Scrollbar->SetOnUserScrolled(FOnUserScrolled::CreateRaw(this, &FVisualLoggerTimeSliderController::HorizontalScrollBar_OnUserScrolled))
```

<a id="sym-954899"></a>

## FVisualLoggerTimeSliderController::HorizontalScrollBar_OnUserScrolled

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 495 · function

```
void FVisualLoggerTimeSliderController::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 495–519

```
497 Если (!TimeSliderArgs.ViewRange.IsBound())
499   Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
500   Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
501   Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
502   Объявляет — double LocalClampMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
503   Объявляет — double LocalClampMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
505   Объявляет — double InThumbSizeFraction = (LocalViewRangeMax - LocalViewRangeMin) / (LocalClampMax - LocalClampMin);
507   Объявляет — double NewViewOutputMin = LocalClampMin + ScrollOffset * (LocalClampMax - LocalClampMin);
509   Объявляет — double NewViewOutputMax = FMath::Min(NewViewOutputMin + (LocalViewRangeMax - LocalViewRangeMin), LocalClampMax);
510   Записывает в NewViewOutputMin значение NewViewOutputMax - (LocalViewRangeMax - LocalViewRangeMin)
512   Объявляет — double InOffsetFraction = (NewViewOutputMin - LocalClampMin) / (LocalClampMax - LocalClampMin);
515   Вызывает TimeSliderArgs.ViewRange.Set(TRange<double>(NewViewOutputMin, NewViewOutputMax))
516   Вызывает Scrollbar->SetState(static_cast<float>(InOffsetFraction), static_cast<float>(InThumbSizeFraction))
```

<a id="sym-954900"></a>

## FVisualLoggerTimeSliderController::SetTimeRange

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 521 · function

```
void FVisualLoggerTimeSliderController::SetTimeRange(double NewViewOutputMin,double NewViewOutputMax)
```

AST · строки 521–531

```
523 Вызывает TimeSliderArgs.ViewRange.Set(TRange<double>(NewViewOutputMin, NewViewOutputMax))
525 Объявляет — double LocalClampMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
526 Объявляет — double LocalClampMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
528 Объявляет — const double InOffsetFraction = (NewViewOutputMin - LocalClampMin) / (LocalClampMax - LocalClampMin);
529 Объявляет — const double InThumbSizeFraction = (NewViewOutputMax - NewViewOutputMin) / (LocalClampMax - LocalClampMin);
530 Вызывает Scrollbar->SetState(static_cast<float>(InOffsetFraction), static_cast<float>(InThumbSizeFraction))
```

<a id="sym-954901"></a>

## FVisualLoggerTimeSliderController::SetClampRange

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 533 · function

```
void FVisualLoggerTimeSliderController::SetClampRange(double MinValue,double MaxValue)
```

AST · строки 533–548

```
535 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
536 Объявляет — double LocalClampMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
537 Объявляет — double LocalClampMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
538 Объявляет — const double CurrentDistance = LocalClampMax - LocalClampMin;
539 Объявляет — const double ZoomDelta = (LocalViewRange.GetUpperBoundValue() - LocalViewRange.GetLowerBoundValue()) / CurrentDistance;
541 Записывает в MaxValue значение MinValue + (MaxValue - MinValue < 2 ? CurrentDistance : MaxValue - MinValue)
543 Записывает в TimeSliderArgs.ClampRange значение TRange<double>(MinValue, MaxValue)
545 Объявляет — const double LocalViewRangeMin = FMath::Clamp(LocalViewRange.GetLowerBoundValue(), MinValue, MaxValue);
546 Объявляет — const double LocalViewRangeMax = FMath::Clamp(LocalViewRange.GetUpperBoundValue(), MinValue, MaxValue);
547 Вызывает SetTimeRange(ZoomDelta >= 1 ? MinValue : LocalViewRangeMin, ZoomDelta >= 1 ? MaxValue : LocalViewRangeMax)
```

<a id="sym-954902"></a>

## FVisualLoggerTimeSliderController::OnMouseWheel

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 550 · function

```
FReply FVisualLoggerTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 550–612

```
552 Объявляет — FReply ReturnValue = FReply::Unhandled();
554 Если (MouseEvent.IsLeftShiftDown())
556   Объявляет — const float ZoomDelta = 0.025f * MouseEvent.GetWheelDelta();
557   Вызывает TimeSliderArgs.CursorSize.Set(FMath::Clamp(TimeSliderArgs.CursorSize.Get() + ZoomDelta, 0.0f, 1.0f))
559   Записывает в ReturnValue значение FReply::Handled()
561 Иначе
561   Если ( TimeSliderArgs.AllowZoom )
563     Объявляет — const float ZoomDelta = -0.1f * MouseEvent.GetWheelDelta();
566     Объявляет — double MouseFractionX = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X;
568     Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
569     Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
570     Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
571     Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
572     Объявляет — const double OutputChange = OutputViewSize * ZoomDelta;
574     Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MouseFractionX);
575     Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.0f - MouseFractionX));
577     Если (NewViewOutputMin < NewViewOutputMax)
579       Объявляет — double LocalClampMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
580       Объявляет — double LocalClampMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
583       Если ( NewViewOutputMin < LocalClampMin )
585         Записывает в NewViewOutputMin значение LocalClampMin
588       Если ( NewViewOutputMax > LocalClampMax )
590         Записывает в NewViewOutputMax значение LocalClampMax
593       Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(TRange<double>(NewViewOutputMin, NewViewOutputMax))
594       Если (Scrollbar.IsValid())
596         Объявляет — const double InOffsetFraction = (NewViewOutputMin - LocalClampMin) / (LocalClampMax - LocalClampMin);
597         Объявляет — const double InThumbSizeFraction = (NewViewOutputMax - NewViewOutputMin) / (LocalClampMax - LocalClampMin);
598         Вызывает Scrollbar->SetState(static_cast<float>(InOffsetFraction), static_cast<float>(InThumbSizeFraction))
600       Если ( !TimeSliderArgs.ViewRange.IsBound() )
603         Вызывает TimeSliderArgs.ViewRange.Set( TRange<double>( NewViewOutputMin, NewViewOutputMax ) )
608     Записывает в ReturnValue значение FReply::Handled()
611 Возвращает ReturnValue
```

<a id="sym-954903"></a>

## FVisualLoggerTimeSliderController::OnPaintSectionView

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.cpp, строка 614 · function

```
int32 FVisualLoggerTimeSliderController::OnPaintSectionView(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,bool bDisplayTickLines,bool bDisplayScrubPosition) const
```

AST · строки 614–681

```
616 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
618 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
619 Объявляет — double LocalScrubPosition = TimeSliderArgs.ScrubPosition.Get();
621 Объявляет — double ViewRange = LocalViewRange.Size<double>();
622 Объявляет — double PixelsPerInput = ViewRange > 0. ? AllottedGeometry.GetLocalSize().X / ViewRange : 0.;
623 Объявляет — double LinePos = (LocalScrubPosition - LocalViewRange.GetLowerBoundValue()) * PixelsPerInput;
625 Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.GetLocalSize());
627 Если ( bDisplayTickLines )
630   Объявляет — FDrawTickArgs Args;
631   Записывает в Args.AllottedGeometry значение AllottedGeometry
632   Записывает в Args.bMirrorLabels значение false
633   Записывает в Args.bOnlyDrawMajorTicks значение true
634   Записывает в Args.TickColor значение FLinearColor( 0.3f, 0.3f, 0.3f, 0.3f )
635   Записывает в Args.ClippingRect значение MyCullingRect
636   Записывает в Args.DrawEffects значение DrawEffects
638   Записывает в Args.StartLayer значение LayerId-1
640   Записывает в Args.TickOffset значение 0.f
641   Записывает в Args.MajorTickHeight значение AllottedGeometry.GetLocalSize().Y
643   Вызывает DrawTicks( OutDrawElements, RangeToScreen, Args )
646 Если ( bDisplayScrubPosition )
649   Объявляет — const float CursorHalfSize = TimeSliderArgs.CursorSize.Get() * 0.5f;
650   Объявляет — const float CursorHalfLength = AllottedGeometry.GetLocalSize().X * CursorHalfSize;
651   Объявляет — FPaintGeometry CursorGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(2 * CursorHalfLength, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LinePos - CursorHalfLength, 0)));
653   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, CursorGeometry, CursorBackground, DrawEffects, FLinearColor::White.CopyWithNewOpacity(0.08f) )
663   Объявляет — TArray<FVector2D> LinePoints;
664   Вызывает LinePoints.AddUninitialized(2)
665   Записывает в LinePoints[0] значение FVector2D( 1., 0. )
666   Записывает в LinePoints[1] значение FVector2D( 1., FMath::RoundToFloat( AllottedGeometry.GetLocalSize().Y ) )
668   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry( FVector2f(1.0f,1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f )) ), LinePoints, DrawEffects, FLinearColor::White.CopyWithNewOpacity(0.39f), false )
680 Возвращает LayerId
```

<a id="sym-954904"></a>

## FVisualLoggerTimeSliderArgs::DECLARE_DELEGATE_OneParam

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 16 · function

```
FVisualLoggerTimeSliderArgs::DECLARE_DELEGATE_OneParam(FOnRangeChanged,TRange<double>)
```

Границы Ctags · строки 16–25

```
25 Пустое тело функции.
```

<a id="sym-954905"></a>

## FVisualLoggerTimeSliderController::FVisualLoggerTimeSliderController

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 65 · prototype

```
FVisualLoggerTimeSliderController::FVisualLoggerTimeSliderController(const FVisualLoggerTimeSliderArgs & InArgs)
```

[Разбор связанной реализации](symbols-0955.md#sym-954888)

<a id="sym-954906"></a>

## FVisualLoggerTimeSliderController::DetermineOptimalSpacing

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 76 · prototype

```
double FVisualLoggerTimeSliderController::DetermineOptimalSpacing(double InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954889)

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-954907"></a>

## FVisualLoggerTimeSliderController::SetTimesliderArgs

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 77 · prototype

```
void FVisualLoggerTimeSliderController::SetTimesliderArgs(const FVisualLoggerTimeSliderArgs & InArgs)
```

[Разбор связанной реализации](symbols-0955.md#sym-954890)

<a id="sym-954908"></a>

## FVisualLoggerTimeSliderController::OnPaintTimeSlider

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 79 · prototype

```
int32 FVisualLoggerTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954892)

<a id="sym-954909"></a>

## FVisualLoggerTimeSliderController::OnMouseButtonDown

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 80 · prototype

```
FReply FVisualLoggerTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954893)

<a id="sym-954910"></a>

## FVisualLoggerTimeSliderController::OnMouseButtonUp

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 81 · prototype

```
FReply FVisualLoggerTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954894)

<a id="sym-954911"></a>

## FVisualLoggerTimeSliderController::OnMouseMove

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 82 · prototype

```
FReply FVisualLoggerTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954896)

<a id="sym-954912"></a>

## FVisualLoggerTimeSliderController::OnMouseWheel

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 83 · prototype

```
FReply FVisualLoggerTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954902)

<a id="sym-954913"></a>

## FVisualLoggerTimeSliderController::OnCursorQuery

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 84 · function

```
FCursorReply FVisualLoggerTimeSliderController::OnCursorQuery(TSharedRef<const SWidget> WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FCursorReply::Unhandled()
```

<a id="sym-954914"></a>

## FVisualLoggerTimeSliderController::OnPaintSectionView

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 89 · prototype

```
int32 FVisualLoggerTimeSliderController::OnPaintSectionView(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,bool bDisplayTickLines,bool bDisplayScrubPosition) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954903)

Комментарий исходника

```
Draws major tick lines in the section view
```

<a id="sym-954915"></a>

## FVisualLoggerTimeSliderController::GetTimeSliderArgs

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 90 · function

```
FVisualLoggerTimeSliderArgs & FVisualLoggerTimeSliderController::GetTimeSliderArgs()
```

Границы Ctags · строки 90–90

```
90 Возвращает TimeSliderArgs
```

<a id="sym-954916"></a>

## FVisualLoggerTimeSliderController::CommitScrubPosition

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 97 · prototype

```
void FVisualLoggerTimeSliderController::CommitScrubPosition(double NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0955.md#sym-954897)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
```

<a id="sym-954917"></a>

## FVisualLoggerTimeSliderController::SetExternalScrollbar

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 99 · prototype

```
void FVisualLoggerTimeSliderController::SetExternalScrollbar(TSharedRef<SScrollBar> Scrollbar)
```

[Разбор связанной реализации](symbols-0955.md#sym-954898)

<a id="sym-954918"></a>

## FVisualLoggerTimeSliderController::SetTimeRange

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 100 · prototype

```
void FVisualLoggerTimeSliderController::SetTimeRange(double MinValue,double MaxValue)
```

[Разбор связанной реализации](symbols-0955.md#sym-954900)

<a id="sym-954919"></a>

## FVisualLoggerTimeSliderController::SetClampRange

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 101 · prototype

```
void FVisualLoggerTimeSliderController::SetClampRange(double MinValue,double MaxValue)
```

[Разбор связанной реализации](symbols-0955.md#sym-954901)

<a id="sym-954920"></a>

## FVisualLoggerTimeSliderController::IsPanning

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 102 · function

```
bool FVisualLoggerTimeSliderController::IsPanning()
```

AST · строки 102–102

```
102 Возвращает bPanning
```

<a id="sym-954921"></a>

## FVisualLoggerTimeSliderController::GetTimeAtCursorPosition

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 104 · prototype

```
double FVisualLoggerTimeSliderController::GetTimeAtCursorPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954895)

<a id="sym-954922"></a>

## FVisualLoggerTimeSliderController::DrawTicks

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 117 · prototype

```
void FVisualLoggerTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954891)

Комментарий исходника

```
Draws time tick marks

@param OutDrawElements	List to add draw elements to
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-954923"></a>

## FVisualLoggerTimeSliderController::HorizontalScrollBar_OnUserScrolled

Source/Developer/LogVisualizer/Private/VisualLoggerTimeSliderController.h, строка 118 · prototype

```
void FVisualLoggerTimeSliderController::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0955.md#sym-954899)

<a id="sym-954924"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFiltersSearchChanged,const FText &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFiltersSearchChanged,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954925"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnFiltersChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFiltersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-954926"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 23 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLogLineSelectionChanged,TSharedPtr<struct FLogEntryItem>,int64,FName)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogLineSelectionChanged,TSharedPtr<struct FLogEntryItem>,int64,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-954927"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 24 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnKeyboardEvent,const FGeometry &,const FKeyEvent &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnKeyboardEvent,const FGeometry &,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-954928"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal(float,FGetAnimationOutlinerFillPercentageFunc)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetAnimationOutlinerFillPercentageFunc). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-954929"></a>

## FLogVisualizer::Reset

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 39 · prototype

```
UE_API void FLogVisualizer::Reset()
```

[Разбор связанной реализации](symbols-0955.md#sym-954154)

Комментарий исходника

```
LogVisualizer interface
```

<a id="sym-954930"></a>

## FLogVisualizer::GetColorForCategory

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 41 · prototype

```
UE_API FLinearColor FLogVisualizer::GetColorForCategory(int32 Index) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954156)

<a id="sym-954931"></a>

## FLogVisualizer::GetColorForCategory

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 42 · prototype

```
UE_API FLinearColor FLogVisualizer::GetColorForCategory(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954157)

<a id="sym-954932"></a>

## FLogVisualizer::GetWorld

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 43 · prototype

```
UE_API UWorld * FLogVisualizer::GetWorld(UObject * OptionalObject=nullptr)
```

[Разбор связанной реализации](symbols-0955.md#sym-954158)

<a id="sym-954933"></a>

## FLogVisualizer::GetEvents

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 44 · function

```
FVisualLoggerEvents & FLogVisualizer::GetEvents()
```

Границы Ctags · строки 44–44

```
44 Возвращает VisualLoggerEvents
```

<a id="sym-954934"></a>

## FLogVisualizer::SetCurrentVisualizer

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 46 · function

```
void FLogVisualizer::SetCurrentVisualizer(TSharedPtr<class SVisualLogger> Visualizer)
```

Выполняет присваивание CurrentVisualizer из Visualizer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в CurrentVisualizer значение Visualizer
```

<a id="sym-954935"></a>

## FLogVisualizer::SetAnimationOutlinerFillPercentage

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 48 · function

```
void FLogVisualizer::SetAnimationOutlinerFillPercentage(float FillPercentage)
```

Выполняет присваивание AnimationOutlinerFillPercentage из FillPercentage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в AnimationOutlinerFillPercentage значение FillPercentage
```

<a id="sym-954936"></a>

## FLogVisualizer::GetAnimationOutlinerFillPercentage

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 49 · function

```
float FLogVisualizer::GetAnimationOutlinerFillPercentage()
```

AST · строки 49–56

```
51 Если (VisualLoggerEvents.GetAnimationOutlinerFillPercentageFunc.IsBound())
53   Вызывает SetAnimationOutlinerFillPercentage(VisualLoggerEvents.GetAnimationOutlinerFillPercentageFunc.Execute())
55 Возвращает AnimationOutlinerFillPercentage
```

<a id="sym-954937"></a>

## FLogVisualizer::GetNextItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 58 · prototype

```
UE_API int32 FLogVisualizer::GetNextItem(FName RowName,int32 MoveDistance=1)
```

[Разбор связанной реализации](symbols-0955.md#sym-954160)

<a id="sym-954938"></a>

## FLogVisualizer::GetPreviousItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 59 · prototype

```
UE_API int32 FLogVisualizer::GetPreviousItem(FName RowName,int32 MoveDistance=1)
```

[Разбор связанной реализации](symbols-0955.md#sym-954161)

<a id="sym-954939"></a>

## FLogVisualizer::GotoNextItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 62 · prototype

```
UE_API void FLogVisualizer::GotoNextItem(FName RowName,int32 MoveDistance=1)
```

[Разбор связанной реализации](symbols-0955.md#sym-954162)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954940"></a>

## FLogVisualizer::GotoPreviousItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 64 · prototype

```
UE_API void FLogVisualizer::GotoPreviousItem(FName RowName,int32 MoveDistance=1)
```

[Разбор связанной реализации](symbols-0955.md#sym-954163)

Комментарий исходника

```
@todo: This function currently doesn't do anything!
```

<a id="sym-954941"></a>

## FLogVisualizer::GotoFirstItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 65 · prototype

```
UE_API void FLogVisualizer::GotoFirstItem(FName RowName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954164)

<a id="sym-954942"></a>

## FLogVisualizer::GotoLastItem

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 66 · prototype

```
UE_API void FLogVisualizer::GotoLastItem(FName RowName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954165)

<a id="sym-954943"></a>

## FLogVisualizer::GotoLastItemAnyRow

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 67 · prototype

```
UE_API void FLogVisualizer::GotoLastItemAnyRow()
```

[Разбор связанной реализации](symbols-0955.md#sym-954166)

<a id="sym-954944"></a>

## FLogVisualizer::UpdateCameraPosition

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 69 · prototype

```
UE_API void FLogVisualizer::UpdateCameraPosition(FName Rowname,int32 ItemIndes)
```

[Разбор связанной реализации](symbols-0955.md#sym-954159)

<a id="sym-954945"></a>

## FLogVisualizer::SeekToTime

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 71 · prototype

```
UE_API void FLogVisualizer::SeekToTime(float Time)
```

[Разбор связанной реализации](symbols-0955.md#sym-954167)

<a id="sym-954946"></a>

## FLogVisualizer::Initialize

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 74 · prototype

```
UE_API void FLogVisualizer::Initialize()
```

[Разбор связанной реализации](symbols-0955.md#sym-954152)

Комментарий исходника

```
Static access
```

<a id="sym-954947"></a>

## FLogVisualizer::Shutdown

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 75 · prototype

```
UE_API void FLogVisualizer::Shutdown()
```

[Разбор связанной реализации](symbols-0955.md#sym-954153)

<a id="sym-954948"></a>

## FLogVisualizer::Get

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 76 · prototype

```
UE_API FLogVisualizer & FLogVisualizer::Get()
```

[Разбор связанной реализации](symbols-0955.md#sym-954155)

<a id="sym-954949"></a>

## FLogVisualizer::GetTimeSliderController

Source/Developer/LogVisualizer/Public/LogVisualizerPublic.h, строка 79 · function

```
TSharedPtr<FVisualLoggerTimeSliderController> FLogVisualizer::GetTimeSliderController()
```

AST · строки 79–79

```
79 Возвращает TimeSliderController
```

<a id="sym-954950"></a>

## ULogVisualizerSessionSettings::DECLARE_EVENT_OneParam

Source/Developer/LogVisualizer/Public/LogVisualizerSessionSettings.h, строка 25 · prototype

```
ULogVisualizerSessionSettings::DECLARE_EVENT_OneParam(ULogVisualizerSessionSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 25–25

```
Объявляет событие. Аргументы объявления — (ULogVisualizerSessionSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-954951"></a>

## ULogVisualizerSessionSettings::OnSettingChanged

Source/Developer/LogVisualizer/Public/LogVisualizerSessionSettings.h, строка 26 · function

```
FSettingChangedEvent & ULogVisualizerSessionSettings::OnSettingChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает SettingChangedEvent
```

<a id="sym-954952"></a>

## ULogVisualizerSessionSettings::PostEditChangeProperty

Source/Developer/LogVisualizer/Public/LogVisualizerSessionSettings.h, строка 30 · prototype

```
UE_API void ULogVisualizerSessionSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954176)

<a id="sym-954953"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFilterCategoryAdded,FString,ELogVerbosity::Type)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterCategoryAdded,FString,ELogVerbosity::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-954954"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnFilterCategoryRemoved,FString)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterCategoryRemoved,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-954955"></a>

## FCategoryFilter::FCategoryFilter

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 28 · function

```
FCategoryFilter::FCategoryFilter()
```

AST · строки 28–32

```
29 Инициализирует — : LogVerbosity(ELogVerbosity::Type::NoLogging) , Enabled(0) , bIsInUse(0)
32 Пустое тело функции.
```

<a id="sym-954956"></a>

## FVisualLoggerFiltersData::GENERATED_USTRUCT_BODY

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 49 · prototype

```
FVisualLoggerFiltersData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-954957"></a>

## FVisualLoggerFilters::Get

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 73 · prototype

```
FVisualLoggerFilters & FVisualLoggerFilters::Get()
```

[Разбор связанной реализации](symbols-0955.md#sym-954184)

<a id="sym-954958"></a>

## FVisualLoggerFilters::Initialize

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 74 · prototype

```
void FVisualLoggerFilters::Initialize()
```

[Разбор связанной реализации](symbols-0955.md#sym-954185)

<a id="sym-954959"></a>

## FVisualLoggerFilters::Shutdown

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 75 · prototype

```
void FVisualLoggerFilters::Shutdown()
```

[Разбор связанной реализации](symbols-0955.md#sym-954186)

<a id="sym-954960"></a>

## FVisualLoggerFilters::Reset

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 77 · prototype

```
void FVisualLoggerFilters::Reset()
```

[Разбор связанной реализации](symbols-0955.md#sym-954201)

<a id="sym-954961"></a>

## FVisualLoggerFilters::InitWith

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 78 · prototype

```
void FVisualLoggerFilters::InitWith(const FVisualLoggerFiltersData & NewFiltersData)
```

[Разбор связанной реализации](symbols-0955.md#sym-954202)

<a id="sym-954962"></a>

## FVisualLoggerFilters::ShouldDisplayLine

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 81 · prototype

```
bool FVisualLoggerFilters::ShouldDisplayLine(const FVisualLogLine & Line,const bool bSearchInsideLogs) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954196)

Комментарий исходника

```
@return whether given log line should be displayed
```

<a id="sym-954963"></a>

## FVisualLoggerFilters::ShouldDisplayCategory

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 87 · prototype

```
bool FVisualLoggerFilters::ShouldDisplayCategory(FName Name,ELogVerbosity::Type Verbosity=ELogVerbosity::All) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954197)

Комментарий исходника

```
This is the preferred version to determine if a category should be displayed base on its name.
@return whether given category name represents a log category we allow to be displayed at given Verbosity
```

<a id="sym-954964"></a>

## FVisualLoggerFilters::ShouldDisplayCategoryByString

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 95 · prototype

```
bool FVisualLoggerFilters::ShouldDisplayCategoryByString(FStringView String,ELogVerbosity::Type Verbosity=ELogVerbosity::All) const
```

[Разбор связанной реализации](symbols-0955.md#sym-954198)

Комментарий исходника

```
@return whether given String represents a log category we allow to be displayed at given Verbosity
@note this function relies on case-insensitive string comparison and is slower than the FName based version
that should be used when the category name is directly accessible.
@see ShouldDisplayCategory
```

<a id="sym-954965"></a>

## FVisualLoggerFilters::IsStringMatchingSearchFilter

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 98 · function

```
bool FVisualLoggerFilters::IsStringMatchingSearchFilter(const FStringView String) const
```

AST · строки 98–101

```
100 Возвращает SearchBoxFilter.Equals(String.GetData(), ESearchCase::IgnoreCase)
```

<a id="sym-954966"></a>

## FVisualLoggerFilters::SetSearchString

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 103 · function

```
void FVisualLoggerFilters::SetSearchString(FString InString)
```

AST · строки 103–106

```
105 Записывает в SearchBoxFilter значение MoveTemp(InString)
```

<a id="sym-954967"></a>

## FVisualLoggerFilters::GetSearchString

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 108 · function

```
FString FVisualLoggerFilters::GetSearchString() const
```

AST · строки 108–111

```
110 Возвращает SearchBoxFilter
```

<a id="sym-954968"></a>

## FVisualLoggerFilters::AddCategory

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 113 · prototype

```
void FVisualLoggerFilters::AddCategory(FString InName,ELogVerbosity::Type InVerbosity)
```

[Разбор связанной реализации](symbols-0955.md#sym-954188)

<a id="sym-954969"></a>

## FVisualLoggerFilters::RemoveCategory

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 114 · prototype

```
void FVisualLoggerFilters::RemoveCategory(FString InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954189)

<a id="sym-954970"></a>

## FVisualLoggerFilters::GetCategoryByName

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 115 · prototype

```
FCategoryFilter & FVisualLoggerFilters::GetCategoryByName(const FString & InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954191)

<a id="sym-954971"></a>

## FVisualLoggerFilters::GetCategoryByName

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 116 · prototype

```
FCategoryFilter & FVisualLoggerFilters::GetCategoryByName(const FName & InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954190)

<a id="sym-954972"></a>

## FVisualLoggerFilters::DeactivateAllButThis

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 118 · prototype

```
void FVisualLoggerFilters::DeactivateAllButThis(const FString & InName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954199)

<a id="sym-954973"></a>

## FVisualLoggerFilters::EnableAllCategories

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 119 · prototype

```
void FVisualLoggerFilters::EnableAllCategories()
```

[Разбор связанной реализации](symbols-0955.md#sym-954200)

<a id="sym-954974"></a>

## FVisualLoggerFilters::MatchObjectName

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 121 · prototype

```
bool FVisualLoggerFilters::MatchObjectName(FString String)
```

[Разбор связанной реализации](symbols-0955.md#sym-954192)

<a id="sym-954975"></a>

## FVisualLoggerFilters::SelectObject

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 122 · prototype

```
void FVisualLoggerFilters::SelectObject(FString ObjectName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954193)

<a id="sym-954976"></a>

## FVisualLoggerFilters::RemoveObjectFromSelection

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 123 · prototype

```
void FVisualLoggerFilters::RemoveObjectFromSelection(FString ObjectName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954194)

<a id="sym-954977"></a>

## FVisualLoggerFilters::GetSelectedObjects

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 124 · prototype

```
const TArray<FString> & FVisualLoggerFilters::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954195)

<a id="sym-954978"></a>

## FVisualLoggerFilters::DisableGraphData

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 126 · prototype

```
void FVisualLoggerFilters::DisableGraphData(FName GraphName,FName DataName,bool SetAsDisabled)
```

[Разбор связанной реализации](symbols-0955.md#sym-954203)

<a id="sym-954979"></a>

## FVisualLoggerFilters::IsGraphDataDisabled

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 127 · prototype

```
bool FVisualLoggerFilters::IsGraphDataDisabled(FName GraphName,FName DataName)
```

[Разбор связанной реализации](symbols-0955.md#sym-954204)

<a id="sym-954980"></a>

## FVisualLoggerFilters::OnNewItemHandler

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 130 · prototype

```
void FVisualLoggerFilters::OnNewItemHandler(const FVisualLoggerDBRow & BDRow,int32 ItemIndex)
```

[Разбор связанной реализации](symbols-0955.md#sym-954187)

<a id="sym-954981"></a>

## ULogVisualizerSettings::DECLARE_EVENT_OneParam

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 149 · prototype

```
ULogVisualizerSettings::DECLARE_EVENT_OneParam(ULogVisualizerSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 149–149

```
Объявляет событие. Аргументы объявления — (ULogVisualizerSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-954982"></a>

## ULogVisualizerSettings::OnSettingChanged

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 150 · function

```
FSettingChangedEvent & ULogVisualizerSettings::OnSettingChanged()
```

Границы Ctags · строки 150–153

```
152 Возвращает SettingChangedEvent
```

<a id="sym-954983"></a>

## ULogVisualizerSettings::PostEditChangeProperty

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 218 · prototype

```
void ULogVisualizerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0955.md#sym-954183)

<a id="sym-954984"></a>

## ULogVisualizerSettings::GetDebugMeshMaterial

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 221 · prototype

```
class:UMaterial * ULogVisualizerSettings::GetDebugMeshMaterial()
```

[Разбор связанной реализации](symbols-0955.md#sym-954178)

<a id="sym-954985"></a>

## ULogVisualizerSettings::SavePersistentData

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 223 · prototype

```
void ULogVisualizerSettings::SavePersistentData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954179)

<a id="sym-954986"></a>

## ULogVisualizerSettings::ClearPersistentData

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 225 · prototype

```
void ULogVisualizerSettings::ClearPersistentData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954180)

<a id="sym-954987"></a>

## ULogVisualizerSettings::LoadPersistentData

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 227 · prototype

```
void ULogVisualizerSettings::LoadPersistentData()
```

[Разбор связанной реализации](symbols-0955.md#sym-954181)

<a id="sym-954988"></a>

## ULogVisualizerSettings::ConfigureVisLog

Source/Developer/LogVisualizer/Public/LogVisualizerSettings.h, строка 229 · prototype

```
void ULogVisualizerSettings::ConfigureVisLog()
```

[Разбор связанной реализации](symbols-0955.md#sym-954182)

<a id="sym-954989"></a>

## AVisualLoggerRenderingActorBase::~AVisualLoggerRenderingActorBase

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 26 · prototype

```
UE_API AVisualLoggerRenderingActorBase::~AVisualLoggerRenderingActorBase()
```

[Разбор связанной реализации](symbols-0955.md#sym-954872)

<a id="sym-954990"></a>

## AVisualLoggerRenderingActorBase::FTimelineDebugShapes::Reset

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 43 · function

```
void AVisualLoggerRenderingActorBase::FTimelineDebugShapes::Reset()
```

AST · строки 43–57

```
45 Вызывает Lines.Reset()
46 Вызывает Circles.Reset()
47 Вызывает Cones.Reset()
48 Вызывает Boxes.Reset()
49 Вызывает Points.Reset()
50 Вызывает Meshes.Reset()
51 Вызывает Texts.Reset()
52 Вызывает Cylinders.Reset()
53 Вызывает Capsules.Reset()
54 Вызывает Arrows.Reset()
55 Вызывает CoordinateSystems.Reset()
56 Вызывает LogEntriesPath.Reset()
```

<a id="sym-954991"></a>

## AVisualLoggerRenderingActorBase::IterateDebugShapes

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 61 · function

```
void AVisualLoggerRenderingActorBase::IterateDebugShapes(TFunction<void (const FTimelineDebugShapes &)> Callback)
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-954992"></a>

## AVisualLoggerRenderingActorBase::MatchCategoryFilters

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 62 · function

```
bool AVisualLoggerRenderingActorBase::MatchCategoryFilters(const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-954993"></a>

## AVisualLoggerRenderingActorBase::IsSelectable

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 65 · function

```
bool AVisualLoggerRenderingActorBase::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-954994"></a>

## AVisualLoggerRenderingActorBase::SetFarClippingDistance

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 69 · prototype

```
UE_API void AVisualLoggerRenderingActorBase::SetFarClippingDistance(double Distance)
```

[Разбор связанной реализации](symbols-0955.md#sym-954873)

Комментарий исходника

```
Allows to override the far clipping distance for all the log elements by this actor :
```

<a id="sym-954995"></a>

## AVisualLoggerRenderingActorBase::GetFarClippingDistance

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 70 · prototype

```
UE_API double AVisualLoggerRenderingActorBase::GetFarClippingDistance() const
```

[Разбор связанной реализации](symbols-0955.md#sym-954874)

<a id="sym-954996"></a>

## AVisualLoggerRenderingActorBase::GetDebugShapes

Source/Developer/LogVisualizer/Public/VisualLoggerRenderingActorBase.h, строка 74 · prototype

```
UE_API void AVisualLoggerRenderingActorBase::GetDebugShapes(const FVisualLogEntry & EntryItem,bool bAddEntryLocationPointer,FTimelineDebugShapes & OutDebugShapes)
```

Реализация для этой записи пока не установлена.

<a id="sym-954997"></a>

## ReadAndAppendAdditionalArgs

Source/Developer/LowLevelTestsRunner/Private/CommandLineUtil.cpp, строка 23 · function

```
const char ** ReadAndAppendAdditionalArgs(const char * FileDir,int * OutNumArgs,const char ** Argv,int Argc)
```

AST · строки 23–105

```
25 Если (!OutNumArgs || !Argv || !FileDir)
27   Возвращает NULL
30 Если (Argc >= MAX_COMMAND_LINE_ARGUMENTS_NUM)
32   Возвращает NULL
35 Объявляет — const size_t DirStrLength = strlen(FileDir);
36 Объявляет — const size_t FilePathLength = DirStrLength + strlen(ADDITIONAL_COMMANDLINE_ARGS_FILE) + 1;
37 Объявляет — char* FilePath = (char*) malloc(FilePathLength);
38 Вызывает safe_strcpy(FilePath, FilePathLength, FileDir)
39 Вызывает safe_strcpy(FilePath + DirStrLength, FilePathLength - DirStrLength, ADDITIONAL_COMMANDLINE_ARGS_FILE)
41 Ветка препроцессора — #ifdef _WIN32
42   Объявляет — FILE* CommandLineFile = NULL;
43   Вызывает fopen_s(&CommandLineFile, FilePath, "r")
44   Ветка препроцессора — #else
45     Объявляет — FILE* CommandLineFile = fopen(FilePath, "r");
47 Вызывает free(FilePath)
48 Записывает в FilePath значение NULL
49 Если (!CommandLineFile)
51   Возвращает NULL
54 Объявляет — char Buffer[4096];
55 Объявляет — const size_t BufferSize = sizeof(Buffer);
58 Объявляет — char* AdditionalConsoleArgsLine = fgets(Buffer, BufferSize, CommandLineFile);
59 Если (!AdditionalConsoleArgsLine)
61   Возвращает NULL
64 Объявляет — const char Delimiters[] = { ' ', '\t', '\n', '\r', '\0' };
66 Объявляет — static char Arguments[MAX_COMMAND_LINE_ARGUMENTS_NUM][MAX_ADDITIONAL_ARGUMENT_SIZE];
67 Объявляет — static char* ArgPtrs[MAX_COMMAND_LINE_ARGUMENTS_NUM];
69 Цикл — for (size_t ArgIndex = 0; ArgIndex < MAX_COMMAND_LINE_ARGUMENTS_NUM; ++ArgIndex)
71   Записывает в Arguments[ArgIndex][0] значение '\0'
72   Записывает в ArgPtrs[ArgIndex] значение &Arguments[ArgIndex][0]
75 Объявляет — int NumArguments = Argc;
78 Цикл — for (int ExistingArgIndex = 0; ExistingArgIndex < NumArguments; ++ExistingArgIndex)
80   Вызывает safe_strcpy(Arguments[ExistingArgIndex], sizeof(char) * MAX_ADDITIONAL_ARGUMENT_SIZE, Argv[ExistingArgIndex])
83 Ветка препроцессора — #ifdef _WIN32
84   Объявляет — char* NextToken = NULL;
85   Объявляет — char* Token = strtok_s(AdditionalConsoleArgsLine, Delimiters, &NextToken);
86   Цикл с условием — while (Token != NULL && NumArguments < MAX_COMMAND_LINE_ARGUMENTS_NUM)
88     Вызывает safe_strcpy(Arguments[NumArguments], sizeof(char) * MAX_ADDITIONAL_ARGUMENT_SIZE, Token)
89     Операция — ++NumArguments
90     Записывает в Token значение strtok_s(NULL, Delimiters, &NextToken)
92   Ветка препроцессора — #else
93     Объявляет — char* Token = strtok(AdditionalConsoleArgsLine, Delimiters);
94     Цикл с условием — while (Token != NULL && NumArguments < MAX_COMMAND_LINE_ARGUMENTS_NUM)
96       Вызывает safe_strcpy(Arguments[NumArguments], sizeof(char) * MAX_ADDITIONAL_ARGUMENT_SIZE, Token)
97       Операция — ++NumArguments
98       Записывает в Token значение strtok(NULL, Delimiters)
102 Записывает в *OutNumArgs значение NumArguments
104 Возвращает (const char**)ArgPtrs
```

<a id="sym-954998"></a>

## LowLevelTestsMain

Source/Developer/LowLevelTestsRunner/Private/Platform/Android/AndroidTestRunner.cpp, строка 12 · function

```
int LowLevelTestsMain(int argc,const char * argv[])
```

Возвращает результат RunTests с аргументами argc, argv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает RunTests(argc, argv)
```

<a id="sym-954999"></a>

## GetCacheDirectory

Source/Developer/LowLevelTestsRunner/Private/Platform/Android/AndroidTestRunner.cpp, строка 17 · function

```
const char * GetCacheDirectory()
```

AST · строки 17–20

```
19 Возвращает AndroidPath
```

<a id="sym-955000"></a>

## GetProcessExecutablePath

Source/Developer/LowLevelTestsRunner/Private/Platform/Android/AndroidTestRunner.cpp, строка 22 · function

```
const char * GetProcessExecutablePath()
```

AST · строки 22–25

```
24 Возвращает AndroidPath
```

