# Записи 953001–954000

[По модулям](README.md) · [Предыдущий том](symbols-0953.md) · [Следующий том](symbols-0955.md)

<a id="sym-953001"></a>

## SProjectLauncherBuildTargetSelector::~SProjectLauncherBuildTargetSelector

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 22 · function

```
SProjectLauncherBuildTargetSelector::~SProjectLauncherBuildTargetSelector()
```

AST с фрагментами · строки 22–41

```
24 Если (Model.IsValid())
26   Вызывает Model->OnProfileSelected().RemoveAll(this)
27   Вызывает Model->GetProfileManager()->OnProjectChanged().RemoveAll(this)
30 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
40 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-953002"></a>

## SProjectLauncherBuildTargetSelector::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 47 · function

```
void SProjectLauncherBuildTargetSelector::Construct(const FArguments & InArgs,const TSharedRef<FProjectLauncherModel> & InModel)
```

AST · строки 47–95

```
49 Записывает в Model значение InModel
50 Записывает в bUseProfile значение InArgs._UseProfile.Get()
52 Если (bUseProfile)
54   Вызывает Model->OnProfileSelected().AddSP(this, &SProjectLauncherBuildTargetSelector::HandleProfileManagerProfileSelected)
56 Вызывает Model->GetProfileManager()->OnProjectChanged().AddSP(this, &SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged)
58 Объявляет — FText LabelText = bUseProfile ? LOCTEXT("BuildTargetComboBoxLabel", "Build Target") : LOCTEXT("DefaultBuildTargetComboBoxLabel", "Default Build Target");
60 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0) .Visibility(this, &SProjectLauncherBuildTargetSelector::IsBuildTargetVisible) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(16, 0, 12, 0) .AutoWidth() [ SNew(SProjectLauncherFormLabel) .LabelText(LabelText) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(BuildTargetCombo,SComboBox<TSharedPtr<FString>>) .OptionsSource(&BuildTargetList) .OnSelectionChanged( this, &SProjectLauncherBuildTargetSelector::HandleBuildTargetSelectionChanged ) .OnGenerateWidget( this, &SProjectLauncherBuildTargetSelector::HandleBuildTargetGenerateWidget ) .ContentPadding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) .Content() [ SNew(STextBlock) .Text(this, &SProjectLauncherBuildTargetSelector::HandleBuildTargetComboButtonText) ] ] ] ]
94 Вызывает RefreshBuildTargetList()
```

<a id="sym-953003"></a>

## SProjectLauncherBuildTargetSelector::GetBuildTargetText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 100 · function

```
FText SProjectLauncherBuildTargetSelector::GetBuildTargetText(FString BuildTarget) const
```

AST · строки 100–108

```
102 Если (!BuildTarget.IsEmpty())
104   Возвращает FText::FromString(BuildTarget)
107 Возвращает LOCTEXT("NoBuildTargetText", "Default")
```

<a id="sym-953004"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetComboButtonText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 112 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText SProjectLauncherBuildTargetSelector::HandleBuildTargetComboButtonText() const
```

AST · строки 112–132

```
114 Объявляет — FString BuildTarget;
116 Если (bUseProfile)
118   Объявляет — ILauncherProfilePtr Profile = GetProfile();
119   Если (Profile.IsValid() && Profile->HasBuildTargetSpecified())
121     Объявляет — const TArray<FString> BuildTargets = Profile->GetBuildTargets();
123     Записывает в BuildTarget значение BuildTargets.Num() > 0 ? BuildTargets[0] : FString()
126 Иначе
128   Записывает в BuildTarget значение Model->GetProfileManager()->GetBuildTarget()
131 Возвращает GetBuildTargetText(BuildTarget)
```

<a id="sym-953005"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetSelectionChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 135 · function

```
void SProjectLauncherBuildTargetSelector::HandleBuildTargetSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 135–141

```
137 Если (Item.IsValid())
139   Вызывает SetBuildTarget(*Item.Get())
```

<a id="sym-953006"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetGenerateWidget

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 143 · function

```
TSharedRef<SWidget> SProjectLauncherBuildTargetSelector::HandleBuildTargetGenerateWidget(TSharedPtr<FString> Item)
```

AST · строки 143–147

```
145 Объявляет — FText BuildTargetText = GetBuildTargetText(*Item.Get());
146 Возвращает SNew(STextBlock).Text(BuildTargetText)
```

<a id="sym-953007"></a>

## SProjectLauncherBuildTargetSelector::IsBuildTargetVisible

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 149 · function

```
EVisibility SProjectLauncherBuildTargetSelector::IsBuildTargetVisible() const
```

AST · строки 149–168

```
151 Если (bUseProfile)
153   Объявляет — ILauncherProfilePtr Profile = GetProfile();
154   Если (Profile.IsValid() && Profile->RequiresExplicitBuildTargetName())
156     Возвращает EVisibility::Visible
159 Иначе
161   Если (Model->GetProfileManager()->GetAllExplicitBuildTargetNames().Num() > 0)
163     Возвращает EVisibility::Visible
167 Возвращает EVisibility::Collapsed
```

<a id="sym-953008"></a>

## SProjectLauncherBuildTargetSelector::SetBuildTarget

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 172 · function

```
void SProjectLauncherBuildTargetSelector::SetBuildTarget(const FString & BuildTarget)
```

AST · строки 172–191

```
174 Если (bUseProfile)
176   Объявляет — ILauncherProfilePtr Profile = GetProfile();
177   Если (Profile.IsValid())
179     Вызывает Profile->ClearBuildTargets()
180     Если (!BuildTarget.IsEmpty())
182       Вызывает Profile->AddBuildTarget(BuildTarget)
184     Вызывает Profile->SetBuildTargetSpecified(true)
187 Иначе
189   Вызывает Model->GetProfileManager()->SetBuildTarget(BuildTarget)
```

<a id="sym-953009"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileManagerProfileSelected

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 193 · function

```
void SProjectLauncherBuildTargetSelector::HandleProfileManagerProfileSelected(const ILauncherProfilePtr & SelectedProfile,const ILauncherProfilePtr & PreviousProfile)
```

AST · строки 193–206

```
195 Если (PreviousProfile.IsValid())
197   Вызывает PreviousProfile->OnProjectChanged().RemoveAll(this)
198   Вызывает PreviousProfile->OnBuildTargetOptionsChanged().RemoveAll(this)
200 Если (SelectedProfile.IsValid())
202   Вызывает SelectedProfile->OnProjectChanged().AddSP(this, &SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged)
203   Вызывает SelectedProfile->OnBuildTargetOptionsChanged().AddSP(this, &SProjectLauncherBuildTargetSelector::HandleProfileBuildTargetOptionsChanged)
205 Вызывает RefreshBuildTargetList()
```

<a id="sym-953010"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 209 · function

```
void SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged()
```

Передаёт управление RefreshBuildTargetList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает RefreshBuildTargetList()
```

<a id="sym-953011"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileBuildTargetOptionsChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 214 · function

```
void SProjectLauncherBuildTargetSelector::HandleProfileBuildTargetOptionsChanged()
```

Передаёт управление RefreshBuildTargetList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает RefreshBuildTargetList()
```

<a id="sym-953012"></a>

## SProjectLauncherBuildTargetSelector::RefreshBuildTargetList

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 220 · function

```
void SProjectLauncherBuildTargetSelector::RefreshBuildTargetList()
```

AST · строки 220–251

```
223 Объявляет — TArray<FString> ExplicitBuildTargetNames;
224 Если (bUseProfile)
226   Объявляет — ILauncherProfilePtr Profile = GetProfile();
227   Если (Profile.IsValid())
229     Записывает в ExplicitBuildTargetNames значение Profile->GetExplicitBuildTargetNames()
232 Иначе
234   Записывает в ExplicitBuildTargetNames значение Model->GetProfileManager()->GetAllExplicitBuildTargetNames()
237 Вызывает BuildTargetList.Reset()
238 Перебор — for ( const FString& BuildTarget : ExplicitBuildTargetNames)
240   Вызывает BuildTargetList.Add(MakeShared<FString>(BuildTarget))
244 Вызывает BuildTargetList.Add(MakeShared<FString>())
247 Если (BuildTargetCombo.IsValid())
249   Вызывает BuildTargetCombo->RefreshOptions()
```

<a id="sym-953013"></a>

## SProjectLauncherBuildTargetSelector::GetProfile

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.cpp, строка 253 · function

```
ILauncherProfilePtr SProjectLauncherBuildTargetSelector::GetProfile() const
```

AST · строки 253–261

```
255 Если (ensure(bUseProfile) && Model.IsValid())
257   Возвращает Model->GetSelectedProfile()
260 Возвращает nullptr
```

<a id="sym-953014"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLauncherProfileChanged,ILauncherProfilePtr)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLauncherProfileChanged,ILauncherProfilePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-953015"></a>

## SProjectLauncherBuildTargetSelector::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 23 · function

```
SProjectLauncherBuildTargetSelector::SLATE_BEGIN_ARGS(SProjectLauncherBuildTargetSelector)
```

AST · строки 23–25

```
24 Инициализирует — : _UseProfile(false)
25 Пустое тело функции.
```

<a id="sym-953016"></a>

## SProjectLauncherBuildTargetSelector::~SProjectLauncherBuildTargetSelector

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 34 · prototype

```
SProjectLauncherBuildTargetSelector::~SProjectLauncherBuildTargetSelector()
```

[Разбор связанной реализации](symbols-0954.md#sym-953001)

Комментарий исходника

```
Destructor.
```

<a id="sym-953017"></a>

## SProjectLauncherBuildTargetSelector::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 44 · prototype

```
void SProjectLauncherBuildTargetSelector::Construct(const FArguments & InArgs,const TSharedRef<FProjectLauncherModel> & InModel)
```

[Разбор связанной реализации](symbols-0954.md#sym-953002)

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
@param InModel The data model.
```

<a id="sym-953018"></a>

## SProjectLauncherBuildTargetSelector::RefreshBuildTargetList

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 49 · prototype

```
void SProjectLauncherBuildTargetSelector::RefreshBuildTargetList()
```

[Разбор связанной реализации](symbols-0954.md#sym-953012)

<a id="sym-953019"></a>

## SProjectLauncherBuildTargetSelector::IsBuildTargetVisible

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 51 · prototype

```
EVisibility SProjectLauncherBuildTargetSelector::IsBuildTargetVisible() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953007)

<a id="sym-953020"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetComboButtonText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 52 · prototype

```
FText SProjectLauncherBuildTargetSelector::HandleBuildTargetComboButtonText() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953004)

<a id="sym-953021"></a>

## SProjectLauncherBuildTargetSelector::GetBuildTargetText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 53 · prototype

```
FText SProjectLauncherBuildTargetSelector::GetBuildTargetText(FString BuildTarget) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953003)

<a id="sym-953022"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetSelectionChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 54 · prototype

```
void SProjectLauncherBuildTargetSelector::HandleBuildTargetSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0954.md#sym-953005)

<a id="sym-953023"></a>

## SProjectLauncherBuildTargetSelector::HandleBuildTargetGenerateWidget

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 55 · prototype

```
TSharedRef<SWidget> SProjectLauncherBuildTargetSelector::HandleBuildTargetGenerateWidget(TSharedPtr<FString> Item)
```

[Разбор связанной реализации](symbols-0954.md#sym-953006)

<a id="sym-953024"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileManagerProfileSelected

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 56 · prototype

```
void SProjectLauncherBuildTargetSelector::HandleProfileManagerProfileSelected(const ILauncherProfilePtr & SelectedProfile,const ILauncherProfilePtr & PreviousProfile)
```

[Разбор связанной реализации](symbols-0954.md#sym-953009)

<a id="sym-953025"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 57 · prototype

```
void SProjectLauncherBuildTargetSelector::HandleProfileProjectChanged()
```

[Разбор связанной реализации](symbols-0954.md#sym-953010)

<a id="sym-953026"></a>

## SProjectLauncherBuildTargetSelector::HandleProfileBuildTargetOptionsChanged

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 58 · prototype

```
void SProjectLauncherBuildTargetSelector::HandleProfileBuildTargetOptionsChanged()
```

[Разбор связанной реализации](symbols-0954.md#sym-953011)

<a id="sym-953027"></a>

## SProjectLauncherBuildTargetSelector::SetBuildTarget

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 60 · prototype

```
void SProjectLauncherBuildTargetSelector::SetBuildTarget(const FString & BuildTarget)
```

[Разбор связанной реализации](symbols-0954.md#sym-953008)

<a id="sym-953028"></a>

## SProjectLauncherBuildTargetSelector::GetProfile

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherBuildTargetSelector.h, строка 62 · prototype

```
ILauncherProfilePtr SProjectLauncherBuildTargetSelector::GetProfile() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953013)

<a id="sym-953029"></a>

## SProjectLauncherCookModeSelector::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherCookModeSelector.h, строка 36 · function

```
SProjectLauncherCookModeSelector::SLATE_BEGIN_ARGS(SProjectLauncherCookModeSelector)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-953030"></a>

## SProjectLauncherCookModeSelector::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherCookModeSelector.h, строка 49 · function

```
void SProjectLauncherCookModeSelector::Construct(const FArguments & InArgs)
```

AST · строки 49–83

```
51 Записывает в OnCookModeSelected значение InArgs._OnCookModeSelected
54 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
56 Объявляет — FUIAction ByTheBookAction(FExecuteAction::CreateSP(this, &SProjectLauncherCookModeSelector::HandleMenuEntryClicked, ELauncherProfileCookModes::ByTheBook));
57 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ByTheBookAction", "By the book"), LOCTEXT("ByTheBookActionHint", "Specify which content should be cooked and cook everything in advance prior to launching the game."), FSlateIcon(), ByTheBookAction)
59 Объявляет — FUIAction OnTheFlyAction(FExecuteAction::CreateSP(this, &SProjectLauncherCookModeSelector::HandleMenuEntryClicked, ELauncherProfileCookModes::OnTheFly));
60 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OnTheFlyAction", "On the fly"), LOCTEXT("OnTheFlyActionHint", "Cook the content at run-time before it is being sent to the device."), FSlateIcon(), OnTheFlyAction)
62 Объявляет — FUIAction DoNotCookAction(FExecuteAction::CreateSP(this, &SProjectLauncherCookModeSelector::HandleMenuEntryClicked, ELauncherProfileCookModes::DoNotCook));
63 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DoNotCookAction", "Do not cook"), LOCTEXT("DoNotCookActionHint", "Do not cook the content at this time."), FSlateIcon(), DoNotCookAction)
66 Операция — ChildSlot [ // build configuration menu SNew(SComboButton) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("SmallFont"))) .Text(InArgs._Text) ] .ContentPadding(FMargin(6.0f, 0.0f)) .MenuContent() [ MenuBuilder.MakeWidget() ] ]
```

<a id="sym-953031"></a>

## SProjectLauncherCookModeSelector::HandleMenuEntryClicked

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherCookModeSelector.h, строка 88 · function

```
void SProjectLauncherCookModeSelector::HandleMenuEntryClicked(ELauncherProfileCookModes::Type CookMode)
```

Передаёт управление OnCookModeSelected.ExecuteIfBound с аргументами CookMode. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OnCookModeSelected.ExecuteIfBound(CookMode)
```

<a id="sym-953032"></a>

## SProjectLauncherFormLabel::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherFormLabel.h, строка 22 · function

```
SProjectLauncherFormLabel::SLATE_BEGIN_ARGS(SProjectLauncherFormLabel)
```

AST · строки 22–26

```
23 Инициализирует — : _ErrorToolTipText() , _ErrorVisibility(EVisibility::Hidden) , _LabelText()
26 Пустое тело функции.
```

<a id="sym-953033"></a>

## SProjectLauncherFormLabel::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherFormLabel.h, строка 46 · function

```
void SProjectLauncherFormLabel::Construct(const FArguments & InArgs)
```

AST · строки 46–70

```
48 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._LabelText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Error"))) .ToolTipText(InArgs._ErrorToolTipText) .Visibility(InArgs._ErrorVisibility) ] ]
```

<a id="sym-953034"></a>

## SProjectLauncherInstanceTypeSelector::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherInstanceTypeSelector.h, строка 38 · function

```
SProjectLauncherInstanceTypeSelector::SLATE_BEGIN_ARGS(SProjectLauncherInstanceTypeSelector)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-953035"></a>

## SProjectLauncherInstanceTypeSelector::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherInstanceTypeSelector.h, строка 51 · function

```
void SProjectLauncherInstanceTypeSelector::Construct(const FArguments & InArgs)
```

AST · строки 51–87

```
53 Записывает в OnInstanceTypeSelected значение InArgs._OnInstanceTypeSelected
56 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
58 Объявляет — FUIAction StandaloneClientAction(FExecuteAction::CreateSP(this, &SProjectLauncherInstanceTypeSelector::HandleMenuEntryClicked, ELauncherProfileRoleInstanceTypes::StandaloneClient));
59 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("StandaloneClient", "Standalone Client"), LOCTEXT("StandaloneClientActionHint", "Launch this instance as a standalone game client."), FSlateIcon(), StandaloneClientAction)
61 Объявляет — FUIAction ListenServerAction(FExecuteAction::CreateSP(this, &SProjectLauncherInstanceTypeSelector::HandleMenuEntryClicked, ELauncherProfileRoleInstanceTypes::ListenServer));
62 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ListenServer", "Listen Server"), LOCTEXT("ListenServerActionHint", "Launch this instance as a game client that can accept connections from other clients."), FSlateIcon(), ListenServerAction)
64 Объявляет — FUIAction DedicatedServerAction(FExecuteAction::CreateSP(this, &SProjectLauncherInstanceTypeSelector::HandleMenuEntryClicked, ELauncherProfileRoleInstanceTypes::DedicatedServer));
65 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DedicatedServer", "Dedicated Server"), LOCTEXT("DedicatedServerActionHint", "Launch this instance as a dedicated game server."), FSlateIcon(), DedicatedServerAction)
71 Операция — ChildSlot [ // build configuration menu SNew(SComboButton) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Text(InArgs._Text) ] .ContentPadding(FMargin(6.0f, 2.0f)) .MenuContent() [ MenuBuilder.MakeWidget() ] ]
```

<a id="sym-953036"></a>

## SProjectLauncherInstanceTypeSelector::HandleMenuEntryClicked

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherInstanceTypeSelector.h, строка 92 · function

```
void SProjectLauncherInstanceTypeSelector::HandleMenuEntryClicked(ELauncherProfileRoleInstanceTypes::Type InstanceType)
```

Передаёт управление OnInstanceTypeSelected.ExecuteIfBound с аргументами InstanceType. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает OnInstanceTypeSelected.ExecuteIfBound(InstanceType)
```

<a id="sym-953037"></a>

## SProjectLauncherProfileLaunchButton::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 31 · function

```
SProjectLauncherProfileLaunchButton::SLATE_BEGIN_ARGS(SProjectLauncherProfileLaunchButton)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-953038"></a>

## SProjectLauncherProfileLaunchButton::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 44 · function

```
void SProjectLauncherProfileLaunchButton::Construct(const FArguments & InArgs,bool InShowText)
```

AST · строки 44–77

```
46 Записывает в LaunchProfileAttr значение InArgs._LaunchProfile
48 Объявляет — TSharedPtr<SVerticalBox> VerticalBoxWidget;
49 Операция — ChildSlot [ SNew(SSimpleButton) .OnClicked(InArgs._OnClicked) .IsEnabled(this, &SProjectLauncherProfileLaunchButton::ButtonEnabled) .Icon(this, &SProjectLauncherProfileLaunchButton::GetLaunchIcon) ]
58 Если (InShowText && VerticalBoxWidget.IsValid())
60   Операция — VerticalBoxWidget->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ProjectLauncherLaunch", "Launch")) ]
69 Операция — SAssignNew(ErrorToolTipWidget, SToolTip) [ SNew(SProjectLauncherValidation) .LaunchProfile(InArgs._LaunchProfile) ]
76 Вызывает SetToolTipText(LOCTEXT("ProjectLauncherLaunchToolTip", "Launch this profile"))
```

<a id="sym-953039"></a>

## SProjectLauncherProfileLaunchButton::GetToolTip

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 79 · function

```
TSharedPtr<IToolTip> SProjectLauncherProfileLaunchButton::GetToolTip()
```

AST · строки 79–99

```
81 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
82 Если (LaunchProfile.IsValid() && LaunchProfile->HasValidationError())
84   Вызывает ErrorToolTipWidget->SetContentWidget( SNew(SProjectLauncherValidation) .LaunchProfile(LaunchProfileAttr))
88   Возвращает ErrorToolTipWidget
90 Иначе
90   Если (!IsLegacyProfile())
92     Вызывает ErrorToolTipWidget->SetContentWidget( SNew(STextBlock) .Text(LOCTEXT("ProjectLauncherNotLegacyProfile", "This profile can only be used with the new Project Launcher")))
96     Возвращает ErrorToolTipWidget
98 Возвращает SWidget::GetToolTip()
```

<a id="sym-953040"></a>

## SProjectLauncherProfileLaunchButton::HasError

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 104 · function

```
bool SProjectLauncherProfileLaunchButton::HasError() const
```

AST · строки 104–112

```
106 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
107 Если (LaunchProfile.IsValid() && !LaunchProfile->HasValidationError())
109   Возвращает false
111 Возвращает true
```

<a id="sym-953041"></a>

## SProjectLauncherProfileLaunchButton::IsLegacyProfile

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 114 · function

```
bool SProjectLauncherProfileLaunchButton::IsLegacyProfile() const
```

AST · строки 114–118

```
116 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
117 Возвращает LaunchProfile.IsValid() && LaunchProfile->SupportsLegacyProjectLauncher()
```

<a id="sym-953042"></a>

## SProjectLauncherProfileLaunchButton::ButtonEnabled

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 121 · function

```
bool SProjectLauncherProfileLaunchButton::ButtonEnabled() const
```

AST · строки 121–124

```
123 Возвращает !HasError() && IsLegacyProfile()
```

<a id="sym-953043"></a>

## SProjectLauncherProfileLaunchButton::GetLaunchIcon

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileLaunchButton.h, строка 127 · function

```
const FSlateBrush * SProjectLauncherProfileLaunchButton::GetLaunchIcon() const
```

AST · строки 127–130

```
129 Возвращает HasError() ? FAppStyle::Get().GetBrush(TEXT("Icons.Error")) : FAppStyle::Get().GetBrush("Icons.Launch")
```

<a id="sym-953044"></a>

## SProjectLauncherProfileNameDescEditor::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.cpp, строка 14 · function

```
void SProjectLauncherProfileNameDescEditor::Construct(const FArguments & InArgs,const TSharedRef<FProjectLauncherModel> & InModel,bool InShowAddDescriptionText)
```

AST · строки 14–69

```
16 Записывает в EnterTextDescription значение FText(LOCTEXT("LaunchProfileEnterDescription", "Enter a description here."))
18 Записывает в Model значение InModel
19 Записывает в LaunchProfileAttr значение InArgs._LaunchProfile
20 Записывает в bShowAddDescriptionText значение InShowAddDescriptionText
22 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(23, 0, 27, 0) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) [ SNew(SImage) .Image(this, &SProjectLauncherProfileNameDescEditor::HandleProfileImage) ] ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(0, 6, 0, 6) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2, 4, 2, 4) [ SAssignNew(NameEditableTextBlock, SInlineEditableTextBlock) .Text(this, &SProjectLauncherProfileNameDescEditor::OnGetNameText) .OnTextCommitted(this, &SProjectLauncherProfileNameDescEditor::OnNameTextCommitted) .Cursor(EMouseCursor::TextEditBeam) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2, 4, 2, 4) [ SNew(SInlineEditableTextBlock) .Text(this, &SProjectLauncherProfileNameDescEditor::OnGetDescriptionText) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .OnTextCommitted(this, &SProjectLauncherProfileNameDescEditor::OnDescriptionTextCommitted) .Cursor(EMouseCursor::TextEditBeam) ] ] ]
```

<a id="sym-953045"></a>

## SProjectLauncherProfileNameDescEditor::TriggerNameEdit

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.cpp, строка 72 · function

```
void SProjectLauncherProfileNameDescEditor::TriggerNameEdit()
```

AST · строки 72–78

```
74 Если (NameEditableTextBlock.IsValid())
76   Вызывает NameEditableTextBlock->EnterEditingMode()
```

<a id="sym-953046"></a>

## SProjectLauncherProfileNameDescEditor::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 21 · function

```
SProjectLauncherProfileNameDescEditor::SLATE_BEGIN_ARGS(SProjectLauncherProfileNameDescEditor)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-953047"></a>

## SProjectLauncherProfileNameDescEditor::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 34 · prototype

```
void SProjectLauncherProfileNameDescEditor::Construct(const FArguments & InArgs,const TSharedRef<FProjectLauncherModel> & InModel,bool InShowAddDescriptionText)
```

[Разбор связанной реализации](symbols-0954.md#sym-953044)

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
@param InModel The data model.
```

<a id="sym-953048"></a>

## SProjectLauncherProfileNameDescEditor::TriggerNameEdit

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 39 · prototype

```
void SProjectLauncherProfileNameDescEditor::TriggerNameEdit()
```

[Разбор связанной реализации](symbols-0954.md#sym-953045)

Комментарий исходника

```
Triggers a name edit for the profile.
```

<a id="sym-953049"></a>

## SProjectLauncherProfileNameDescEditor::HandleProfileImage

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 44 · function

```
const FSlateBrush * SProjectLauncherProfileNameDescEditor::HandleProfileImage() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "LauncherCommand.QuickLaunch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–49

```
48 Возвращает FAppStyle::GetBrush("LauncherCommand.QuickLaunch")
```

<a id="sym-953050"></a>

## SProjectLauncherProfileNameDescEditor::OnGetNameText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 52 · function

```
FText SProjectLauncherProfileNameDescEditor::OnGetNameText() const
```

AST · строки 52–60

```
54 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
55 Если (LaunchProfile.IsValid())
57   Возвращает FText::FromString(LaunchProfile->GetName())
59 Возвращает FText()
```

<a id="sym-953051"></a>

## SProjectLauncherProfileNameDescEditor::OnNameTextCommitted

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 63 · function

```
void SProjectLauncherProfileNameDescEditor::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 63–70

```
65 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
66 Если (LaunchProfile.IsValid())
68   Вызывает Model->GetProfileManager()->ChangeProfileName(LaunchProfile.ToSharedRef(), NewText.ToString())
```

<a id="sym-953052"></a>

## SProjectLauncherProfileNameDescEditor::OnGetDescriptionText

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 73 · function

```
FText SProjectLauncherProfileNameDescEditor::OnGetDescriptionText() const
```

AST · строки 73–85

```
75 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
76 Если (LaunchProfile.IsValid())
78   Объявляет — FString Desc = LaunchProfile->GetDescription();
79   Если (!bShowAddDescriptionText || !Desc.IsEmpty())
81     Возвращает FText::FromString(Desc)
84 Возвращает EnterTextDescription
```

<a id="sym-953053"></a>

## SProjectLauncherProfileNameDescEditor::OnDescriptionTextCommitted

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherProfileNameDescEditor.h, строка 88 · function

```
void SProjectLauncherProfileNameDescEditor::OnDescriptionTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 88–102

```
90 Объявляет — ILauncherProfilePtr LaunchProfile = LaunchProfileAttr.Get();
91 Если (LaunchProfile.IsValid())
93   Если (NewText.EqualTo(EnterTextDescription))
95     Вызывает LaunchProfile->SetDescription("")
97   Иначе
99     Вызывает LaunchProfile->SetDescription(NewText.ToString())
```

<a id="sym-953054"></a>

## SProjectLauncherValidation::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 29 · function

```
SProjectLauncherValidation::SLATE_BEGIN_ARGS(SProjectLauncherValidation)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-953055"></a>

## SProjectLauncherValidation::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 42 · function

```
void SProjectLauncherValidation::Construct(const FArguments & InArgs)
```

AST · строки 42–208

```
44 Записывает в LaunchProfileAttr значение InArgs._LaunchProfile
46 Объявляет — TSharedPtr<SVerticalBox> VertBox;
47 Вызывает SAssignNew(VertBox, SVerticalBox)
49 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::CopyToDeviceRequiresCookByTheBook) ]
54 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::CustomRolesNotSupportedYet) ]
59 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::DeployedDeviceGroupRequired) ]
64 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::InitialCultureNotAvailable) ]
69 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::InitialMapNotAvailable) ]
74 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::MalformedLaunchCommandLine) ]
79 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoBuildConfigurationSelected) ]
84 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoCookedCulturesSelected) ]
89 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoLaunchRoleDeviceAssigned) ]
94 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoPlatformSelected) ]
99 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoProjectSelected) ]
104 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoPackageDirectorySpecified) ]
109 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::LaunchDeviceIsUnauthorized) ]
114 Операция — VertBox->AddSlot().AutoHeight() [ MakeCallbackMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoPlatformSDKInstalled) ]
119 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::UnversionedAndIncremental) ]
124 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingPatchesCanOnlyRunFromByTheBookCookMode) ]
129 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingMultiLevelPatchesRequiresGeneratePatch) ]
134 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::StagingBaseReleasePaksWithoutABaseReleaseVersion) ]
139 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingChunksRequiresCookByTheBook) ]
144 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingChunksRequiresUnrealPak) ]
149 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresGeneratingChunks) ]
154 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::GeneratingHttpChunkDataRequiresValidDirectoryAndName) ]
159 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::ShippingDoesntSupportCommandlineOptionsCantUseCookOnTheFly) ]
164 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::CookOnTheFlyDoesntSupportServer) ]
169 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::NoArchiveDirectorySpecified) ]
174 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::IoStoreRequiresPakFiles) ]
179 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::BuildTargetCookVariantMismatch) ]
184 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::BuildTargetIsRequired) ]
189 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::FallbackBuildTargetIsRequired) ]
194 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::ZenPakStreamingRequiresDeployAndLaunch) ]
199 Операция — VertBox->AddSlot().AutoHeight() [ MakeValidationMessage(TEXT("Icons.Error"), ELauncherProfileValidationErrors::AutomatedTestRequiredBuildCookRun) ]
204 Операция — static_assert(ELauncherProfileValidationErrors::Count == 31, "SProjectLauncherValidation::Construct() needs to be updated to account for modified enum values.");
205 Вызывает check(VertBox->NumSlots() == ELauncherProfileValidationErrors::Count)
207 Операция — ChildSlot[VertBox.ToSharedRef()]
```

<a id="sym-953056"></a>

## SProjectLauncherValidation::MakeValidationMessage

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 219 · function

```
TSharedRef<SWidget> SProjectLauncherValidation::MakeValidationMessage(const TCHAR * IconName,ELauncherProfileValidationErrors::Type Message)
```

AST · строки 219–239

```
221 Возвращает SNew(SHorizontalBox) .Visibility(this, &SProjectLauncherValidation::HandleValidationMessageVisibility, Message) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush(IconName)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(LexToStringLocalized(Message))) ]
```

<a id="sym-953057"></a>

## SProjectLauncherValidation::MakeCallbackMessage

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 247 · function

```
TSharedRef<SWidget> SProjectLauncherValidation::MakeCallbackMessage(const TCHAR * IconName,ELauncherProfileValidationErrors::Type Message)
```

AST · строки 247–267

```
249 Возвращает SNew(SHorizontalBox) .Visibility(this, &SProjectLauncherValidation::HandleValidationMessageVisibility, Message) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush(IconName)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SProjectLauncherValidation::HandleValidationMessage, Message) ]
```

<a id="sym-953058"></a>

## SProjectLauncherValidation::HandleValidationMessageVisibility

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 272 · function

```
EVisibility SProjectLauncherValidation::HandleValidationMessageVisibility(ELauncherProfileValidationErrors::Type Error) const
```

AST · строки 272–280

```
274 Объявляет — TSharedPtr<ILauncherProfile> LaunchProfile = LaunchProfileAttr.Get();
275 Если (!LaunchProfile.IsValid() || LaunchProfile->HasValidationError(Error))
277   Возвращает EVisibility::Visible
279 Возвращает EVisibility::Collapsed
```

<a id="sym-953059"></a>

## SProjectLauncherValidation::HandleValidationMessage

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherValidation.h, строка 282 · function

```
FText SProjectLauncherValidation::HandleValidationMessage(ELauncherProfileValidationErrors::Type Error) const
```

AST · строки 282–295

```
284 Объявляет — TSharedPtr<ILauncherProfile> LaunchProfile = LaunchProfileAttr.Get();
285 Если (LaunchProfile.IsValid())
287   Если (LaunchProfile->HasValidationError(Error))
289     Возвращает FText::Format(LOCTEXT("NoPlatformSDKInstalledFmt", "A required platform SDK is missing: {0}"), FText::FromString(LaunchProfile->GetInvalidPlatform()))
292   Возвращает FText::GetEmpty()
294 Возвращает LOCTEXT("InvalidLaunchProfile", "Invalid Launch Profile.")
```

<a id="sym-953060"></a>

## SProjectLauncherVariantSelector::SLATE_BEGIN_ARGS

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherVariantSelector.h, строка 36 · function

```
SProjectLauncherVariantSelector::SLATE_BEGIN_ARGS(SProjectLauncherVariantSelector)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-953061"></a>

## SProjectLauncherVariantSelector::Construct

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherVariantSelector.h, строка 49 · function

```
void SProjectLauncherVariantSelector::Construct(const FArguments & InArgs,TSharedPtr<ITargetDeviceProxy> DeviceProxy)
```

AST · строки 49–88

```
51 Записывает в OnVariantSelected значение InArgs._OnVariantSelected
54 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
56 Объявляет — TArray<FName> Variants;
57 Вызывает DeviceProxy->GetVariants(Variants)
59 Цикл — for (TArray<FName>::TIterator It(Variants); It; ++It)
61   Объявляет — FName Variant = (*It);
62   Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SProjectLauncherVariantSelector::HandleMenuEntryClicked, Variant));
63   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Variant.ToString()), FText::GetEmpty(), FSlateIcon(), Action)
66 Объявляет — FName DefaultVariant = NAME_None;
67 Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SProjectLauncherVariantSelector::HandleMenuEntryClicked, DefaultVariant));
68 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DefaultVariant", "Default"), FText::GetEmpty(), FSlateIcon(), Action)
70 Операция — ChildSlot [ // build configuration menu SNew(SComboButton) .VAlign(VAlign_Center) .ComboButtonStyle(FAppStyle::Get(), "ComboButton") .ButtonContent() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("SmallFont"))) .Text(InArgs._Text) ] .ContentPadding(FMargin(6.0f, 0.0f)) .MenuContent() [ MenuBuilder.MakeWidget() ] ]
```

<a id="sym-953062"></a>

## SProjectLauncherVariantSelector::HandleMenuEntryClicked

Source/Developer/LegacyProjectLauncher/Private/Widgets/Shared/SProjectLauncherVariantSelector.h, строка 93 · function

```
void SProjectLauncherVariantSelector::HandleMenuEntryClicked(FName Variant)
```

Передаёт управление OnVariantSelected.ExecuteIfBound с аргументами Variant. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OnVariantSelected.ExecuteIfBound(Variant)
```

<a id="sym-953063"></a>

## ILegacyProjectLauncherModule::~ILegacyProjectLauncherModule

Source/Developer/LegacyProjectLauncher/Public/IProjectLauncherModule.h, строка 17 · prototype

```
ILegacyProjectLauncherModule::~ILegacyProjectLauncherModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-953064"></a>

## FLinuxArm64TargetPlatformModule::GetTargetPlatforms

Source/Developer/Linux/LinuxArm64TargetPlatform/Private/LinuxArm64TargetPlatformModule.cpp, строка 20 · function

```
void FLinuxArm64TargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-953065"></a>

## FLinuxArm64TargetPlatformModule::GetTargetPlatforms

Source/Developer/Linux/LinuxArm64TargetPlatform/Private/LinuxArm64TargetPlatformModule.cpp, строка 24 · function

```
void FLinuxArm64TargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 24–30

```
26 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
28   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-953066"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxArm64TargetPlatform/Private/LinuxArm64TargetPlatformModule.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FLinuxArm64TargetPlatformModule,LinuxArm64TargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953067"></a>

## FLinuxArm64TargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/Linux/LinuxArm64TargetPlatformControls/Private/LinuxArm64TargetPlatformControlsModule.cpp, строка 22 · function

```
void FLinuxArm64TargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 22–69

```
24 Объявляет — ILinuxArm64TargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<ILinuxArm64TargetPlatformSettingsModule>(PlatformSettingsModuleName);
25 Если (ModuleSettings != nullptr)
28   Вызывает check(SinglePlatforms.IsEmpty())
29   Объявляет — const FString GameTPName = FLinuxPlatformProperties<false, false, false, true>::PlatformName();
30   Объявляет — const FString ServerTPName = FLinuxPlatformProperties<false, true, false, true>::PlatformName();
31   Объявляет — const FString ClientTPName = FLinuxPlatformProperties<false, false, true, true>::PlatformName();
33   Объявляет — TMap<FString, ITargetPlatformSettings*> OutMap;
34   Вызывает ModuleSettings->GetPlatformSettingsMaps(OutMap)
37   Вызывает TargetPlatforms.Add(new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, false, false, true>>(OutMap[GameTPName]))
38   Вызывает TargetPlatforms.Add(new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, true, false, true>>(OutMap[ServerTPName]))
39   Вызывает TargetPlatforms.Add(new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, false, true, true>>(OutMap[ClientTPName]))
42   Вызывает SinglePlatforms.Add(new TLinuxDXTTargetPlatformControls<FLinuxPlatformProperties<false, false, false, true>>(OutMap[GameTPName + TEXT("_DXT")]))
43   Вызывает SinglePlatforms.Add(new TLinuxDXTTargetPlatformControls<FLinuxPlatformProperties<false, true, false, true>>(OutMap[ServerTPName + TEXT("_DXT")]))
44   Вызывает SinglePlatforms.Add(new TLinuxDXTTargetPlatformControls<FLinuxPlatformProperties<false, false, true, true>>(OutMap[ClientTPName + TEXT("_DXT")]))
47   Вызывает SinglePlatforms.Add(new TLinuxASTCTargetPlatformControls<FLinuxPlatformProperties<false, false, false, true>>(OutMap[GameTPName + TEXT("_ASTC")]))
48   Вызывает SinglePlatforms.Add(new TLinuxASTCTargetPlatformControls<FLinuxPlatformProperties<false, true, false, true>>(OutMap[ServerTPName + TEXT("_ASTC")]))
49   Вызывает SinglePlatforms.Add(new TLinuxASTCTargetPlatformControls<FLinuxPlatformProperties<false, false, true, true>>(OutMap[ClientTPName + TEXT("_ASTC")]))
52   Вызывает SinglePlatforms.Add(new TLinuxETC2TargetPlatformControls<FLinuxPlatformProperties<false, false, false, true>>(OutMap[GameTPName + TEXT("_ETC2")]))
53   Вызывает SinglePlatforms.Add(new TLinuxETC2TargetPlatformControls<FLinuxPlatformProperties<false, true, false, true>>(OutMap[ServerTPName + TEXT("_ETC2")]))
54   Вызывает SinglePlatforms.Add(new TLinuxETC2TargetPlatformControls<FLinuxPlatformProperties<false, false, true, true>>(OutMap[ClientTPName + TEXT("_ETC2")]))
56   Вызывает TargetPlatforms.Append(SinglePlatforms)
59   Записывает в MultiGameTP значение new TLinuxMultiTargetPlatformControls<FLinuxPlatformProperties<false, false, false, true>>(OutMap[GameTPName + TEXT("_Multi")])
60   Записывает в MultiServerTP значение new TLinuxMultiTargetPlatformControls<FLinuxPlatformProperties<false, true, false, true>>(OutMap[ServerTPName + TEXT("_Multi")])
61   Записывает в MultiClientTP значение new TLinuxMultiTargetPlatformControls<FLinuxPlatformProperties<false, false, true, true>>(OutMap[ClientTPName + TEXT("_Multi")])
62   Вызывает TargetPlatforms.Add(MultiGameTP)
63   Вызывает TargetPlatforms.Add(MultiServerTP)
64   Вызывает TargetPlatforms.Add(MultiClientTP)
67   Вызывает NotifyMultiSelectedFormatsChanged()
```

<a id="sym-953068"></a>

## FLinuxArm64TargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged

Source/Developer/Linux/LinuxArm64TargetPlatformControls/Private/LinuxArm64TargetPlatformControlsModule.cpp, строка 71 · function

```
void FLinuxArm64TargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged()
```

AST · строки 71–79

```
73 Если (MultiGameTP && MultiServerTP && MultiClientTP)
75   Вызывает MultiGameTP->LoadFormats(SinglePlatforms)
76   Вызывает MultiServerTP->LoadFormats(SinglePlatforms)
77   Вызывает MultiClientTP->LoadFormats(SinglePlatforms)
```

<a id="sym-953069"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxArm64TargetPlatformControls/Private/LinuxArm64TargetPlatformControlsModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FLinuxArm64TargetPlatformControlsModule,LinuxArm64TargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953070"></a>

## ILinuxArm64TargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged

Source/Developer/Linux/LinuxArm64TargetPlatformControls/Public/ILinuxArm64TargetPlatformControlsModule.h, строка 12 · prototype

```
void ILinuxArm64TargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953071"></a>

## FLinuxArm64TargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/Linux/LinuxArm64TargetPlatformSettings/Private/LinuxArm64TargetPlatformSettingsModule.cpp, строка 22 · function

```
void FLinuxArm64TargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 22–95

```
24 Объявляет — const FString NoEditorTPName = FLinuxPlatformProperties<false, false, false, true>::PlatformName();
25 Объявляет — const FString ServerTPName = FLinuxPlatformProperties<false, true, false, true>::PlatformName();
26 Объявляет — const FString ClientTPName = FLinuxPlatformProperties<false, false, true, true>::PlatformName();
29 Объявляет — ITargetPlatformSettings* NoEditorTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, false, false, true>>();
30 Вызывает TargetPlatforms.Add(NoEditorTP)
31 Вызывает PlatformNameToPlatformSettings.Add(NoEditorTPName, NoEditorTP)
33 Объявляет — ITargetPlatformSettings* ServerTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, true, false, true>>();
34 Вызывает TargetPlatforms.Add(ServerTP)
35 Вызывает PlatformNameToPlatformSettings.Add(ServerTPName, ServerTP)
37 Объявляет — ITargetPlatformSettings* ClientTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, false, true, true>>();
38 Вызывает TargetPlatforms.Add(ClientTP)
39 Вызывает PlatformNameToPlatformSettings.Add(ClientTPName, ClientTP)
43 Записывает в NoEditorTP значение new TLinux_DXTTargetPlatformSettings<FLinuxPlatformProperties<false, false, false, true>>()
44 Вызывает TargetPlatforms.Add(NoEditorTP)
45 Вызывает PlatformNameToPlatformSettings.Add(NoEditorTPName + TEXT("_DXT"), NoEditorTP)
47 Записывает в ServerTP значение new TLinux_DXTTargetPlatformSettings<FLinuxPlatformProperties<false, true, false, true>>()
48 Вызывает TargetPlatforms.Add(ServerTP)
49 Вызывает PlatformNameToPlatformSettings.Add(ServerTPName + TEXT("_DXT"), ServerTP)
51 Записывает в ClientTP значение new TLinux_DXTTargetPlatformSettings<FLinuxPlatformProperties<false, false, true, true>>()
52 Вызывает TargetPlatforms.Add(ClientTP)
53 Вызывает PlatformNameToPlatformSettings.Add(ClientTPName + TEXT("_DXT"), ClientTP)
57 Записывает в NoEditorTP значение new TLinux_ASTCTargetPlatformSettings<FLinuxPlatformProperties<false, false, false, true>>()
58 Вызывает TargetPlatforms.Add(NoEditorTP)
59 Вызывает PlatformNameToPlatformSettings.Add(NoEditorTPName + TEXT("_ASTC"), NoEditorTP)
61 Записывает в ServerTP значение new TLinux_ASTCTargetPlatformSettings<FLinuxPlatformProperties<false, true, false, true>>()
62 Вызывает TargetPlatforms.Add(ServerTP)
63 Вызывает PlatformNameToPlatformSettings.Add(ServerTPName + TEXT("_ASTC"), ServerTP)
65 Записывает в ClientTP значение new TLinux_ASTCTargetPlatformSettings<FLinuxPlatformProperties<false, false, true, true>>()
66 Вызывает TargetPlatforms.Add(ClientTP)
67 Вызывает PlatformNameToPlatformSettings.Add(ClientTPName + TEXT("_ASTC"), ClientTP)
70 Записывает в NoEditorTP значение new TLinux_ETC2TargetPlatformSettings<FLinuxPlatformProperties<false, false, false, true>>()
71 Вызывает TargetPlatforms.Add(NoEditorTP)
72 Вызывает PlatformNameToPlatformSettings.Add(NoEditorTPName + TEXT("_ETC2"), NoEditorTP)
74 Записывает в ServerTP значение new TLinux_ETC2TargetPlatformSettings<FLinuxPlatformProperties<false, true, false, true>>()
75 Вызывает TargetPlatforms.Add(ServerTP)
76 Вызывает PlatformNameToPlatformSettings.Add(ServerTPName + TEXT("_ETC2"), ServerTP)
78 Записывает в ClientTP значение new TLinux_ETC2TargetPlatformSettings<FLinuxPlatformProperties<false, false, true, true>>()
79 Вызывает TargetPlatforms.Add(ClientTP)
80 Вызывает PlatformNameToPlatformSettings.Add(ClientTPName + TEXT("_ETC2"), ClientTP)
84 Записывает в NoEditorTP значение new TLinux_MultiTargetPlatformSettings<FLinuxPlatformProperties<false, false, false, true>>()
85 Вызывает TargetPlatforms.Add(NoEditorTP)
86 Вызывает PlatformNameToPlatformSettings.Add(NoEditorTPName + TEXT("_Multi"), NoEditorTP)
88 Записывает в ServerTP значение new TLinux_MultiTargetPlatformSettings<FLinuxPlatformProperties<false, true, false, true>>()
89 Вызывает TargetPlatforms.Add(ServerTP)
90 Вызывает PlatformNameToPlatformSettings.Add(ServerTPName + TEXT("_Multi"), ServerTP)
92 Записывает в ClientTP значение new TLinux_MultiTargetPlatformSettings<FLinuxPlatformProperties<false, false, true, true>>()
93 Вызывает TargetPlatforms.Add(ClientTP)
94 Вызывает PlatformNameToPlatformSettings.Add(ClientTPName + TEXT("_Multi"), ClientTP)
```

<a id="sym-953072"></a>

## FLinuxArm64TargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Linux/LinuxArm64TargetPlatformSettings/Private/LinuxArm64TargetPlatformSettingsModule.cpp, строка 97 · function

```
void FLinuxArm64TargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Выполняет присваивание OutMap из PlatformNameToPlatformSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в OutMap значение PlatformNameToPlatformSettings
```

<a id="sym-953073"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxArm64TargetPlatformSettings/Private/LinuxArm64TargetPlatformSettingsModule.cpp, строка 107 · prototype

```
IMPLEMENT_MODULE(FLinuxArm64TargetPlatformSettingsModule,LinuxArm64TargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953074"></a>

## ILinuxArm64TargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Linux/LinuxArm64TargetPlatformSettings/Public/ILinuxArm64TargetPlatformSettingsModule.h, строка 15 · prototype

```
void ILinuxArm64TargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953075"></a>

## FLinuxPlatformEditorModule::StartupModule

Source/Developer/Linux/LinuxPlatformEditor/Private/LinuxPlatformEditorModule.cpp, строка 22 · function

```
void FLinuxPlatformEditorModule::StartupModule()
```

AST · строки 22–35

```
25 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
27 Если (SettingsModule != nullptr)
29   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Linux", LOCTEXT("TargetSettingsName", "Linux"), LOCTEXT("TargetSettingsDescription", "Settings for Linux target platform"), GetMutableDefault<ULinuxTargetSettings>() )
```

<a id="sym-953076"></a>

## FLinuxPlatformEditorModule::ShutdownModule

Source/Developer/Linux/LinuxPlatformEditor/Private/LinuxPlatformEditorModule.cpp, строка 37 · function

```
void FLinuxPlatformEditorModule::ShutdownModule()
```

AST · строки 37–45

```
39 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
41 Если (SettingsModule != nullptr)
43   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Linux")
```

<a id="sym-953077"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxPlatformEditor/Private/LinuxPlatformEditorModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FLinuxPlatformEditorModule,LinuxPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953078"></a>

## FLinuxTargetPlatformModule::GetTargetPlatforms

Source/Developer/Linux/LinuxTargetPlatform/Private/LinuxTargetPlatformModule.cpp, строка 17 · function

```
void FLinuxTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-953079"></a>

## FLinuxTargetPlatformModule::GetTargetPlatforms

Source/Developer/Linux/LinuxTargetPlatform/Private/LinuxTargetPlatformModule.cpp, строка 22 · function

```
void FLinuxTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 22–28

```
24 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
26   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-953080"></a>

## FLinuxTargetPlatformModule::StartupModule

Source/Developer/Linux/LinuxTargetPlatform/Private/LinuxTargetPlatformModule.cpp, строка 34 · function

```
void FLinuxTargetPlatformModule::StartupModule()
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-953081"></a>

## FLinuxTargetPlatformModule::ShutdownModule

Source/Developer/Linux/LinuxTargetPlatform/Private/LinuxTargetPlatformModule.cpp, строка 39 · function

```
void FLinuxTargetPlatformModule::ShutdownModule()
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-953082"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxTargetPlatform/Private/LinuxTargetPlatformModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FLinuxTargetPlatformModule,LinuxTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953083"></a>

## FLinuxTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Private/LinuxTargetPlatformControlsModule.cpp, строка 21 · function

```
void FLinuxTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 21–38

```
23 Объявляет — TMap<FString, ITargetPlatformSettings*> PlatformNameToPlatformSettings;
24 Объявляет — ILinuxTargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<ILinuxTargetPlatformSettingsModule>(PlatformSettingsModuleName);
25 Если (ModuleSettings != nullptr)
27   Объявляет — TMap<FString, ITargetPlatformSettings*> OutMap;
28   Вызывает ModuleSettings->GetPlatformSettingsMaps(OutMap)
29   Объявляет — ITargetPlatformControls* GameTP = new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, false, false, false>>(OutMap[FLinuxPlatformProperties<false, false, false, false>::PlatformName()]);
30   Объявляет — ITargetPlatformControls* EditorTP = new TLinuxTargetPlatformControls<FLinuxPlatformProperties<true, false, false, false>>(OutMap[FLinuxPlatformProperties<true, false, false, false>::PlatformName()]);
31   Объявляет — ITargetPlatformControls* ServerTP = new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, true, false, false>>(OutMap[FLinuxPlatformProperties<false, true, false, false>::PlatformName()]);
32   Объявляет — ITargetPlatformControls* ClientTP = new TLinuxTargetPlatformControls<FLinuxPlatformProperties<false, false, true, false>>(OutMap[FLinuxPlatformProperties<false, false, true, false>::PlatformName()]);
33   Вызывает TargetPlatforms.Add(GameTP)
34   Вызывает TargetPlatforms.Add(EditorTP)
35   Вызывает TargetPlatforms.Add(ServerTP)
36   Вызывает TargetPlatforms.Add(ClientTP)
```

<a id="sym-953084"></a>

## FLinuxTargetPlatformControlsModule::StartupModule

Source/Developer/Linux/LinuxTargetPlatformControls/Private/LinuxTargetPlatformControlsModule.cpp, строка 44 · function

```
void FLinuxTargetPlatformControlsModule::StartupModule()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-953085"></a>

## FLinuxTargetPlatformControlsModule::ShutdownModule

Source/Developer/Linux/LinuxTargetPlatformControls/Private/LinuxTargetPlatformControlsModule.cpp, строка 48 · function

```
void FLinuxTargetPlatformControlsModule::ShutdownModule()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-953086"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxTargetPlatformControls/Private/LinuxTargetPlatformControlsModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FLinuxTargetPlatformControlsModule,LinuxTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953087"></a>

## FLinuxTargetDevice::FLinuxTargetDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 46 · function

```
FLinuxTargetDevice::FLinuxTargetDevice(const ITargetPlatformControls & InTargetPlatformControls,const FString & InDeviceName,TFunction<void ()> InSavePlatformDevices)
```

AST · строки 46–50

```
47 Инициализирует — : TargetPlatformControls(InTargetPlatformControls) , DeviceName(InDeviceName) , SavePlatformDevices(InSavePlatformDevices)
50 Пустое тело функции.
```

<a id="sym-953088"></a>

## FLinuxTargetDevice::FLinuxTargetDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 54 · function

```
FLinuxTargetDevice::FLinuxTargetDevice(const ITargetPlatformControls & InTargetPlatformControls)
```

AST · строки 54–56

```
55 Инициализирует — : FLinuxTargetDevice(InTargetPlatformControls, TEXT("UnknownName"), nullptr)
56 Пустое тело функции.
```

<a id="sym-953089"></a>

## FLinuxTargetDevice::Connect

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 60 · function

```
bool FLinuxTargetDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-953090"></a>

## FLinuxTargetDevice::Disconnect

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 65 · function

```
void FLinuxTargetDevice::Disconnect()
```

AST · строки 65–66

```
66 Пустое тело функции.
```

<a id="sym-953091"></a>

## FLinuxTargetDevice::GetDeviceType

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 68 · function

```
ETargetDeviceTypes FLinuxTargetDevice::GetDeviceType() const
```

AST · строки 68–71

```
70 Возвращает ETargetDeviceTypes::Desktop
```

<a id="sym-953092"></a>

## FLinuxTargetDevice::GetId

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 73 · function

```
FTargetDeviceId FLinuxTargetDevice::GetId() const
```

AST · строки 73–76

```
75 Возвращает FTargetDeviceId(TargetPlatformControls.PlatformName(), GetName())
```

<a id="sym-953093"></a>

## FLinuxTargetDevice::GetName

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 78 · function

```
FString FLinuxTargetDevice::GetName() const
```

AST · строки 78–81

```
80 Возвращает DeviceName
```

<a id="sym-953094"></a>

## FLinuxTargetDevice::GetOperatingSystemName

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 83 · function

```
FString FLinuxTargetDevice::GetOperatingSystemName()
```

Возвращает результат TEXT с аргументами "GNU/Linux". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("GNU/Linux")
```

<a id="sym-953095"></a>

## FLinuxTargetDevice::GetProcessSnapshot

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 88 · function

```
int32 FLinuxTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 88–92

```
90 Вызывает STUBBED("FLinuxTargetDevice::GetProcessSnapshot")
91 Возвращает 0
```

<a id="sym-953096"></a>

## FLinuxTargetDevice::GetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 94 · function

```
const class ITargetPlatformSettings & FLinuxTargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 94–97

```
96 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-953097"></a>

## FLinuxTargetDevice::GetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 98 · function

```
const class ITargetPlatformControls & FLinuxTargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 98–101

```
100 Возвращает TargetPlatformControls
```

<a id="sym-953098"></a>

## FLinuxTargetDevice::IsConnected

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 103 · function

```
bool FLinuxTargetDevice::IsConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-953099"></a>

## FLinuxTargetDevice::IsDefault

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 108 · function

```
bool FLinuxTargetDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-953100"></a>

## FLinuxTargetDevice::PowerOff

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 113 · function

```
bool FLinuxTargetDevice::PowerOff(bool Force)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–116

```
115 Возвращает false
```

<a id="sym-953101"></a>

## FLinuxTargetDevice::PowerOn

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 118 · function

```
bool FLinuxTargetDevice::PowerOn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-953102"></a>

## FLinuxTargetDevice::Reboot

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 123 · function

```
bool FLinuxTargetDevice::Reboot(bool bReconnect=false)
```

AST · строки 123–127

```
125 Вызывает STUBBED("FLinuxTargetDevice::Reboot")
126 Возвращает false
```

<a id="sym-953103"></a>

## FLinuxTargetDevice::SupportsFeature

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 129 · function

```
bool FLinuxTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

AST · строки 129–154

```
131 Выбор ветви — switch (Feature)
133   Ветка ETargetDeviceFeatures::MultiLaunch
134     Возвращает true
137   Ветка ETargetDeviceFeatures::PowerOff
138     Возвращает false
141   Ветка ETargetDeviceFeatures::PowerOn
142     Возвращает false
145   Ветка ETargetDeviceFeatures::ProcessSnapshot
146     Возвращает false
149   Ветка ETargetDeviceFeatures::Reboot
150     Возвращает false
153 Возвращает false
```

<a id="sym-953104"></a>

## FLinuxTargetDevice::SetUserCredentials

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 156 · function

```
void FLinuxTargetDevice::SetUserCredentials(const FString & InUserName,const FString & InUserPassword)
```

AST · строки 156–165

```
158 Записывает в UserName значение InUserName
159 Записывает в UserPassword значение InUserPassword
161 Если (SavePlatformDevices)
163   Вызывает SavePlatformDevices()
```

<a id="sym-953105"></a>

## FLinuxTargetDevice::GetUserCredentials

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 167 · function

```
bool FLinuxTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

AST · строки 167–172

```
169 Записывает в OutUserName значение UserName
170 Записывает в OutUserPassword значение UserPassword
171 Возвращает true
```

<a id="sym-953106"></a>

## FLinuxTargetDevice::TerminateProcess

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetDevice.h, строка 174 · function

```
bool FLinuxTargetDevice::TerminateProcess(const int64 ProcessId)
```

AST · строки 174–205

```
176 Ветка препроцессора — #if PLATFORM_LINUX // if running natively, just terminate the local process
178   Объявляет — const int32 ReadLinkSize = 1024;
179   Объявляет — char ReadLinkCmd[ReadLinkSize] = { 0 };
180   Вызывает FCStringAnsi::Sprintf(ReadLinkCmd, "/proc/%lld/exe", ProcessId)
181   Объявляет — char ProcessPath[UNIX_MAX_PATH + 1] = { 0 };
182   Объявляет — int32 Ret = readlink(ReadLinkCmd, ProcessPath, UE_ARRAY_COUNT(ProcessPath) - 1);
183   Если (Ret != -1)
185     Объявляет — struct stat st;
186     Объявляет — uid_t euid;
187     Вызывает stat(ProcessPath, &st)
188     Записывает в euid значение geteuid()
191     Если (st.st_uid == euid)
194       Вызывает kill(ProcessId, SIGTERM)
195       Вызывает sleep(2)
196       Вызывает kill(ProcessId, SIGKILL)
197       Возвращает true
200   Ветка препроцессора — #else
202     Вызывает STUBBED("FLinuxTargetDevice::TerminateProcess")
204 Возвращает false
```

<a id="sym-953107"></a>

## TLinuxTargetPlatformControls::TLinuxTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 38 · function

```
TLinuxTargetPlatformControls::TLinuxTargetPlatformControls(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 38–68

```
39 Инициализирует — : TSuper(InPlatformInfo ? InPlatformInfo : new PlatformInfo::FTargetPlatformInfo( TProperties::IniPlatformName(), TProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TProperties::IsServerOnly() ? EBuildTargetType::Server : TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("")), TargetPlatformSettings) #if WITH_ENGINE , bChangingDeviceConfig(false)
50 Ветка препроцессора — #if PLATFORM_LINUX
51   Если (!TProperties::IsArm64())
54     Записывает в LocalDevice значение MakeShareable(new FLinuxTargetDevice(*this, FPlatformProcess::ComputerName(), nullptr))
58 Ветка препроцессора — #if WITH_ENGINE
60   Вызывает InitDevicesFromConfig()
62   Если (!TProperties::IsArm64())
64     Записывает в SteamDevices значение TSteamDeckDevice<FLinuxTargetDevice>::DiscoverDevices(*this, TEXT("Native Linux"))
```

<a id="sym-953108"></a>

## TLinuxTargetPlatformControls::TLinuxTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 72 · function

```
TLinuxTargetPlatformControls::TLinuxTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 72–75

```
73 Инициализирует — : TLinuxTargetPlatformControls(nullptr, TargetPlatformSettings)
74 Пустое тело функции.
```

<a id="sym-953109"></a>

## TLinuxTargetPlatformControls::PlatformName

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 81 · function

```
FString TLinuxTargetPlatformControls::PlatformName() const
```

Возвращает результат this->PlatformInfo->Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает this->PlatformInfo->Name.ToString()
```

<a id="sym-953110"></a>

## TLinuxTargetPlatformControls::EnableDeviceCheck

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 87 · function

```
void TLinuxTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-953111"></a>

## TLinuxTargetPlatformControls::CookingDeviceProfileName

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 89 · function

```
FString TLinuxTargetPlatformControls::CookingDeviceProfileName() const
```

Возвращает результат TEXT с аргументами "Linux". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает TEXT("Linux")
```

<a id="sym-953112"></a>

## TLinuxTargetPlatformControls::AddDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 95 · function

```
bool TLinuxTargetPlatformControls::AddDevice(const FString & DeviceName,bool bDefault)
```

AST · строки 95–98

```
97 Возвращает AddDevice(DeviceName, TEXT(""), TEXT(""), TEXT(""), bDefault)
```

<a id="sym-953113"></a>

## TLinuxTargetPlatformControls::AddDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 100 · function

```
bool TLinuxTargetPlatformControls::AddDevice(const FString & DeviceName,const FString & DeviceUserFriendlyName,const FString & Username,const FString & Password,bool bDefault)
```

AST с фрагментами · строки 100–125

```
102 Объявляет — FLinuxTargetDevicePtr& Device = Devices.FindOrAdd(DeviceName);
104 Если (Device.IsValid())
107   Возвращает false
110 Записывает в Device значение MakeShareable(new FLinuxTargetDevice(*this, DeviceName, #if WITH_ENGINE [&]() { SaveDevicesToConfig(); }))
113 Вызывает SaveDevicesToConfig()
114 Операция — #else
115 Операция — nullptr
116 Операция — #endif // WITH_ENGINE
118 Если (!Username.IsEmpty() || !Password.IsEmpty())
120   Вызывает Device->SetUserCredentials(Username, Password)
123 Вызывает ITargetPlatformControls::OnDeviceDiscovered().Broadcast(Device.ToSharedRef())
124 Возвращает true
```

<a id="sym-953114"></a>

## TLinuxTargetPlatformControls::AddDevice::__anondb6c8f8c0102

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 112 · function

```
TLinuxTargetPlatformControls::AddDevice::__anondb6c8f8c0102()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&]
112 Вызывает SaveDevicesToConfig()
```

<a id="sym-953115"></a>

## TLinuxTargetPlatformControls::GetAllDevices

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 128 · function

```
void TLinuxTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 128–149

```
131 Вызывает OutDevices.Reset()
132 Если (LocalDevice.IsValid())
134   Вызывает OutDevices.Add(LocalDevice)
137 Перебор — for (const auto& DeviceIter : Devices)
139   Вызывает OutDevices.Add(DeviceIter.Value)
142 Перебор — for (const ITargetDevicePtr& SteamDeck : SteamDevices)
144   Если (SteamDeck.IsValid())
146     Вызывает OutDevices.Add(SteamDeck)
```

<a id="sym-953116"></a>

## TLinuxTargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 151 · function

```
bool TLinuxTargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-953117"></a>

## TLinuxTargetPlatformControls::GetDefaultDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 156 · function

```
ITargetDevicePtr TLinuxTargetPlatformControls::GetDefaultDevice() const
```

AST · строки 156–164

```
158 Если (LocalDevice.IsValid())
160   Возвращает LocalDevice
163 Возвращает nullptr
```

<a id="sym-953118"></a>

## TLinuxTargetPlatformControls::GetDevice

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 166 · function

```
ITargetDevicePtr TLinuxTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

AST · строки 166–190

```
168 Если (LocalDevice.IsValid() && (DeviceId == LocalDevice->GetId()))
170   Возвращает LocalDevice
173 Перебор — for (const auto& DeviceIter : Devices)
175   Если (DeviceId == DeviceIter.Value->GetId())
177     Возвращает DeviceIter.Value
181 Перебор — for (const ITargetDevicePtr& SteamDeck : SteamDevices)
183   Если (SteamDeck.IsValid() && DeviceId == SteamDeck->GetId())
185     Возвращает SteamDeck
189 Возвращает nullptr
```

<a id="sym-953119"></a>

## TLinuxTargetPlatformControls::IsSdkInstalled

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 192 · function

```
bool TLinuxTargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

AST · строки 192–225

```
194 Если (!PLATFORM_LINUX)
199   Объявляет — FString ToolchainMultiarchRoot = FPlatformMisc::GetEnvironmentVariable(TEXT("LINUX_MULTIARCH_ROOT"));
200   Если (ToolchainMultiarchRoot.Len() > 0 && FPaths::DirectoryExists(ToolchainMultiarchRoot))
202     Возвращает true
206   Объявляет — FString ToolchainCompiler = FPlatformMisc::GetEnvironmentVariable(TEXT("LINUX_ROOT"));
207   Если (PLATFORM_WINDOWS)
209     Обновляет ToolchainCompiler операцией += с "/bin/clang++.exe"
211   Иначе
211     Если (PLATFORM_MAC)
213       Обновляет ToolchainCompiler операцией += с "/bin/clang++"
215     Иначе
217       Вызывает checkf(false, TEXT("Unable to target Linux on an unknown platform."))
218       Возвращает false
221   Возвращает FPaths::FileExists(ToolchainCompiler)
224 Возвращает true
```

<a id="sym-953120"></a>

## TLinuxTargetPlatformControls::CheckRequirements

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 227 · function

```
int32 TLinuxTargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

AST · строки 227–247

```
229 Объявляет — int32 ReadyToBuild = TSuper::CheckRequirements(bProjectHasCode, Configuration, bRequiresAssetNativization, OutTutorialPath, OutDocumentationPath, CustomizedLogMessage);
232 Если (!PLATFORM_LINUX && !FInstalledPlatformInfo::Get().IsValidPlatform(TSuper::GetPlatformInfo().UBTPlatformString, EProjectType::Code))
234   Если (bProjectHasCode)
236     Обновляет ReadyToBuild операцией |= с ETargetPlatformReadyStatus::CodeUnsupported
239   Объявляет — FText Reason;
240   Если (this->RequiresTempTarget(bProjectHasCode, Configuration, bRequiresAssetNativization, Reason))
242     Обновляет ReadyToBuild операцией |= с ETargetPlatformReadyStatus::PluginsUnsupported
246 Возвращает ReadyToBuild
```

<a id="sym-953121"></a>

## TLinuxTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 249 · function

```
void TLinuxTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 249–254

```
251 Вызывает TSuper::GetPlatformSpecificProjectAnalytics(AnalyticsParamArray)
253 Вызывает TSuper::AppendAnalyticsEventConfigArray(AnalyticsParamArray, TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), GEngineIni)
```

<a id="sym-953122"></a>

## TLinuxTargetPlatformControls::GetTextureFormats

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 258 · function

```
void TLinuxTargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 258–282

```
260 Если (this->AllowAudioVisualData())
263   Вызывает GetDefaultTextureFormatNamePerLayer(OutFormats.AddDefaulted_GetRef(), this->GetTargetPlatformSettings(), this, InTexture, true, 4, true)
267 Если (!OutFormats.IsEmpty())
269   Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
270   Перебор — for (FName& TextureFormatName : LayerFormats)
272     Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(LinuxTexFormat::GenericRemap); ++RemapIndex)
274       Если (TextureFormatName == LinuxTexFormat::GenericRemap[RemapIndex][0])
276         Записывает в TextureFormatName значение LinuxTexFormat::GenericRemap[RemapIndex][1]
277         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-953123"></a>

## TLinuxTargetPlatformControls::SupportsVariants

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 286 · function

```
bool TLinuxTargetPlatformControls::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 286–289

```
288 Возвращает true
```

<a id="sym-953124"></a>

## TLinuxTargetPlatformControls::GetVariantPriority

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 291 · function

```
float TLinuxTargetPlatformControls::GetVariantPriority() const
```

Возвращает результат TProperties::GetVariantPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает TProperties::GetVariantPriority()
```

<a id="sym-953125"></a>

## TLinuxTargetPlatformControls::InitDevicesFromConfig

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 304 · function

```
void TLinuxTargetPlatformControls::InitDevicesFromConfig()
```

AST · строки 304–350

```
306 Если (bChangingDeviceConfig)
308   Завершает вызов без значения
310 Записывает в bChangingDeviceConfig значение true
312 Объявляет — int NumDevices = 0;
313 Цикл — for (;; ++NumDevices)
315   Объявляет — FString DeviceName, DeviceUser, DevicePass;
317   Объявляет — FString DeviceBaseKey(FString::Printf(TEXT("LinuxTargetPlatfrom_%s_Device_%d"), *PlatformName(), NumDevices));
318   Объявляет — FString DeviceNameKey = DeviceBaseKey + TEXT("_Name");
319   Если (!GConfig->GetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DeviceNameKey, DeviceName, GEngineIni))
322     Выходит из ближайшего цикла или switch — break;
325   Если (!AddDevice(DeviceName, false))
327     Выходит из ближайшего цикла или switch — break;
331   Объявляет — FString DeviceUserKey = DeviceBaseKey + TEXT("_User");
332   Если (GConfig->GetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DeviceUserKey, DeviceUser, GEngineIni))
334     Объявляет — FString DevicePassKey = DeviceBaseKey + TEXT("_Pass");
335     Если (GConfig->GetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DevicePassKey, DevicePass, GEngineIni))
337       Перебор — for (const auto& DeviceIter : Devices)
339         Объявляет — ITargetDevicePtr Device = DeviceIter.Value;
340         Если (Device.IsValid() && Device->GetId().GetDeviceName() == DeviceName)
342           Вызывает Device->SetUserCredentials(DeviceUser, DevicePass)
349 Записывает в bChangingDeviceConfig значение false
```

<a id="sym-953126"></a>

## TLinuxTargetPlatformControls::SaveDevicesToConfig

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 352 · function

```
void TLinuxTargetPlatformControls::SaveDevicesToConfig()
```

AST · строки 352–394

```
354 Если (bChangingDeviceConfig)
356   Завершает вызов без значения
358 Записывает в bChangingDeviceConfig значение true
360 Объявляет — int DeviceIndex = 0;
361 Перебор — for (const auto& DeviceIter : Devices)
363   Объявляет — ITargetDevicePtr Device = DeviceIter.Value;
365   Объявляет — FString DeviceBaseKey(FString::Printf(TEXT("LinuxTargetPlatfrom_%s_Device_%d"), *TSuper::PlatformName(), DeviceIndex));
366   Объявляет — FString DeviceNameKey = DeviceBaseKey + TEXT("_Name");
368   Если (Device.IsValid())
370     Объявляет — FString DeviceName = Device->GetId().GetDeviceName();
372     Если (PLATFORM_LINUX && DeviceName == FPlatformProcess::ComputerName())
374       Переходит к следующей итерации — continue;
377     Вызывает GConfig->SetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DeviceNameKey, *DeviceName, GEngineIni)
379     Объявляет — FString DeviceUser, DevicePass;
380     Если (Device->GetUserCredentials(DeviceUser, DevicePass))
382       Объявляет — FString DeviceUserKey = DeviceBaseKey + TEXT("_User");
383       Объявляет — FString DevicePassKey = DeviceBaseKey + TEXT("_Pass");
385       Вызывает GConfig->SetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DeviceUserKey, *DeviceUser, GEngineIni)
386       Вызывает GConfig->SetString(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), *DevicePassKey, *DevicePass, GEngineIni)
389     Операция — ++DeviceIndex
393 Записывает в bChangingDeviceConfig значение false
```

<a id="sym-953127"></a>

## TLinuxDXTTargetPlatformControls::TLinuxDXTTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 409 · function

```
TLinuxDXTTargetPlatformControls::TLinuxDXTTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 409–419

```
410 Инициализирует — : TLinuxTargetPlatformControls<TProperties>(new PlatformInfo::FTargetPlatformInfo( TProperties::IniPlatformName(), TProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TProperties::IsServerOnly() ? EBuildTargetType::Server : TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("DXT")), TargetPlatformSettings)
418 Пустое тело функции.
```

<a id="sym-953128"></a>

## TLinuxDXTTargetPlatformControls::GetVariantPriority

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 421 · function

```
float TLinuxDXTTargetPlatformControls::GetVariantPriority() const
```

AST · строки 421–426

```
423 Объявляет — float Priority;
424 Возвращает (FConfigCacheIni::ForPlatform(TEXT("Linux"))->GetFloat(LINUX_SECTION_TEXT, TEXT("TextureFormatPriority_DXT"), Priority, GEngineIni) ? Priority : 0.6f) * 10.0f + (TProperties::IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-953129"></a>

## TLinuxASTCTargetPlatformControls::TLinuxASTCTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 434 · function

```
TLinuxASTCTargetPlatformControls::TLinuxASTCTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 434–444

```
435 Инициализирует — : TLinuxTargetPlatformControls<TProperties>(new PlatformInfo::FTargetPlatformInfo( TProperties::IniPlatformName(), TProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TProperties::IsServerOnly() ? EBuildTargetType::Server : TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("ASTC")), TargetPlatformSettings)
443 Пустое тело функции.
```

<a id="sym-953130"></a>

## TLinuxASTCTargetPlatformControls::GetVariantPriority

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 446 · function

```
float TLinuxASTCTargetPlatformControls::GetVariantPriority() const
```

AST · строки 446–451

```
448 Объявляет — float Priority;
449 Возвращает (FConfigCacheIni::ForPlatform(TEXT("Linux"))->GetFloat(LINUX_SECTION_TEXT, TEXT("TextureFormatPriority_ASTC"), Priority, GEngineIni) ? Priority : 0.9f) * 10.0f + (TProperties::IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-953131"></a>

## TLinuxASTCTargetPlatformControls::GetTextureFormats

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 454 · function

```
void TLinuxASTCTargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 454–488

```
457 Вызывает TLinuxTargetPlatformControls<TProperties>::GetTextureFormats(InTexture, OutFormats)
460 Если (!OutFormats.IsEmpty())
462   Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
463   Перебор — for (FName& TextureFormatName : LayerFormats)
465     Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(LinuxTexFormat::ASTCRemap); ++RemapIndex)
467       Если (TextureFormatName == LinuxTexFormat::ASTCRemap[RemapIndex][0])
469         Записывает в TextureFormatName значение LinuxTexFormat::ASTCRemap[RemapIndex][1]
470         Выходит из ближайшего цикла или switch — break;
475   Объявляет — bool bSupportASTCHDR = this->GetTargetPlatformSettings()->UsesASTCHDR();
477   Если (!bSupportASTCHDR)
479     Перебор — for (FName& TextureFormatName : LayerFormats)
481       Если (TextureFormatName == LinuxTexFormat::NameASTC_RGB_HDR)
483         Записывает в TextureFormatName значение LinuxTexFormat::NameRGBA16F
```

<a id="sym-953132"></a>

## TLinuxETC2TargetPlatformControls::TLinuxETC2TargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 498 · function

```
TLinuxETC2TargetPlatformControls::TLinuxETC2TargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 498–508

```
499 Инициализирует — : TLinuxTargetPlatformControls<TProperties>(new PlatformInfo::FTargetPlatformInfo( TProperties::IniPlatformName(), TProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TProperties::IsServerOnly() ? EBuildTargetType::Server : TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("ETC2")), TargetPlatformSettings)
507 Пустое тело функции.
```

<a id="sym-953133"></a>

## TLinuxETC2TargetPlatformControls::GetVariantPriority

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 510 · function

```
float TLinuxETC2TargetPlatformControls::GetVariantPriority() const
```

AST · строки 510–515

```
512 Объявляет — float Priority;
513 Возвращает (FConfigCacheIni::ForPlatform(TEXT("Linux"))->GetFloat(LINUX_SECTION_TEXT, TEXT("TextureFormatPriority_ETC2"), Priority, GEngineIni) ? Priority : 0.2f) * 10.0f + (TProperties::IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-953134"></a>

## TLinuxETC2TargetPlatformControls::GetTextureFormats

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 518 · function

```
void TLinuxETC2TargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 518–539

```
521 Вызывает TLinuxTargetPlatformControls<TProperties>::GetTextureFormats(InTexture, OutFormats)
524 Если (!OutFormats.IsEmpty())
526   Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
527   Перебор — for (FName& TextureFormatName : LayerFormats)
529     Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(LinuxTexFormat::ETCRemap); ++RemapIndex)
531       Если (TextureFormatName == LinuxTexFormat::ETCRemap[RemapIndex][0])
533         Записывает в TextureFormatName значение LinuxTexFormat::ETCRemap[RemapIndex][1]
534         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-953135"></a>

## TLinuxMultiTargetPlatformControls::TLinuxMultiTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 552 · function

```
TLinuxMultiTargetPlatformControls::TLinuxMultiTargetPlatformControls(ITargetPlatformSettings * InTargetPlatformSettings)
```

AST · строки 552–562

```
553 Инициализирует — : TLinuxTargetPlatformControls<TProperties>(new PlatformInfo::FTargetPlatformInfo( TProperties::IniPlatformName(), TProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TProperties::IsServerOnly() ? EBuildTargetType::Server : TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("Multi")), InTargetPlatformSettings)
561 Пустое тело функции.
```

<a id="sym-953136"></a>

## TLinuxMultiTargetPlatformControls::LoadFormats

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 566 · function

```
void TLinuxMultiTargetPlatformControls::LoadFormats(TArray<ITargetPlatformControls * > SingleFormatTPs)
```

AST · строки 566–622

```
570 Вызывает SingleFormatTPs.Sort([](const ITargetPlatformControls& A, const ITargetPlatformControls& B) { return A.GetVariantPriority() > B.GetVariantPriority(); })
575 Вызывает FormatTargetPlatforms.Empty()
576 Записывает в FormatTargetString значение TEXT("")
579 Если (TProperties::IsServerOnly())
581   Завершает вызов без значения
584 Объявляет — TSet<FString> SeenFormats;
588 Объявляет — const EBuildTargetType MyType = TProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game;
590 Перебор — for (ITargetPlatformControls* SingleFormatTP : SingleFormatTPs)
592   Объявляет — FString FlavorName = SingleFormatTP->GetTargetPlatformInfo().PlatformFlavor.ToString();
593   Если (FlavorName.IsEmpty())
595     Переходит к следующей итерации — continue;
598   Объявляет — const EBuildTargetType TPType = SingleFormatTP->GetTargetPlatformInfo().PlatformType;
600   Если (SeenFormats.Contains(FlavorName) || TPType == EBuildTargetType::Server || TPType != MyType)
602     Переходит к следующей итерации — continue;
604   Вызывает SeenFormats.Add(FlavorName)
606   Объявляет — bool bEnabled = false;
607   Объявляет — FString SettingsName = FString(TEXT("bMultiTargetFormat_")) + FlavorName;
608   Вызывает FConfigCacheIni::ForPlatform(TEXT("Linux"))->GetBool(LINUX_SECTION_TEXT, *SettingsName, bEnabled, GEngineIni)
609   Если (bEnabled)
611     Если (FormatTargetPlatforms.Num())
613       Обновляет FormatTargetString операцией += с TEXT(",")
615     Обновляет FormatTargetString операцией += с FlavorName
616     Вызывает FormatTargetPlatforms.Add(SingleFormatTP)
620 Вызывает PlatformInfo::UpdatePlatformDisplayName( FString(TProperties::IniPlatformName()) + TEXT("_Multi"), DisplayName())
```

<a id="sym-953137"></a>

## TLinuxMultiTargetPlatformControls::LoadFormats::__anondb6c8f8c0202

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 571 · function

```
TLinuxMultiTargetPlatformControls::LoadFormats::__anondb6c8f8c0202(const ITargetPlatformControls& A, const ITargetPlatformControls& B)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — []
572 Возвращает A.GetVariantPriority() > B.GetVariantPriority()
```

<a id="sym-953138"></a>

## TLinuxMultiTargetPlatformControls::GetVariantPriority

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 624 · function

```
float TLinuxMultiTargetPlatformControls::GetVariantPriority() const
```

AST · строки 624–628

```
627 Возвращает 0.5f
```

<a id="sym-953139"></a>

## TLinuxMultiTargetPlatformControls::GetTextureFormats

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 631 · function

```
void TLinuxMultiTargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 631–643

```
634 Перебор — for (ITargetPlatformControls* Platform : FormatTargetPlatforms)
636   Объявляет — TArray< TArray<FName> > PlatformFormats;
637   Вызывает Platform->GetTextureFormats(InTexture, PlatformFormats)
638   Перебор — for (TArray<FName>& FormatPerLayer : PlatformFormats)
640     Вызывает OutFormats.AddUnique(FormatPerLayer)
```

<a id="sym-953140"></a>

## TLinuxMultiTargetPlatformControls::DisplayName

Source/Developer/Linux/LinuxTargetPlatformControls/Public/LinuxTargetPlatformControls.h, строка 646 · function

```
FText TLinuxMultiTargetPlatformControls::DisplayName() const
```

AST · строки 646–652

```
648 Возвращает FText::Format( LOCTEXT("Linux_Multi", "{0} (Multi:{1})"), FText::FromString(TProperties::IniPlatformName()), FText::FromString(FormatTargetString))
```

<a id="sym-953141"></a>

## ULinuxTargetSettings::PostInitProperties

Source/Developer/Linux/LinuxTargetPlatformSettings/Classes/LinuxTargetSettings.h, строка 27 · prototype

```
void ULinuxTargetSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0954.md#sym-953145)

<a id="sym-953142"></a>

## ULinuxTargetSettings::PostEditChangeProperty

Source/Developer/Linux/LinuxTargetPlatformSettings/Classes/LinuxTargetSettings.h, строка 98 · prototype

```
void ULinuxTargetSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0954.md#sym-953146)

<a id="sym-953143"></a>

## ULinuxTargetSettings::OverrideConfigSection

Source/Developer/Linux/LinuxTargetPlatformSettings/Classes/LinuxTargetSettings.h, строка 101 · function

```
void ULinuxTargetSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 101–104

```
103 Записывает в InOutSectionName значение TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings")
```

<a id="sym-953144"></a>

## ULinuxTargetSettings::ULinuxTargetSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformClasses.cpp, строка 21 · function

```
ULinuxTargetSettings::ULinuxTargetSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–29

```
22 Инициализирует — : Super(ObjectInitializer) , bMultiTargetFormat_DXT(true) , bMultiTargetFormat_ASTC(true) , bMultiTargetFormat_ETC2(true) , TextureFormatPriority_ETC2(0.2f) , TextureFormatPriority_DXT(0.6f) , TextureFormatPriority_ASTC(0.9f)
29 Пустое тело функции.
```

<a id="sym-953145"></a>

## ULinuxTargetSettings::PostInitProperties

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformClasses.cpp, строка 31 · function

```
void ULinuxTargetSettings::PostInitProperties()
```

AST · строки 31–60

```
33 Вызывает Super::PostInitProperties()
37 Если (!bMultiTargetFormat_DXT && !bMultiTargetFormat_ASTC && !bMultiTargetFormat_ETC2)
39   Вызывает UE_LOGF(LogTemp, Warning, "LinuxTargetSettings: All bMultiTargetFormat_* flags were false (possibly from a manual ini edit); defaulting bMultiTargetFormat_ASTC to true.")
40   Записывает в bMultiTargetFormat_ASTC значение true
41   Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULinuxTargetSettings, bMultiTargetFormat_ASTC)), GetDefaultConfigFilename())
44 Объявляет — FProperty* RayTracingModeProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULinuxTargetSettings, RayTracingMode));
45 Если (RayTracingModeProperty)
47   Объявляет — FConfigFile LocalEngineIni;
48   Объявляет — FConfigFile* EngineIni = FConfigCacheIni::FindOrLoadPlatformConfig(LocalEngineIni, TEXT("Engine"), TEXT("Linux"));
52   Объявляет — bool bOldEnableRayTracing = false;
53   Если (EngineIni->GetBool(LINUX_SECTION_TEXT, TEXT("bEnableRayTracing"), bOldEnableRayTracing))
55     Записывает в RayTracingMode значение bOldEnableRayTracing ? ETargetSettingsRayTracingRuntimeMode::Full : ETargetSettingsRayTracingRuntimeMode::Disabled
56     Вызывает UpdateSinglePropertyInConfigFile(RayTracingModeProperty, GetDefaultConfigFilename())
57     Вызывает UpdateSinglePropertyInConfigFile(GetClass()->FindPropertyByName(FName(TEXT("bEnableRayTracing"))), GetDefaultConfigFilename())
```

<a id="sym-953146"></a>

## ULinuxTargetSettings::PostEditChangeProperty

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformClasses.cpp, строка 63 · function

```
void ULinuxTargetSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 63–95

```
65 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
67 Если (PropertyChangedEvent.Property != nullptr && (PropertyChangedEvent.Property->GetName().StartsWith(TEXT("bMultiTargetFormat")) || PropertyChangedEvent.Property->GetName().StartsWith(TEXT("TextureFormatPriority"))))
73   Объявляет — FProperty* ASTCProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULinuxTargetSettings, bMultiTargetFormat_ASTC));
74   Объявляет — bool bWroteCorrectedASTC = false;
75   Если (!bMultiTargetFormat_DXT && !bMultiTargetFormat_ASTC && !bMultiTargetFormat_ETC2)
77     Записывает в bMultiTargetFormat_ASTC значение true
78     Вызывает UpdateSinglePropertyInConfigFile(ASTCProperty, GetDefaultConfigFilename())
79     Записывает в bWroteCorrectedASTC значение true
83   Если (!bWroteCorrectedASTC || PropertyChangedEvent.Property != ASTCProperty)
85     Вызывает UpdateSinglePropertyInConfigFile(PropertyChangedEvent.Property, GetDefaultConfigFilename())
89   Объявляет — ILinuxArm64TargetPlatformControlsModule* Module = FModuleManager::GetModulePtr<ILinuxArm64TargetPlatformControlsModule>("LinuxArm64TargetPlatformControls");
90   Если (Module)
92     Вызывает Module->NotifyMultiSelectedFormatsChanged()
```

<a id="sym-953147"></a>

## FLinuxTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformSettingsModule.cpp, строка 24 · function

```
void FLinuxTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 24–42

```
27 Объявляет — ITargetPlatformSettings* NoEditorTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, false, false, false>>();
28 Вызывает TargetPlatforms.Add(NoEditorTP)
29 Вызывает PlatformNameToPlatformSettings.Add(FLinuxPlatformProperties<false, false, false, false>::PlatformName(), NoEditorTP)
31 Объявляет — ITargetPlatformSettings* EditorTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<true, false, false, false>>();
32 Вызывает TargetPlatforms.Add(EditorTP)
33 Вызывает PlatformNameToPlatformSettings.Add(FLinuxPlatformProperties<true, false, false, false>::PlatformName(), EditorTP)
35 Объявляет — ITargetPlatformSettings* ServerTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, true, false, false>>();
36 Вызывает TargetPlatforms.Add(ServerTP)
37 Вызывает PlatformNameToPlatformSettings.Add(FLinuxPlatformProperties<false, true, false, false>::PlatformName(), ServerTP)
39 Объявляет — ITargetPlatformSettings* ClientTP = new TLinuxTargetPlatformSettings<FLinuxPlatformProperties<false, false, true, false>>();
40 Вызывает TargetPlatforms.Add(ClientTP)
41 Вызывает PlatformNameToPlatformSettings.Add(FLinuxPlatformProperties<false, false, true, false>::PlatformName(), ClientTP)
```

<a id="sym-953148"></a>

## FLinuxTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformSettingsModule.cpp, строка 44 · function

```
void FLinuxTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Выполняет присваивание OutMap из PlatformNameToPlatformSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в OutMap значение PlatformNameToPlatformSettings
```

<a id="sym-953149"></a>

## FLinuxTargetPlatformSettingsModule::StartupModule

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformSettingsModule.cpp, строка 53 · function

```
void FLinuxTargetPlatformSettingsModule::StartupModule()
```

AST · строки 53–71

```
55 Записывает в TargetSettings значение NewObject<ULinuxTargetSettings>(GetTransientPackage(), "LinuxTargetSettings", RF_Standalone)
58 Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), TargetSettings->TargetedRHIs, GEngineIni)
59 Вызывает TargetSettings->AddToRoot()
61 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
63 Если (SettingsModule != nullptr)
65   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Linux", LOCTEXT("TargetSettingsName", "Linux"), LOCTEXT("TargetSettingsDescription", "Settings for Linux target platform"), TargetSettings )
```

<a id="sym-953150"></a>

## FLinuxTargetPlatformSettingsModule::ShutdownModule

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformSettingsModule.cpp, строка 73 · function

```
void FLinuxTargetPlatformSettingsModule::ShutdownModule()
```

AST · строки 73–91

```
75 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
77 Если (SettingsModule != nullptr)
79   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Linux")
82 Если (!GExitPurge)
85   Вызывает TargetSettings->RemoveFromRoot()
87 Иначе
89   Записывает в TargetSettings значение NULL
```

<a id="sym-953151"></a>

## IMPLEMENT_MODULE

Source/Developer/Linux/LinuxTargetPlatformSettings/Private/LinuxTargetPlatformSettingsModule.cpp, строка 104 · prototype

```
IMPLEMENT_MODULE(FLinuxTargetPlatformSettingsModule,LinuxTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953152"></a>

## ILinuxTargetPlatformSettingsModule::GetPlatformSettingsMaps

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/ILinuxTargetPlatformSettingsModule.h, строка 15 · prototype

```
void ILinuxTargetPlatformSettingsModule::GetPlatformSettingsMaps(TMap<FString,ITargetPlatformSettings * > & OutMap)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953153"></a>

## TLinuxTargetPlatformSettings::TLinuxTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 108 · function

```
TLinuxTargetPlatformSettings::TLinuxTargetPlatformSettings(const TCHAR * CookFlavor=nullptr,const TCHAR * OverrideIniPlatformName=nullptr)
```

AST · строки 108–125

```
109 Инициализирует — : TSuper(CookFlavor, OverrideIniPlatformName)
111 Ветка препроцессора — #if WITH_ENGINE
112   Записывает в TextureLODSettings значение nullptr
113   Вызывает StaticMeshLODSettings.Initialize(this)
116   Объявляет — TArray<FName> TargetedShaderFormats;
117   Вызывает TLinuxTargetPlatformSettings::GetAllTargetedShaderFormats(TargetedShaderFormats)
120   Объявляет — static FName NAME_SF_VULKAN_ES31(TEXT("SF_VULKAN_ES31"));
121   Объявляет — static FName NAME_OPENGL_150_ES3_1(TEXT("GLSL_150_ES31"));
122   Записывает в bRequiresEncodedHDRReflectionCaptures значение TargetedShaderFormats.Contains(NAME_SF_VULKAN_ES31) || TargetedShaderFormats.Contains(NAME_OPENGL_150_ES3_1)
```

<a id="sym-953154"></a>

## TLinuxTargetPlatformSettings::SupportsFeature

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 132 · function

```
bool TLinuxTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 132–145

```
134 Если (Feature == ETargetPlatformFeatures::UserCredentials || Feature == ETargetPlatformFeatures::Packaging)
136   Возвращает true
139 Если (Feature == ETargetPlatformFeatures::CanCookPackages)
141   Возвращает TProperties::HasEditorOnlyData()
144 Возвращает TSuper::SupportsFeature(Feature)
```

<a id="sym-953155"></a>

## TLinuxTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 147 · function

```
void TLinuxTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 147–159

```
149 Если (!TProperties::IsServerOnly())
151   Объявляет — static FName NAME_VULKAN_SM5(TEXT("SF_VULKAN_SM5"));
152   Объявляет — static FName NAME_VULKAN_SM6(TEXT("SF_VULKAN_SM6"));
153   Объявляет — static FName NAME_VULKAN_ES31(TEXT("SF_VULKAN_ES31"));
155   Вызывает OutFormats.AddUnique(NAME_VULKAN_SM5)
156   Вызывает OutFormats.AddUnique(NAME_VULKAN_SM6)
157   Вызывает OutFormats.AddUnique(NAME_VULKAN_ES31)
```

<a id="sym-953156"></a>

## TLinuxTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 161 · function

```
void TLinuxTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 161–184

```
164 Объявляет — TArray<FString>TargetedShaderFormats;
165 Вызывает GConfig->GetArray(LINUX_SECTION_TEXT, TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
168 Объявляет — TArray<FName> PossibleShaderFormats;
169 Вызывает GetAllPossibleShaderFormats(PossibleShaderFormats)
171 Цикл — for (int32 ShaderFormatIdx = TargetedShaderFormats.Num() - 1; ShaderFormatIdx >= 0; ShaderFormatIdx--)
173   Объявляет — FString ShaderFormat = TargetedShaderFormats[ShaderFormatIdx];
174   Если (PossibleShaderFormats.Contains(FName(*ShaderFormat)) == false)
176     Вызывает TargetedShaderFormats.RemoveAt(ShaderFormatIdx)
180 Перебор — for(const FString& ShaderFormat : TargetedShaderFormats)
182   Вызывает OutFormats.AddUnique(FName(*ShaderFormat))
```

<a id="sym-953157"></a>

## TLinuxTargetPlatformSettings::IsRunningPlatform

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 186 · function

```
bool TLinuxTargetPlatformSettings::IsRunningPlatform() const
```

AST · строки 186–190

```
189 Возвращает PLATFORM_LINUX && !UE_SERVER && !UE_GAME && WITH_EDITOR && TProperties::HasEditorOnlyData()
```

<a id="sym-953158"></a>

## TLinuxTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 193 · function

```
void TLinuxTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 193–201

```
195 Если (bRequiresEncodedHDRReflectionCaptures)
197   Вызывает OutFormats.Add(FName(TEXT("EncodedHDR")))
200 Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
```

<a id="sym-953159"></a>

## TLinuxTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 203 · function

```
const class FStaticMeshLODSettings & TLinuxTargetPlatformSettings::GetStaticMeshLODSettings() const
```

Границы Ctags · строки 203–206

```
205 Возвращает StaticMeshLODSettings
```

<a id="sym-953160"></a>

## TLinuxTargetPlatformSettings::GetTextureLODSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 208 · function

```
const UTextureLODSettings & TLinuxTargetPlatformSettings::GetTextureLODSettings() const
```

Границы Ctags · строки 208–211

```
210 Возвращает *TextureLODSettings
```

<a id="sym-953161"></a>

## TLinuxTargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 213 · function

```
void TLinuxTargetPlatformSettings::RegisterTextureLODSettings(const UTextureLODSettings * InTextureLODSettings)
```

Выполняет присваивание TextureLODSettings из InTextureLODSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в TextureLODSettings значение InTextureLODSettings
```

<a id="sym-953162"></a>

## TLinuxTargetPlatformSettings::ShouldStripNaniteFallbackMeshes

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 220 · function

```
bool TLinuxTargetPlatformSettings::ShouldStripNaniteFallbackMeshes() const
```

AST · строки 220–226

```
222 Объявляет — bool bGenerateNaniteFallbackMeshes = true;
223 Вызывает GConfig->GetBool(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("bGenerateNaniteFallbackMeshes"), bGenerateNaniteFallbackMeshes, GEngineIni)
225 Возвращает !bGenerateNaniteFallbackMeshes
```

<a id="sym-953163"></a>

## TLinuxTargetPlatformSettings::UsesRayTracing

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 228 · function

```
bool TLinuxTargetPlatformSettings::UsesRayTracing() const
```

AST · строки 228–231

```
230 Возвращает GetRayTracingMode() != ERayTracingRuntimeMode::Disabled
```

<a id="sym-953164"></a>

## TLinuxTargetPlatformSettings::GetRayTracingMode

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 233 · function

```
ERayTracingRuntimeMode TLinuxTargetPlatformSettings::GetRayTracingMode() const
```

AST · строки 233–241

```
235 Если (!TTargetPlatformSettingsBase<TProperties>::UsesRayTracing())
237   Возвращает ERayTracingRuntimeMode::Disabled
240 Возвращает TTargetPlatformSettingsBase<TProperties>::ParseRuntimeRayTracingMode(LINUX_SECTION_TEXT)
```

<a id="sym-953165"></a>

## TLinux_DXTTargetPlatformSettings::TLinux_DXTTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 264 · function

```
TLinux_DXTTargetPlatformSettings::TLinux_DXTTargetPlatformSettings()
```

AST · строки 264–266

```
264 Инициализирует — : TLinuxTargetPlatformSettings<TProperties>(TEXT("DXT"))
265 Пустое тело функции.
```

<a id="sym-953166"></a>

## TLinux_ASTCTargetPlatformSettings::TLinux_ASTCTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 273 · function

```
TLinux_ASTCTargetPlatformSettings::TLinux_ASTCTargetPlatformSettings()
```

AST · строки 273–275

```
273 Инициализирует — : TLinuxTargetPlatformSettings<TProperties>(TEXT("ASTC"))
274 Пустое тело функции.
```

<a id="sym-953167"></a>

## TLinux_ETC2TargetPlatformSettings::TLinux_ETC2TargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 283 · function

```
TLinux_ETC2TargetPlatformSettings::TLinux_ETC2TargetPlatformSettings()
```

AST · строки 283–285

```
283 Инициализирует — : TLinuxTargetPlatformSettings<TProperties>(TEXT("ETC2"))
284 Пустое тело функции.
```

<a id="sym-953168"></a>

## TLinux_MultiTargetPlatformSettings::TLinux_MultiTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/Public/LinuxTargetPlatformSettings.h, строка 293 · function

```
TLinux_MultiTargetPlatformSettings::TLinux_MultiTargetPlatformSettings()
```

AST · строки 293–295

```
293 Инициализирует — : TLinuxTargetPlatformSettings<TProperties>(TEXT("Multi"))
294 Пустое тело функции.
```

<a id="sym-953169"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLocTextHelper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953170"></a>

## FLocTextPlatformSplitUtils::ShouldSplitPlatformData

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 31 · function

```
bool FLocTextPlatformSplitUtils::ShouldSplitPlatformData(const ELocTextPlatformSplitMode & InSplitMode)
```

Результат определяет оператор != для левого операнда InSplitMode и правого операнда ELocTextPlatformSplitMode::None.

AST · строки 31–34

```
33 Возвращает InSplitMode != ELocTextPlatformSplitMode::None
```

<a id="sym-953171"></a>

## FLocTextPlatformSplitUtils::GetPlatformsToSplit

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 36 · function

```
const TArray<FString> & FLocTextPlatformSplitUtils::GetPlatformsToSplit(const ELocTextPlatformSplitMode & InSplitMode)
```

Границы Ctags · строки 36–76

```
38 Выбор ветви — switch (InSplitMode)
40   Ветка ELocTextPlatformSplitMode::Confidential
42     Объявляет — static const TArray<FString> ConfidentialPlatformNames = []() { TArray<FString> TmpArray; for (FName Name : FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms()) { TmpArray.Add(Name.ToString()); } TmpArray.Sort(); return TmpArray; }();
52     Возвращает ConfidentialPlatformNames
55   Ветка ELocTextPlatformSplitMode::All
57     Объявляет — static const TArray<FString> AllPlatformNames = []() { // the Keys of the FDataDrivenPlatformInfoRegistry platforms are the known ini platform names TArray<FString> TmpArray; for (FName Name : FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::AllPlatformInfos)) { TmpArray.Add(Name.ToString()); } return TmpArray; }();
67     Возвращает AllPlatformNames
70   Ветка default
71     Выходит из ближайшего цикла или switch — break;
74 Объявляет — static TArray<FString> EmptyArray;
75 Возвращает EmptyArray
```

<a id="sym-953172"></a>

## FLocTextPlatformSplitUtils::GetPlatformsToSplit::__anona0601c500102

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 43 · function

```
FLocTextPlatformSplitUtils::GetPlatformsToSplit::__anona0601c500102()
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — []
44 Объявляет — TArray<FString> TmpArray;
45 Перебор — for (FName Name : FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms())
47   Вызывает TmpArray.Add(Name.ToString())
49 Вызывает TmpArray.Sort()
50 Возвращает TmpArray
```

<a id="sym-953173"></a>

## FLocTextPlatformSplitUtils::GetPlatformsToSplit::__anona0601c500202

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 58 · function

```
FLocTextPlatformSplitUtils::GetPlatformsToSplit::__anona0601c500202()
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — []
60 Объявляет — TArray<FString> TmpArray;
61 Перебор — for (FName Name : FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::AllPlatformInfos))
63   Вызывает TmpArray.Add(Name.ToString())
65 Возвращает TmpArray
```

<a id="sym-953174"></a>

## FLocTextConflicts::AddConflict

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 79 · function

```
void FLocTextConflicts::AddConflict(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadata,const FLocItem & InSource,const FString & InSourceLocation)
```

AST · строки 79–89

```
81 Объявляет — TSharedPtr<FConflict> ExistingEntry = FindEntryByKey(InNamespace, InKey, InKeyMetadata);
82 Если (!ExistingEntry.IsValid())
84   Объявляет — TSharedRef<FConflict> NewEntry = MakeShared<FConflict>(InNamespace, InKey, InKeyMetadata);
85   Вызывает EntriesByKey.Add(InKey, NewEntry)
86   Записывает в ExistingEntry значение NewEntry
88 Вызывает ExistingEntry->Add(InSource, InSourceLocation.ReplaceCharWithEscapedChar())
```

<a id="sym-953175"></a>

## FLocTextConflicts::FindEntryByKey

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 91 · function

```
TSharedPtr<FLocTextConflicts::FConflict> FLocTextConflicts::FindEntryByKey(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadata) const
```

AST · строки 91–112

```
93 Объявляет — TArray<TSharedRef<FConflict>> MatchingEntries;
94 Вызывает EntriesByKey.MultiFind(InKey, MatchingEntries)
96 Перебор — for (const TSharedRef<FConflict>& Entry : MatchingEntries)
98   Если (Entry->Namespace == InNamespace)
100     Если (InKeyMetadata.IsValid() != Entry->KeyMetadataObj.IsValid())
102       Переходит к следующей итерации — continue;
104     Иначе
104       Если ((!InKeyMetadata.IsValid() && !Entry->KeyMetadataObj.IsValid()) || (*InKeyMetadata == *Entry->KeyMetadataObj))
106         Возвращает Entry
111 Возвращает nullptr
```

<a id="sym-953176"></a>

## FLocTextConflicts::GetConflictReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 114 · function

```
FString FLocTextConflicts::GetConflictReport() const
```

AST · строки 114–166

```
116 Объявляет — FString Report;
118 Перебор — for (const auto& ConflictPair : EntriesByKey)
120   Объявляет — const TSharedRef<FConflict>& Conflict = ConflictPair.Value;
121   Объявляет — const FString& Namespace = Conflict->Namespace.GetString();
122   Объявляет — const FString& Key = Conflict->Key.GetString();
124   Объявляет — bool bAddToReport = false;
126   Объявляет — TArray<FLocItem> SourceList;
127   Вызывает Conflict->EntriesBySourceLocation.GenerateValueArray(SourceList)
129   Если (SourceList.Num() >= 2)
131     Цикл — for (int32 i = 0; i < SourceList.Num() - 1 && !bAddToReport; ++i)
134       Цикл — for (int32 j = i + 1; j < SourceList.Num() && !bAddToReport; ++j)
136         Если (!(SourceList[i] == SourceList[j]))
138           Записывает в bAddToReport значение true
144   Если (bAddToReport)
146     Объявляет — FString KeyMetadataString = FJsonInternationalizationMetaDataSerializer::MetadataToString(Conflict->KeyMetadataObj);
147     Обновляет Report операцией += с FString::Printf(TEXT("%s - %s %s\n"), *Namespace, *Key, *KeyMetadataString)
149     Цикл — for (auto EntryIter = Conflict->EntriesBySourceLocation.CreateConstIterator(); EntryIter; ++EntryIter)
151       Объявляет — const FString& SourceLocation = EntryIter.Key();
152       Объявляет — FString ProcessedSourceLocation = FPaths::ConvertRelativePathToFull(SourceLocation);
153       Вызывает ProcessedSourceLocation.ReplaceInline(TEXT("\\"), TEXT("/"))
154       Вызывает ProcessedSourceLocation.ReplaceInline(*FPaths::RootDir(), TEXT("/"))
156       Объявляет — const FString& SourceText = EntryIter.Value().Text.ReplaceCharWithEscapedChar();
158       Объявляет — FString SourceMetadataString = FJsonInternationalizationMetaDataSerializer::MetadataToString(EntryIter.Value().MetadataObj);
159       Обновляет Report операцией += с FString::Printf(TEXT("\t%s - \"%s\" %s\n"), *ProcessedSourceLocation, *SourceText, *SourceMetadataString)
161     Обновляет Report операцией += с TEXT("\n")
165 Возвращает Report
```

<a id="sym-953177"></a>

## FLocTextConflicts::GetConflictReportAsCSV

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 168 · function

```
FString FLocTextConflicts::GetConflictReportAsCSV() const
```

AST · строки 168–248

```
171 Объявляет — FString Report = TEXT("Namespace,Key,File1,Line1,File2,Line2,Source1,Source2\n");
173 Перебор — for (const auto& ConflictPair : EntriesByKey)
175   Объявляет — const TSharedRef<FConflict>& Conflict = ConflictPair.Value;
176   Объявляет — const FString& Namespace = Conflict->Namespace.GetString();
177   Объявляет — const FString& Key = Conflict->Key.GetString();
179   Объявляет — bool bAddToReport = false;
180   Объявляет — TArray<FLocItem> SourceList;
181   Вызывает Conflict->EntriesBySourceLocation.GenerateValueArray(SourceList)
182   Если (SourceList.Num() >= 2)
184     Цикл — for (int32 i = 0; i < SourceList.Num() - 1 && !bAddToReport; ++i)
186       Цикл — for (int32 j = i + 1; j < SourceList.Num() && !bAddToReport; ++j)
189         Если (!(SourceList[i] == SourceList[j]))
191           Записывает в bAddToReport значение true
197   Если (bAddToReport)
203     Объявляет — bool bFirstEntry = true;
204     Объявляет — FString FirstEntrySourceFile;
205     Объявляет — FString FirstEntryLineNumber;
206     Объявляет — FString FirstEntrySourceText;
210     Цикл — for (auto EntryIter = Conflict->EntriesBySourceLocation.CreateConstIterator(); EntryIter; ++EntryIter)
212       Объявляет — const FString& SourceLocation = EntryIter.Key();
213       Объявляет — FString ProcessedSourceLocation = SourceLocation;
214       Вызывает ProcessedSourceLocation.ReplaceInline(TEXT("\\"), TEXT("/"))
216       Объявляет — const FString& SourceText = EntryIter.Value().Text.ReplaceCharWithEscapedChar();
219       Если (bFirstEntry)
222         Объявляет — bool bSplitSuccessful = ProcessedSourceLocation.Split(TEXT(":"), &FirstEntrySourceFile, &FirstEntryLineNumber, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
225         Если (!bSplitSuccessful || !FirstEntryLineNumber.IsNumeric())
227           Записывает в FirstEntrySourceFile значение ProcessedSourceLocation
228           Записывает в FirstEntryLineNumber значение TEXT("0")
230         Записывает в FirstEntrySourceText значение SourceText
231         Записывает в bFirstEntry значение false
232         Переходит к следующей итерации — continue;
234       Объявляет — FString CurrentSourceFile;
235       Объявляет — FString CurrentLineNumber;
236       Объявляет — bool bSplitSuccessful = ProcessedSourceLocation.Split(TEXT(":"), &CurrentSourceFile, &CurrentLineNumber, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
238       Если (!bSplitSuccessful || !CurrentLineNumber.IsNumeric())
240         Записывает в CurrentSourceFile значение ProcessedSourceLocation
241         Записывает в CurrentLineNumber значение TEXT("0")
243       Обновляет Report операцией += с FString::Printf(TEXT("%s,%s,%s,%s,%s,%s,%s,%s\n"), *Namespace, *Key, *FirstEntrySourceFile, *FirstEntryLineNumber, *CurrentSourceFile, *CurrentLineNumber, *FirstEntrySourceText, *SourceText)
247 Возвращает Report
```

<a id="sym-953178"></a>

## FLocTextWordCounts::FRowData::ResetWordCounts

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 253 · function

```
void FLocTextWordCounts::FRowData::ResetWordCounts()
```

Границы Ctags · строки 253–257

```
255 Записывает в SourceWordCount значение 0
256 Вызывает PerCultureWordCounts.Reset()
```

<a id="sym-953179"></a>

## FLocTextWordCounts::FRowData::IdenticalWordCounts

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 259 · function

```
bool FLocTextWordCounts::FRowData::IdenticalWordCounts(const FRowData & InOther) const
```

Границы Ctags · строки 259–286

```
261 Если (SourceWordCount != InOther.SourceWordCount)
263   Возвращает false
266 Если (PerCultureWordCounts.Num() != InOther.PerCultureWordCounts.Num())
268   Возвращает false
271 Перебор — for (const auto& PerCultureWordCountPair : PerCultureWordCounts)
273   Объявляет — int32 OtherPerCultureWordCount = 0;
274   Если (const int32* FoundOtherPerCultureWordCount = InOther.PerCultureWordCounts.Find(PerCultureWordCountPair.Key))
276     Записывает в OtherPerCultureWordCount значение *FoundOtherPerCultureWordCount
279   Если (OtherPerCultureWordCount != PerCultureWordCountPair.Value)
281     Возвращает false
285 Возвращает true
```

<a id="sym-953180"></a>

## FLocTextWordCounts::AddRow

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 288 · function

```
FLocTextWordCounts::FRowData & FLocTextWordCounts::AddRow(int32 * OutIndex)
```

Границы Ctags · строки 288–296

```
290 Объявляет — const int32 RowIndex = Rows.AddDefaulted();
291 Если (OutIndex)
293   Записывает в *OutIndex значение RowIndex
295 Возвращает Rows[RowIndex]
```

<a id="sym-953181"></a>

## FLocTextWordCounts::GetRow

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 298 · function

```
FLocTextWordCounts::FRowData * FLocTextWordCounts::GetRow(const int32 InIndex)
```

AST · строки 298–301

```
300 Возвращает Rows.IsValidIndex(InIndex) ? &Rows[InIndex] : nullptr
```

<a id="sym-953182"></a>

## FLocTextWordCounts::GetRow

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 303 · function

```
const FLocTextWordCounts::FRowData * FLocTextWordCounts::GetRow(const int32 InIndex) const
```

AST · строки 303–306

```
305 Возвращает Rows.IsValidIndex(InIndex) ? &Rows[InIndex] : nullptr
```

<a id="sym-953183"></a>

## FLocTextWordCounts::GetRowCount

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 308 · function

```
int32 FLocTextWordCounts::GetRowCount() const
```

Возвращает результат Rows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает Rows.Num()
```

<a id="sym-953184"></a>

## FLocTextWordCounts::TrimReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 313 · function

```
void FLocTextWordCounts::TrimReport()
```

AST · строки 313–327

```
315 Вызывает SortRowsByDate()
317 Цикл — for (int32 RowIndex = 1; RowIndex < Rows.Num(); ++RowIndex)
319   Объявляет — const FRowData& PreviousRowData = Rows[RowIndex - 1];
320   Объявляет — const FRowData& CurrentRowData = Rows[RowIndex];
321   Если (PreviousRowData.IdenticalWordCounts(CurrentRowData))
323     Вызывает Rows.RemoveAt(RowIndex--, EAllowShrinking::No)
324     Переходит к следующей итерации — continue;
```

<a id="sym-953185"></a>

## FLocTextWordCounts::FromCSV

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 329 · function

```
bool FLocTextWordCounts::FromCSV(const FString & InCSVString,FText * OutError)
```

AST · строки 329–409

```
331 Объявляет — const FCsvParser CsvParser(InCSVString);
332 Объявляет — const auto& CsvRows = CsvParser.GetRows();
335 Если (CsvRows.Num() <= 1)
337   Если (OutError)
339     Записывает в *OutError значение FText::Format(LOCTEXT("Error_WordCountsFromCSV_TooFewRows", "Failed to parse the CSV string as it contained too few rows (expected at least 2, got {0})."), CsvRows.Num())
341   Возвращает false
344 Объявляет — int32 DateTimeColumn = INDEX_NONE;
345 Объявляет — int32 WordCountColumn = INDEX_NONE;
346 Объявляет — TMap<FString, int32> PerCultureColumns;
350 Объявляет — const TArray<const TCHAR*>& CsvCells = CsvRows[0];
352 Цикл — for (int32 CellIdx = 0; CellIdx < CsvCells.Num(); ++CellIdx)
354   Объявляет — const TCHAR* Cell = CsvCells[CellIdx];
355   Если (FCString::Stricmp(Cell, *ColHeadingDateTime) == 0 && DateTimeColumn == INDEX_NONE)
357     Записывает в DateTimeColumn значение CellIdx
359   Иначе
359     Если (FCString::Stricmp(Cell, *ColHeadingWordCount) == 0 && WordCountColumn == INDEX_NONE)
361       Записывает в WordCountColumn значение CellIdx
363     Иначе
365       Вызывает PerCultureColumns.Add(Cell, CellIdx)
369 Объявляет — const bool bValidHeader = DateTimeColumn != INDEX_NONE && WordCountColumn != INDEX_NONE;
370 Если (!bValidHeader)
372   Если (OutError)
374     Записывает в *OutError значение FText::Format(LOCTEXT("Error_WordCountsFromCSV_InvalidHeader", "Failed to parse the CSV string as the header was missing one of the required rows (either '{0}' or '{1}')."), FText::FromString(ColHeadingDateTime), FText::FromString(ColHeadingWordCount))
376   Возвращает false
381 Вызывает Rows.Reset(CsvRows.Num() - 1)
382 Цикл — for (int32 CsvRowIdx = 1; CsvRowIdx < CsvRows.Num(); ++CsvRowIdx)
384   Объявляет — const TArray<const TCHAR*>& CsvCells = CsvRows[CsvRowIdx];
387   Если (CsvCells.IsValidIndex(DateTimeColumn) && CsvCells.IsValidIndex(WordCountColumn))
389     Объявляет — FRowData& RowData = Rows[Rows.AddDefaulted()];
392     Вызывает FDateTime::Parse(CsvCells[DateTimeColumn], RowData.Timestamp)
393     Вызывает LexFromString(RowData.SourceWordCount, CsvCells[WordCountColumn])
396     Перебор — for (const auto& PerCultureColumnPair : PerCultureColumns)
398       Если (CsvCells.IsValidIndex(PerCultureColumnPair.Value))
400         Объявляет — int32 PerCultureWordCount = 0;
401         Вызывает LexFromString(PerCultureWordCount, CsvCells[PerCultureColumnPair.Value])
402         Вызывает RowData.PerCultureWordCounts.Add(PerCultureColumnPair.Key, PerCultureWordCount)
408 Возвращает true
```

<a id="sym-953186"></a>

## FLocTextWordCounts::ToCSV

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 411 · function

```
FString FLocTextWordCounts::ToCSV()
```

AST · строки 411–462

```
413 Вызывает SortRowsByDate()
416 Объявляет — TArray<FString> PerCultureColumnNames;
417 Перебор — for (const FRowData& RowData : Rows)
419   Перебор — for (const auto& PerCultureWordCountPair : RowData.PerCultureWordCounts)
421     Вызывает PerCultureColumnNames.AddUnique(PerCultureWordCountPair.Key)
424 Вызывает PerCultureColumnNames.Sort()
426 Объявляет — FString CSVString;
430 Обновляет CSVString операцией += с ColHeadingDateTime
431 Обновляет CSVString операцией += с TEXT(",")
432 Обновляет CSVString операцией += с ColHeadingWordCount
433 Перебор — for (const FString& PerCultureColumnName : PerCultureColumnNames)
435   Обновляет CSVString операцией += с TEXT(",")
436   Обновляет CSVString операцией += с PerCultureColumnName
438 Обновляет CSVString операцией += с TEXT("\n")
442 Перебор — for (const FRowData& RowData : Rows)
444   Обновляет CSVString операцией += с RowData.Timestamp.ToString()
445   Обновляет CSVString операцией += с TEXT(",")
446   Обновляет CSVString операцией += с FString::Printf(TEXT("%d"), RowData.SourceWordCount)
447   Перебор — for (const FString& PerCultureColumnName : PerCultureColumnNames)
449     Объявляет — int32 PerCultureWordCount = 0;
450     Если (const int32* FoundPerCultureWordCount = RowData.PerCultureWordCounts.Find(PerCultureColumnName))
452       Записывает в PerCultureWordCount значение *FoundPerCultureWordCount
455     Обновляет CSVString операцией += с TEXT(",")
456     Обновляет CSVString операцией += с FString::Printf(TEXT("%d"), PerCultureWordCount)
458   Обновляет CSVString операцией += с TEXT("\n")
461 Возвращает CSVString
```

<a id="sym-953187"></a>

## FLocTextWordCounts::SortRowsByDate

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 464 · function

```
void FLocTextWordCounts::SortRowsByDate()
```

AST · строки 464–470

```
466 Вызывает Rows.Sort([](const FRowData& InOne, const FRowData& InTwo) { return InOne.Timestamp < InTwo.Timestamp; })
```

<a id="sym-953188"></a>

## FLocTextWordCounts::SortRowsByDate::__anona0601c500302

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 467 · function

```
FLocTextWordCounts::SortRowsByDate::__anona0601c500302(const FRowData& InOne, const FRowData& InTwo)
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — []
468 Возвращает InOne.Timestamp < InTwo.Timestamp
```

<a id="sym-953189"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 473 · function

```
FLocTextHelper::FLocTextHelper(FString InTargetName,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode)
```

AST · строки 473–478

```
474 Инициализирует — : PlatformSplitMode(InPlatformSplitMode) , TargetName(MoveTemp(InTargetName)) , LocFileNotifies(MoveTemp(InLocFileNotifies))
477 Пустое тело функции.
```

<a id="sym-953190"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 480 · function

```
FLocTextHelper::FLocTextHelper(FString InTargetPath,FString InManifestName,FString InArchiveName,FString InNativeCulture,TArray<FString> InForeignCultures,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode)
```

AST · строки 480–501

```
481 Инициализирует — : PlatformSplitMode(InPlatformSplitMode) , TargetPath(MoveTemp(InTargetPath)) , ManifestName(MoveTemp(InManifestName)) , ArchiveName(MoveTemp(InArchiveName)) , NativeCulture(MoveTemp(InNativeCulture)) , ForeignCultures(MoveTemp(InForeignCultures)) , LocFileNotifies(MoveTemp(InLocFileNotifies))
489 Вызывает checkf(!TargetPath.IsEmpty(), TEXT("Target path may not be empty!"))
490 Вызывает checkf(!ManifestName.IsEmpty(), TEXT("Manifest name may not be empty!"))
491 Вызывает checkf(!ArchiveName.IsEmpty(), TEXT("Archive name may not be empty!"))
494 Записывает в TargetName значение FPaths::GetBaseFilename(ManifestName)
497 Если (!NativeCulture.IsEmpty())
499   Вызывает ForeignCultures.Remove(NativeCulture)
```

<a id="sym-953191"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 503 · function

```
FLocTextHelper::FLocTextHelper(TSharedPtr<FInternationalizationManifest> InLoadedManifest,FString InTargetName,FString InTargetPath,FString InNativeCulture,TArray<FString> InForeignCultures,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode)
```

AST · строки 503–514

```
504 Инициализирует — : FLocTextHelper(MoveTemp(InTargetPath), InTargetName + TEXT(".manifest"), InTargetName + TEXT(".archive"), MoveTemp(InNativeCulture), MoveTemp(InForeignCultures), MoveTemp(InLocFileNotifies), InPlatformSplitMode)
512 Записывает в TargetName значение MoveTemp(InTargetName)
513 Записывает в Manifest значение MoveTemp(InLoadedManifest)
```

<a id="sym-953192"></a>

## FLocTextHelper::ShouldSplitPlatformData

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 516 · function

```
bool FLocTextHelper::ShouldSplitPlatformData() const
```

Возвращает результат FLocTextPlatformSplitUtils::ShouldSplitPlatformData с аргументами PlatformSplitMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает FLocTextPlatformSplitUtils::ShouldSplitPlatformData(PlatformSplitMode)
```

<a id="sym-953193"></a>

## FLocTextHelper::GetPlatformSplitMode

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 521 · function

```
ELocTextPlatformSplitMode FLocTextHelper::GetPlatformSplitMode() const
```

AST · строки 521–524

```
523 Возвращает PlatformSplitMode
```

<a id="sym-953194"></a>

## FLocTextHelper::GetPlatformsToSplit

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 526 · function

```
const TArray<FString> & FLocTextHelper::GetPlatformsToSplit() const
```

Возвращает результат FLocTextPlatformSplitUtils::GetPlatformsToSplit с аргументами PlatformSplitMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 526–529

```
528 Возвращает FLocTextPlatformSplitUtils::GetPlatformsToSplit(PlatformSplitMode)
```

<a id="sym-953195"></a>

## FLocTextHelper::GetTargetName

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 531 · function

```
const FString & FLocTextHelper::GetTargetName() const
```

Границы Ctags · строки 531–534

```
533 Возвращает TargetName
```

<a id="sym-953196"></a>

## FLocTextHelper::GetTargetPath

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 536 · function

```
const FString & FLocTextHelper::GetTargetPath() const
```

Границы Ctags · строки 536–539

```
538 Возвращает TargetPath
```

<a id="sym-953197"></a>

## FLocTextHelper::GetLocFileNotifies

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 541 · function

```
TSharedPtr<ILocFileNotifies> FLocTextHelper::GetLocFileNotifies() const
```

AST · строки 541–544

```
543 Возвращает LocFileNotifies
```

<a id="sym-953198"></a>

## FLocTextHelper::SetCopyrightNotice

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 546 · function

```
void FLocTextHelper::SetCopyrightNotice(const FString & InCopyrightNotice)
```

Выполняет присваивание CopyrightNotice из InCopyrightNotice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 546–549

```
548 Записывает в CopyrightNotice значение InCopyrightNotice
```

<a id="sym-953199"></a>

## FLocTextHelper::GetCopyrightNotice

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 551 · function

```
const FString & FLocTextHelper::GetCopyrightNotice() const
```

Границы Ctags · строки 551–554

```
553 Возвращает CopyrightNotice
```

<a id="sym-953200"></a>

## FLocTextHelper::GetNativeCulture

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 556 · function

```
const FString & FLocTextHelper::GetNativeCulture() const
```

Границы Ctags · строки 556–559

```
558 Возвращает NativeCulture
```

<a id="sym-953201"></a>

## FLocTextHelper::GetForeignCultures

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 561 · function

```
const TArray<FString> & FLocTextHelper::GetForeignCultures() const
```

Границы Ctags · строки 561–564

```
563 Возвращает ForeignCultures
```

<a id="sym-953202"></a>

## FLocTextHelper::GetAllCultures

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 566 · function

```
TArray<FString> FLocTextHelper::GetAllCultures(const bool bSingleCultureMode) const
```

AST · строки 566–579

```
570 Объявляет — const bool bIncludeNativeCulture = (!bSingleCultureMode || ForeignCultures.Num() == 0) && !NativeCulture.IsEmpty();
572 Объявляет — TArray<FString> AllCultures;
573 Если (bIncludeNativeCulture)
575   Вызывает AllCultures.Add(NativeCulture)
577 Вызывает AllCultures.Append(ForeignCultures)
578 Возвращает AllCultures
```

<a id="sym-953203"></a>

## FLocTextHelper::HasManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 581 · function

```
bool FLocTextHelper::HasManifest() const
```

Возвращает результат Manifest.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает Manifest.IsValid()
```

<a id="sym-953204"></a>

## FLocTextHelper::LoadManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 586 · function

```
bool FLocTextHelper::LoadManifest(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 586–590

```
588 Объявляет — const FString ManifestFilePath = TargetPath / ManifestName;
589 Возвращает LoadManifest(ManifestFilePath, InLoadFlags, OutError)
```

<a id="sym-953205"></a>

## FLocTextHelper::LoadManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 592 · function

```
bool FLocTextHelper::LoadManifest(const FString & InManifestFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 592–597

```
594 Вызывает Manifest.Reset()
595 Записывает в Manifest значение LoadManifestImpl(InManifestFilePath, InLoadFlags, OutError)
596 Возвращает Manifest.IsValid()
```

<a id="sym-953206"></a>

## FLocTextHelper::SaveManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 599 · function

```
bool FLocTextHelper::SaveManifest(FText * OutError) const
```

AST · строки 599–603

```
601 Объявляет — const FString ManifestFilePath = TargetPath / ManifestName;
602 Возвращает SaveManifest(ManifestFilePath, OutError)
```

<a id="sym-953207"></a>

## FLocTextHelper::SaveManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 605 · function

```
bool FLocTextHelper::SaveManifest(const FString & InManifestFilePath,FText * OutError) const
```

AST · строки 605–617

```
607 Если (!Manifest.IsValid())
609   Если (OutError)
611     Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveManifest_NoManifest", "Failed to save file '{0}' as there is no manifest instance to save."), FText::FromString(InManifestFilePath))
613   Возвращает false
616 Возвращает SaveManifestImpl(Manifest.ToSharedRef(), InManifestFilePath, OutError)
```

<a id="sym-953208"></a>

## FLocTextHelper::TrimManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 619 · function

```
void FLocTextHelper::TrimManifest()
```

AST · строки 619–692

```
621 Если (Dependencies.Num() > 0)
624   Объявляет — TSharedRef<FInternationalizationManifest> TrimmedManifest = MakeShared<FInternationalizationManifest>();
626   Цикл — for (FManifestEntryByStringContainer::TConstIterator It(Manifest->GetEntriesBySourceTextIterator()); It; ++It)
628     Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = It.Value();
630     Перебор — for (const FManifestContext& Context : ManifestEntry->Contexts)
632       Объявляет — FString DependencyFileName;
633       Объявляет — TSharedPtr<FManifestEntry> DependencyEntry = FindDependencyEntry(ManifestEntry->Namespace, Context, &DependencyFileName);
636       Если (DependencyEntry.IsValid())
638         Объявляет — const FManifestContext* DependencyContext = DependencyEntry->FindContext(Context.Key, Context.KeyMetadataObj);
639         Если (Context.PlatformName != DependencyContext->PlatformName)
641           Вызывает DependencyEntry.Reset()
642           Вызывает DependencyFileName.Reset()
646       Если (DependencyEntry.IsValid())
648         Если (!(DependencyEntry->Source.IsExactMatch(ManifestEntry->Source)))
650           Объявляет — const FManifestContext* ConflictingContext = DependencyEntry->FindContext(Context.Key, Context.KeyMetadataObj);
651           Объявляет — const FString DependencyEntryFullSrcLoc = (!DependencyFileName.IsEmpty()) ? DependencyFileName : ConflictingContext->SourceLocation;
654           Вызывает UE_LOGFMT(LogLocTextHelper, Warning, "Text conflict for namespace '{locNamespace}' and key '{locKey}'{locKeyMetaData}. Main manifest entry is '{text}'{textMetaData}. Conflict from manifest dependency is {conflictLocation}:'{conflictText}'{conflictTextMetaData}.", ("locNamespace", *SanitizeLogOutput(ManifestEntry->Namespace.GetString())), ("locKey", *SanitizeLogOutput(Context.Key.GetString())), ("locKeyMetaData", (Context.KeyMetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(Context.KeyMetadataObj))) : TEXT(""))), ("text", *SanitizeLogOutput(ManifestEntry->Source.Text)), ("textMetaData", (ManifestEntry->Source.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(ManifestEntry->Source.MetadataObj))) : TEXT(""))), ("conflictLocation", *DependencyFileName), ("conflictText", *SanitizeLogOutput(DependencyEntry->Source.Text)), ("conflictTextMetaData", (DependencyEntry->Source.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(DependencyEntry->Source.MetadataObj))) : TEXT(""))), ("id", LocTextHelper::LocalizationLogIdentifier) )
666           Вызывает ConflictTracker.AddConflict(ManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ManifestEntry->Source, *Context.SourceLocation)
667           Вызывает ConflictTracker.AddConflict(ManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, DependencyEntry->Source, DependencyEntryFullSrcLoc)
670       Иначе
673         Объявляет — const bool bAddSuccessful = TrimmedManifest->AddSource(ManifestEntry->Namespace, ManifestEntry->Source, Context);
674         Если (!bAddSuccessful)
676           Вызывает UE_LOGFMT(LogLocTextHelper, Error, "Failed to add text for namespace '{locNamespace}' and key '{locKey}'{locKeyMetaData} with source '{text}'{textMetaData} from manifest dependency '{file}'.", ("file", *DependencyFileName), ("locNamespace", *ManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("locKeyMetaData", (Context.KeyMetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(Context.KeyMetadataObj)) : TEXT(""))), ("text", *ManifestEntry->Source.Text), ("textMetaData", (ManifestEntry->Source.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(ManifestEntry->Source.MetadataObj)) : TEXT(""))), ("id", LocTextHelper::LocalizationLogIdentifier) )
690   Записывает в Manifest значение TrimmedManifest
```

<a id="sym-953209"></a>

## FLocTextHelper::SortManifest

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 694 · function

```
void FLocTextHelper::SortManifest()
```

AST · строки 694–698

```
696 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to enumerate source texts, but no manifest has been loaded!"))
697 Вызывает FJsonInternationalizationManifestSerializer::SortManifest(Manifest.ToSharedRef())
```

<a id="sym-953210"></a>

## FLocTextHelper::HasNativeArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 700 · function

```
bool FLocTextHelper::HasNativeArchive() const
```

Возвращает результат HasArchive с аргументами NativeCulture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает HasArchive(NativeCulture)
```

<a id="sym-953211"></a>

## FLocTextHelper::LoadNativeArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 705 · function

```
bool FLocTextHelper::LoadNativeArchive(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

Возвращает результат LoadArchive с аргументами NativeCulture, InLoadFlags, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–708

```
707 Возвращает LoadArchive(NativeCulture, InLoadFlags, OutError)
```

<a id="sym-953212"></a>

## FLocTextHelper::LoadNativeArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 710 · function

```
bool FLocTextHelper::LoadNativeArchive(const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

Возвращает результат LoadArchive с аргументами NativeCulture, InArchiveFilePath, InLoadFlags, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает LoadArchive(NativeCulture, InArchiveFilePath, InLoadFlags, OutError)
```

<a id="sym-953213"></a>

## FLocTextHelper::SaveNativeArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 715 · function

```
bool FLocTextHelper::SaveNativeArchive(FText * OutError) const
```

Возвращает результат SaveArchive с аргументами NativeCulture, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает SaveArchive(NativeCulture, OutError)
```

<a id="sym-953214"></a>

## FLocTextHelper::SaveNativeArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 720 · function

```
bool FLocTextHelper::SaveNativeArchive(const FString & InArchiveFilePath,FText * OutError) const
```

Возвращает результат SaveArchive с аргументами NativeCulture, InArchiveFilePath, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–723

```
722 Возвращает SaveArchive(NativeCulture, InArchiveFilePath, OutError)
```

<a id="sym-953215"></a>

## FLocTextHelper::HasForeignArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 725 · function

```
bool FLocTextHelper::HasForeignArchive(const FString & InCulture) const
```

AST · строки 725–729

```
727 Вызывает checkf(ForeignCultures.Contains(InCulture), TEXT("Attempted to check for a foreign culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
728 Возвращает HasArchive(InCulture)
```

<a id="sym-953216"></a>

## FLocTextHelper::LoadForeignArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 731 · function

```
bool FLocTextHelper::LoadForeignArchive(const FString & InCulture,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 731–735

```
733 Вызывает checkf(ForeignCultures.Contains(InCulture), TEXT("Attempted to load a foreign culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
734 Возвращает LoadArchive(InCulture, InLoadFlags, OutError)
```

<a id="sym-953217"></a>

## FLocTextHelper::LoadForeignArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 737 · function

```
bool FLocTextHelper::LoadForeignArchive(const FString & InCulture,const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 737–741

```
739 Вызывает checkf(ForeignCultures.Contains(InCulture), TEXT("Attempted to load a foreign culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
740 Возвращает LoadArchive(InCulture, InArchiveFilePath, InLoadFlags, OutError)
```

<a id="sym-953218"></a>

## FLocTextHelper::SaveForeignArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 743 · function

```
bool FLocTextHelper::SaveForeignArchive(const FString & InCulture,FText * OutError) const
```

AST · строки 743–747

```
745 Вызывает checkf(ForeignCultures.Contains(InCulture), TEXT("Attempted to load a foreign culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
746 Возвращает SaveArchive(InCulture, OutError)
```

<a id="sym-953219"></a>

## FLocTextHelper::SaveForeignArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 749 · function

```
bool FLocTextHelper::SaveForeignArchive(const FString & InCulture,const FString & InArchiveFilePath,FText * OutError) const
```

AST · строки 749–753

```
751 Вызывает checkf(ForeignCultures.Contains(InCulture), TEXT("Attempted to load a foreign culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
752 Возвращает SaveArchive(InCulture, InArchiveFilePath, OutError)
```

<a id="sym-953220"></a>

## FLocTextHelper::HasArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 755 · function

```
bool FLocTextHelper::HasArchive(const FString & InCulture) const
```

AST · строки 755–759

```
757 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
758 Возвращает Archive.IsValid()
```

<a id="sym-953221"></a>

## FLocTextHelper::LoadArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 761 · function

```
bool FLocTextHelper::LoadArchive(const FString & InCulture,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 761–765

```
763 Объявляет — const FString ArchiveFilePath = TargetPath / InCulture / ArchiveName;
764 Возвращает LoadArchive(InCulture, ArchiveFilePath, InLoadFlags, OutError)
```

<a id="sym-953222"></a>

## FLocTextHelper::LoadArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 767 · function

```
bool FLocTextHelper::LoadArchive(const FString & InCulture,const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 767–783

```
769 Объявляет — const bool bIsNativeArchive = !NativeCulture.IsEmpty() && InCulture == NativeCulture;
770 Объявляет — const bool bIsForeignArchive = ForeignCultures.Contains(InCulture);
771 Вызывает checkf(bIsNativeArchive || bIsForeignArchive, TEXT("Attempted to load a culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
772 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to load a culture archive file, but no manifest has been loaded!"))
774 Вызывает Archives.Remove(InCulture)
776 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = LoadArchiveImpl(InArchiveFilePath, InLoadFlags, OutError);
777 Если (Archive.IsValid())
779   Вызывает Archives.Add(InCulture, Archive)
780   Возвращает true
782 Возвращает false
```

<a id="sym-953223"></a>

## FLocTextHelper::SaveArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 785 · function

```
bool FLocTextHelper::SaveArchive(const FString & InCulture,FText * OutError) const
```

AST · строки 785–789

```
787 Объявляет — const FString ArchiveFilePath = TargetPath / InCulture / ArchiveName;
788 Возвращает SaveArchive(InCulture, ArchiveFilePath, OutError)
```

<a id="sym-953224"></a>

## FLocTextHelper::SaveArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 791 · function

```
bool FLocTextHelper::SaveArchive(const FString & InCulture,const FString & InArchiveFilePath,FText * OutError) const
```

AST · строки 791–808

```
793 Объявляет — const bool bIsNativeArchive = !NativeCulture.IsEmpty() && InCulture == NativeCulture;
794 Объявляет — const bool bIsForeignArchive = ForeignCultures.Contains(InCulture);
795 Вызывает checkf(bIsNativeArchive || bIsForeignArchive, TEXT("Attempted to save a culture archive file, but the given culture (%s) wasn't set during construction!"), *InCulture)
797 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
798 Если (!Archive.IsValid())
800   Если (OutError)
802     Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveArchive_NoArchive", "Failed to save file '{0}' as there is no archive instance to save."), FText::FromString(InArchiveFilePath))
804   Возвращает false
807 Возвращает SaveArchiveImpl(Archive.ToSharedRef(), InArchiveFilePath, OutError)
```

<a id="sym-953225"></a>

## FLocTextHelper::LoadAllArchives

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 810 · function

```
bool FLocTextHelper::LoadAllArchives(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 810–826

```
812 Если (!NativeCulture.IsEmpty() && !LoadNativeArchive(InLoadFlags, OutError))
814   Возвращает false
817 Перебор — for (const FString& Culture : ForeignCultures)
819   Если (!LoadForeignArchive(Culture, InLoadFlags, OutError))
821     Возвращает false
825 Возвращает true
```

<a id="sym-953226"></a>

## FLocTextHelper::SaveAllArchives

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 828 · function

```
bool FLocTextHelper::SaveAllArchives(FText * OutError) const
```

AST · строки 828–844

```
830 Если (!NativeCulture.IsEmpty() && !SaveNativeArchive(OutError))
832   Возвращает false
835 Перебор — for (const FString& Culture : ForeignCultures)
837   Если (!SaveForeignArchive(Culture, OutError))
839     Возвращает false
843 Возвращает true
```

<a id="sym-953227"></a>

## FLocTextHelper::TrimArchive

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 846 · function

```
void FLocTextHelper::TrimArchive(const FString & InCulture)
```

AST · строки 846–878

```
848 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to trim an archive file, but no manifest has been loaded!"))
850 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
851 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to trim an archive file, but no valid archive could be found for '%s'!"), *InCulture)
853 Объявляет — TSharedPtr<FInternationalizationArchive> NativeArchive;
854 Если (!NativeCulture.IsEmpty() && InCulture != NativeCulture)
856   Записывает в NativeArchive значение Archives.FindRef(NativeCulture)
857   Вызывает checkf(NativeArchive.IsValid(), TEXT("Attempted to trim an archive file, but no valid archive could be found for '%s'!"), *NativeCulture)
861 Объявляет — TSharedRef<FInternationalizationArchive> TrimmedArchive = MakeShared<FInternationalizationArchive>();
862 Вызывает EnumerateSourceTexts([&](TSharedRef<FManifestEntry> InManifestEntry) -> bool { for (const FManifestContext& Context : InManifestEntry->Contexts) { // Keep any translation for the source text TSharedPtr<FArchiveEntry> ArchiveEntry = Archive->FindEntryByKey(InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj); if (ArchiveEntry.IsValid()) { TrimmedArchive->AddEntry(ArchiveEntry.ToSharedRef()); } } return true; // continue enumeration }, true)
877 Записывает в Archives[InCulture] значение TrimmedArchive
```

<a id="sym-953228"></a>

## FLocTextHelper::TrimArchive::__anona0601c500402

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 863 · function

```
bool FLocTextHelper::TrimArchive::__anona0601c500402(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 863–875

```
862 Захват лямбды — [&]
864 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
867   Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = Archive->FindEntryByKey(InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj);
868   Если (ArchiveEntry.IsValid())
870     Вызывает TrimmedArchive->AddEntry(ArchiveEntry.ToSharedRef())
874 Возвращает true
```

<a id="sym-953229"></a>

## FLocTextHelper::LoadAll

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 880 · function

```
bool FLocTextHelper::LoadAll(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 880–888

```
882 Если (!LoadManifest(InLoadFlags, OutError))
884   Возвращает false
887 Возвращает LoadAllArchives(InLoadFlags, OutError)
```

<a id="sym-953230"></a>

## FLocTextHelper::SaveAll

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 890 · function

```
bool FLocTextHelper::SaveAll(FText * OutError) const
```

AST · строки 890–898

```
892 Если (!SaveManifest(OutError))
894   Возвращает false
897 Возвращает SaveAllArchives(OutError)
```

<a id="sym-953231"></a>

## FLocTextHelper::AddDependency

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 900 · function

```
bool FLocTextHelper::AddDependency(const FString & InDependencyFilePath,FText * OutError)
```

AST · строки 900–916

```
902 Если (DependencyPaths.Contains(InDependencyFilePath))
904   Возвращает true
907 Объявляет — TSharedPtr<FInternationalizationManifest> DepManifest = LoadManifestImpl(InDependencyFilePath, ELocTextHelperLoadFlags::Load, OutError);
908 Если (DepManifest.IsValid())
910   Вызывает DependencyPaths.Add(InDependencyFilePath)
911   Вызывает Dependencies.Add(DepManifest)
912   Возвращает true
915 Возвращает false
```

<a id="sym-953232"></a>

## FLocTextHelper::FindDependencyEntry

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 918 · function

```
TSharedPtr<FManifestEntry> FLocTextHelper::FindDependencyEntry(const FLocKey & InNamespace,const FLocKey & InKey,const FString * InSourceText,FString * OutDependencyFilePath) const
```

AST · строки 918–936

```
920 Цикл — for (int32 DepIndex = 0; DepIndex < Dependencies.Num(); ++DepIndex)
922   Объявляет — TSharedPtr<FInternationalizationManifest> DepManifest = Dependencies[DepIndex];
924   Объявляет — const TSharedPtr<FManifestEntry> DepEntry = DepManifest->FindEntryByKey(InNamespace, InKey, InSourceText);
925   Если (DepEntry.IsValid())
927     Если (OutDependencyFilePath)
929       Записывает в *OutDependencyFilePath значение DependencyPaths[DepIndex]
931     Возвращает DepEntry
935 Возвращает nullptr
```

<a id="sym-953233"></a>

## FLocTextHelper::FindDependencyEntry

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 938 · function

```
TSharedPtr<FManifestEntry> FLocTextHelper::FindDependencyEntry(const FLocKey & InNamespace,const FManifestContext & InContext,FString * OutDependencyFilePath) const
```

AST · строки 938–956

```
940 Цикл — for (int32 DepIndex = 0; DepIndex < Dependencies.Num(); ++DepIndex)
942   Объявляет — TSharedPtr<FInternationalizationManifest> DepManifest = Dependencies[DepIndex];
944   Объявляет — const TSharedPtr<FManifestEntry> DepEntry = DepManifest->FindEntryByContext(InNamespace, InContext);
945   Если (DepEntry.IsValid())
947     Если (OutDependencyFilePath)
949       Записывает в *OutDependencyFilePath значение DependencyPaths[DepIndex]
951     Возвращает DepEntry
955 Возвращает nullptr
```

<a id="sym-953234"></a>

## FLocTextHelper::AddSourceText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 958 · function

```
bool FLocTextHelper::AddSourceText(const FLocKey & InNamespace,const FLocItem & InSource,const FManifestContext & InContext,const FString * InDescription)
```

AST · строки 958–1033

```
960 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to add source text, but no manifest has been loaded!"))
962 Объявляет — bool bAddSuccessful = false;
965 Объявляет — FString ExistingEntryFileName;
966 Объявляет — TSharedPtr<FManifestEntry> ExistingEntry = Manifest->FindEntryByContext(InNamespace, InContext);
967 Если (!ExistingEntry.IsValid())
969   Записывает в ExistingEntry значение FindDependencyEntry(InNamespace, InContext, &ExistingEntryFileName)
972   Если (ExistingEntry.IsValid())
974     Объявляет — const FManifestContext* DependencyContext = ExistingEntry->FindContext(InContext.Key, InContext.KeyMetadataObj);
975     Если (InContext.PlatformName != DependencyContext->PlatformName)
977       Вызывает ExistingEntry.Reset()
978       Вызывает ExistingEntryFileName.Reset()
983 Если (ExistingEntry.IsValid())
985   Если (InSource.IsExactMatch(ExistingEntry->Source))
987     Записывает в bAddSuccessful значение true
988     Вызывает ExistingEntry->MergeContextPlatformInfo(InContext)
990   Иначе
993     Объявляет — const FManifestContext* ConflictingContext = ExistingEntry->FindContext(InContext.Key, InContext.KeyMetadataObj);
994     Объявляет — const FString& ExistingEntrySourceLocation = (!ExistingEntryFileName.IsEmpty()) ? ExistingEntryFileName : ConflictingContext->SourceLocation;
996     Вызывает UE_LOGFMT(LogLocTextHelper, Warning, "Text conflict{from} for namespace '{locNamespace}' and key '{locKey}'{locKeyMetaData}. First entry is {location}:'{text}'{textMetaData}. Conflicting entry is {conflictLocation}:'{conflictText}'{conflictTextMetaData}.", ("from", (InDescription ? *FString::Printf(TEXT(" from %s"), **InDescription) : TEXT(""))), ("location", *InContext.SourceLocation), ("locNamespace", *SanitizeLogOutput(InNamespace.GetString())), ("locKey", *SanitizeLogOutput(InContext.Key.GetString())), ("locKeyMetaData", (InContext.KeyMetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(InContext.KeyMetadataObj))) : TEXT(""))), ("text", *SanitizeLogOutput(InSource.Text)), ("textMetaData", (InSource.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(InSource.MetadataObj))) : TEXT(""))), ("conflictLocation", *ExistingEntrySourceLocation), ("conflictText", *SanitizeLogOutput(ExistingEntry->Source.Text)), ("conflictTextMetaData", (ExistingEntry->Source.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *SanitizeLogOutput(FJsonInternationalizationMetaDataSerializer::MetadataToString(ExistingEntry->Source.MetadataObj))) : TEXT(""))), ("id", LocTextHelper::LocalizationLogIdentifier) )
1010     Вызывает ConflictTracker.AddConflict(InNamespace, InContext.Key, InContext.KeyMetadataObj, InSource, InContext.SourceLocation)
1011     Вызывает ConflictTracker.AddConflict(InNamespace, InContext.Key, InContext.KeyMetadataObj, ExistingEntry->Source, ExistingEntrySourceLocation)
1014 Иначе
1016   Записывает в bAddSuccessful значение Manifest->AddSource(InNamespace, InSource, InContext)
1017   Если (!bAddSuccessful)
1019     Вызывает UE_LOGFMT(LogLocTextHelper, Error, "{location}: Failed to add text{from} for namespace '{locNamespace}' and key '{locKey}'{locKeyMetaData} with source '{text}'{textMetaData}.", ("location", *InContext.SourceLocation), ("from", (InDescription ? *FString::Printf(TEXT(" from %s"), **InDescription) : TEXT(""))), ("locNamespace", *InNamespace.GetString()), ("locKey", *InContext.Key.GetString()), ("locKeyMetaData", (InContext.KeyMetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(InContext.KeyMetadataObj)) : TEXT(""))), ("text", *InSource.Text), ("textMetaData", (InSource.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(InSource.MetadataObj)) : TEXT(""))), ("id", LocTextHelper::LocalizationLogIdentifier) )
1032 Возвращает bAddSuccessful
```

<a id="sym-953235"></a>

## FLocTextHelper::UpdateSourceText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1035 · function

```
void FLocTextHelper::UpdateSourceText(const TSharedRef<FManifestEntry> & InOldEntry,TSharedRef<FManifestEntry> & InNewEntry)
```

AST · строки 1035–1039

```
1037 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to update source text, but no manifest has been loaded!"))
1038 Вызывает Manifest->UpdateEntry(InOldEntry, InNewEntry)
```

<a id="sym-953236"></a>

## FLocTextHelper::FindSourceText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1041 · function

```
TSharedPtr<FManifestEntry> FLocTextHelper::FindSourceText(const FLocKey & InNamespace,const FLocKey & InKey,const FString * InSourceText) const
```

AST · строки 1041–1045

```
1043 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to find source text, but no manifest has been loaded!"))
1044 Возвращает Manifest->FindEntryByKey(InNamespace, InKey, InSourceText)
```

<a id="sym-953237"></a>

## FLocTextHelper::FindSourceText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1047 · function

```
TSharedPtr<FManifestEntry> FLocTextHelper::FindSourceText(const FLocKey & InNamespace,const FManifestContext & InContext) const
```

AST · строки 1047–1051

```
1049 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to find source text, but no manifest has been loaded!"))
1050 Возвращает Manifest->FindEntryByContext(InNamespace, InContext)
```

<a id="sym-953238"></a>

## FLocTextHelper::EnumerateSourceTexts

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1053 · function

```
void FLocTextHelper::EnumerateSourceTexts(const FEnumerateSourceTextsFuncPtr & InCallback,const bool InCheckDependencies) const
```

AST · строки 1053–1081

```
1055 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to enumerate source texts, but no manifest has been loaded!"))
1057 Цикл — for (FManifestEntryByStringContainer::TConstIterator It(Manifest->GetEntriesBySourceTextIterator()); It; ++It)
1059   Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = It.Value();
1061   Объявляет — bool bShouldEnumerate = true;
1062   Если (InCheckDependencies)
1064     Перебор — for (const TSharedPtr<FInternationalizationManifest>& DepManifest : Dependencies)
1066       Объявляет — const TSharedPtr<FManifestEntry> DepEntry = DepManifest->FindEntryBySource(ManifestEntry->Namespace, ManifestEntry->Source);
1067       Если (DepEntry.IsValid())
1069         Записывает в bShouldEnumerate значение false
1070         Выходит из ближайшего цикла или switch — break;
1075   Если (bShouldEnumerate && !InCallback(ManifestEntry))
1077     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-953239"></a>

## FLocTextHelper::EnumerateSourceTextsParallel

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1083 · function

```
void FLocTextHelper::EnumerateSourceTextsParallel(const FEnumerateSourceTextsFuncPtr & InCallback,const bool InCheckDependencies) const
```

AST · строки 1083–1118

```
1085 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to enumerate source texts, but no manifest has been loaded!"))
1087 Объявляет — std::atomic<bool> bBreak = false;
1089 Объявляет — TArray<TPair<FString, TSharedRef<FManifestEntry>>> ManifestEntries = Manifest->GetEntriesBySourceTextAsArray();
1090 Вызывает ParallelFor(ManifestEntries.Num(), [this, &ManifestEntries, &bBreak, &InCallback, &InCheckDependencies](int32 Index) { if (bBreak.load(std::memory_order_acquire)) { return; } const TSharedRef<FManifestEntry> ManifestEntry = ManifestEntries[Index].Value; bool bShouldEnumerate = true; if (InCheckDependencies) { for (const TSharedPtr<FInternationalizationManifest>& DepManifest : Dependencies) { const TSharedPtr<FManifestEntry> DepEntry = DepManifest->FindEntryBySource(ManifestEntry->Namespace, ManifestEntry->Source); if (DepEntry.IsValid()) { bShouldEnumerate = false; break; } } } if (bShouldEnumerate && !InCallback(ManifestEntry)) { bBreak.store(true, std::memory_order_release); } })
```

<a id="sym-953240"></a>

## FLocTextHelper::EnumerateSourceTextsParallel::__anona0601c500502

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1091 · function

```
FLocTextHelper::EnumerateSourceTextsParallel::__anona0601c500502(int32 Index)
```

Лямбда AST · строки 1091–1117

```
1090 Захват лямбды — [this, &ManifestEntries, &bBreak, &InCallback, &InCheckDependencies]
1092 Если (bBreak.load(std::memory_order_acquire))
1094   Завершает вызов без значения
1097 Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = ManifestEntries[Index].Value;
1099 Объявляет — bool bShouldEnumerate = true;
1100 Если (InCheckDependencies)
1102   Перебор — for (const TSharedPtr<FInternationalizationManifest>& DepManifest : Dependencies)
1104     Объявляет — const TSharedPtr<FManifestEntry> DepEntry = DepManifest->FindEntryBySource(ManifestEntry->Namespace, ManifestEntry->Source);
1105     Если (DepEntry.IsValid())
1107       Записывает в bShouldEnumerate значение false
1108       Выходит из ближайшего цикла или switch — break;
1113 Если (bShouldEnumerate && !InCallback(ManifestEntry))
1115   Вызывает bBreak.store(true, std::memory_order_release)
```

<a id="sym-953241"></a>

## FLocTextHelper::AddTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1120 · function

```
bool FLocTextHelper::AddTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation,const bool InOptional)
```

AST · строки 1120–1125

```
1122 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1123 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to add a translation, but no valid archive could be found for '%s'!"), *InCulture)
1124 Возвращает Archive->AddEntry(InNamespace, InKey, InSource, InTranslation, InKeyMetadataObj, InOptional)
```

<a id="sym-953242"></a>

## FLocTextHelper::AddTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1127 · function

```
bool FLocTextHelper::AddTranslation(const FString & InCulture,const TSharedRef<FArchiveEntry> & InEntry)
```

AST · строки 1127–1132

```
1129 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1130 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to add a translation, but no valid archive could be found for '%s'!"), *InCulture)
1131 Возвращает Archive->AddEntry(InEntry)
```

<a id="sym-953243"></a>

## FLocTextHelper::UpdateTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1134 · function

```
bool FLocTextHelper::UpdateTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation)
```

AST · строки 1134–1139

```
1136 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1137 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to update a translation, but no valid archive could be found for '%s'!"), *InCulture)
1138 Возвращает Archive->SetTranslation(InNamespace, InKey, InSource, InTranslation, InKeyMetadataObj)
```

<a id="sym-953244"></a>

## FLocTextHelper::UpdateTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1141 · function

```
void FLocTextHelper::UpdateTranslation(const FString & InCulture,const TSharedRef<FArchiveEntry> & InOldEntry,const TSharedRef<FArchiveEntry> & InNewEntry)
```

AST · строки 1141–1146

```
1143 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1144 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to update a translation, but no valid archive could be found for '%s'!"), *InCulture)
1145 Вызывает Archive->UpdateEntry(InOldEntry, InNewEntry)
```

<a id="sym-953245"></a>

## FLocTextHelper::ImportTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1148 · function

```
bool FLocTextHelper::ImportTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation,const bool InOptional)
```

AST · строки 1148–1161

```
1150 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1151 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to update a translation, but no valid archive could be found for '%s'!"), *InCulture)
1154 Если (Archive->SetTranslation(InNamespace, InKey, InSource, InTranslation, InKeyMetadataObj))
1156   Возвращает true
1160 Возвращает Archive->AddEntry(InNamespace, InKey, InSource, InTranslation, InKeyMetadataObj, InOptional)
```

<a id="sym-953246"></a>

## FLocTextHelper::FindTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1163 · function

```
TSharedPtr<FArchiveEntry> FLocTextHelper::FindTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj) const
```

Возвращает результат FindTranslationImpl с аргументами InCulture, InNamespace, InKey, InKeyMetadataObj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает FindTranslationImpl(InCulture, InNamespace, InKey, InKeyMetadataObj)
```

<a id="sym-953247"></a>

## FLocTextHelper::EnumerateTranslations

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1168 · function

```
void FLocTextHelper::EnumerateTranslations(const FString & InCulture,const FEnumerateTranslationsFuncPtr & InCallback,const bool InCheckDependencies) const
```

AST · строки 1168–1189

```
1170 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1171 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to enumerate translations, but no valid archive could be found for '%s'!"), *InCulture)
1173 Вызывает EnumerateSourceTexts([&](TSharedRef<FManifestEntry> InManifestEntry) -> bool { bool bContinue = true; for (const FManifestContext& ManifestContext : InManifestEntry->Contexts) { TSharedPtr<FArchiveEntry> ArchiveEntry = FindTranslation(InCulture, InManifestEntry->Namespace, ManifestContext.Key, ManifestContext.KeyMetadataObj); if (ArchiveEntry.IsValid() && !InCallback(ArchiveEntry.ToSharedRef())) { bContinue = false; break; } } return bContinue; }, InCheckDependencies)
```

<a id="sym-953248"></a>

## FLocTextHelper::EnumerateTranslations::__anona0601c500602

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1174 · function

```
bool FLocTextHelper::EnumerateTranslations::__anona0601c500602(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 1174–1188

```
1173 Захват лямбды — [&]
1175 Объявляет — bool bContinue = true;
1177 Перебор — for (const FManifestContext& ManifestContext : InManifestEntry->Contexts)
1179   Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = FindTranslation(InCulture, InManifestEntry->Namespace, ManifestContext.Key, ManifestContext.KeyMetadataObj);
1180   Если (ArchiveEntry.IsValid() && !InCallback(ArchiveEntry.ToSharedRef()))
1182     Записывает в bContinue значение false
1183     Выходит из ближайшего цикла или switch — break;
1187 Возвращает bContinue
```

<a id="sym-953249"></a>

## FLocTextHelper::GetExportText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1191 · function

```
void FLocTextHelper::GetExportText(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const ELocTextExportSourceMethod InSourceMethod,const FLocItem & InSource,FLocItem & OutSource,FLocItem & OutTranslation) const
```

AST · строки 1191–1222

```
1194 Записывает в OutSource значение InSource
1195 Записывает в OutTranslation значение FLocItem()
1197 Если (InSourceMethod == ELocTextExportSourceMethod::NativeText && !NativeCulture.IsEmpty() && InCulture != NativeCulture)
1199   Объявляет — TSharedPtr<FArchiveEntry> NativeArchiveEntry = FindTranslationImpl(NativeCulture, InNamespace, InKey, InKeyMetadataObj);
1200   Если (NativeArchiveEntry.IsValid() && !NativeArchiveEntry->Source.IsExactMatch(NativeArchiveEntry->Translation))
1203     Записывает в OutSource значение NativeArchiveEntry->Translation
1207 Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = FindTranslationImpl(InCulture, InNamespace, InKey, InKeyMetadataObj);
1208 Если (ArchiveEntry.IsValid())
1211   Если (ArchiveEntry->Source.IsExactMatch(OutSource))
1213     Записывает в OutTranslation значение ArchiveEntry->Translation
1218 Если (OutTranslation.Text.IsEmpty() && !NativeCulture.IsEmpty() && InCulture == NativeCulture)
1220   Записывает в OutTranslation значение OutSource
```

<a id="sym-953250"></a>

## FLocTextHelper::GetRuntimeText

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1224 · function

```
void FLocTextHelper::GetRuntimeText(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const ELocTextExportSourceMethod InSourceMethod,const FLocItem & InSource,FLocItem & OutTranslation,const bool bSkipSourceCheck) const
```

AST · строки 1224–1257

```
1226 Записывает в OutTranslation значение InSource
1228 Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = FindTranslationImpl(InCulture, InNamespace, InKey, InKeyMetadataObj);
1229 Если (ArchiveEntry.IsValid() && !ArchiveEntry->Translation.Text.IsEmpty())
1231   Если (bSkipSourceCheck)
1234     Записывает в OutTranslation значение ArchiveEntry->Translation
1236   Иначе
1238     Объявляет — FLocItem ExpectedSource = InSource;
1240     Если (InSourceMethod == ELocTextExportSourceMethod::NativeText && !NativeCulture.IsEmpty() && InCulture != NativeCulture)
1242       Объявляет — TSharedPtr<FArchiveEntry> NativeArchiveEntry = FindTranslationImpl(NativeCulture, InNamespace, InKey, InKeyMetadataObj);
1243       Если (NativeArchiveEntry.IsValid() && !NativeArchiveEntry->Source.IsExactMatch(NativeArchiveEntry->Translation))
1246         Записывает в ExpectedSource значение NativeArchiveEntry->Translation
1250     Если (ArchiveEntry->Source.IsExactMatch(ExpectedSource))
1253       Записывает в OutTranslation значение ArchiveEntry->Translation
```

<a id="sym-953251"></a>

## FLocTextHelper::AddConflict

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1259 · function

```
void FLocTextHelper::AddConflict(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadata,const FLocItem & InSource,const FString & InSourceLocation)
```

Передаёт управление ConflictTracker.AddConflict с аргументами InNamespace, InKey, InKeyMetadata, InSource, InSourceLocation. Сам вызов записан как отдельная инструкция.

AST · строки 1259–1262

```
1261 Вызывает ConflictTracker.AddConflict(InNamespace, InKey, InKeyMetadata, InSource, InSourceLocation)
```

<a id="sym-953252"></a>

## FLocTextHelper::GetConflictReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1264 · function

```
FString FLocTextHelper::GetConflictReport() const
```

Возвращает результат ConflictTracker.GetConflictReport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1264–1267

```
1266 Возвращает ConflictTracker.GetConflictReport()
```

<a id="sym-953253"></a>

## FLocTextHelper::SaveConflictReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1269 · function

```
bool FLocTextHelper::SaveConflictReport(const FString & InReportFilePath,EConflictReportFormat InConflictReportFormat,FText * OutError) const
```

AST · строки 1269–1306

```
1271 Объявляет — FString ConflictReport;
1272 Выбор ветви — switch (InConflictReportFormat)
1274   Ветка EConflictReportFormat::Txt
1276     Записывает в ConflictReport значение ConflictTracker.GetConflictReport()
1277     Выходит из ближайшего цикла или switch — break;
1279   Ветка EConflictReportFormat::CSV
1281     Записывает в ConflictReport значение ConflictTracker.GetConflictReportAsCSV()
1282     Выходит из ближайшего цикла или switch — break;
1284   Ветка default
1286     Если (OutError)
1288       Записывает в *OutError значение FText::Format(LOCTEXT("Error_UnsupportedConflictReportFormat", "Failed to generate conflict report '{0}'. An unsupported conflict report format was specified. Supported formats can be found in EConflictReportFormat."), FText::FromString(InReportFilePath))
1290     Возвращает false
1294 Объявляет — const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InReportFilePath, [&ConflictReport](const FString& Filename) { return FFileHelper::SaveStringToFile(ConflictReport, *Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies);
1300 Если (!bSaved && OutError)
1302   Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveConflictReport_SaveStringToFile", "Failed to save conflict report '{0}'."), FText::FromString(InReportFilePath))
1305 Возвращает bSaved
```

<a id="sym-953254"></a>

## FLocTextHelper::SaveConflictReport::__anona0601c500702

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1296 · function

```
FLocTextHelper::SaveConflictReport::__anona0601c500702(const FString& Filename)
```

Лямбда AST · строки 1296–1298

```
1295 Захват лямбды — [&ConflictReport]
1297 Возвращает FFileHelper::SaveStringToFile(ConflictReport, *Filename)
```

<a id="sym-953255"></a>

## FLocTextHelper::GetWordCountReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1308 · function

```
FLocTextWordCounts FLocTextHelper::GetWordCountReport(const FDateTime & InTimestamp,const TCHAR * InBaseReportFilePath) const
```

AST · строки 1308–1447

```
1310 Объявляет — FLocTextWordCounts WordCounts;
1313 Объявляет — TSharedRef<IBreakIterator> LineBreakIterator = FBreakIterator::CreateLineBreakIterator();
1314 Объявляет — auto CountWords = [&LineBreakIterator](const FString& InTextToCount) -> int32 { int32 NumWords = 0; LineBreakIterator->SetString(InTextToCount); int32 PreviousBreak = 0; int32 CurrentBreak = 0; while ((CurrentBreak = LineBreakIterator->MoveToNext()) != INDEX_NONE) { if (CurrentBreak > PreviousBreak) { ++NumWords; } PreviousBreak = CurrentBreak; } LineBreakIterator->ClearString(); return NumWords; };
1336 Если (InBaseReportFilePath && FPaths::FileExists(InBaseReportFilePath))
1338   Объявляет — FString BaseReportCSV;
1339   Если (FFileHelper::LoadFileToString(BaseReportCSV, InBaseReportFilePath))
1341     Объявляет — FText BaseReportError;
1342     Если (!WordCounts.FromCSV(BaseReportCSV, &BaseReportError))
1344       Вызывает UE_LOGFMT(LogLocTextHelper, Warning, "Failed to parse base word count report '{report}': {reportError}", ("report", InBaseReportFilePath), ("reportError", *BaseReportError.ToString()), ("id", LocTextHelper::LocalizationLogIdentifier) )
1351   Иначе
1353     Вызывает UE_LOGFMT(LogLocTextHelper, Warning, "Failed to load base word count report '{report}'.", ("report", InBaseReportFilePath), ("id", LocTextHelper::LocalizationLogIdentifier) )
1361 Объявляет — FLocTextWordCounts::FRowData* WordCountRowData = nullptr;
1362 Если (WordCounts.GetRowCount() > 0)
1364   Объявляет — FLocTextWordCounts::FRowData* LastRowData = WordCounts.GetRow(WordCounts.GetRowCount() - 1);
1365   Вызывает check(LastRowData)
1366   Если (LastRowData->Timestamp == InTimestamp)
1368     Записывает в WordCountRowData значение LastRowData
1369     Вызывает WordCountRowData->ResetWordCounts()
1372 Если (!WordCountRowData)
1374   Записывает в WordCountRowData значение &WordCounts.AddRow()
1375   Записывает в WordCountRowData->Timestamp значение InTimestamp
1380 Объявляет — TSet<FLocKey> CountedEntries;
1381 Вызывает EnumerateSourceTexts([&WordCountRowData, &CountedEntries, &CountWords](TSharedRef<FManifestEntry> InManifestEntry) -> bool { const int32 NumWords = CountWords(InManifestEntry->Source.Text); // Gather relevant info from each manifest entry for (const FManifestContext& Context : InManifestEntry->Contexts) { if (!Context.bIsOptional) { const FLocKey CountedEntryId = FString::Printf(TEXT("%s::%s::%s"), *InManifestEntry->Source.Text, *InManifestEntry->Namespace.GetString(), *Context.Key.GetString()); if (!CountedEntries.Contains(CountedEntryId)) { WordCountRowData->SourceWordCount += NumWords; bool IsAlreadySet = false; CountedEntries.Add(CountedEntryId, &IsAlreadySet); check(!IsAlreadySet); } } } return true; // continue enumeration }, true)
1407 Перебор — for (const FString& CultureName : GetAllCultures())
1409   Объявляет — int32& PerCultureWordCount = WordCountRowData->PerCultureWordCounts.Add(CultureName, 0);
1410   Объявляет — TSet<FLocKey> CountedEntries;
1413   Вызывает EnumerateSourceTexts([this, &CultureName, &PerCultureWordCount, &CountedEntries, &CountWords](TSharedRef<FManifestEntry> InManifestEntry) -> bool { const int32 NumWords = CountWords(InManifestEntry->Source.Text); // Gather relevant info from each manifest entry for (const FManifestContext& Context : InManifestEntry->Contexts) { if (!Context.bIsOptional) { // Use the exported text when counting as it will take native translations into account FLocItem WordCountSource; FLocItem WordCountTranslation; GetExportText(CultureName, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, WordCountSource, WordCountTranslation); if (!WordCountTranslation.Text.IsEmpty()) { const FLocKey CountedEntryId = FString::Printf(TEXT("%s::%s::%s"), *InManifestEntry->Source.Text, *InManifestEntry->Namespace.GetString(), *Context.Key.GetString()); if (!CountedEntries.Contains(CountedEntryId)) { PerCultureWordCount += NumWords; bool IsAlreadySet = false; CountedEntries.Add(CountedEntryId, &IsAlreadySet); check(!IsAlreadySet); } } } } return true; // continue enumeration }, true)
1446 Возвращает WordCounts
```

<a id="sym-953256"></a>

## FLocTextHelper::GetWordCountReport::__anona0601c500802

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1315 · function

```
int32 FLocTextHelper::GetWordCountReport::__anona0601c500802(const FString& InTextToCount)
```

Лямбда AST · строки 1315–1333

```
1314 Захват лямбды — [&LineBreakIterator]
1316 Объявляет — int32 NumWords = 0;
1317 Вызывает LineBreakIterator->SetString(InTextToCount)
1319 Объявляет — int32 PreviousBreak = 0;
1320 Объявляет — int32 CurrentBreak = 0;
1322 Цикл с условием — while ((CurrentBreak = LineBreakIterator->MoveToNext()) != INDEX_NONE)
1324   Если (CurrentBreak > PreviousBreak)
1326     Операция — ++NumWords
1328   Записывает в PreviousBreak значение CurrentBreak
1331 Вызывает LineBreakIterator->ClearString()
1332 Возвращает NumWords
```

<a id="sym-953257"></a>

## FLocTextHelper::GetWordCountReport::__anona0601c500902

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1382 · function

```
bool FLocTextHelper::GetWordCountReport::__anona0601c500902(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 1382–1403

```
1381 Захват лямбды — [&WordCountRowData, &CountedEntries, &CountWords]
1383 Объявляет — const int32 NumWords = CountWords(InManifestEntry->Source.Text);
1386 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
1388   Если (!Context.bIsOptional)
1390     Объявляет — const FLocKey CountedEntryId = FString::Printf(TEXT("%s::%s::%s"), *InManifestEntry->Source.Text, *InManifestEntry->Namespace.GetString(), *Context.Key.GetString());
1391     Если (!CountedEntries.Contains(CountedEntryId))
1393       Обновляет WordCountRowData->SourceWordCount операцией += с NumWords
1395       Объявляет — bool IsAlreadySet = false;
1396       Вызывает CountedEntries.Add(CountedEntryId, &IsAlreadySet)
1397       Вызывает check(!IsAlreadySet)
1402 Возвращает true
```

<a id="sym-953258"></a>

## FLocTextHelper::GetWordCountReport::__anona0601c500a02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1414 · function

```
bool FLocTextHelper::GetWordCountReport::__anona0601c500a02(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 1414–1443

```
1413 Захват лямбды — [this, &CultureName, &PerCultureWordCount, &CountedEntries, &CountWords]
1415 Объявляет — const int32 NumWords = CountWords(InManifestEntry->Source.Text);
1418 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
1420   Если (!Context.bIsOptional)
1423     Объявляет — FLocItem WordCountSource;
1424     Объявляет — FLocItem WordCountTranslation;
1425     Вызывает GetExportText(CultureName, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, WordCountSource, WordCountTranslation)
1427     Если (!WordCountTranslation.Text.IsEmpty())
1429       Объявляет — const FLocKey CountedEntryId = FString::Printf(TEXT("%s::%s::%s"), *InManifestEntry->Source.Text, *InManifestEntry->Namespace.GetString(), *Context.Key.GetString());
1430       Если (!CountedEntries.Contains(CountedEntryId))
1432         Обновляет PerCultureWordCount операцией += с NumWords
1434         Объявляет — bool IsAlreadySet = false;
1435         Вызывает CountedEntries.Add(CountedEntryId, &IsAlreadySet)
1436         Вызывает check(!IsAlreadySet)
1442 Возвращает true
```

<a id="sym-953259"></a>

## FLocTextHelper::SaveWordCountReport

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1449 · function

```
bool FLocTextHelper::SaveWordCountReport(const FDateTime & InTimestamp,const FString & InReportFilePath,FText * OutError) const
```

AST · строки 1449–1466

```
1451 Объявляет — FLocTextWordCounts WordCounts = GetWordCountReport(InTimestamp, *InReportFilePath);
1452 Вызывает WordCounts.TrimReport()
1454 Объявляет — const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InReportFilePath, [&WordCounts](const FString& Filename) { return FFileHelper::SaveStringToFile(WordCounts.ToCSV(), *Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies);
1460 Если (!bSaved && OutError)
1462   Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveWordCountReport_SaveStringToFile", "Failed to save word count report '{0}'."), FText::FromString(InReportFilePath))
1465 Возвращает bSaved
```

<a id="sym-953260"></a>

## FLocTextHelper::SaveWordCountReport::__anona0601c500b02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1456 · function

```
FLocTextHelper::SaveWordCountReport::__anona0601c500b02(const FString& Filename)
```

Лямбда AST · строки 1456–1458

```
1455 Захват лямбды — [&WordCounts]
1457 Возвращает FFileHelper::SaveStringToFile(WordCounts.ToCSV(), *Filename)
```

<a id="sym-953261"></a>

## FLocTextHelper::SanitizeLogOutput

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1468 · function

```
FString FLocTextHelper::SanitizeLogOutput(FStringView InString)
```

AST · строки 1468–1471

```
1470 Возвращает SanitizeLogOutput(FString(InString))
```

<a id="sym-953262"></a>

## FLocTextHelper::SanitizeLogOutput

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1473 · function

```
FString FLocTextHelper::SanitizeLogOutput(FString && ResultStr)
```

AST · строки 1473–1541

```
1475 Если (ResultStr.IsEmpty())
1477   Возвращает MoveTemp(ResultStr)
1480 Вызывает ResultStr.ReplaceCharWithEscapedCharInline()
1482 Если (!GIsBuildMachine)
1484   Возвращает MoveTemp(ResultStr)
1487 Объявляет — static const TCHAR* ErrorStrs[] = { TEXT("Error"), TEXT("Failed"), TEXT("[BEROR]"), TEXT("Utility finished with exit code: -1"), TEXT("is not recognized as an internal or external command"), TEXT("Could not open solution: "), TEXT("Parameter format not correct"), TEXT("Another build is already started on this computer."), TEXT("Sorry but the link was not completed because memory was exhausted."), TEXT("simply rerunning the compiler might fix this problem"), TEXT("No connection could be made because the target machine actively refused"), TEXT("Internal Linker Exception:"), TEXT(": warning LNK4019: corrupt string table"), TEXT("Proxy could not update its cache"), TEXT("You have not agreed to the Xcode license agreements"), TEXT("Connection to build service terminated"), TEXT("cannot execute binary file"), TEXT("Invalid solution configuration"), TEXT("is from a previous version of this application and must be converted in order to build"), TEXT("This computer has not been authenticated for your account using Steam Guard"), TEXT("invalid name for SPA section"), TEXT(": Invalid file name, "), TEXT("The specified PFX file do not exist. Aborting"), TEXT("binary is not found. Aborting"), TEXT("Input file not found: "), TEXT("An exception occurred during merging:"), TEXT("Install the 'Microsoft Windows SDK for Windows 7 and .NET Framework 3.5 SP1'"), TEXT("is less than package's new version 0x"), TEXT("current engine version is older than version the package was originally saved with"), TEXT("exceeds maximum length"), TEXT("can't edit exclusive file already opened"), };
1521 Объявляет — static const TArray<FString> ReplacementStrings = []() { TArray<FString> TmpReplacementStrings; TmpReplacementStrings.Reserve(UE_ARRAY_COUNT(ErrorStrs)); for (const TCHAR* ErrorStr : ErrorStrs) { FString ReplacementStr = TmpReplacementStrings.Add_GetRef(ErrorStr); ReplacementStr.InsertAt(1, TEXT(' ')); } return TmpReplacementStrings; }();
1533 Вызывает check(UE_ARRAY_COUNT(ErrorStrs) == ReplacementStrings.Num())
1535 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < UE_ARRAY_COUNT(ErrorStrs); ++ErrorIndex)
1537   Вызывает ResultStr.ReplaceInline(ErrorStrs[ErrorIndex], *ReplacementStrings[ErrorIndex])
1540 Возвращает MoveTemp(ResultStr)
```

<a id="sym-953263"></a>

## FLocTextHelper::SanitizeLogOutput::__anona0601c500c02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1522 · function

```
FLocTextHelper::SanitizeLogOutput::__anona0601c500c02()
```

Лямбда AST · строки 1522–1531

```
1521 Захват лямбды — []
1523 Объявляет — TArray<FString> TmpReplacementStrings;
1524 Вызывает TmpReplacementStrings.Reserve(UE_ARRAY_COUNT(ErrorStrs))
1525 Перебор — for (const TCHAR* ErrorStr : ErrorStrs)
1527   Объявляет — FString ReplacementStr = TmpReplacementStrings.Add_GetRef(ErrorStr);
1528   Вызывает ReplacementStr.InsertAt(1, TEXT(' '))
1530 Возвращает TmpReplacementStrings
```

<a id="sym-953264"></a>

## FLocTextHelper::FindKeysForLegacyTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1543 · function

```
bool FLocTextHelper::FindKeysForLegacyTranslation(const FString & InCulture,const FLocKey & InNamespace,const FString & InSource,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,TArray<FLocKey> & OutKeys) const
```

AST · строки 1543–1555

```
1545 Вызывает checkf(Manifest.IsValid(), TEXT("Attempted to find a key for a legacy translation, but no manifest has been loaded!"))
1547 Объявляет — TSharedPtr<FInternationalizationArchive> NativeArchive;
1548 Если (!NativeCulture.IsEmpty() && InCulture != NativeCulture)
1550   Записывает в NativeArchive значение Archives.FindRef(NativeCulture)
1551   Вызывает checkf(NativeArchive.IsValid(), TEXT("Attempted to find a key for a legacy translation, but no valid archive could be found for '%s'!"), *NativeCulture)
1554 Возвращает FindKeysForLegacyTranslation(Manifest.ToSharedRef(), NativeArchive, InNamespace, InSource, InKeyMetadataObj, OutKeys)
```

<a id="sym-953265"></a>

## FLocTextHelper::FindKeysForLegacyTranslation

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1557 · function

```
bool FLocTextHelper::FindKeysForLegacyTranslation(const TSharedRef<const FInternationalizationManifest> & InManifest,const TSharedPtr<const FInternationalizationArchive> & InNativeArchive,const FLocKey & InNamespace,const FString & InSource,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,TArray<FLocKey> & OutKeys)
```

AST · строки 1557–1613

```
1559 Объявляет — FString RealSourceText = InSource;
1562 Если (InNativeArchive.IsValid())
1565   Цикл — for (FArchiveEntryByStringContainer::TConstIterator It = InNativeArchive->GetEntriesBySourceTextIterator(); It; ++It)
1567     Объявляет — const TSharedRef<FArchiveEntry>& ArchiveEntry = It.Value();
1568     Если (ArchiveEntry->Namespace == InNamespace && ArchiveEntry->Translation.Text.Equals(InSource, ESearchCase::CaseSensitive))
1570       Если (!ArchiveEntry->KeyMetadataObj.IsValid() && !InKeyMetadataObj.IsValid())
1572         Записывает в RealSourceText значение ArchiveEntry->Source.Text
1573         Выходит из ближайшего цикла или switch — break;
1575       Иначе
1575         Если ((InKeyMetadataObj.IsValid() != ArchiveEntry->KeyMetadataObj.IsValid()))
1578           Если ((InKeyMetadataObj.IsValid() && InKeyMetadataObj->Values.Num() == 0) || (ArchiveEntry->KeyMetadataObj.IsValid() && ArchiveEntry->KeyMetadataObj->Values.Num() == 0))
1580             Записывает в RealSourceText значение ArchiveEntry->Source.Text
1581             Выходит из ближайшего цикла или switch — break;
1584         Иначе
1584           Если (*ArchiveEntry->KeyMetadataObj == *InKeyMetadataObj)
1586             Записывает в RealSourceText значение ArchiveEntry->Source.Text
1587             Выходит из ближайшего цикла или switch — break;
1593 Объявляет — bool bFoundKeys = false;
1595 Объявляет — TSharedPtr<FManifestEntry> ManifestEntry = InManifest->FindEntryBySource(InNamespace, FLocItem(RealSourceText));
1596 Если (ManifestEntry.IsValid())
1598   Перебор — for (const FManifestContext& Context : ManifestEntry->Contexts)
1600     Если (Context.KeyMetadataObj.IsValid() != InKeyMetadataObj.IsValid())
1602       Переходит к следующей итерации — continue;
1604     Иначе
1604       Если ((!Context.KeyMetadataObj.IsValid() && !InKeyMetadataObj.IsValid()) || (*Context.KeyMetadataObj == *InKeyMetadataObj))
1606         Вызывает OutKeys.AddUnique(Context.Key)
1607         Записывает в bFoundKeys значение true
1612 Возвращает bFoundKeys
```

<a id="sym-953266"></a>

## FLocTextHelper::LoadManifestImpl

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1615 · function

```
TSharedPtr<FInternationalizationManifest> FLocTextHelper::LoadManifestImpl(const FString & InManifestFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 1615–1704

```
1617 Объявляет — TSharedRef<FInternationalizationManifest> LocalManifest = MakeShared<FInternationalizationManifest>();
1619 Объявляет — auto LoadSingleManifest = [this, &LocalManifest, &OutError](const FString& InManifestFilePathToLoad, const FName InPlatformName) -> bool { bool bLoaded = false; if (LocFileNotifies.IsValid()) { LocFileNotifies->PreFileRead(InManifestFilePathToLoad); } if (FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile(InManifestFilePathToLoad, LocalManifest, InPlatformName)) { bLoaded = true; } else if (OutError) { *OutError = FText::Format(LOCTEXT("Error_LoadManifest_DeserializeFile", "Failed to deserialize manifest '{0}'."), FText::FromString(InManifestFilePathToLoad)); } if (LocFileNotifies.IsValid()) { LocFileNotifies->PostFileRead(InManifestFilePathToLoad); } return bLoaded; };
1646 Если (EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Load))
1648   Объявляет — const bool bExists = FPaths::FileExists(InManifestFilePath);
1650   Если (bExists)
1652     Объявляет — bool bLoadedAll = true;
1653     Обновляет bLoadedAll операцией &= с LoadSingleManifest(InManifestFilePath, FName())
1657     Объявляет — const FString PlatformManifestName = FPaths::GetCleanFilename(InManifestFilePath);
1658     Объявляет — const FString PlatformLocalizationPath = FPaths::GetPath(InManifestFilePath) / FPaths::GetPlatformLocalizationFolderName();
1659     Вызывает IFileManager::Get().IterateDirectory(*PlatformLocalizationPath, [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { const FString PlatformManifestFilePath = FilenameOrDirectory / PlatformManifestName; if (FPaths::FileExists(PlatformManifestFilePath)) { const FString SplitPlatformName = FPaths::GetCleanFilename(FilenameOrDirectory); bLoadedAll &= LoadSingleManifest(PlatformManifestFilePath, *SplitPlatformName); } } return true; })
1674     Если (bLoadedAll)
1676       Возвращает LocalManifest
1678     Иначе
1681       Возвращает nullptr
1687 Если (EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Create))
1689   Возвращает LocalManifest
1692 Если (OutError)
1694   Если (!EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Load))
1696     Записывает в *OutError значение LOCTEXT("Error_LoadManifest_CallerDidNotSpecifyLoadOrCreate", "Caller did not specify either Load or Create.")
1698   Иначе
1700     Записывает в *OutError значение FText::Format(LOCTEXT("Error_LoadManifest_MissingManifest", "Manifest '{0}' does not exist."), FText::FromString(InManifestFilePath))
1703 Возвращает nullptr
```

<a id="sym-953267"></a>

## FLocTextHelper::LoadManifestImpl::__anona0601c500d02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1620 · function

```
bool FLocTextHelper::LoadManifestImpl::__anona0601c500d02(const FString& InManifestFilePathToLoad, const FName InPlatformName)
```

Лямбда AST · строки 1620–1643

```
1619 Захват лямбды — [this, &LocalManifest, &OutError]
1621 Объявляет — bool bLoaded = false;
1623 Если (LocFileNotifies.IsValid())
1625   Вызывает LocFileNotifies->PreFileRead(InManifestFilePathToLoad)
1628 Если (FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile(InManifestFilePathToLoad, LocalManifest, InPlatformName))
1630   Записывает в bLoaded значение true
1632 Иначе
1632   Если (OutError)
1634     Записывает в *OutError значение FText::Format(LOCTEXT("Error_LoadManifest_DeserializeFile", "Failed to deserialize manifest '{0}'."), FText::FromString(InManifestFilePathToLoad))
1637 Если (LocFileNotifies.IsValid())
1639   Вызывает LocFileNotifies->PostFileRead(InManifestFilePathToLoad)
1642 Возвращает bLoaded
```

<a id="sym-953268"></a>

## FLocTextHelper::LoadManifestImpl::__anona0601c500e02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1660 · function

```
bool FLocTextHelper::LoadManifestImpl::__anona0601c500e02(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1660–1671

```
1659 Захват лямбды — [&]
1661 Если (bIsDirectory)
1663   Объявляет — const FString PlatformManifestFilePath = FilenameOrDirectory / PlatformManifestName;
1664   Если (FPaths::FileExists(PlatformManifestFilePath))
1666     Объявляет — const FString SplitPlatformName = FPaths::GetCleanFilename(FilenameOrDirectory);
1667     Обновляет bLoadedAll операцией &= с LoadSingleManifest(PlatformManifestFilePath, *SplitPlatformName)
1670 Возвращает true
```

<a id="sym-953269"></a>

## FLocTextHelper::SaveManifestImpl

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1706 · function

```
bool FLocTextHelper::SaveManifestImpl(const TSharedRef<const FInternationalizationManifest> & InManifest,const FString & InManifestFilePath,FText * OutError) const
```

AST · строки 1706–1784

```
1708 Объявляет — auto SaveSingleManifest = [this, &OutError](const TSharedRef<const FInternationalizationManifest>& InManifestToSave, const FString& InManifestFilePathToSave) -> bool { const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InManifestFilePathToSave, [&InManifestToSave](const FString& Filename) { return FJsonInternationalizationManifestSerializer::SerializeManifestToFile(InManifestToSave, Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies); if (!bSaved && OutError) { *OutError = FText::Format(LOCTEXT("Error_SaveManifest_SerializeFile", "Failed to serialize manifest '{0}'."), FText::FromString(InManifestFilePathToSave)); } return bSaved; };
1724 Объявляет — bool bSavedAll = true;
1725 Если (ShouldSplitPlatformData())
1727   Объявляет — const FString PlatformManifestName = FPaths::GetCleanFilename(InManifestFilePath);
1728   Объявляет — const FString PlatformLocalizationPath = FPaths::GetPath(InManifestFilePath) / FPaths::GetPlatformLocalizationFolderName();
1731   Объявляет — TSharedRef<FInternationalizationManifest> PlatformAgnosticManifest = MakeShared<FInternationalizationManifest>();
1732   Объявляет — TMap<FName, TSharedRef<FInternationalizationManifest>> PerPlatformManifests;
1735   Перебор — for (const FString& SplitPlatformName : GetPlatformsToSplit())
1737     Вызывает PerPlatformManifests.Add(*SplitPlatformName, MakeShared<FInternationalizationManifest>())
1741   Цикл — for (FManifestEntryByStringContainer::TConstIterator It(InManifest->GetEntriesBySourceTextIterator()); It; ++It)
1743     Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = It.Value();
1744     Перебор — for (const FManifestContext& Context : ManifestEntry->Contexts)
1746       Объявляет — TSharedPtr<FInternationalizationManifest> ManifestToUpdate = PlatformAgnosticManifest;
1747       Если (!Context.PlatformName.IsNone())
1749         Если (TSharedRef<FInternationalizationManifest>* PerPlatformManifest = PerPlatformManifests.Find(Context.PlatformName))
1751           Записывает в ManifestToUpdate значение *PerPlatformManifest
1754       Вызывает check(ManifestToUpdate.IsValid())
1756       Если (!ManifestToUpdate->AddSource(ManifestEntry->Namespace, ManifestEntry->Source, Context))
1758         Вызывает UE_LOGFMT(LogLocTextHelper, Error, "Failed to add text for namespace '{locNamespace}' and key '{locKey}'{locKeyMetaData} with source '{text}'{textMetaData}{forPlatform}.", ("locNamespace", *ManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("locKeyMetaData", (Context.KeyMetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(Context.KeyMetadataObj)) : TEXT(""))), ("text", *ManifestEntry->Source.Text), ("textMetaData", (ManifestEntry->Source.MetadataObj ? *FString::Printf(TEXT(" (meta-data \"%s\")"), *FJsonInternationalizationMetaDataSerializer::MetadataToString(ManifestEntry->Source.MetadataObj)) : TEXT(""))), ("forPlatform", (Context.PlatformName.IsNone() ? TEXT("") : *FString::Printf(TEXT(" for platform \"%s\""), *Context.PlatformName.ToString()))), ("id", LocTextHelper::LocalizationLogIdentifier) )
1772   Обновляет bSavedAll операцией &= с SaveSingleManifest(PlatformAgnosticManifest, InManifestFilePath)
1773   Перебор — for (const auto& PerPlatformManifestPair : PerPlatformManifests)
1775     Объявляет — const FString PlatformManifestFilePath = PlatformLocalizationPath / PerPlatformManifestPair.Key.ToString() / PlatformManifestName;
1776     Обновляет bSavedAll операцией &= с SaveSingleManifest(PerPlatformManifestPair.Value, PlatformManifestFilePath)
1779 Иначе
1781   Обновляет bSavedAll операцией &= с SaveSingleManifest(InManifest, InManifestFilePath)
1783 Возвращает bSavedAll
```

<a id="sym-953270"></a>

## FLocTextHelper::SaveManifestImpl::__anona0601c500f02

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1709 · function

```
bool FLocTextHelper::SaveManifestImpl::__anona0601c500f02(const TSharedRef<const FInternationalizationManifest>& InManifestToSave, const FString& InManifestFilePathToSave)
```

Лямбда AST · строки 1709–1722

```
1708 Захват лямбды — [this, &OutError]
1710 Объявляет — const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InManifestFilePathToSave, [&InManifestToSave](const FString& Filename) { return FJsonInternationalizationManifestSerializer::SerializeManifestToFile(InManifestToSave, Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies);
1716 Если (!bSaved && OutError)
1718   Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveManifest_SerializeFile", "Failed to serialize manifest '{0}'."), FText::FromString(InManifestFilePathToSave))
1721 Возвращает bSaved
```

<a id="sym-953271"></a>

## FLocTextHelper::SaveManifestImpl::__anona0601c500f02::__anona0601c501002

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1712 · function

```
FLocTextHelper::SaveManifestImpl::__anona0601c500f02::__anona0601c501002(const FString& Filename)
```

Лямбда AST · строки 1712–1714

```
1711 Захват лямбды — [&InManifestToSave]
1713 Возвращает FJsonInternationalizationManifestSerializer::SerializeManifestToFile(InManifestToSave, Filename)
```

<a id="sym-953272"></a>

## FLocTextHelper::LoadArchiveImpl

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1786 · function

```
TSharedPtr<FInternationalizationArchive> FLocTextHelper::LoadArchiveImpl(const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

AST · строки 1786–1885

```
1788 Объявляет — TSharedRef<FInternationalizationArchive> LocalArchive = MakeShared<FInternationalizationArchive>();
1790 Объявляет — auto LoadSingleArchive = [this, &LocalArchive, &OutError](const FString& InArchiveFilePathToLoad) -> bool { bool bLoaded = false; if (LocFileNotifies.IsValid()) { LocFileNotifies->PreFileRead(InArchiveFilePathToLoad); } TSharedPtr<FInternationalizationArchive> NativeArchive; if (!NativeCulture.IsEmpty()) { NativeArchive = Archives.FindRef(NativeCulture); } if (FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile(InArchiveFilePathToLoad, LocalArchive, Manifest, NativeArchive)) { bLoaded = true; } else { if (OutError) { *OutError = FText::Format(LOCTEXT("Error_LoadArchive_DeserializeFile", "Failed to deserialize archive '{0}'."), FText::FromString(InArchiveFilePathToLoad)); } } if (LocFileNotifies.IsValid()) { LocFileNotifies->PostFileRead(InArchiveFilePathToLoad); } return bLoaded; };
1826 Если (EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Load))
1828   Объявляет — const bool bExists = FPaths::FileExists(InArchiveFilePath);
1830   Если (bExists)
1832     Объявляет — bool bLoadedAll = true;
1833     Обновляет bLoadedAll операцией &= с LoadSingleArchive(InArchiveFilePath)
1837     Объявляет — const FString ArchiveCultureFilePath = FPaths::GetPath(InArchiveFilePath);
1838     Объявляет — const FString PlatformArchiveName = FPaths::GetCleanFilename(InArchiveFilePath);
1839     Объявляет — const FString PlatformArchiveCulture = FPaths::GetCleanFilename(ArchiveCultureFilePath);
1840     Объявляет — const FString PlatformLocalizationPath = FPaths::GetPath(ArchiveCultureFilePath) / FPaths::GetPlatformLocalizationFolderName();
1841     Вызывает IFileManager::Get().IterateDirectory(*PlatformLocalizationPath, [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { const FString PlatformArchiveFilePath = FilenameOrDirectory / PlatformArchiveCulture / PlatformArchiveName; if (FPaths::FileExists(PlatformArchiveFilePath)) { bLoadedAll &= LoadSingleArchive(PlatformArchiveFilePath); } } return true; })
1854     Если (bLoadedAll)
1856       Возвращает LocalArchive
1858     Иначе
1861       Возвращает nullptr
1867 Если (EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Create))
1869   Возвращает LocalArchive
1872 Если (OutError)
1874   Если (!EnumHasAnyFlags(InLoadFlags, ELocTextHelperLoadFlags::Load))
1876     Записывает в *OutError значение LOCTEXT("Error_LoadManifest_CallerDidNotSpecifyLoadOrCreate", "Caller did not specify either Load or Create.")
1878   Иначе
1880     Записывает в *OutError значение FText::Format(LOCTEXT("Error_LoadArchive_MissingArchive", "Archive '{0}' does not exist."), FText::FromString(InArchiveFilePath))
1884 Возвращает nullptr
```

<a id="sym-953273"></a>

## FLocTextHelper::LoadArchiveImpl::__anona0601c501102

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1791 · function

```
bool FLocTextHelper::LoadArchiveImpl::__anona0601c501102(const FString& InArchiveFilePathToLoad)
```

Лямбда AST · строки 1791–1823

```
1790 Захват лямбды — [this, &LocalArchive, &OutError]
1792 Объявляет — bool bLoaded = false;
1794 Если (LocFileNotifies.IsValid())
1796   Вызывает LocFileNotifies->PreFileRead(InArchiveFilePathToLoad)
1799 Объявляет — TSharedPtr<FInternationalizationArchive> NativeArchive;
1800 Если (!NativeCulture.IsEmpty())
1802   Записывает в NativeArchive значение Archives.FindRef(NativeCulture)
1805 Если (FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile(InArchiveFilePathToLoad, LocalArchive, Manifest, NativeArchive))
1807   Записывает в bLoaded значение true
1809 Иначе
1811   Если (OutError)
1813     Записывает в *OutError значение FText::Format(LOCTEXT("Error_LoadArchive_DeserializeFile", "Failed to deserialize archive '{0}'."), FText::FromString(InArchiveFilePathToLoad))
1817 Если (LocFileNotifies.IsValid())
1819   Вызывает LocFileNotifies->PostFileRead(InArchiveFilePathToLoad)
1822 Возвращает bLoaded
```

<a id="sym-953274"></a>

## FLocTextHelper::LoadArchiveImpl::__anona0601c501202

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1842 · function

```
bool FLocTextHelper::LoadArchiveImpl::__anona0601c501202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1842–1852

```
1841 Захват лямбды — [&]
1843 Если (bIsDirectory)
1845   Объявляет — const FString PlatformArchiveFilePath = FilenameOrDirectory / PlatformArchiveCulture / PlatformArchiveName;
1846   Если (FPaths::FileExists(PlatformArchiveFilePath))
1848     Обновляет bLoadedAll операцией &= с LoadSingleArchive(PlatformArchiveFilePath)
1851 Возвращает true
```

<a id="sym-953275"></a>

## FLocTextHelper::SaveArchiveImpl

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1887 · function

```
bool FLocTextHelper::SaveArchiveImpl(const TSharedRef<const FInternationalizationArchive> & InArchive,const FString & InArchiveFilePath,FText * OutError) const
```

AST · строки 1887–1962

```
1889 Объявляет — auto SaveSingleArchive = [this, &OutError](const TSharedRef<const FInternationalizationArchive>& InArchiveToSave, const FString& InArchiveFilePathToSave) -> bool { const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InArchiveFilePathToSave, [&InArchiveToSave](const FString& Filename) { return FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile(InArchiveToSave, Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies); if (!bSaved && OutError) { *OutError = FText::Format(LOCTEXT("Error_SaveArchive_SerializeFile", "Failed to serialize archive '{0}'."), FText::FromString(InArchiveFilePathToSave)); } return bSaved; };
1905 Объявляет — bool bSavedAll = true;
1906 Если (ShouldSplitPlatformData())
1908   Объявляет — const FString ArchiveCultureFilePath = FPaths::GetPath(InArchiveFilePath);
1909   Объявляет — const FString PlatformArchiveName = FPaths::GetCleanFilename(InArchiveFilePath);
1910   Объявляет — const FString PlatformArchiveCulture = FPaths::GetCleanFilename(ArchiveCultureFilePath);
1911   Объявляет — const FString PlatformLocalizationPath = FPaths::GetPath(ArchiveCultureFilePath) / FPaths::GetPlatformLocalizationFolderName();
1914   Объявляет — TSharedRef<FInternationalizationArchive> PlatformAgnosticArchive = MakeShared<FInternationalizationArchive>();
1915   Объявляет — TMap<FName, TSharedRef<FInternationalizationArchive>> PerPlatformArchives;
1918   Перебор — for (const FString& SplitPlatformName : GetPlatformsToSplit())
1920     Вызывает PerPlatformArchives.Add(*SplitPlatformName, MakeShared<FInternationalizationArchive>())
1924   Вызывает EnumerateSourceTexts([&InArchive, &PlatformAgnosticArchive, &PerPlatformArchives](TSharedRef<FManifestEntry> InManifestEntry) -> bool { for (const FManifestContext& Context : InManifestEntry->Contexts) { TSharedPtr<FInternationalizationArchive> ArchiveToUpdate = PlatformAgnosticArchive; if (!Context.PlatformName.IsNone()) { if (TSharedRef<FInternationalizationArchive>* PerPlatformArchive = PerPlatformArchives.Find(Context.PlatformName)) { ArchiveToUpdate = *PerPlatformArchive; } } check(ArchiveToUpdate.IsValid()); // Keep any translation for the source text TSharedPtr<FArchiveEntry> ArchiveEntry = InArchive->FindEntryByKey(InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj); if (ArchiveEntry.IsValid()) { ArchiveToUpdate->AddEntry(ArchiveEntry.ToSharedRef()); } } return true; // continue enumeration }, true)
1950   Обновляет bSavedAll операцией &= с SaveSingleArchive(PlatformAgnosticArchive, InArchiveFilePath)
1951   Перебор — for (const auto& PerPlatformArchivePair : PerPlatformArchives)
1953     Объявляет — const FString PlatformArchiveFilePath = PlatformLocalizationPath / PerPlatformArchivePair.Key.ToString() / PlatformArchiveCulture / PlatformArchiveName;
1954     Обновляет bSavedAll операцией &= с SaveSingleArchive(PerPlatformArchivePair.Value, PlatformArchiveFilePath)
1957 Иначе
1959   Обновляет bSavedAll операцией &= с SaveSingleArchive(InArchive, InArchiveFilePath)
1961 Возвращает bSavedAll
```

<a id="sym-953276"></a>

## FLocTextHelper::SaveArchiveImpl::__anona0601c501302

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1890 · function

```
bool FLocTextHelper::SaveArchiveImpl::__anona0601c501302(const TSharedRef<const FInternationalizationArchive>& InArchiveToSave, const FString& InArchiveFilePathToSave)
```

Лямбда AST · строки 1890–1903

```
1889 Захват лямбды — [this, &OutError]
1891 Объявляет — const bool bSaved = UE::Localization::FileUtil::WriteFileIfModified(InArchiveFilePathToSave, [&InArchiveToSave](const FString& Filename) { return FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile(InArchiveToSave, Filename); }, &UE::Localization::FileUtil::TextHash, LocFileNotifies);
1897 Если (!bSaved && OutError)
1899   Записывает в *OutError значение FText::Format(LOCTEXT("Error_SaveArchive_SerializeFile", "Failed to serialize archive '{0}'."), FText::FromString(InArchiveFilePathToSave))
1902 Возвращает bSaved
```

<a id="sym-953277"></a>

## FLocTextHelper::SaveArchiveImpl::__anona0601c501302::__anona0601c501402

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1893 · function

```
FLocTextHelper::SaveArchiveImpl::__anona0601c501302::__anona0601c501402(const FString& Filename)
```

Лямбда AST · строки 1893–1895

```
1892 Захват лямбды — [&InArchiveToSave]
1894 Возвращает FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile(InArchiveToSave, Filename)
```

<a id="sym-953278"></a>

## FLocTextHelper::SaveArchiveImpl::__anona0601c501502

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1925 · function

```
bool FLocTextHelper::SaveArchiveImpl::__anona0601c501502(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 1925–1947

```
1924 Захват лямбды — [&InArchive, &PlatformAgnosticArchive, &PerPlatformArchives]
1926 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
1928   Объявляет — TSharedPtr<FInternationalizationArchive> ArchiveToUpdate = PlatformAgnosticArchive;
1929   Если (!Context.PlatformName.IsNone())
1931     Если (TSharedRef<FInternationalizationArchive>* PerPlatformArchive = PerPlatformArchives.Find(Context.PlatformName))
1933       Записывает в ArchiveToUpdate значение *PerPlatformArchive
1936   Вызывает check(ArchiveToUpdate.IsValid())
1939   Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = InArchive->FindEntryByKey(InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj);
1940   Если (ArchiveEntry.IsValid())
1942     Вызывает ArchiveToUpdate->AddEntry(ArchiveEntry.ToSharedRef())
1946 Возвращает true
```

<a id="sym-953279"></a>

## FLocTextHelper::FindTranslationImpl

Source/Developer/Localization/Private/LocTextHelper.cpp, строка 1964 · function

```
TSharedPtr<FArchiveEntry> FLocTextHelper::FindTranslationImpl(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj) const
```

AST · строки 1964–1969

```
1966 Объявляет — TSharedPtr<FInternationalizationArchive> Archive = Archives.FindRef(InCulture);
1967 Вызывает checkf(Archive.IsValid(), TEXT("Attempted to find a translation, but no valid archive could be found for '%s'!"), *InCulture)
1968 Возвращает Archive->FindEntryByKey(InNamespace, InKey, InKeyMetadataObj)
```

<a id="sym-953280"></a>

## FLocTextHelperTest::RunTest

Source/Developer/Localization/Private/LocTextHelperTests.cpp, строка 29 · function

```
bool FLocTextHelperTest::RunTest(const FString & Parameters)
```

AST · строки 29–195

```
31 Объявляет — const int32 NumTestEntries = 100;
33 Объявляет — const FString TestingPath = FPaths::GameAgnosticSavedDir() / TEXT("LocTextHelperTest_") + FGuid::NewGuid().ToString();
35 Объявляет — TArray<FString> ForeignCultures;
36 Вызывает ForeignCultures.Add(TEXT("fr"))
37 Вызывает ForeignCultures.Add(TEXT("de"))
39 Объявляет — FLocTextHelper LocTestHelper(TestingPath, TEXT("Test.manifest"), TEXT("Test.archive"), TEXT("en"), ForeignCultures, nullptr);
40 Вызывает LocTestHelper.LoadAll(ELocTextHelperLoadFlags::Create)
42 Объявляет — TArray<FLocTextHelperTestSourceEntry> TestSources;
43 Вызывает TestSources.Reserve(NumTestEntries)
45 Объявляет — TArray<FLocTextHelperTestTranslationEntry> EnglishTranslations;
46 Вызывает EnglishTranslations.Reserve(NumTestEntries)
48 Объявляет — TArray<FLocTextHelperTestTranslationEntry> FrenchTranslations;
49 Вызывает FrenchTranslations.Reserve(NumTestEntries)
51 Объявляет — TArray<FLocTextHelperTestTranslationEntry> GermanTranslations;
52 Вызывает GermanTranslations.Reserve(NumTestEntries)
55 Цикл — for (int32 Index = 0; Index < NumTestEntries; ++Index)
57   Объявляет — FLocTextHelperTestSourceEntry& TestSourceEntry = TestSources[TestSources.AddDefaulted()];
58   Записывает в TestSourceEntry.Namespace значение TEXT("Test")
59   Записывает в TestSourceEntry.Key значение FString::Printf(TEXT("Test_%d"), Index + 1)
60   Записывает в TestSourceEntry.SourceText значение FString::Printf(TEXT("Source Text %d"), Index + 1)
62   Объявляет — FLocTextHelperTestTranslationEntry& TestEnglishEntry = EnglishTranslations[EnglishTranslations.AddDefaulted()];
63   Записывает в TestEnglishEntry.Namespace значение TestSourceEntry.Namespace
64   Записывает в TestEnglishEntry.Key значение TestSourceEntry.Key
65   Записывает в TestEnglishEntry.SourceText значение TestSourceEntry.SourceText
66   Записывает в TestEnglishEntry.TranslationText значение FString::Printf(TEXT("English Text %d"), Index + 1)
68   Объявляет — FLocTextHelperTestTranslationEntry& TestFrenchEntry = FrenchTranslations[FrenchTranslations.AddDefaulted()];
69   Записывает в TestFrenchEntry.Namespace значение TestSourceEntry.Namespace
70   Записывает в TestFrenchEntry.Key значение TestSourceEntry.Key
71   Записывает в TestFrenchEntry.SourceText значение TestEnglishEntry.TranslationText
72   Записывает в TestFrenchEntry.TranslationText значение FString::Printf(TEXT("French Text %d"), Index + 1)
74   Объявляет — FLocTextHelperTestTranslationEntry& TestGermanEntry = GermanTranslations[GermanTranslations.AddDefaulted()];
75   Записывает в TestGermanEntry.Namespace значение TestSourceEntry.Namespace
76   Записывает в TestGermanEntry.Key значение TestSourceEntry.Key
77   Записывает в TestGermanEntry.SourceText значение TestEnglishEntry.TranslationText
78   Записывает в TestGermanEntry.TranslationText значение FString::Printf(TEXT("German Text %d"), Index + 1)
82 Цикл — for (int32 Index = 0; Index < NumTestEntries; ++Index)
85   Объявляет — const FLocTextHelperTestSourceEntry& TestSource = TestSources[Index];
87   Объявляет — FManifestContext Ctx;
88   Записывает в Ctx.Key значение TestSource.Key
89   Вызывает LocTestHelper.AddSourceText(TestSource.Namespace, FLocItem(TestSource.SourceText), Ctx)
93   Объявляет — FLocTextHelperTestTranslationEntry& TestEnglishEntry = EnglishTranslations[Index];
94   Вызывает LocTestHelper.AddTranslation(TEXT("en"), TestEnglishEntry.Namespace, TestEnglishEntry.Key, nullptr, FLocItem(TestEnglishEntry.SourceText), FLocItem(TestEnglishEntry.TranslationText), false)
98   Объявляет — FLocTextHelperTestTranslationEntry& TestFrenchEntry = FrenchTranslations[Index];
99   Вызывает LocTestHelper.AddTranslation(TEXT("fr"), TestFrenchEntry.Namespace, TestFrenchEntry.Key, nullptr, FLocItem(TestFrenchEntry.SourceText), FLocItem(TestFrenchEntry.TranslationText), false)
103   Объявляет — FLocTextHelperTestTranslationEntry& TestGermanEntry = GermanTranslations[Index];
104   Вызывает LocTestHelper.AddTranslation(TEXT("de"), TestGermanEntry.Namespace, TestGermanEntry.Key, nullptr, FLocItem(TestGermanEntry.SourceText), FLocItem(TestGermanEntry.TranslationText), false)
109 Цикл — for (int32 Index = 0; Index < NumTestEntries; ++Index)
111   Объявляет — const FLocTextHelperTestSourceEntry& TestSourceEntry = TestSources[Index];
112   Объявляет — const FLocTextHelperTestTranslationEntry& TestEnglishEntry = EnglishTranslations[Index];
113   Объявляет — const FLocTextHelperTestTranslationEntry& TestFrenchEntry = FrenchTranslations[Index];
114   Объявляет — const FLocTextHelperTestTranslationEntry& TestGermanEntry = GermanTranslations[Index];
117   Объявляет — TSharedPtr<FManifestEntry> ManifestEntry = LocTestHelper.FindSourceText(TestSourceEntry.Namespace, TestSourceEntry.Key, &TestSourceEntry.SourceText);
118   Если (!ManifestEntry.IsValid())
120     Вызывает AddError(FString::Printf(TEXT("Failed to find expected source text: '%s', '%s', '%s'."), *TestSourceEntry.Namespace, *TestSourceEntry.Key, *TestSourceEntry.SourceText))
124   Объявляет — auto TestTranslationLookup = [this, &LocTestHelper](const FString& InCultureName, const FLocTextHelperTestSourceEntry& InSourceEntry, const FLocTextHelperTestTranslationEntry& InTranslationEntry) { TSharedPtr<FArchiveEntry> FoundArchiveEntry = LocTestHelper.FindTranslation(InCultureName, InTranslationEntry.Namespace, InTranslationEntry.Key, nullptr); if (!FoundArchiveEntry.IsValid() || !FoundArchiveEntry->Translation.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("Failed to find expected translation for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText)); } FoundArchiveEntry = LocTestHelper.FindTranslation(InCultureName, InSourceEntry.Namespace, InSourceEntry.Key, nullptr); if (!FoundArchiveEntry.IsValid() || !FoundArchiveEntry->Translation.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("Failed to find expected translation for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InSourceEntry.Namespace, *InSourceEntry.Key, *InSourceEntry.SourceText, *InTranslationEntry.TranslationText)); } FLocItem FoundSourceText; FLocItem FoundTranslationText; LocTestHelper.GetExportText(InCultureName, InTranslationEntry.Namespace, InTranslationEntry.Key, nullptr, ELocTextExportSourceMethod::NativeText, FLocItem(InTranslationEntry.SourceText), FoundSourceText, FoundTranslationText); if (!FoundTranslationText.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive) && !FoundSourceText.Text.Equals(InTranslationEntry.SourceText, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("Failed to find expected export text for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText)); } LocTestHelper.GetExportText(InCultureName, InSourceEntry.Namespace, InSourceEntry.Key, nullptr, ELocTextExportSourceMethod::NativeText, FLocItem(InSourceEntry.SourceText), FoundSourceText, FoundTranslationText); if (!FoundTranslationText.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive) && !FoundSourceText.Text.Equals(InSourceEntry.SourceText, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("Failed to find expected export text for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText)); } };
153   Вызывает TestTranslationLookup(TEXT("en"), TestSourceEntry, TestEnglishEntry)
154   Вызывает TestTranslationLookup(TEXT("fr"), TestSourceEntry, TestFrenchEntry)
155   Вызывает TestTranslationLookup(TEXT("de"), TestSourceEntry, TestGermanEntry)
160 Объявляет — int32 EnumeratedCount = 0;
161 Вызывает LocTestHelper.EnumerateSourceTexts([&EnumeratedCount](TSharedRef<FManifestEntry> InManifestEntry) -> bool { ++EnumeratedCount; return true; }, true)
167 Если (NumTestEntries != EnumeratedCount)
169   Вызывает AddError(FString::Printf(TEXT("Failed to enumerate the expected number of source texts. Expected: %d. Actual: %d."), NumTestEntries, EnumeratedCount))
173 Объявляет — auto TestTranslationEnumeration = [this, &LocTestHelper, &NumTestEntries](const FString& InCultureName) { int32 EnumeratedCount = 0; LocTestHelper.EnumerateTranslations(InCultureName, [&EnumeratedCount](TSharedRef<FArchiveEntry> InArchiveEntry) -> bool { ++EnumeratedCount; return true; }, true); if (NumTestEntries != EnumeratedCount) //-V547 { AddError(FString::Printf(TEXT("Failed to enumerate the expected number of translations for '%s'. Expected: %d. Actual: %d."), *InCultureName, NumTestEntries, EnumeratedCount)); } };
188 Вызывает TestTranslationEnumeration(TEXT("en"))
189 Вызывает TestTranslationEnumeration(TEXT("fr"))
190 Вызывает TestTranslationEnumeration(TEXT("de"))
192 Вызывает IFileManager::Get().DeleteDirectory(*TestingPath, true, true)
194 Возвращает true
```

<a id="sym-953281"></a>

## FLocTextHelperTest::RunTest::__anon02ea06630102

Source/Developer/Localization/Private/LocTextHelperTests.cpp, строка 125 · function

```
FLocTextHelperTest::RunTest::__anon02ea06630102(const FString& InCultureName, const FLocTextHelperTestSourceEntry& InSourceEntry, const FLocTextHelperTestTranslationEntry& InTranslationEntry)
```

Лямбда AST · строки 125–151

```
124 Захват лямбды — [this, &LocTestHelper]
126 Объявляет — TSharedPtr<FArchiveEntry> FoundArchiveEntry = LocTestHelper.FindTranslation(InCultureName, InTranslationEntry.Namespace, InTranslationEntry.Key, nullptr);
127 Если (!FoundArchiveEntry.IsValid() || !FoundArchiveEntry->Translation.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive))
129   Вызывает AddError(FString::Printf(TEXT("Failed to find expected translation for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText))
132 Записывает в FoundArchiveEntry значение LocTestHelper.FindTranslation(InCultureName, InSourceEntry.Namespace, InSourceEntry.Key, nullptr)
133 Если (!FoundArchiveEntry.IsValid() || !FoundArchiveEntry->Translation.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive))
135   Вызывает AddError(FString::Printf(TEXT("Failed to find expected translation for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InSourceEntry.Namespace, *InSourceEntry.Key, *InSourceEntry.SourceText, *InTranslationEntry.TranslationText))
138 Объявляет — FLocItem FoundSourceText;
139 Объявляет — FLocItem FoundTranslationText;
140 Вызывает LocTestHelper.GetExportText(InCultureName, InTranslationEntry.Namespace, InTranslationEntry.Key, nullptr, ELocTextExportSourceMethod::NativeText, FLocItem(InTranslationEntry.SourceText), FoundSourceText, FoundTranslationText)
141 Если (!FoundTranslationText.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive) && !FoundSourceText.Text.Equals(InTranslationEntry.SourceText, ESearchCase::CaseSensitive))
143   Вызывает AddError(FString::Printf(TEXT("Failed to find expected export text for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText))
146 Вызывает LocTestHelper.GetExportText(InCultureName, InSourceEntry.Namespace, InSourceEntry.Key, nullptr, ELocTextExportSourceMethod::NativeText, FLocItem(InSourceEntry.SourceText), FoundSourceText, FoundTranslationText)
147 Если (!FoundTranslationText.Text.Equals(InTranslationEntry.TranslationText, ESearchCase::CaseSensitive) && !FoundSourceText.Text.Equals(InSourceEntry.SourceText, ESearchCase::CaseSensitive))
149   Вызывает AddError(FString::Printf(TEXT("Failed to find expected export text for '%s': '%s', '%s', '%s', '%s'."), *InCultureName, *InTranslationEntry.Namespace, *InTranslationEntry.Key, *InTranslationEntry.SourceText, *InTranslationEntry.TranslationText))
```

<a id="sym-953282"></a>

## FLocTextHelperTest::RunTest::__anon02ea06630202

Source/Developer/Localization/Private/LocTextHelperTests.cpp, строка 162 · function

```
bool FLocTextHelperTest::RunTest::__anon02ea06630202(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 162–165

```
161 Захват лямбды — [&EnumeratedCount]
163 Операция — ++EnumeratedCount
164 Возвращает true
```

<a id="sym-953283"></a>

## FLocTextHelperTest::RunTest::__anon02ea06630302

Source/Developer/Localization/Private/LocTextHelperTests.cpp, строка 174 · function

```
FLocTextHelperTest::RunTest::__anon02ea06630302(const FString& InCultureName)
```

Лямбда AST · строки 174–186

```
173 Захват лямбды — [this, &LocTestHelper, &NumTestEntries]
175 Объявляет — int32 EnumeratedCount = 0;
176 Вызывает LocTestHelper.EnumerateTranslations(InCultureName, [&EnumeratedCount](TSharedRef<FArchiveEntry> InArchiveEntry) -> bool { ++EnumeratedCount; return true; }, true)
182 Если (NumTestEntries != EnumeratedCount)
184   Вызывает AddError(FString::Printf(TEXT("Failed to enumerate the expected number of translations for '%s'. Expected: %d. Actual: %d."), *InCultureName, NumTestEntries, EnumeratedCount))
```

<a id="sym-953284"></a>

## FLocTextHelperTest::RunTest::__anon02ea06630302::__anon02ea06630402

Source/Developer/Localization/Private/LocTextHelperTests.cpp, строка 177 · function

```
bool FLocTextHelperTest::RunTest::__anon02ea06630302::__anon02ea06630402(TSharedRef<FArchiveEntry> InArchiveEntry)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [&EnumeratedCount]
178 Операция — ++EnumeratedCount
179 Возвращает true
```

<a id="sym-953285"></a>

## LocalizationConfigSCC::PreWriteFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 18 · function

```
void LocalizationConfigSCC::PreWriteFile(const FString & InFilename)
```

AST · строки 18–58

```
20 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InFilename);
22 Если (!FPaths::FileExists(AbsoluteFilename))
24   Завершает вызов без значения
28 Если (FLocalizationSourceControlSettings::IsSourceControlAvailable() && FLocalizationSourceControlSettings::IsSourceControlEnabled())
30   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
31   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
33   Если (SourceControlState.IsValid() && SourceControlState->IsDeleted())
36     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), AbsoluteFilename)
37     Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
40   Если (SourceControlState.IsValid())
42     Если (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut())
46     Иначе
46       Если (SourceControlState->CanCheckout())
48         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), AbsoluteFilename)
54 Если (IFileManager::Get().IsReadOnly(*AbsoluteFilename))
56   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*AbsoluteFilename, false)
```

<a id="sym-953286"></a>

## LocalizationConfigSCC::PostWriteFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 60 · function

```
void LocalizationConfigSCC::PostWriteFile(const FString & InFilename)
```

AST · строки 60–83

```
62 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InFilename);
64 Если (!FPaths::FileExists(AbsoluteFilename))
66   Завершает вызов без значения
70 Если (FLocalizationSourceControlSettings::IsSourceControlAvailable() && FLocalizationSourceControlSettings::IsSourceControlEnabled())
72   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
73   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
75   Если (SourceControlState.IsValid())
77     Если (!SourceControlState->IsSourceControlled() && SourceControlState->CanAdd())
79       Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), AbsoluteFilename)
```

<a id="sym-953287"></a>

## __anon336232830111::GetConfigDir

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 89 · function

```
FString __anon336232830111::GetConfigDir(const ULocalizationTarget * const Target)
```

AST · строки 89–92

```
91 Возвращает Target->IsMemberOfEngineTargetSet() ? FPaths::EngineConfigDir() : FPaths::ProjectConfigDir()
```

<a id="sym-953288"></a>

## __anon336232830111::GetContentDir

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 94 · function

```
FString __anon336232830111::GetContentDir(const ULocalizationTarget * const Target)
```

AST · строки 94–97

```
96 Возвращает Target->IsMemberOfEngineTargetSet() ? FPaths::EngineContentDir() : FPaths::ProjectContentDir()
```

<a id="sym-953289"></a>

## FLocalizationConfigurationScript::WriteWithSCC

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 100 · function

```
bool FLocalizationConfigurationScript::WriteWithSCC(const FString & InConfigFilename)
```

Возвращает результат LocalizationConfigurationScript::WriteConfigFileWithSCC с аргументами InConfigFilename, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает LocalizationConfigurationScript::WriteConfigFileWithSCC(InConfigFilename, *this)
```

<a id="sym-953290"></a>

## LocalizationConfigurationScript::MakePathRelativeForCommandletProcess

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 107 · function

```
FString LocalizationConfigurationScript::MakePathRelativeForCommandletProcess(const FString & Path,const bool IsUsingProjectFile)
```

AST · строки 107–116

```
109 Объявляет — FString Result = Path;
110 Объявляет — const FString ProjectDir = !IsUsingProjectFile ? FPaths::EngineDir() : FPaths::ProjectDir();
111 Если (!FPaths::MakePathRelativeTo(Result, *ProjectDir))
113   Записывает в Result значение FPaths::ConvertRelativePathToFull(Path)
115 Возвращает Result
```

<a id="sym-953291"></a>

## LocalizationConfigurationScript::GetConfigDirectory

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 118 · function

```
FString LocalizationConfigurationScript::GetConfigDirectory(const ULocalizationTarget * const Target)
```

AST · строки 118–121

```
120 Возвращает GetConfigDir(Target) / TEXT("Localization")
```

<a id="sym-953292"></a>

## LocalizationConfigurationScript::GetDataDirectory

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 123 · function

```
FString LocalizationConfigurationScript::GetDataDirectory(const ULocalizationTarget * const Target)
```

AST · строки 123–126

```
125 Возвращает GetContentDir(Target) / TEXT("Localization") / Target->Settings.Name
```

<a id="sym-953293"></a>

## LocalizationConfigurationScript::GetConfigPaths

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 128 · function

```
TArray<FString> LocalizationConfigurationScript::GetConfigPaths(const ULocalizationTarget * const Target)
```

AST · строки 128–140

```
130 Объявляет — TArray<FString> Result;
131 Вызывает Result.Add(GetGatherTextConfigPath(Target))
132 Вызывает Result.Add(GetImportTextConfigPath(Target))
133 Вызывает Result.Add(GetExportTextConfigPath(Target))
134 Вызывает Result.Add(GetImportDialogueScriptConfigPath(Target))
135 Вызывает Result.Add(GetExportDialogueScriptConfigPath(Target))
136 Вызывает Result.Add(GetImportDialogueConfigPath(Target))
137 Вызывает Result.Add(GetCompileTextConfigPath(Target))
138 Вызывает Result.Add(GetWordCountReportConfigPath(Target))
139 Возвращает Result
```

<a id="sym-953294"></a>

## LocalizationConfigurationScript::GenerateAllConfigFiles

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 142 · function

```
void LocalizationConfigurationScript::GenerateAllConfigFiles(const ULocalizationTarget * const Target)
```

AST · строки 142–152

```
144 Вызывает GenerateGatherTextConfigFile(Target).WriteWithSCC(GetGatherTextConfigPath(Target))
145 Вызывает GenerateImportTextConfigFile(Target).WriteWithSCC(GetImportTextConfigPath(Target))
146 Вызывает GenerateExportTextConfigFile(Target).WriteWithSCC(GetExportTextConfigPath(Target))
147 Вызывает GenerateImportDialogueScriptConfigFile(Target).WriteWithSCC(GetImportDialogueScriptConfigPath(Target))
148 Вызывает GenerateExportDialogueScriptConfigFile(Target).WriteWithSCC(GetExportDialogueScriptConfigPath(Target))
149 Вызывает GenerateImportDialogueConfigFile(Target).WriteWithSCC(GetImportDialogueConfigPath(Target))
150 Вызывает GenerateCompileTextConfigFile(Target).WriteWithSCC(GetCompileTextConfigPath(Target))
151 Вызывает GenerateWordCountReportConfigFile(Target).WriteWithSCC(GetWordCountReportConfigPath(Target))
```

<a id="sym-953295"></a>

## LocalizationConfigurationScript::GetOutputFilePaths

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 154 · function

```
TArray<FString> LocalizationConfigurationScript::GetOutputFilePaths(const ULocalizationTarget * const Target)
```

AST · строки 154–175

```
156 Объявляет — TArray<FString> Result;
159 Вызывает Result.Add(GetLocMetaPath(Target))
160 Вызывает Result.Add(GetManifestPath(Target))
161 Вызывает Result.Add(GetWordCountCSVPath(Target))
162 Вызывает Result.Add(GetConflictReportPath(Target))
163 Вызывает Result.Add(GetDataDirectory(Target))
166 Перебор — for (const FCultureStatistics& Culture : Target->Settings.SupportedCulturesStatistics)
168   Вызывает Result.Add(GetArchivePath(Target, Culture.CultureName))
169   Вызывает Result.Add(GetDefaultPOPath(Target, Culture.CultureName))
170   Вызывает Result.Add(GetDefaultDialogueScriptPath(Target, Culture.CultureName))
171   Вызывает Result.Add(GetLocResPath(Target, Culture.CultureName))
174 Возвращает Result
```

<a id="sym-953296"></a>

## LocalizationConfigurationScript::GetManifestFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 177 · function

```
FString LocalizationConfigurationScript::GetManifestFileName(const ULocalizationTarget * const Target)
```

AST · строки 177–180

```
179 Возвращает FString::Printf(TEXT("%s.manifest"), *Target->Settings.Name)
```

<a id="sym-953297"></a>

## LocalizationConfigurationScript::GetManifestPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 182 · function

```
FString LocalizationConfigurationScript::GetManifestPath(const ULocalizationTarget * const Target)
```

AST · строки 182–185

```
184 Возвращает GetDataDirectory(Target) / GetManifestFileName(Target)
```

<a id="sym-953298"></a>

## LocalizationConfigurationScript::GetArchiveFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 187 · function

```
FString LocalizationConfigurationScript::GetArchiveFileName(const ULocalizationTarget * const Target)
```

AST · строки 187–190

```
189 Возвращает FString::Printf(TEXT("%s.archive"), *Target->Settings.Name)
```

<a id="sym-953299"></a>

## LocalizationConfigurationScript::GetArchivePath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 192 · function

```
FString LocalizationConfigurationScript::GetArchivePath(const ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 192–195

```
194 Возвращает GetDataDirectory(Target) / CultureName / GetArchiveFileName(Target)
```

<a id="sym-953300"></a>

## LocalizationConfigurationScript::GetDefaultPOFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 197 · function

```
FString LocalizationConfigurationScript::GetDefaultPOFileName(const ULocalizationTarget * const Target)
```

AST · строки 197–200

```
199 Возвращает FString::Printf(TEXT("%s.po"), *Target->Settings.Name)
```

<a id="sym-953301"></a>

## LocalizationConfigurationScript::GetDefaultPOPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 202 · function

```
FString LocalizationConfigurationScript::GetDefaultPOPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 202–205

```
204 Возвращает GetDataDirectory(Target) / CultureName / GetDefaultPOFileName(Target)
```

<a id="sym-953302"></a>

## LocalizationConfigurationScript::GetDefaultDialogueScriptFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 207 · function

```
FString LocalizationConfigurationScript::GetDefaultDialogueScriptFileName(const ULocalizationTarget * const Target)
```

AST · строки 207–210

```
209 Возвращает FString::Printf(TEXT("%sDialogue.csv"), *Target->Settings.Name)
```

<a id="sym-953303"></a>

## LocalizationConfigurationScript::GetDefaultDialogueScriptPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 212 · function

```
FString LocalizationConfigurationScript::GetDefaultDialogueScriptPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 212–215

```
214 Возвращает GetDataDirectory(Target) / CultureName / GetDefaultDialogueScriptFileName(Target)
```

<a id="sym-953304"></a>

## LocalizationConfigurationScript::GetLocResFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 217 · function

```
FString LocalizationConfigurationScript::GetLocResFileName(const ULocalizationTarget * const Target)
```

AST · строки 217–220

```
219 Возвращает FString::Printf(TEXT("%s.locres"), *Target->Settings.Name)
```

<a id="sym-953305"></a>

## LocalizationConfigurationScript::GetLocResPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 222 · function

```
FString LocalizationConfigurationScript::GetLocResPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 222–225

```
224 Возвращает GetDataDirectory(Target) / CultureName / GetLocResFileName(Target)
```

<a id="sym-953306"></a>

## LocalizationConfigurationScript::GetLocMetaFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 227 · function

```
FString LocalizationConfigurationScript::GetLocMetaFileName(const ULocalizationTarget * const Target)
```

AST · строки 227–230

```
229 Возвращает FString::Printf(TEXT("%s.locmeta"), *Target->Settings.Name)
```

<a id="sym-953307"></a>

## LocalizationConfigurationScript::GetLocMetaPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 232 · function

```
FString LocalizationConfigurationScript::GetLocMetaPath(const ULocalizationTarget * const Target)
```

AST · строки 232–235

```
234 Возвращает GetDataDirectory(Target) / GetLocMetaFileName(Target)
```

<a id="sym-953308"></a>

## LocalizationConfigurationScript::GetWordCountCSVFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 237 · function

```
FString LocalizationConfigurationScript::GetWordCountCSVFileName(const ULocalizationTarget * const Target)
```

AST · строки 237–240

```
239 Возвращает FString::Printf(TEXT("%s.csv"), *Target->Settings.Name)
```

<a id="sym-953309"></a>

## LocalizationConfigurationScript::GetWordCountCSVPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 242 · function

```
FString LocalizationConfigurationScript::GetWordCountCSVPath(const ULocalizationTarget * const Target)
```

AST · строки 242–245

```
244 Возвращает GetDataDirectory(Target) / GetWordCountCSVFileName(Target)
```

<a id="sym-953310"></a>

## LocalizationConfigurationScript::GetConflictReportFileName

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 247 · function

```
FString LocalizationConfigurationScript::GetConflictReportFileName(const ULocalizationTarget * const Target)
```

AST · строки 247–250

```
249 Возвращает FString::Printf(TEXT("%s_Conflicts.txt"), *Target->Settings.Name)
```

<a id="sym-953311"></a>

## LocalizationConfigurationScript::GetConflictReportPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 252 · function

```
FString LocalizationConfigurationScript::GetConflictReportPath(const ULocalizationTarget * const Target)
```

AST · строки 252–255

```
254 Возвращает GetDataDirectory(Target) / GetConflictReportFileName(Target)
```

<a id="sym-953312"></a>

## LocalizationConfigurationScript::GenerateGatherTextConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 257 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateGatherTextConfigFile(const ULocalizationTarget * const Target)
```

AST · строки 257–553

```
259 Объявляет — FLocalizationConfigurationScript Script;
261 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
262 Объявляет — const FString ConfigDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetConfigDir(Target), !bIsEngineTarget);
263 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
267 Объявляет — FConfigSection ConfigSection;
269 Объявляет — TArray<ULocalizationTarget*> AllLocalizationTargets;
271 Объявляет — ULocalizationTargetSet* EngineTargetSet = ULocalizationSettings::GetEngineTargetSet();
272 Если (EngineTargetSet)
274   Вызывает AllLocalizationTargets.Append(EngineTargetSet->TargetObjects)
278 Если (!bIsEngineTarget)
280   Объявляет — ULocalizationTargetSet* GameTargetSet = ULocalizationSettings::GetGameTargetSet();
281   Если (GameTargetSet)
283     Вызывает AllLocalizationTargets.Append(GameTargetSet->TargetObjects)
287 Объявляет — const ULocalizationTargetSet* const LocalizationTargetSet = GetDefault<ULocalizationTargetSet>(ULocalizationTargetSet::StaticClass());
288 Перебор — for (const FGuid& TargetDependencyGuid : Target->Settings.TargetDependencies)
290   Объявляет — const ULocalizationTarget* const * OtherTarget = AllLocalizationTargets.FindByPredicate([&TargetDependencyGuid](ULocalizationTarget* const InOtherTarget)->bool{return InOtherTarget->Settings.Guid == TargetDependencyGuid;});
291   Если (OtherTarget && Target != *OtherTarget)
293     Вызывает ConfigSection.Add( TEXT("ManifestDependencies"), MakePathRelativeForCommandletProcess(GetManifestPath(*OtherTarget), !bIsEngineTarget) )
297 Перебор — for (const FFilePath& Path : Target->Settings.AdditionalManifestDependencies)
299   Вызывает ConfigSection.Add( TEXT("ManifestDependencies"), MakePathRelativeForCommandletProcess(Path.FilePath, !bIsEngineTarget) )
302 Перебор — for (const FString& ModuleName : Target->Settings.RequiredModuleNames)
304   Вызывает ConfigSection.Add( TEXT("ModulesToPreload"), ModuleName )
307 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
308 Вызывает ConfigSection.Add( TEXT("SourcePath"), SourcePath )
309 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
310 Вызывает ConfigSection.Add( TEXT("DestinationPath"), DestinationPath )
312 Вызывает ConfigSection.Add( TEXT("ManifestName"), GetManifestFileName(Target) )
313 Вызывает ConfigSection.Add( TEXT("ArchiveName"), GetArchiveFileName(Target) )
315 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
317   Вызывает ConfigSection.Add( TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName )
319 Перебор — for (const FCultureStatistics& CultureStatistics : Target->Settings.SupportedCulturesStatistics)
321   Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), CultureStatistics.CultureName )
324 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
327 Объявляет — uint32 GatherTextStepIndex = 0;
329 Если (Target->Settings.GatherFromTextFiles.IsEnabled)
331   Объявляет — FConfigSection ConfigSection;
334   Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GatherTextFromSource") )
337   Перебор — for (const auto& IncludePath : Target->Settings.GatherFromTextFiles.SearchDirectories)
339     Вызывает ConfigSection.Add( TEXT("SearchDirectoryPaths"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(IncludePath.PathRoot), *IncludePath.Path) )
343   Вызывает ConfigSection.Add( TEXT("ExcludePathFilters"), TEXT("Config/Localization/*") )
344   Перебор — for (const auto& ExcludePath : Target->Settings.GatherFromTextFiles.ExcludePathWildcards)
346     Вызывает ConfigSection.Add( TEXT("ExcludePathFilters"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(ExcludePath.PathRoot), *ExcludePath.Pattern) )
350   Перебор — for (const auto& FileExtension : Target->Settings.GatherFromTextFiles.FileExtensions)
352     Вызывает ConfigSection.Add( TEXT("FileNameFilters"), FString::Printf( TEXT("*.%s"), *FileExtension.Pattern) )
355   Вызывает ConfigSection.Add( TEXT("ShouldGatherFromEditorOnlyData"), Target->Settings.GatherFromTextFiles.ShouldGatherFromEditorOnlyData ? TEXT("true") : TEXT("false") )
357   Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
361 Если (Target->Settings.GatherFromPackages.IsEnabled)
363   Объявляет — FConfigSection ConfigSection;
366   Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GatherTextFromAssets") )
369   Перебор — for (const auto& IncludePath : Target->Settings.GatherFromPackages.IncludePathWildcards)
371     Вызывает ConfigSection.Add( TEXT("IncludePathFilters"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(IncludePath.PathRoot), *IncludePath.Pattern) )
375   Вызывает ConfigSection.Add( TEXT("ExcludePathFilters"), TEXT("Content/Localization/*") )
376   Перебор — for (const auto& ExcludePath : Target->Settings.GatherFromPackages.ExcludePathWildcards)
378     Вызывает ConfigSection.Add( TEXT("ExcludePathFilters"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(ExcludePath.PathRoot), *ExcludePath.Pattern) )
382   Перебор — for (const auto& FileExtension : Target->Settings.GatherFromPackages.FileExtensions)
384     Вызывает ConfigSection.Add( TEXT("PackageFileNameFilters"), FString::Printf( TEXT("*.%s"), *FileExtension.Pattern) )
387   Перебор — for (const auto& CollectionName : Target->Settings.GatherFromPackages.Collections)
389     Вызывает ConfigSection.Add( TEXT("CollectionFilters"), CollectionName.ToString() )
392   Перебор — for (const auto& CollectionName : Target->Settings.GatherFromPackages.WorldCollections)
394     Вызывает ConfigSection.Add( TEXT("WorldCollectionFilters"), CollectionName.ToString() )
398   Перебор — for (const FSoftClassPath& ExcludeClass : Target->Settings.GatherFromPackages.ExcludeClasses)
400     Если (ExcludeClass.IsValid())
402       Вызывает ConfigSection.Add(TEXT("ExcludeClasses"), ExcludeClass.GetAssetPathString())
405   Вызывает ConfigSection.Add(TEXT("ShouldExcludeDerivedClasses"), Target->Settings.GatherFromPackages.ShouldExcludeDerivedClasses ? TEXT("true") : TEXT("false"))
408   Перебор — for (const FMetaDataKeyGatherSpecification& Specification : Target->Settings.GatherFromPackages.MetadataKeySpecifications)
410     Вызывает ConfigSection.Add(TEXT("MetadataInputKeys"), Specification.MetaDataKey.Name)
411     Вызывает ConfigSection.Add(TEXT("MetadataOutputNamespaces"), Specification.TextNamespace)
412     Вызывает ConfigSection.Add(TEXT("MetadataOutputKeys"), Specification.TextKeyPattern.Pattern)
416   Перебор — for (const FString& FieldTypeToInclude : Target->Settings.GatherFromPackages.MetadataFieldTypesToInclude)
418     Вызывает ConfigSection.Add(TEXT("MetadataFieldTypesToInclude"), FieldTypeToInclude)
420   Перебор — for (const FString& FieldTypeToExclude : Target->Settings.GatherFromPackages.MetadataFieldTypesToExclude)
422     Вызывает ConfigSection.Add(TEXT("MetadataFieldTypesToExclude"), FieldTypeToExclude)
426   Перебор — for (const FString& FieldOwnerTypeToInclude : Target->Settings.GatherFromPackages.MetadataFieldOwnerTypesToInclude)
428     Вызывает ConfigSection.Add(TEXT("MetadataFieldOwnerTypesToInclude"), FieldOwnerTypeToInclude)
430   Перебор — for (const FString& FieldOwnerTypeToExclude : Target->Settings.GatherFromPackages.MetadataFieldOwnerTypesToExclude)
432     Вызывает ConfigSection.Add(TEXT("MetadataFieldOwnerTypesToExclude"), FieldOwnerTypeToExclude)
436   Перебор — for (const FString& FieldOuterTypeToInclude : Target->Settings.GatherFromPackages.MetadataFieldOuterTypesToInclude)
438     Вызывает ConfigSection.Add(TEXT("MetadataFieldOuterTypesToInclude"), FieldOuterTypeToInclude)
440   Перебор — for (const FString& FieldOuterTypeToExclude : Target->Settings.GatherFromPackages.MetadataFieldOuterTypesToExclude)
442     Вызывает ConfigSection.Add(TEXT("MetadataFieldOuterTypesToExclude"), FieldOuterTypeToExclude)
445   Вызывает ConfigSection.Add( TEXT("ShouldGatherFromEditorOnlyData"), Target->Settings.GatherFromPackages.ShouldGatherFromEditorOnlyData ? TEXT("true") : TEXT("false") )
446   Вызывает ConfigSection.Add( TEXT("SkipGatherCache"), Target->Settings.GatherFromPackages.SkipGatherCache ? TEXT("true") : TEXT("false") )
448   Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
452 Если (Target->Settings.GatherFromMetaData.IsEnabled)
454   Объявляет — FConfigSection ConfigSection;
457   Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GatherTextFromMetadata") )
460   Перебор — for (const auto& IncludePath : Target->Settings.GatherFromMetaData.IncludePathWildcards)
462     Вызывает ConfigSection.Add( TEXT("IncludePathFilters"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(IncludePath.PathRoot), *IncludePath.Pattern) )
466   Перебор — for (const auto& ExcludePath : Target->Settings.GatherFromMetaData.ExcludePathWildcards)
468     Вызывает ConfigSection.Add( TEXT("ExcludePathFilters"), FString::Printf(TEXT("%s%s"), *FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(ExcludePath.PathRoot), *ExcludePath.Pattern) )
472   Перебор — for (const FMetaDataKeyGatherSpecification& Specification : Target->Settings.GatherFromMetaData.KeySpecifications)
474     Вызывает ConfigSection.Add( TEXT("InputKeys"), Specification.MetaDataKey.Name )
475     Вызывает ConfigSection.Add( TEXT("OutputNamespaces"), Specification.TextNamespace )
476     Вызывает ConfigSection.Add( TEXT("OutputKeys"), Specification.TextKeyPattern.Pattern )
480   Перебор — for (const FString& FieldTypeToInclude : Target->Settings.GatherFromMetaData.FieldTypesToInclude)
482     Вызывает ConfigSection.Add(TEXT("FieldTypesToInclude"), FieldTypeToInclude)
484   Перебор — for (const FString& FieldTypeToExclude : Target->Settings.GatherFromMetaData.FieldTypesToExclude)
486     Вызывает ConfigSection.Add(TEXT("FieldTypesToExclude"), FieldTypeToExclude)
490   Перебор — for (const FString& FieldOwnerTypeToInclude : Target->Settings.GatherFromMetaData.FieldOwnerTypesToInclude)
492     Вызывает ConfigSection.Add(TEXT("FieldOwnerTypesToInclude"), FieldOwnerTypeToInclude)
494   Перебор — for (const FString& FieldOwnerTypeToExclude : Target->Settings.GatherFromMetaData.FieldOwnerTypesToExclude)
496     Вызывает ConfigSection.Add(TEXT("FieldOwnerTypesToExclude"), FieldOwnerTypeToExclude)
500   Перебор — for (const FString& FieldOuterTypeToInclude : Target->Settings.GatherFromMetaData.FieldOuterTypesToInclude)
502     Вызывает ConfigSection.Add(TEXT("FieldOuterTypesToInclude"), FieldOuterTypeToInclude)
504   Перебор — for (const FString& FieldOuterTypeToExclude : Target->Settings.GatherFromMetaData.FieldOuterTypesToExclude)
506     Вызывает ConfigSection.Add(TEXT("FieldOuterTypesToExclude"), FieldOuterTypeToExclude)
509   Вызывает ConfigSection.Add( TEXT("ShouldGatherFromEditorOnlyData"), Target->Settings.GatherFromMetaData.ShouldGatherFromEditorOnlyData ? TEXT("true") : TEXT("false") )
511   Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
516 Объявляет — FConfigSection ConfigSection;
519 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GenerateGatherManifest") )
521 Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
526 Объявляет — FConfigSection ConfigSection;
529 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GenerateGatherArchive") )
531 Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
536 Объявляет — FConfigSection ConfigSection;
539 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GenerateTextLocalizationReport") )
541 Вызывает ConfigSection.Add( TEXT("bWordCountReport"), TEXT("true") )
542 Вызывает ConfigSection.Add( TEXT("WordCountReportName"), GetWordCountCSVFileName(Target) )
544 Вызывает ConfigSection.Add( TEXT("bConflictReport"), TEXT("true") )
545 Вызывает ConfigSection.Add( TEXT("ConflictReportName"), GetConflictReportFileName(Target) )
547 Вызывает Script.AddGatherTextStep(GatherTextStepIndex++, MoveTemp(ConfigSection))
550 Записывает в Script.Dirty значение true
552 Возвращает Script
```

<a id="sym-953313"></a>

## LocalizationConfigurationScript::GenerateGatherTextConfigFile::__anon336232830202

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 290 · function

```
bool LocalizationConfigurationScript::GenerateGatherTextConfigFile::__anon336232830202(ULocalizationTarget* const InOtherTarget)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [&TargetDependencyGuid]
290 Возвращает InOtherTarget->Settings.Guid == TargetDependencyGuid
```

<a id="sym-953314"></a>

## LocalizationConfigurationScript::GetGatherTextConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 555 · function

```
FString LocalizationConfigurationScript::GetGatherTextConfigPath(const ULocalizationTarget * const Target)
```

AST · строки 555–558

```
557 Возвращает GetConfigDirectory(Target) / FString::Printf(TEXT("%s_Gather.ini"), *(Target->Settings.Name))
```

<a id="sym-953315"></a>

## LocalizationConfigurationScript::GenerateImportTextConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 560 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName,const TOptional<FString> ImportPathOverride)
```

AST · строки 560–671

```
562 Объявляет — FLocalizationConfigurationScript Script;
564 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
565 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
569 Объявляет — FConfigSection ConfigSection;
571 Объявляет — FString SourcePath;
573 Если (ImportPathOverride.IsSet())
576   Если (CultureName.IsSet())
578     Записывает в SourcePath значение MakePathRelativeForCommandletProcess( FPaths::GetPath(ImportPathOverride.GetValue()), !bIsEngineTarget )
581   Иначе
583     Записывает в SourcePath значение MakePathRelativeForCommandletProcess( ImportPathOverride.GetValue(), !bIsEngineTarget )
587 Иначе
589   Записывает в SourcePath значение ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name
591 Вызывает ConfigSection.Add( TEXT("SourcePath"), SourcePath )
593 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
594 Вызывает ConfigSection.Add( TEXT("DestinationPath"), DestinationPath )
596 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
598   Вызывает ConfigSection.Add( TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName )
601 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName ); };
607 Если (CultureName.IsSet())
609   Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), CultureName.GetValue() )
612 Иначе
614   Перебор — for (const FCultureStatistics& CultureStatistics : Target->Settings.SupportedCulturesStatistics)
616     Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), CultureStatistics.CultureName )
621 Если (CultureName.IsSet() && ImportPathOverride.IsSet())
623   Вызывает ConfigSection.Add( TEXT("bUseCultureDirectory"), TEXT("false") )
626 Вызывает ConfigSection.Add( TEXT("ManifestName"), GetManifestFileName(Target) )
627 Вызывает ConfigSection.Add( TEXT("ArchiveName"), GetArchiveFileName(Target) )
629 Объявляет — FString POFileName;
631 Если (CultureName.IsSet() && ImportPathOverride.IsSet())
633   Записывает в POFileName значение FPaths::GetCleanFilename( ImportPathOverride.GetValue() )
636 Иначе
638   Записывает в POFileName значение GetDefaultPOFileName( Target )
640 Вызывает ConfigSection.Add( TEXT("PortableObjectName"), POFileName )
642 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
647 Объявляет — FConfigSection ConfigSection;
650 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("InternationalizationExport") )
652 Вызывает ConfigSection.Add( TEXT("bImportLoc"), TEXT("true") )
656 Объявляет — UEnum* LocalizedTextCollapseModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizedTextCollapseMode"));
657 Объявляет — const FName CollapseModeName = LocalizedTextCollapseModeEnum->GetNameByValue((int64)Target->Settings.ExportSettings.CollapseMode);
658 Вызывает ConfigSection.Add(TEXT("LocalizedTextCollapseMode"), CollapseModeName.ToString())
660 Объявляет — UEnum* POFormatEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.EPortableObjectFormat"));
661 Объявляет — const FName POFormatName = POFormatEnum->GetNameByValue((int64)Target->Settings.ExportSettings.POFormat);
662 Вызывает ConfigSection.Add(TEXT("POFormat"), POFormatName.ToString())
665 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
668 Записывает в Script.Dirty значение true
670 Возвращает Script
```

<a id="sym-953316"></a>

## LocalizationConfigurationScript::GenerateImportTextConfigFile::__anon336232830302

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 602 · function

```
LocalizationConfigurationScript::GenerateImportTextConfigFile::__anon336232830302(const int32 Index)
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — [&]
603 Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName )
```

<a id="sym-953317"></a>

## LocalizationConfigurationScript::GetImportTextConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 673 · function

```
FString LocalizationConfigurationScript::GetImportTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 673–686

```
675 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
676 Объявляет — FString ConfigFilePath;
677 Если (CultureName.IsSet())
679   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Import_%s.ini"), *Target->Settings.Name, *CultureName.GetValue() )
681 Иначе
683   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Import.ini"), *Target->Settings.Name )
685 Возвращает ConfigFilePath
```

<a id="sym-953318"></a>

## LocalizationConfigurationScript::GenerateExportTextConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 688 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateExportTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName,const TOptional<FString> ExportPathOverride)
```

AST · строки 688–803

```
690 Объявляет — FLocalizationConfigurationScript Script;
692 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
693 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
697 Объявляет — FConfigSection ConfigSection;
699 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
700 Вызывает ConfigSection.Add( TEXT("SourcePath"), SourcePath )
702 Объявляет — FString DestinationPath;
704 Если (ExportPathOverride.IsSet())
707   Если (CultureName.IsSet())
709     Записывает в DestinationPath значение MakePathRelativeForCommandletProcess( FPaths::GetPath(ExportPathOverride.GetValue()), !bIsEngineTarget )
712   Иначе
714     Записывает в DestinationPath значение MakePathRelativeForCommandletProcess( ExportPathOverride.GetValue(), !bIsEngineTarget )
718 Иначе
720   Записывает в DestinationPath значение ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name
722 Вызывает ConfigSection.Add( TEXT("DestinationPath"), DestinationPath )
724 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
726   Вызывает ConfigSection.Add( TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName )
729 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName ); };
735 Если (CultureName.IsSet())
737   Объявляет — const int32 CultureIndex = Target->Settings.SupportedCulturesStatistics.IndexOfByPredicate([CultureName](const FCultureStatistics& Culture) { return Culture.CultureName == CultureName.GetValue(); });
738   Вызывает AddCultureToGenerate(CultureIndex)
741 Иначе
743   Цикл — for (int32 CultureIndex = 0; CultureIndex < Target->Settings.SupportedCulturesStatistics.Num(); ++CultureIndex)
745     Вызывает AddCultureToGenerate(CultureIndex)
750 Если (CultureName.IsSet() && ExportPathOverride.IsSet())
752   Вызывает ConfigSection.Add( TEXT("bUseCultureDirectory"), TEXT("false") )
755 Вызывает ConfigSection.Add( TEXT("ManifestName"), GetManifestFileName(Target) )
756 Вызывает ConfigSection.Add( TEXT("ArchiveName"), GetArchiveFileName(Target) )
758 Объявляет — FString POFileName;
760 Если (CultureName.IsSet() && ExportPathOverride.IsSet())
762   Записывает в POFileName значение FPaths::GetCleanFilename( ExportPathOverride.GetValue() )
765 Иначе
767   Записывает в POFileName значение GetDefaultPOFileName(Target)
769 Вызывает ConfigSection.Add( TEXT("PortableObjectName"), POFileName )
771 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
776 Объявляет — FConfigSection ConfigSection;
779 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("InternationalizationExport") )
781 Вызывает ConfigSection.Add(TEXT("bExportLoc"), TEXT("true"))
785 Объявляет — UEnum* LocalizedTextCollapseModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizedTextCollapseMode"));
786 Объявляет — const FName CollapseModeName = LocalizedTextCollapseModeEnum->GetNameByValue((int64)Target->Settings.ExportSettings.CollapseMode);
787 Вызывает ConfigSection.Add(TEXT("LocalizedTextCollapseMode"), CollapseModeName.ToString())
789 Объявляет — UEnum* POFormatEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.EPortableObjectFormat"));
790 Объявляет — const FName POFormatName = POFormatEnum->GetNameByValue((int64)Target->Settings.ExportSettings.POFormat);
791 Вызывает ConfigSection.Add(TEXT("POFormat"), POFormatName.ToString())
793 Вызывает ConfigSection.Add(TEXT("ShouldPersistCommentsOnExport"), Target->Settings.ExportSettings.ShouldPersistCommentsOnExport ? TEXT("true") : TEXT("false"))
794 Вызывает ConfigSection.Add(TEXT("ShouldAddSourceLocationsAsComments"), Target->Settings.ExportSettings.ShouldAddSourceLocationsAsComments ? TEXT("true") : TEXT("false"))
797 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
800 Записывает в Script.Dirty значение true
802 Возвращает Script
```

<a id="sym-953319"></a>

## LocalizationConfigurationScript::GenerateExportTextConfigFile::__anon336232830402

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 730 · function

```
LocalizationConfigurationScript::GenerateExportTextConfigFile::__anon336232830402(const int32 Index)
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — [&]
731 Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName )
```

<a id="sym-953320"></a>

## LocalizationConfigurationScript::GenerateExportTextConfigFile::__anon336232830502

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 737 · function

```
LocalizationConfigurationScript::GenerateExportTextConfigFile::__anon336232830502(const FCultureStatistics& Culture)
```

Лямбда AST · строки 737–737

```
737 Захват лямбды — [CultureName]
737 Возвращает Culture.CultureName == CultureName.GetValue()
```

<a id="sym-953321"></a>

## LocalizationConfigurationScript::GetExportTextConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 805 · function

```
FString LocalizationConfigurationScript::GetExportTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 805–818

```
807 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
808 Объявляет — FString ConfigFilePath;
809 Если (CultureName.IsSet())
811   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Export_%s.ini"), *Target->Settings.Name, *CultureName.GetValue() )
813 Иначе
815   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Export.ini"), *Target->Settings.Name )
817 Возвращает ConfigFilePath
```

<a id="sym-953322"></a>

## LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 820 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName,const TOptional<FString> ImportPathOverride)
```

AST · строки 820–918

```
822 Объявляет — FLocalizationConfigurationScript Script;
824 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
825 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
829 Объявляет — FConfigSection ConfigSection;
831 Объявляет — FString SourcePath;
833 Если (ImportPathOverride.IsSet())
836   Если (CultureName.IsSet())
838     Записывает в SourcePath значение MakePathRelativeForCommandletProcess(FPaths::GetPath(ImportPathOverride.GetValue()), !bIsEngineTarget)
841   Иначе
843     Записывает в SourcePath значение MakePathRelativeForCommandletProcess(ImportPathOverride.GetValue(), !bIsEngineTarget)
847 Иначе
849   Записывает в SourcePath значение ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name
851 Вызывает ConfigSection.Add(TEXT("SourcePath"), SourcePath)
853 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
854 Вызывает ConfigSection.Add(TEXT("DestinationPath"), DestinationPath)
856 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
858   Вызывает ConfigSection.Add(TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName)
861 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName); };
867 Если (CultureName.IsSet())
869   Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), CultureName.GetValue())
872 Иначе
874   Перебор — for (const FCultureStatistics& CultureStatistics : Target->Settings.SupportedCulturesStatistics)
876     Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), CultureStatistics.CultureName)
881 Если (CultureName.IsSet() && ImportPathOverride.IsSet())
883   Вызывает ConfigSection.Add(TEXT("bUseCultureDirectory"), TEXT("false"))
886 Вызывает ConfigSection.Add(TEXT("ManifestName"), GetManifestFileName(Target))
887 Вызывает ConfigSection.Add(TEXT("ArchiveName"), GetArchiveFileName(Target))
889 Объявляет — FString DialogueScriptFileName;
891 Если (CultureName.IsSet() && ImportPathOverride.IsSet())
893   Записывает в DialogueScriptFileName значение FPaths::GetCleanFilename(ImportPathOverride.GetValue())
896 Иначе
898   Записывает в DialogueScriptFileName значение GetDefaultDialogueScriptFileName(Target)
900 Вызывает ConfigSection.Add(TEXT("DialogueScriptName"), DialogueScriptFileName)
902 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
907 Объявляет — FConfigSection ConfigSection;
910 Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("ImportDialogueScript"))
912 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
915 Записывает в Script.Dirty значение true
917 Возвращает Script
```

<a id="sym-953323"></a>

## LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile::__anon336232830602

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 862 · function

```
LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile::__anon336232830602(const int32 Index)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [&]
863 Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName)
```

<a id="sym-953324"></a>

## LocalizationConfigurationScript::GetImportDialogueScriptConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 920 · function

```
FString LocalizationConfigurationScript::GetImportDialogueScriptConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 920–933

```
922 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
923 Объявляет — FString ConfigFilePath;
924 Если (CultureName.IsSet())
926   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ImportDialogueScript_%s.ini"), *Target->Settings.Name, *CultureName.GetValue())
928 Иначе
930   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ImportDialogueScript.ini"), *Target->Settings.Name)
932 Возвращает ConfigFilePath
```

<a id="sym-953325"></a>

## LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 935 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName,const TOptional<FString> ExportPathOverride)
```

AST · строки 935–1034

```
937 Объявляет — FLocalizationConfigurationScript Script;
939 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
940 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
944 Объявляет — FConfigSection ConfigSection;
946 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
947 Вызывает ConfigSection.Add(TEXT("SourcePath"), SourcePath)
949 Объявляет — FString DestinationPath;
951 Если (ExportPathOverride.IsSet())
954   Если (CultureName.IsSet())
956     Записывает в DestinationPath значение MakePathRelativeForCommandletProcess(FPaths::GetPath(ExportPathOverride.GetValue()), !bIsEngineTarget)
959   Иначе
961     Записывает в DestinationPath значение MakePathRelativeForCommandletProcess(ExportPathOverride.GetValue(), !bIsEngineTarget)
965 Иначе
967   Записывает в DestinationPath значение ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name
969 Вызывает ConfigSection.Add(TEXT("DestinationPath"), DestinationPath)
971 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
973   Вызывает ConfigSection.Add(TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName)
976 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName); };
982 Если (CultureName.IsSet())
984   Объявляет — const int32 CultureIndex = Target->Settings.SupportedCulturesStatistics.IndexOfByPredicate([CultureName](const FCultureStatistics& Culture) { return Culture.CultureName == CultureName.GetValue(); });
985   Вызывает AddCultureToGenerate(CultureIndex)
988 Иначе
990   Цикл — for (int32 CultureIndex = 0; CultureIndex < Target->Settings.SupportedCulturesStatistics.Num(); ++CultureIndex)
992     Вызывает AddCultureToGenerate(CultureIndex)
997 Если (CultureName.IsSet() && ExportPathOverride.IsSet())
999   Вызывает ConfigSection.Add(TEXT("bUseCultureDirectory"), TEXT("false"))
1002 Вызывает ConfigSection.Add(TEXT("ManifestName"), GetManifestFileName(Target))
1003 Вызывает ConfigSection.Add(TEXT("ArchiveName"), GetArchiveFileName(Target))
1005 Объявляет — FString DialogueScriptFileName;
1007 Если (CultureName.IsSet() && ExportPathOverride.IsSet())
1009   Записывает в DialogueScriptFileName значение FPaths::GetCleanFilename(ExportPathOverride.GetValue())
1012 Иначе
1014   Записывает в DialogueScriptFileName значение GetDefaultDialogueScriptFileName(Target)
1016 Вызывает ConfigSection.Add(TEXT("DialogueScriptName"), DialogueScriptFileName)
1018 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
1023 Объявляет — FConfigSection ConfigSection;
1026 Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("ExportDialogueScript"))
1028 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
1031 Записывает в Script.Dirty значение true
1033 Возвращает Script
```

<a id="sym-953326"></a>

## LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile::__anon336232830702

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 977 · function

```
LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile::__anon336232830702(const int32 Index)
```

Лямбда AST · строки 977–979

```
976 Захват лямбды — [&]
978 Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName)
```

<a id="sym-953327"></a>

## LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile::__anon336232830802

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 984 · function

```
LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile::__anon336232830802(const FCultureStatistics& Culture)
```

Лямбда AST · строки 984–984

```
984 Захват лямбды — [CultureName]
984 Возвращает Culture.CultureName == CultureName.GetValue()
```

<a id="sym-953328"></a>

## LocalizationConfigurationScript::GetExportDialogueScriptConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1036 · function

```
FString LocalizationConfigurationScript::GetExportDialogueScriptConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 1036–1049

```
1038 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
1039 Объявляет — FString ConfigFilePath;
1040 Если (CultureName.IsSet())
1042   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ExportDialogueScript_%s.ini"), *Target->Settings.Name, *CultureName.GetValue())
1044 Иначе
1046   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ExportDialogueScript.ini"), *Target->Settings.Name)
1048 Возвращает ConfigFilePath
```

<a id="sym-953329"></a>

## LocalizationConfigurationScript::GenerateImportDialogueConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1051 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportDialogueConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 1051–1111

```
1053 Объявляет — FLocalizationConfigurationScript Script;
1055 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
1056 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
1060 Объявляет — FConfigSection ConfigSection;
1062 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1063 Вызывает ConfigSection.Add(TEXT("SourcePath"), SourcePath)
1065 Вызывает ConfigSection.Add(TEXT("ManifestName"), GetManifestFileName(Target))
1066 Вызывает ConfigSection.Add(TEXT("ArchiveName"), GetArchiveFileName(Target))
1068 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
1070   Вызывает ConfigSection.Add(TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName)
1073 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName); };
1078 Если (CultureName.IsSet())
1080   Объявляет — const int32 CultureIndex = Target->Settings.SupportedCulturesStatistics.IndexOfByPredicate([CultureName](const FCultureStatistics& Culture) { return Culture.CultureName == CultureName.GetValue(); });
1081   Вызывает AddCultureToGenerate(CultureIndex)
1083 Иначе
1085   Цикл — for (int32 CultureIndex = 0; CultureIndex < Target->Settings.SupportedCulturesStatistics.Num(); ++CultureIndex)
1087     Вызывает AddCultureToGenerate(CultureIndex)
1091 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
1096 Объявляет — FConfigSection ConfigSection;
1099 Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("ImportLocalizedDialogue"))
1101 Вызывает ConfigSection.Add(TEXT("RawAudioPath"), Target->Settings.ImportDialogueSettings.RawAudioPath.Path)
1102 Вызывает ConfigSection.Add(TEXT("ImportedDialogueFolder"), Target->Settings.ImportDialogueSettings.ImportedDialogueFolder)
1103 Вызывает ConfigSection.Add(TEXT("bImportNativeAsSource"), Target->Settings.ImportDialogueSettings.bImportNativeAsSource ? TEXT("true") : TEXT("false"))
1105 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
1108 Записывает в Script.Dirty значение true
1110 Возвращает Script
```

<a id="sym-953330"></a>

## LocalizationConfigurationScript::GenerateImportDialogueConfigFile::__anon336232830902

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1074 · function

```
LocalizationConfigurationScript::GenerateImportDialogueConfigFile::__anon336232830902(const int32 Index)
```

Лямбда AST · строки 1074–1076

```
1073 Захват лямбды — [&]
1075 Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName)
```

<a id="sym-953331"></a>

## LocalizationConfigurationScript::GenerateImportDialogueConfigFile::__anon336232830a02

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1080 · function

```
LocalizationConfigurationScript::GenerateImportDialogueConfigFile::__anon336232830a02(const FCultureStatistics& Culture)
```

Лямбда AST · строки 1080–1080

```
1080 Захват лямбды — [CultureName]
1080 Возвращает Culture.CultureName == CultureName.GetValue()
```

<a id="sym-953332"></a>

## LocalizationConfigurationScript::GetImportDialogueConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1113 · function

```
FString LocalizationConfigurationScript::GetImportDialogueConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 1113–1126

```
1115 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
1116 Объявляет — FString ConfigFilePath;
1117 Если (CultureName.IsSet())
1119   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ImportDialogue_%s.ini"), *Target->Settings.Name, *CultureName.GetValue())
1121 Иначе
1123   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf(TEXT("%s_ImportDialogue.ini"), *Target->Settings.Name)
1125 Возвращает ConfigFilePath
```

<a id="sym-953333"></a>

## LocalizationConfigurationScript::GenerateWordCountReportConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1128 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateWordCountReportConfigFile(const ULocalizationTarget * const Target)
```

AST · строки 1128–1172

```
1130 Объявляет — FLocalizationConfigurationScript Script;
1132 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
1133 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
1137 Объявляет — FConfigSection ConfigSection;
1139 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1140 Вызывает ConfigSection.Add( TEXT("SourcePath"), SourcePath )
1141 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1142 Вызывает ConfigSection.Add( TEXT("DestinationPath"), DestinationPath )
1144 Вызывает ConfigSection.Add( TEXT("ManifestName"), GetManifestFileName(Target) )
1145 Вызывает ConfigSection.Add( TEXT("ArchiveName"), GetArchiveFileName(Target) )
1147 Перебор — for (const FCultureStatistics& CultureStatistics : Target->Settings.SupportedCulturesStatistics)
1149   Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), CultureStatistics.CultureName )
1152 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
1157 Объявляет — FConfigSection ConfigSection;
1160 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GenerateTextLocalizationReport") )
1162 Вызывает ConfigSection.Add( TEXT("bWordCountReport"), TEXT("true") )
1164 Вызывает ConfigSection.Add( TEXT("WordCountReportName"), GetWordCountCSVFileName(Target) )
1166 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
1169 Записывает в Script.Dirty значение true
1171 Возвращает Script
```

<a id="sym-953334"></a>

## LocalizationConfigurationScript::GetWordCountReportConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1174 · function

```
FString LocalizationConfigurationScript::GetWordCountReportConfigPath(const ULocalizationTarget * const Target)
```

AST · строки 1174–1177

```
1176 Возвращает GetConfigDirectory(Target) / FString::Printf(TEXT("%s_GenerateReports.ini"), *Target->Settings.Name)
```

<a id="sym-953335"></a>

## LocalizationConfigurationScript::GenerateCompileTextConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1179 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateCompileTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 1179–1245

```
1181 Объявляет — FLocalizationConfigurationScript Script;
1183 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
1184 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
1188 Объявляет — FConfigSection ConfigSection;
1190 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1191 Вызывает ConfigSection.Add( TEXT("SourcePath"), SourcePath )
1192 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1193 Вызывает ConfigSection.Add( TEXT("DestinationPath"), DestinationPath )
1195 Вызывает ConfigSection.Add( TEXT("ManifestName"), GetManifestFileName(Target) )
1196 Вызывает ConfigSection.Add( TEXT("ArchiveName"), GetArchiveFileName(Target) )
1197 Вызывает ConfigSection.Add( TEXT("ResourceName"), GetLocResFileName(Target) )
1199 Вызывает ConfigSection.Add( TEXT("bSkipSourceCheck"), Target->Settings.CompileSettings.SkipSourceCheck ? TEXT("true") : TEXT("false") )
1200 Вызывает ConfigSection.Add( TEXT("bValidateFormatPatterns"), Target->Settings.CompileSettings.ValidateFormatPatterns ? TEXT("true") : TEXT("false") )
1201 Вызывает ConfigSection.Add( TEXT("bValidateSafeWhitespace"), Target->Settings.CompileSettings.ValidateSafeWhitespace ? TEXT("true") : TEXT("false") )
1202 Вызывает ConfigSection.Add( TEXT("bValidateRichTextTags"), Target->Settings.CompileSettings.ValidateRichTextTags ? TEXT("true") : TEXT("false"))
1204 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
1206   Вызывает ConfigSection.Add( TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName )
1209 Объявляет — const auto& AddCultureToGenerate = [&](const int32 Index) { ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName ); };
1215 Если (CultureName.IsSet())
1217   Объявляет — const int32 CultureIndex = Target->Settings.SupportedCulturesStatistics.IndexOfByPredicate([CultureName](const FCultureStatistics& Culture) { return Culture.CultureName == CultureName.GetValue(); });
1218   Вызывает AddCultureToGenerate(CultureIndex)
1221 Иначе
1223   Цикл — for (int32 CultureIndex = 0; CultureIndex < Target->Settings.SupportedCulturesStatistics.Num(); ++CultureIndex)
1225     Вызывает AddCultureToGenerate(CultureIndex)
1229 Вызывает Script.AddCommonSettings(MoveTemp(ConfigSection))
1234 Объявляет — FConfigSection ConfigSection;
1237 Вызывает ConfigSection.Add( TEXT("CommandletClass"), TEXT("GenerateTextLocalizationResource") )
1239 Вызывает Script.AddGatherTextStep(0, MoveTemp(ConfigSection))
1242 Записывает в Script.Dirty значение true
1244 Возвращает Script
```

<a id="sym-953336"></a>

## LocalizationConfigurationScript::GenerateCompileTextConfigFile::__anon336232830b02

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1210 · function

```
LocalizationConfigurationScript::GenerateCompileTextConfigFile::__anon336232830b02(const int32 Index)
```

Лямбда AST · строки 1210–1212

```
1209 Захват лямбды — [&]
1211 Вызывает ConfigSection.Add( TEXT("CulturesToGenerate"), Target->Settings.SupportedCulturesStatistics[Index].CultureName )
```

<a id="sym-953337"></a>

## LocalizationConfigurationScript::GenerateCompileTextConfigFile::__anon336232830c02

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1217 · function

```
LocalizationConfigurationScript::GenerateCompileTextConfigFile::__anon336232830c02(const FCultureStatistics& Culture)
```

Лямбда AST · строки 1217–1217

```
1217 Захват лямбды — [CultureName]
1217 Возвращает Culture.CultureName == CultureName.GetValue()
```

<a id="sym-953338"></a>

## LocalizationConfigurationScript::GetCompileTextConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1247 · function

```
FString LocalizationConfigurationScript::GetCompileTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName)
```

AST · строки 1247–1260

```
1249 Объявляет — const FString ConfigFileDirectory = GetConfigDirectory(Target);
1250 Объявляет — FString ConfigFilePath;
1251 Если (CultureName.IsSet())
1253   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Compile_%s.ini"), *Target->Settings.Name, *CultureName.GetValue() )
1255 Иначе
1257   Записывает в ConfigFilePath значение ConfigFileDirectory / FString::Printf( TEXT("%s_Compile.ini"), *Target->Settings.Name )
1259 Возвращает ConfigFilePath
```

<a id="sym-953339"></a>

## LocalizationConfigurationScript::GenerateRegenerateResourcesConfigFile

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1262 · function

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateRegenerateResourcesConfigFile(const ULocalizationTarget * const Target)
```

AST · строки 1262–1293

```
1264 Объявляет — FLocalizationConfigurationScript Script;
1266 Объявляет — const bool bIsEngineTarget = Target->IsMemberOfEngineTargetSet();
1267 Объявляет — const FString ContentDirRelativeToGameDir = MakePathRelativeForCommandletProcess(GetContentDir(Target), !bIsEngineTarget);
1271 Объявляет — FConfigSection ConfigSection;
1273 Если (Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex))
1275   Вызывает ConfigSection.Add(TEXT("NativeCulture"), Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName)
1278 Объявляет — const FString SourcePath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1279 Вызывает ConfigSection.Add(TEXT("SourcePath"), SourcePath)
1280 Объявляет — const FString DestinationPath = ContentDirRelativeToGameDir / TEXT("Localization") / Target->Settings.Name;
1281 Вызывает ConfigSection.Add(TEXT("DestinationPath"), DestinationPath)
1283 Вызывает ConfigSection.Add(TEXT("ManifestName"), GetManifestFileName(Target))
1284 Вызывает ConfigSection.Add(TEXT("ArchiveName"), GetArchiveFileName(Target))
1285 Вызывает ConfigSection.Add(TEXT("ResourceName"), GetLocResFileName(Target))
1287 Вызывает Script.Add(TEXT("RegenerateResources"), MoveTemp(ConfigSection))
1290 Записывает в Script.Dirty значение true
1292 Возвращает Script
```

<a id="sym-953340"></a>

## LocalizationConfigurationScript::GetRegenerateResourcesConfigPath

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1295 · function

```
FString LocalizationConfigurationScript::GetRegenerateResourcesConfigPath(const ULocalizationTarget * const Target)
```

AST · строки 1295–1298

```
1297 Возвращает GetConfigDirectory(Target) / FString::Printf(TEXT("Regenerate%s.ini"), *(Target->Settings.Name))
```

<a id="sym-953341"></a>

## LocalizationConfigurationScript::WriteConfigFileWithSCC

Source/Developer/Localization/Private/LocalizationConfigurationScript.cpp, строка 1300 · function

```
bool LocalizationConfigurationScript::WriteConfigFileWithSCC(const FString & InConfigFilename,FLocalizationConfigurationScript & InConfigScript)
```

AST · строки 1300–1342

```
1302 Объявляет — FString NewConfigContents;
1305 Объявляет — const FString TempConfigFilename = FPaths::CreateTempFilename(*(FPaths::ProjectIntermediateDir() / TEXT("Localization")), TEXT("Localization"));
1306 Если (!InConfigScript.Write(TempConfigFilename))
1308   Возвращает false
1312 Объявляет — const bool bReadFile = FFileHelper::LoadFileToString(NewConfigContents, *TempConfigFilename);
1313 Вызывает IFileManager::Get().Delete(*TempConfigFilename)
1314 Если (!bReadFile)
1316   Возвращает false
1318 Иначе
1320   Записывает в NewConfigContents значение TEXT("; THESE ARE GENERATED FILES, DO NOT EDIT DIRECTLY!\r\n; USE THE LOCALIZATION DASHBOARD IN THE UNREAL EDITOR TO EDIT THE CONFIGURATION\r\n") + NewConfigContents
1324 Объявляет — bool bWriteFile = true;
1326 Объявляет — FString OldConfigContents;
1327 Если (FFileHelper::LoadFileToString(OldConfigContents, *InConfigFilename))
1329   Записывает в bWriteFile значение !OldConfigContents.Equals(NewConfigContents, ESearchCase::CaseSensitive)
1333 Если (bWriteFile)
1335   Вызывает LocalizationConfigSCC::PreWriteFile(InConfigFilename)
1336   Объявляет — const bool bWroteFile = FFileHelper::SaveStringToFile(NewConfigContents, *InConfigFilename);
1337   Вызывает LocalizationConfigSCC::PostWriteFile(InConfigFilename)
1338   Возвращает bWroteFile
1341 Возвращает true
```

<a id="sym-953342"></a>

## UE::Localization::FileUtil::Private::WriteFileIfModified

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 16 · function

```
bool UE::Localization::FileUtil::Private::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc,ILocFileNotifies * LocFileNotifies)
```

AST с фрагментами · строки 16–53

```
18 Объявляет — const FString TempFilename = Filename + TEXTVIEW(".tmp");
20 Если (!WriteFunc(TempFilename))
22   Возвращает false
25 Объявляет — IFileManager& FileManager = IFileManager::Get();
27 Операция — ON_SCOPE_EXIT { FileManager.Delete(*TempFilename); }
32 Объявляет — const uint64 CurrentHash = HashFunc(Filename);
33 Объявляет — const uint64 NewHash = HashFunc(TempFilename);
35 Если (CurrentHash == NewHash && FileManager.FileExists(*Filename))
37   Возвращает true
40 Если (LocFileNotifies)
42   Вызывает LocFileNotifies->PreFileWrite(Filename)
45 Объявляет — const bool bUpdatedFile = FileManager.Move(*Filename, *TempFilename);
47 Если (LocFileNotifies)
49   Вызывает LocFileNotifies->PostFileWrite(Filename)
52 Возвращает bUpdatedFile
```

<a id="sym-953343"></a>

## UE::Localization::FileUtil::BinaryHash

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 57 · function

```
uint64 UE::Localization::FileUtil::BinaryHash(const FString & Filename)
```

Границы Ctags · строки 57–69

```
59 Объявляет — FXxHash64Builder HashBuilder;
60 Если (FPaths::FileExists(Filename))
62   Вызывает FFileHelper::LoadFileInBlocks(Filename, [&HashBuilder](FMemoryView Block) { HashBuilder.Update(Block); })
68 Возвращает HashBuilder.Finalize().Hash
```

<a id="sym-953344"></a>

## UE::Localization::FileUtil::BinaryHash::__anon830105740102

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 64 · function

```
UE::Localization::FileUtil::BinaryHash::__anon830105740102(FMemoryView Block)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&HashBuilder]
65 Вызывает HashBuilder.Update(Block)
```

<a id="sym-953345"></a>

## UE::Localization::FileUtil::TextHash

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 71 · function

```
uint64 UE::Localization::FileUtil::TextHash(const FString & Filename)
```

Границы Ctags · строки 71–83

```
73 Объявляет — FXxHash64Builder HashBuilder;
74 Если (FPaths::FileExists(Filename))
76   Вызывает FFileHelper::LoadFileToStringWithLineVisitor(*Filename, [&HashBuilder](FStringView Line) { HashBuilder.Update(Line.GetData(), Line.Len() * sizeof(TCHAR)); })
82 Возвращает HashBuilder.Finalize().Hash
```

<a id="sym-953346"></a>

## UE::Localization::FileUtil::TextHash::__anon830105740202

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 78 · function

```
UE::Localization::FileUtil::TextHash::__anon830105740202(FStringView Line)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&HashBuilder]
79 Вызывает HashBuilder.Update(Line.GetData(), Line.Len() * sizeof(TCHAR))
```

<a id="sym-953347"></a>

## UE::Localization::FileUtil::PortableObjectHash

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 85 · function

```
uint64 UE::Localization::FileUtil::PortableObjectHash(const FString & Filename)
```

Границы Ctags · строки 85–106

```
87 Объявляет — FXxHash64Builder HashBuilder;
88 Если (FPaths::FileExists(Filename))
91   Объявляет — bool bSkippingPOFileHeader = true;
93   Вызывает FFileHelper::LoadFileToStringWithLineVisitor(*Filename, [&bSkippingPOFileHeader, &HashBuilder](FStringView Line) { if (bSkippingPOFileHeader) { // PO file headers end on the first empty line in the file bSkippingPOFileHeader = !Line.IsEmpty(); return; } HashBuilder.Update(Line.GetData(), Line.Len() * sizeof(TCHAR)); })
105 Возвращает HashBuilder.Finalize().Hash
```

<a id="sym-953348"></a>

## UE::Localization::FileUtil::PortableObjectHash::__anon830105740302

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 95 · function

```
UE::Localization::FileUtil::PortableObjectHash::__anon830105740302(FStringView Line)
```

Лямбда AST · строки 95–103

```
94 Захват лямбды — [&bSkippingPOFileHeader, &HashBuilder]
96 Если (bSkippingPOFileHeader)
99   Записывает в bSkippingPOFileHeader значение !Line.IsEmpty()
100   Завершает вызов без значения
102 Вызывает HashBuilder.Update(Line.GetData(), Line.Len() * sizeof(TCHAR))
```

<a id="sym-953349"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 108 · function

```
bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc)
```

Возвращает результат Private::WriteFileIfModified с аргументами Filename, WriteFunc, HashFunc, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–111

```
110 Возвращает Private::WriteFileIfModified(Filename, WriteFunc, HashFunc, nullptr)
```

<a id="sym-953350"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 113 · function

```
bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc,const TSharedPtr<FLocalizationSCC> & SourceControlInfo)
```

Границы Ctags · строки 113–117

```
115 Объявляет — FLocFileSCCNotifies LocFileNotifies{SourceControlInfo};
116 Возвращает Private::WriteFileIfModified(Filename, WriteFunc, HashFunc, &LocFileNotifies)
```

<a id="sym-953351"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Private/LocalizationFileUtil.cpp, строка 119 · function

```
bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc,const TSharedPtr<ILocFileNotifies> & LocFileNotifies)
```

Границы Ctags · строки 119–122

```
121 Возвращает Private::WriteFileIfModified(Filename, WriteFunc, HashFunc, LocFileNotifies.Get())
```

<a id="sym-953352"></a>

## FLocalizationModule::HandleRegenLocCommand

Source/Developer/Localization/Private/LocalizationModule.cpp, строка 10 · function

```
bool FLocalizationModule::HandleRegenLocCommand(const FString & InConfigFilePath)
```

Возвращает результат FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig с аргументами InConfigFilePath, EGenerateLocResFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig(InConfigFilePath, EGenerateLocResFlags::None)
```

<a id="sym-953353"></a>

## FLocalizationModule::GetLocalizationTargetByName

Source/Developer/Localization/Private/LocalizationModule.cpp, строка 15 · function

```
ULocalizationTarget * FLocalizationModule::GetLocalizationTargetByName(FString TargetName,bool bIsEngineTarget)
```

AST · строки 15–41

```
17 Если (bIsEngineTarget)
19   Объявляет — ULocalizationTargetSet* EngineTargetSet = ULocalizationSettings::GetEngineTargetSet();
20   Перебор — for (ULocalizationTarget* Target : EngineTargetSet->TargetObjects)
22     Если (Target->Settings.Name == TargetName)
24       Возвращает Target
28 Иначе
30   Объявляет — ULocalizationTargetSet* GameTargetSet = ULocalizationSettings::GetGameTargetSet();
31   Перебор — for (ULocalizationTarget* Target : GameTargetSet->TargetObjects)
33     Если (Target->Settings.Name == TargetName)
35       Возвращает Target
40 Возвращает nullptr
```

<a id="sym-953354"></a>

## IMPLEMENT_MODULE

Source/Developer/Localization/Private/LocalizationModule.cpp, строка 44 · prototype

```
IMPLEMENT_MODULE(FLocalizationModule,Localization)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-953355"></a>

## ULocalizationSettings::ULocalizationSettings

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 10 · function

```
ULocalizationSettings::ULocalizationSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer) , EngineTargetSet(ObjectInitializer.CreateDefaultSubobject<ULocalizationTargetSet>(this, TEXT("EngineLocalizationTargetSet"))) , GameTargetSet(ObjectInitializer.CreateDefaultSubobject<ULocalizationTargetSet>(this, TEXT("ProjectLocalizationTargetSet")))
14 Пустое тело функции.
```

<a id="sym-953356"></a>

## ULocalizationSettings::PostInitProperties

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 18 · function

```
void ULocalizationSettings::PostInitProperties()
```

AST · строки 18–49

```
20 Вызывает Super::PostInitProperties()
23 Если (EngineTargetSet)
25   Вызывает EngineTargetSet->TargetObjects.Empty(EngineTargetsSettings.Num())
26   Перебор — for (const auto& TargetSettings : EngineTargetsSettings)
28     Объявляет — ULocalizationTarget* const TargetObject = NewObject<ULocalizationTarget>(EngineTargetSet);
29     Записывает в TargetObject->Settings значение TargetSettings
30     Вызывает TargetObject->UpdateStatusFromConflictReport()
31     Вызывает TargetObject->UpdateWordCountsFromCSV()
32     Вызывает EngineTargetSet->TargetObjects.Add(TargetObject)
37 Если (GameTargetSet)
39   Вызывает GameTargetSet->TargetObjects.Empty(EngineTargetsSettings.Num())
40   Перебор — for (const auto& TargetSettings : GameTargetsSettings)
42     Объявляет — ULocalizationTarget* const TargetObject = NewObject<ULocalizationTarget>(GameTargetSet);
43     Записывает в TargetObject->Settings значение TargetSettings
44     Вызывает TargetObject->UpdateStatusFromConflictReport()
45     Вызывает TargetObject->UpdateWordCountsFromCSV()
46     Вызывает GameTargetSet->TargetObjects.Add(TargetObject)
```

<a id="sym-953357"></a>

## ULocalizationSettings::PostEditChangeProperty

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 51 · function

```
void ULocalizationSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 51–76

```
53 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
56 Если (EngineTargetSet)
58   Вызывает EngineTargetsSettings.Empty(EngineTargetSet->TargetObjects.Num())
59   Перебор — for (const auto& TargetObject : EngineTargetSet->TargetObjects)
61     Вызывает EngineTargetsSettings.Add(TargetObject ? TargetObject->Settings : FLocalizationTargetSettings())
66 Если (GameTargetSet)
68   Вызывает GameTargetsSettings.Empty(GameTargetSet->TargetObjects.Num())
69   Перебор — for (const auto& TargetObject : GameTargetSet->TargetObjects)
71     Вызывает GameTargetsSettings.Add(TargetObject ? TargetObject->Settings : FLocalizationTargetSettings())
75 Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-953358"></a>

## ULocalizationSettings::GetEngineTargetSet

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 79 · function

```
ULocalizationTargetSet * ULocalizationSettings::GetEngineTargetSet()
```

AST · строки 79–84

```
81 Объявляет — const ULocalizationSettings* LocalizationSettings = GetDefault<ULocalizationSettings>();
82 Вызывает check(LocalizationSettings)
83 Возвращает LocalizationSettings->EngineTargetSet
```

<a id="sym-953359"></a>

## ULocalizationSettings::GetGameTargetSet

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 86 · function

```
ULocalizationTargetSet * ULocalizationSettings::GetGameTargetSet()
```

AST · строки 86–91

```
88 Объявляет — const ULocalizationSettings* LocalizationSettings = GetDefault<ULocalizationSettings>();
89 Вызывает check(LocalizationSettings)
90 Возвращает LocalizationSettings->GameTargetSet
```

<a id="sym-953360"></a>

## FLocalizationSourceControlSettings::IsSourceControlAvailable

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 98 · function

```
bool FLocalizationSourceControlSettings::IsSourceControlAvailable()
```

AST · строки 98–102

```
100 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
101 Возвращает SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable()
```

<a id="sym-953361"></a>

## FLocalizationSourceControlSettings::IsSourceControlEnabled

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 104 · function

```
bool FLocalizationSourceControlSettings::IsSourceControlEnabled()
```

AST · строки 104–117

```
106 Если (!IsSourceControlAvailable())
108   Возвращает false
111 Объявляет — bool bIsEnabled = true;
112 Если (!GConfig->GetBool(*LocalizationSourceControlSettingsCategoryName, *SourceControlEnabledSettingName, bIsEnabled, GEditorPerProjectIni))
114   Записывает в bIsEnabled значение true
116 Возвращает bIsEnabled
```

<a id="sym-953362"></a>

## FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 119 · function

```
bool FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled()
```

AST · строки 119–132

```
121 Если (!IsSourceControlAvailable())
123   Возвращает false
126 Объявляет — bool bIsEnabled = false;
127 Если (!GConfig->GetBool(*LocalizationSourceControlSettingsCategoryName, *SourceControlAutoSubmitEnabledSettingName, bIsEnabled, GEditorPerProjectIni))
129   Записывает в bIsEnabled значение false
131 Возвращает bIsEnabled
```

<a id="sym-953363"></a>

## FLocalizationSourceControlSettings::SetSourceControlEnabled

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 134 · function

```
void FLocalizationSourceControlSettings::SetSourceControlEnabled(const bool bIsEnabled)
```

Передаёт управление GConfig->SetBool с аргументами *LocalizationSourceControlSettingsCategoryName, *SourceControlEnabledSettingName, bIsEnabled, GEditorPerProjectIni. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает GConfig->SetBool(*LocalizationSourceControlSettingsCategoryName, *SourceControlEnabledSettingName, bIsEnabled, GEditorPerProjectIni)
```

<a id="sym-953364"></a>

## FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled

Source/Developer/Localization/Private/LocalizationSettings.cpp, строка 139 · function

```
void FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled(const bool bIsEnabled)
```

Передаёт управление GConfig->SetBool с аргументами *LocalizationSourceControlSettingsCategoryName, *SourceControlAutoSubmitEnabledSettingName, bIsEnabled, GEditorPerProjectIni. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает GConfig->SetBool(*LocalizationSourceControlSettingsCategoryName, *SourceControlAutoSubmitEnabledSettingName, bIsEnabled, GEditorPerProjectIni)
```

<a id="sym-953365"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLocalizationSourceControl,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953366"></a>

## FLocalizationSCC::FLocalizationSCC

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 22 · function

```
FLocalizationSCC::FLocalizationSCC(const EInitSCC InitSCC)
```

AST · строки 22–31

```
24 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC must be created on the game-thread"))
26 Если (InitSCC == EInitSCC::Always || (InitSCC == EInitSCC::Commandlet && IsRunningCommandlet()))
28   Вызывает ISourceControlModule::Get().GetProvider().Init()
29   Записывает в bDidInitSCC значение true
```

<a id="sym-953367"></a>

## FLocalizationSCC::~FLocalizationSCC

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 33 · function

```
FLocalizationSCC::~FLocalizationSCC()
```

AST · строки 33–46

```
35 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC must be destroyed on the game-thread"))
37 Если (CheckedOutFiles.Num() > 0)
39   Вызывает UE_LOGF(LogLocalizationSourceControl, Log, "Revision Control wrapper shutting down with checked out files.")
42 Если (bDidInitSCC)
44   Вызывает ISourceControlModule::Get().GetProvider().Close()
```

<a id="sym-953368"></a>

## FLocalizationSCC::CreateIfSCCEnabled

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 48 · function

```
TSharedPtr<FLocalizationSCC> FLocalizationSCC::CreateIfSCCEnabled(const EInitSCC InitSCC)
```

AST · строки 48–58

```
50 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::CreateIfSCCEnabled must be called on the game-thread"))
52 Если (ISourceControlModule::Get().IsEnabled())
54   Возвращает MakeShared<FLocalizationSCC>(InitSCC)
57 Возвращает nullptr
```

<a id="sym-953369"></a>

## FLocalizationSCC::BeginParallelTasks

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 60 · function

```
void FLocalizationSCC::BeginParallelTasks()
```

AST · строки 60–63

```
62 Операция — ++ParallelTasksCount
```

<a id="sym-953370"></a>

## FLocalizationSCC::EndParallelTasks

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 65 · function

```
bool FLocalizationSCC::EndParallelTasks(FText & OutError)
```

AST · строки 65–143

```
67 Объявляет — const uint16 PrevParallelTasksCount = ParallelTasksCount--;
68 Вызывает checkf(PrevParallelTasksCount > 0, TEXT("FLocalizationSCC::EndParallelTasks was called while no parallel tasks are running"))
69 Если (PrevParallelTasksCount > 1)
71   Возвращает true
74 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::EndParallelTasks must be called on the game-thread when closing the final block"))
76 Если (DeferredCheckedOutFiles.IsEmpty())
78   Возвращает true
81 Объявляет — TArray<FString> DeferredCheckedOutFilesArray = DeferredCheckedOutFiles.Array();
82 Вызывает DeferredCheckedOutFiles.Reset()
84 Если (!IsReady(OutError))
86   Возвращает false
90 Если (!USourceControlHelpers::CheckOutOrAddFiles(DeferredCheckedOutFilesArray))
92   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
95   Если (TArray<FSourceControlStateRef> SourceControlStates; SourceControlProvider.GetState(DeferredCheckedOutFilesArray, SourceControlStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded)
98     Вызывает check(DeferredCheckedOutFilesArray.Num() == SourceControlStates.Num())
100     Объявляет — TArray<FString> FilesToForceSync;
101     Цикл — for (int32 Index = 0; Index < DeferredCheckedOutFilesArray.Num(); ++Index)
103       Объявляет — FString& DeferredCheckedOutFile = DeferredCheckedOutFilesArray[Index];
104       Объявляет — const FSourceControlStateRef& SourceControlState = SourceControlStates[Index];
106       Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
108         Вызывает CheckedOutFiles.Add(MoveTemp(DeferredCheckedOutFile))
110       Иначе
112         Вызывает FilesToForceSync.Add(MoveTemp(DeferredCheckedOutFile))
116     Если (FilesToForceSync.Num() > 0)
119       Объявляет — TSharedRef<FSync> ForceSyncOperation = ISourceControlOperation::Create<FSync>();
120       Вызывает ForceSyncOperation->SetForce(true)
121       Вызывает ForceSyncOperation->SetLastSyncedFlag(true)
123       Вызывает SourceControlProvider.Execute(ForceSyncOperation, FilesToForceSync)
126     Записывает в OutError значение FText::Format(LOCTEXT("EndParallelTasksFailed.WithFiles", "FLocalizationSCC::EndParallelTasks failed to check-out or add: {0}"), FText::FromString(FString::Join(FilesToForceSync, TEXT(", "))))
128   Иначе
130     Записывает в OutError значение LOCTEXT("EndParallelTasksFailed.Generic", "FLocalizationSCC::EndParallelTasksFailed failed to check-out or add some files, but querying the file states also failed")
132   Возвращает false
134 Иначе
136   Перебор — for (FString& DeferredCheckedOutFile : DeferredCheckedOutFilesArray)
138     Вызывает CheckedOutFiles.Add(MoveTemp(DeferredCheckedOutFile))
142 Возвращает true
```

<a id="sym-953371"></a>

## FLocalizationSCC::CheckOutFile

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 145 · function

```
bool FLocalizationSCC::CheckOutFile(const FString & InFile,FText & OutError)
```

AST · строки 145–218

```
147 Если (InFile.IsEmpty())
149   Записывает в OutError значение LOCTEXT("InvalidFileSpecified", "Could not checkout file at invalid path.")
150   Возвращает false
153 Если (InFile.StartsWith(TEXT("\\\\")))
156   Возвращает true
159 Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InFile);
161 Если (ParallelTasksCount > 0)
163   Объявляет — UE::TScopeLock _(FilesMutex);
165   Если (CheckedOutFiles.Contains(AbsoluteFilename) || DeferredCheckedOutFiles.Contains(AbsoluteFilename))
167     Возвращает true
171   Если (IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); PlatformFile.IsReadOnly(*AbsoluteFilename))
174     Если (PlatformFile.SetReadOnly(*AbsoluteFilename, false))
176       Вызывает DeferredCheckedOutFiles.Add(MoveTemp(AbsoluteFilename))
178     Иначе
180       Записывает в OutError значение FText::Format(LOCTEXT("FailedToCheckOutFile", "Failed to make file writable '{0}'."), FText::FromString(AbsoluteFilename))
181       Возвращает false
184   Иначе
186     Вызывает DeferredCheckedOutFiles.Add(MoveTemp(AbsoluteFilename))
189   Возвращает true
192 Если (!IsReady(OutError))
194   Возвращает false
197 Если (CheckedOutFiles.Contains(AbsoluteFilename))
199   Возвращает true
202 Если (!USourceControlHelpers::CheckOutOrAddFile(AbsoluteFilename))
204   Записывает в OutError значение USourceControlHelpers::LastErrorMsg()
205   Возвращает false
209 Если (IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); PlatformFile.IsReadOnly(*AbsoluteFilename))
212   Вызывает PlatformFile.SetReadOnly(*AbsoluteFilename, false)
215 Вызывает CheckedOutFiles.Add(MoveTemp(AbsoluteFilename))
217 Возвращает true
```

<a id="sym-953372"></a>

## FLocalizationSCC::CheckinFiles

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 220 · function

```
bool FLocalizationSCC::CheckinFiles(const FText & InChangeDescription,FText & OutError)
```

AST · строки 220–275

```
222 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::CheckinFiles must be called on the game-thread"))
223 Вызывает checkf(ParallelTasksCount == 0, TEXT("FLocalizationSCC::CheckinFiles was called while parallel tasks are running"))
225 Если (CheckedOutFiles.IsEmpty())
227   Возвращает true
230 Если (!IsReady(OutError))
232   Возвращает false
235 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
239 Объявляет — TArray<FString> CheckedOutFilesArray = CheckedOutFiles.Array();
240 Вызывает USourceControlHelpers::RevertUnchangedFiles(SourceControlProvider, CheckedOutFilesArray)
243 Если (TArray<FSourceControlStateRef> SourceControlStates; SourceControlProvider.GetState(CheckedOutFilesArray, SourceControlStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded)
246   Вызывает check(CheckedOutFilesArray.Num() == SourceControlStates.Num())
248   Вызывает CheckedOutFiles.Reset()
249   Цикл — for (int32 Index = 0; Index < CheckedOutFilesArray.Num(); ++Index)
251     Объявляет — FString& CheckedOutFile = CheckedOutFilesArray[Index];
252     Объявляет — const FSourceControlStateRef& SourceControlState = SourceControlStates[Index];
254     Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
256       Вызывает CheckedOutFiles.Add(MoveTemp(CheckedOutFile))
262 Если (CheckedOutFiles.Num() > 0)
264   Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
265   Вызывает CheckInOperation->SetDescription(InChangeDescription)
266   Если (!SourceControlProvider.Execute(CheckInOperation, CheckedOutFiles.Array()))
268     Записывает в OutError значение LOCTEXT("FailedToCheckInFiles", "The checked out localization files could not be checked in.")
269     Возвращает false
271   Вызывает CheckedOutFiles.Reset()
274 Возвращает true
```

<a id="sym-953373"></a>

## FLocalizationSCC::CleanUp

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 277 · function

```
bool FLocalizationSCC::CleanUp(FText & OutError)
```

AST · строки 277–327

```
279 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::CleanUp must be called on the game-thread"))
280 Вызывает checkf(ParallelTasksCount == 0, TEXT("FLocalizationSCC::CleanUp was called while parallel tasks are running"))
282 Если (CheckedOutFiles.IsEmpty())
284   Возвращает true
287 Если (!IsReady(OutError))
289   Возвращает false
292 Объявляет — TArray<FString> CheckedOutFilesArray = CheckedOutFiles.Array();
293 Вызывает CheckedOutFiles.Reset()
296 Если (!USourceControlHelpers::RevertFiles(CheckedOutFilesArray))
298   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
301   Если (TArray<FSourceControlStateRef> SourceControlStates; SourceControlProvider.GetState(CheckedOutFilesArray, SourceControlStates, EStateCacheUsage::ForceUpdate) == ECommandResult::Succeeded)
304     Вызывает check(CheckedOutFilesArray.Num() == SourceControlStates.Num())
306     Цикл — for (int32 Index = 0; Index < CheckedOutFilesArray.Num(); ++Index)
308       Объявляет — FString& CheckedOutFile = CheckedOutFilesArray[Index];
309       Объявляет — const FSourceControlStateRef& SourceControlState = SourceControlStates[Index];
311       Если (SourceControlState->IsCheckedOut() || SourceControlState->IsAdded())
313         Вызывает CheckedOutFiles.Add(MoveTemp(CheckedOutFile))
317     Записывает в OutError значение FText::Format(LOCTEXT("CleanUpFailed.WithFiles", "FLocalizationSCC::CleanUp failed to revert: {0}"), FText::FromString(FString::Join(CheckedOutFiles, TEXT(", "))))
319   Иначе
321     Записывает в OutError значение LOCTEXT("CleanUpFailed.Generic", "FLocalizationSCC::CleanUp failed to revert some files, but querying the file states also failed")
323   Возвращает false
326 Возвращает true
```

<a id="sym-953374"></a>

## FLocalizationSCC::IsReady

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 329 · function

```
bool FLocalizationSCC::IsReady(FText & OutError) const
```

AST · строки 329–347

```
331 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::IsReady must be called on the game-thread"))
332 Вызывает checkf(ParallelTasksCount == 0, TEXT("FLocalizationSCC::IsReady was called while parallel tasks are running"))
334 Если (!ISourceControlModule::Get().IsEnabled())
336   Записывает в OutError значение LOCTEXT("SourceControlNotEnabled", "Revision control is not enabled.")
337   Возвращает false
340 Если (!ISourceControlModule::Get().GetProvider().IsAvailable())
342   Записывает в OutError значение LOCTEXT("SourceControlNotAvailable", "Revision control server is currently not available.")
343   Возвращает false
346 Возвращает true
```

<a id="sym-953375"></a>

## FLocalizationSCC::RevertFile

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 349 · function

```
bool FLocalizationSCC::RevertFile(const FString & InFile,FText & OutError)
```

AST · строки 349–376

```
351 Вызывает checkf(IsInGameThread(), TEXT("FLocalizationSCC::RevertFile must be called on the game-thread"))
352 Вызывает checkf(ParallelTasksCount == 0, TEXT("FLocalizationSCC::RevertFile was called while parallel tasks are running"))
354 Если (InFile.IsEmpty() || InFile.StartsWith(TEXT("\\\\")))
356   Записывает в OutError значение LOCTEXT("CouldNotRevertFile", "Could not revert file.")
357   Возвращает false
360 Если (!IsReady(OutError))
362   Возвращает false
365 Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(InFile);
367 Если (!USourceControlHelpers::RevertFile(AbsoluteFilename))
369   Записывает в OutError значение USourceControlHelpers::LastErrorMsg()
370   Возвращает false
373 Вызывает CheckedOutFiles.Remove(AbsoluteFilename)
375 Возвращает true
```

<a id="sym-953376"></a>

## FLocFileSCCNotifies::BeginParallelTasks

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 378 · function

```
void FLocFileSCCNotifies::BeginParallelTasks()
```

AST · строки 378–384

```
380 Если (SourceControlInfo)
382   Вызывает SourceControlInfo->BeginParallelTasks()
```

<a id="sym-953377"></a>

## FLocFileSCCNotifies::EndParallelTasks

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 386 · function

```
void FLocFileSCCNotifies::EndParallelTasks()
```

AST · строки 386–399

```
388 Если (SourceControlInfo)
390   Объявляет — FText ErrorMsg;
391   Если (!SourceControlInfo->EndParallelTasks(ErrorMsg))
393     Вызывает UE_LOGFMT(LogLocalizationSourceControl, Error, "{error}", ("error", ErrorMsg.ToString()), ("id", LocalizationSourceControlUtil::LocalizationLogIdentifier) )
```

<a id="sym-953378"></a>

## FLocFileSCCNotifies::PreFileWrite

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 401 · function

```
void FLocFileSCCNotifies::PreFileWrite(const FString & InFilename)
```

AST · строки 401–416

```
403 Если (SourceControlInfo && FPaths::FileExists(InFilename))
406   Объявляет — FText ErrorMsg;
407   Если (!SourceControlInfo->CheckOutFile(InFilename, ErrorMsg))
409     Вызывает UE_LOGFMT(LogLocalizationSourceControl, Error, "Failed to check out file '{file}'. {error}", ("file", InFilename), ("error", ErrorMsg.ToString()), ("id", LocalizationSourceControlUtil::LocalizationLogIdentifier) )
```

<a id="sym-953379"></a>

## FLocFileSCCNotifies::PostFileWrite

Source/Developer/Localization/Private/LocalizationSourceControlUtil.cpp, строка 418 · function

```
void FLocFileSCCNotifies::PostFileWrite(const FString & InFilename)
```

AST · строки 418–433

```
420 Если (SourceControlInfo)
423   Объявляет — FText ErrorMsg;
424   Если (!SourceControlInfo->CheckOutFile(InFilename, ErrorMsg))
426     Вызывает UE_LOGFMT(LogLocalizationSourceControl, Error, "Failed to check out file '{file}'. {error}", ("file", InFilename), ("error", ErrorMsg.ToString()), ("id", LocalizationSourceControlUtil::LocalizationLogIdentifier) )
```

<a id="sym-953380"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRootToken

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 22 · function

```
FString FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(const ELocalizationGatherPathRoot InPathRoot)
```

AST · строки 22–33

```
24 Выбор ветви — switch (InPathRoot)
26   Ветка ELocalizationGatherPathRoot::Engine
27     Возвращает TEXT("%LOCENGINEROOT%")
28   Ветка ELocalizationGatherPathRoot::Project
29     Возвращает TEXT("%LOCPROJECTROOT%")
32 Возвращает FString()
```

<a id="sym-953381"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRoot

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 35 · function

```
FString FLocalizationGatherPathRootUtil::GetResolvedPathRoot(const ELocalizationGatherPathRoot InPathRoot,const bool bIsEngineTarget)
```

AST · строки 35–49

```
37 Выбор ветви — switch (InPathRoot)
39   Ветка ELocalizationGatherPathRoot::Auto
40     Возвращает bIsEngineTarget ? FPaths::EngineDir() : FPaths::ProjectDir()
41   Ветка ELocalizationGatherPathRoot::Engine
42     Возвращает FPaths::EngineDir()
43   Ветка ELocalizationGatherPathRoot::Project
44     Возвращает FPaths::ProjectDir()
47 Вызывает checkf(0, TEXT("Unknown ELocalizationGatherPathRoot!"))
48 Возвращает FString()
```

<a id="sym-953382"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 51 · function

```
FText FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName(const ELocalizationGatherPathRoot InPathRoot,const bool bIsEngineTarget)
```

AST · строки 51–70

```
53 Объявляет — auto CreateProjectRootDisplayName = []() -> FText { return FText::Format(LOCTEXT("ProjectRootDisplayNameFmt", "{0}/"), FText::AsCultureInvariant(FApp::GetProjectName())); };
58 Выбор ветви — switch (InPathRoot)
60   Ветка ELocalizationGatherPathRoot::Auto
61     Возвращает bIsEngineTarget ? LOCTEXT("EngineRootDisplayName", "Engine/") : CreateProjectRootDisplayName()
62   Ветка ELocalizationGatherPathRoot::Engine
63     Возвращает LOCTEXT("EngineRootDisplayName", "Engine/")
64   Ветка ELocalizationGatherPathRoot::Project
65     Возвращает CreateProjectRootDisplayName()
68 Вызывает checkf(0, TEXT("Unknown ELocalizationGatherPathRoot!"))
69 Возвращает FText()
```

<a id="sym-953383"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName::__anon28954e320102

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 54 · function

```
FText FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName::__anon28954e320102()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает FText::Format(LOCTEXT("ProjectRootDisplayNameFmt", "{0}/"), FText::AsCultureInvariant(FApp::GetProjectName()))
```

<a id="sym-953384"></a>

## FGatherTextSearchDirectory::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 72 · function

```
bool FGatherTextSearchDirectory::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 72–111

```
74 Если (bIsEngineTarget && PathRoot == ELocalizationGatherPathRoot::Project)
76   Записывает в OutError значение LOCTEXT("EngineCannotUseProjectRootError", "Engine targets cannot use 'Project' as their path root.")
77   Возвращает false
80 Объявляет — FString ResolvedPath = FPaths::IsRelative(Path) ? FPaths::Combine(*FLocalizationGatherPathRootUtil::GetResolvedPathRoot(PathRoot, bIsEngineTarget), *Path) : Path;
81 Если (ResolvedPath.IsEmpty())
83   Записывает в OutError значение LOCTEXT("SearchDirectoryEmptyError", "Search directory not specified. Use \".\" to specify the root directory.")
84   Возвращает false
88 Объявляет — constexpr FAsciiSet Wildcards("*?");
89 Если (const TCHAR* FirstWildcard = FAsciiSet::FindFirstOrEnd(*ResolvedPath, Wildcards); *FirstWildcard != 0)
92   Записывает в ResolvedPath значение ResolvedPath.Left(UE_PTRDIFF_TO_INT32(FirstWildcard - *ResolvedPath))
93   Записывает в ResolvedPath значение FPaths::GetPath(MoveTemp(ResolvedPath))
97 Объявляет — FText InvalidPathReason;
98 Если (!FPaths::ValidatePath(ResolvedPath, &InvalidPathReason))
100   Записывает в OutError значение InvalidPathReason
101   Возвращает false
104 Если (!FPaths::DirectoryExists(ResolvedPath))
106   Записывает в OutError значение LOCTEXT("SearchDirectoryNonExistentError", "Search directory does not exist.")
107   Возвращает false
110 Возвращает true
```

<a id="sym-953385"></a>

## FGatherTextIncludePath::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 113 · function

```
bool FGatherTextIncludePath::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 113–128

```
115 Если (Pattern.IsEmpty())
117   Записывает в OutError значение LOCTEXT("IncludePathEmptyError", "Include path not specified. Use \".\" to specify the root directory.")
118   Возвращает false
121 Если (!Pattern.Contains(TEXT("*")))
123   Записывает в OutError значение LOCTEXT("IncludePathNoWildcardError", "Include path does not specify a wild card (\"*\"). Append \"*\" or only the file at the exact specified directory will be gathered from.")
124   Возвращает false
127 Возвращает true
```

<a id="sym-953386"></a>

## FGatherTextExcludePath::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 130 · function

```
bool FGatherTextExcludePath::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 130–145

```
132 Если (Pattern.IsEmpty())
134   Записывает в OutError значение LOCTEXT("ExcludePathEmptyError", "Exclude path not specified. Use \".\" to specify the root directory.")
135   Возвращает false
138 Если (!Pattern.Contains(TEXT("*")))
140   Записывает в OutError значение LOCTEXT("ExcludePathNoWildcardError", "Exclude path does not specify a wild card (\"*\"). Append \"*\" or only the file at the exact specified directory will be excluded.")
141   Возвращает false
144 Возвращает true
```

<a id="sym-953387"></a>

## FGatherTextFileExtension::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 147 · function

```
bool FGatherTextFileExtension::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 147–156

```
149 Если (Pattern.IsEmpty())
151   Записывает в OutError значение LOCTEXT("FileExtensionEmptyError", "File extension not specified.")
152   Возвращает false
155 Возвращает true
```

<a id="sym-953388"></a>

## FGatherTextFromTextFilesConfiguration::GetDefaultTextFileExtensions

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 158 · function

```
const TArray<FGatherTextFileExtension> & FGatherTextFromTextFilesConfiguration::GetDefaultTextFileExtensions()
```

Границы Ctags · строки 158–169

```
160 Объявляет — static const TArray<FGatherTextFileExtension> DefaultTextFileExtensions = []() { TArray<FGatherTextFileExtension> Result; Result.Add(FGatherTextFileExtension{TEXT("h")}); Result.Add(FGatherTextFileExtension{TEXT("cpp")}); Result.Add(FGatherTextFileExtension{TEXT("ini")}); return Result; }();
168 Возвращает DefaultTextFileExtensions
```

<a id="sym-953389"></a>

## FGatherTextFromTextFilesConfiguration::GetDefaultTextFileExtensions::__anon28954e320202

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 161 · function

```
FGatherTextFromTextFilesConfiguration::GetDefaultTextFileExtensions::__anon28954e320202()
```

Лямбда AST · строки 161–167

```
160 Захват лямбды — []
162 Объявляет — TArray<FGatherTextFileExtension> Result;
163 Вызывает Result.Add(FGatherTextFileExtension{TEXT("h")})
164 Вызывает Result.Add(FGatherTextFileExtension{TEXT("cpp")})
165 Вызывает Result.Add(FGatherTextFileExtension{TEXT("ini")})
166 Возвращает Result
```

<a id="sym-953390"></a>

## FGatherTextFromPackagesConfiguration::GetDefaultPackageFileExtensions

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 171 · function

```
const TArray<FGatherTextFileExtension> & FGatherTextFromPackagesConfiguration::GetDefaultPackageFileExtensions()
```

Границы Ctags · строки 171–181

```
173 Объявляет — static const TArray<FGatherTextFileExtension> DefaultPackageFileExtensions = []() { TArray<FGatherTextFileExtension> Result; Result.Add(FGatherTextFileExtension{TEXT("umap")}); Result.Add(FGatherTextFileExtension{TEXT("uasset")}); return Result; }();
180 Возвращает DefaultPackageFileExtensions
```

<a id="sym-953391"></a>

## FGatherTextFromPackagesConfiguration::GetDefaultPackageFileExtensions::__anon28954e320302

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 174 · function

```
FGatherTextFromPackagesConfiguration::GetDefaultPackageFileExtensions::__anon28954e320302()
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — []
175 Объявляет — TArray<FGatherTextFileExtension> Result;
176 Вызывает Result.Add(FGatherTextFileExtension{TEXT("umap")})
177 Вызывает Result.Add(FGatherTextFileExtension{TEXT("uasset")})
178 Возвращает Result
```

<a id="sym-953392"></a>

## FGatherTextFromTextFilesConfiguration::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 183 · function

```
bool FGatherTextFromTextFilesConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 183–210

```
185 Объявляет — const auto& InvalidSearchDirectoryPredicate = [bIsEngineTarget](const FGatherTextSearchDirectory& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
190 Объявляет — const auto& InvalidExcludePathPredicate = [bIsEngineTarget](const FGatherTextExcludePath& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
195 Объявляет — const auto& InvalidFileExtensionPredicate = [bIsEngineTarget](const FGatherTextFileExtension& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
201 Если (SearchDirectories.Num() > 0 && !SearchDirectories.ContainsByPredicate(InvalidSearchDirectoryPredicate) && !ExcludePathWildcards.ContainsByPredicate(InvalidExcludePathPredicate) && FileExtensions.Num() > 0 && !FileExtensions.ContainsByPredicate(InvalidFileExtensionPredicate))
205   Возвращает true
208 Записывает в OutError значение LOCTEXT("InvalidGatherTextFromFilesConfigurationError", "Must have at least one search directory, one file extension, and no invalid settings.")
209 Возвращает false
```

<a id="sym-953393"></a>

## FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320402

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 186 · function

```
bool FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320402(const FGatherTextSearchDirectory& Element)
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [bIsEngineTarget]
187 Объявляет — FText ElementError;
188 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953394"></a>

## FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320502

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 191 · function

```
bool FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320502(const FGatherTextExcludePath& Element)
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [bIsEngineTarget]
192 Объявляет — FText ElementError;
193 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953395"></a>

## FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320602

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 196 · function

```
bool FGatherTextFromTextFilesConfiguration::Validate::__anon28954e320602(const FGatherTextFileExtension& Element)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [bIsEngineTarget]
197 Объявляет — FText ElementError;
198 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953396"></a>

## FGatherTextFromPackagesConfiguration::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 212 · function

```
bool FGatherTextFromPackagesConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 212–245

```
214 Объявляет — const auto& InvalidIncludePathPredicate = [bIsEngineTarget](const FGatherTextIncludePath& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
219 Объявляет — const auto& InvalidExcludePathPredicate = [bIsEngineTarget](const FGatherTextExcludePath& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
224 Объявляет — const auto& InvalidFileExtensionPredicate = [bIsEngineTarget](const FGatherTextFileExtension& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
229 Объявляет — const auto& InvalidMetaDataKeySpecificationPredicate = [bIsEngineTarget](const FMetaDataKeyGatherSpecification& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
235 Если (IncludePathWildcards.Num() > 0 && !IncludePathWildcards.ContainsByPredicate(InvalidIncludePathPredicate) && !ExcludePathWildcards.ContainsByPredicate(InvalidExcludePathPredicate) && FileExtensions.Num() > 0 && !FileExtensions.ContainsByPredicate(InvalidFileExtensionPredicate) && !MetadataKeySpecifications.ContainsByPredicate(InvalidMetaDataKeySpecificationPredicate))
240   Возвращает true
243 Записывает в OutError значение LOCTEXT("InvalidGatherTextFromPackagesConfigurationError", "Must have at least one include path, one file extension, and no invalid settings.")
244 Возвращает false
```

<a id="sym-953397"></a>

## FGatherTextFromPackagesConfiguration::Validate::__anon28954e320702

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 215 · function

```
bool FGatherTextFromPackagesConfiguration::Validate::__anon28954e320702(const FGatherTextIncludePath& Element)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [bIsEngineTarget]
216 Объявляет — FText ElementError;
217 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953398"></a>

## FGatherTextFromPackagesConfiguration::Validate::__anon28954e320802

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 220 · function

```
bool FGatherTextFromPackagesConfiguration::Validate::__anon28954e320802(const FGatherTextExcludePath& Element)
```

Лямбда AST · строки 220–223

```
219 Захват лямбды — [bIsEngineTarget]
221 Объявляет — FText ElementError;
222 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953399"></a>

## FGatherTextFromPackagesConfiguration::Validate::__anon28954e320902

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 225 · function

```
bool FGatherTextFromPackagesConfiguration::Validate::__anon28954e320902(const FGatherTextFileExtension& Element)
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [bIsEngineTarget]
226 Объявляет — FText ElementError;
227 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953400"></a>

## FGatherTextFromPackagesConfiguration::Validate::__anon28954e320a02

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 230 · function

```
bool FGatherTextFromPackagesConfiguration::Validate::__anon28954e320a02(const FMetaDataKeyGatherSpecification& Element)
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [bIsEngineTarget]
231 Объявляет — FText ElementError;
232 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953401"></a>

## FMetaDataTextKeyPattern::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 247 · function

```
bool FMetaDataTextKeyPattern::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 247–259

```
249 Перебор — for (const auto& PossiblePlaceHolder : GetPossiblePlaceHolders())
251   Если (Pattern.Contains(PossiblePlaceHolder))
253     Возвращает true
257 Записывает в OutError значение LOCTEXT("NoMetaDataLocalizationKeyPlaceHolderError", "No place holders used. All generated keys will conflict!")
258 Возвращает false
```

<a id="sym-953402"></a>

## FMetaDataTextKeyPattern::GetPossiblePlaceHolders

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 261 · function

```
const TArray<FString> & FMetaDataTextKeyPattern::GetPossiblePlaceHolders()
```

Границы Ctags · строки 261–272

```
263 Объявляет — static const TArray<FString> PossiblePlaceHolders = []() -> TArray<FString> { TArray<FString> Result; Result.Add(TEXT("{FieldPath}")); Result.Add(TEXT("{MetaDataValue}")); return Result; }();
271 Возвращает PossiblePlaceHolders
```

<a id="sym-953403"></a>

## FMetaDataTextKeyPattern::GetPossiblePlaceHolders::__anon28954e320b02

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 264 · function

```
TArray<FString> FMetaDataTextKeyPattern::GetPossiblePlaceHolders::__anon28954e320b02()
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — []
265 Объявляет — TArray<FString> Result;
266 Вызывает Result.Add(TEXT("{FieldPath}"))
267 Вызывает Result.Add(TEXT("{MetaDataValue}"))
268 Возвращает Result
```

<a id="sym-953404"></a>

## FMetaDataKeyName::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 274 · function

```
bool FMetaDataKeyName::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 274–283

```
276 Если (Name.IsEmpty())
278   Записывает в OutError значение LOCTEXT("MetaDataKeyNameEmptyError", "Meta data key not specified.")
279   Возвращает false
282 Возвращает true
```

<a id="sym-953405"></a>

## FMetaDataKeyGatherSpecification::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 285 · function

```
bool FMetaDataKeyGatherSpecification::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 285–288

```
287 Возвращает MetaDataKey.Validate(bIsEngineTarget, OutError) && TextKeyPattern.Validate(bIsEngineTarget, OutError)
```

<a id="sym-953406"></a>

## FGatherTextFromMetaDataConfiguration::Validate

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 290 · function

```
bool FGatherTextFromMetaDataConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

AST · строки 290–317

```
292 Объявляет — const auto& InvalidIncludePathPredicate = [bIsEngineTarget](const FGatherTextIncludePath& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
297 Объявляет — const auto& InvalidExcludePathPredicate = [bIsEngineTarget](const FGatherTextExcludePath& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
302 Объявляет — const auto& InvalidMetaDataKeySpecificationPredicate = [bIsEngineTarget](const FMetaDataKeyGatherSpecification& Element) -> bool { FText ElementError; return !(Element.Validate(bIsEngineTarget, ElementError)); };
308 Если (IncludePathWildcards.Num() > 0 && !IncludePathWildcards.ContainsByPredicate(InvalidIncludePathPredicate) && !ExcludePathWildcards.ContainsByPredicate(InvalidExcludePathPredicate) && KeySpecifications.Num() > 0 && !KeySpecifications.ContainsByPredicate(InvalidMetaDataKeySpecificationPredicate))
312   Возвращает true
315 Записывает в OutError значение LOCTEXT("InvalidGatherTextFromMetadataConfigurationError", "Must have at least one include path, one meta data key specification, and no invalid settings.")
316 Возвращает false
```

<a id="sym-953407"></a>

## FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320c02

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 293 · function

```
bool FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320c02(const FGatherTextIncludePath& Element)
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [bIsEngineTarget]
294 Объявляет — FText ElementError;
295 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953408"></a>

## FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320d02

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 298 · function

```
bool FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320d02(const FGatherTextExcludePath& Element)
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [bIsEngineTarget]
299 Объявляет — FText ElementError;
300 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953409"></a>

## FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320e02

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 303 · function

```
bool FGatherTextFromMetaDataConfiguration::Validate::__anon28954e320e02(const FMetaDataKeyGatherSpecification& Element)
```

Лямбда AST · строки 303–306

```
302 Захват лямбды — [bIsEngineTarget]
304 Объявляет — FText ElementError;
305 Возвращает !(Element.Validate(bIsEngineTarget, ElementError))
```

<a id="sym-953410"></a>

## __anon28954e320f11::FWordCountCSVParser::Execute

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 326 · function

```
bool __anon28954e320f11::FWordCountCSVParser::Execute(FLocalizationTargetSettings & Target,const FString & CSVFilePath)
```

AST · строки 326–365

```
329 Объявляет — FString CSVString;
330 Если (!FFileHelper::LoadFileToString(CSVString, *CSVFilePath))
332   Возвращает false
336 Объявляет — FCsvParser CSVParser(CSVString);
337 Объявляет — const FCsvParser::FRows& CSVRows = CSVParser.GetRows();
340 Объявляет — FWordCountCSVParser Instance(Target);
343 Если ( !(CSVRows.Num() > 0) ||!Instance.ParseHeaderRow(CSVRows[0]) )
345   Возвращает false
349 Объявляет — TMap<FString, uint32> WordCounts;
350 Если ( !Instance.ParseWordCountRow(CSVRows.Top(), WordCounts) )
352   Возвращает false
355 Перебор — for (FCultureStatistics& SupportedCultureStatistics : Target.SupportedCulturesStatistics)
357   Объявляет — uint32* SupportedWordCount = WordCounts.Find(SupportedCultureStatistics.CultureName);
358   Если (SupportedWordCount)
360     Записывает в SupportedCultureStatistics.WordCount значение *SupportedWordCount
364 Возвращает true
```

<a id="sym-953411"></a>

## __anon28954e320f11::FWordCountCSVParser::FWordCountCSVParser

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 368 · function

```
__anon28954e320f11::FWordCountCSVParser::FWordCountCSVParser(FLocalizationTargetSettings & InTarget)
```

AST · строки 368–372

```
370 Вызывает MandatoryColumnNames.Add( TEXT("Date/Time") )
371 Вызывает MandatoryColumnNames.Add( TEXT("Word Count") )
```

<a id="sym-953412"></a>

## __anon28954e320f11::FWordCountCSVParser::ParseHeaderRow

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 374 · function

```
bool __anon28954e320f11::FWordCountCSVParser::ParseHeaderRow(const FRow & HeaderRow)
```

AST · строки 374–407

```
377 Объявляет — const bool IsHeaderRowValid = [&]() -> bool { if (HeaderRow.Num() < MandatoryColumnNames.Num()) { // Not enough columns present to represent the mandatory columns. return false; } for (int32 i = 0; i < MandatoryColumnNames.Num(); ++i) { if (!MandatoryColumnNames[i].Equals(HeaderRow[i])) { return false; } } return true; }();
395 Если (!IsHeaderRowValid)
397   Возвращает false
401 Цикл — for (int32 i = MandatoryColumnNames.Num(); i < HeaderRow.Num(); ++i)
403   Вызывает CultureNames.Add(HeaderRow[i])
406 Возвращает true
```

<a id="sym-953413"></a>

## __anon28954e320f11::FWordCountCSVParser::ParseHeaderRow::__anon28954e321002

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 378 · function

```
bool __anon28954e320f11::FWordCountCSVParser::ParseHeaderRow::__anon28954e321002()
```

Лямбда AST · строки 378–393

```
377 Захват лямбды — [&]
379 Если (HeaderRow.Num() < MandatoryColumnNames.Num())
382   Возвращает false
384 Цикл — for (int32 i = 0; i < MandatoryColumnNames.Num(); ++i)
386   Если (!MandatoryColumnNames[i].Equals(HeaderRow[i]))
388     Возвращает false
392 Возвращает true
```

<a id="sym-953414"></a>

## __anon28954e320f11::FWordCountCSVParser::ParseWordCountRow

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 409 · function

```
bool __anon28954e320f11::FWordCountCSVParser::ParseWordCountRow(const FRow & WordCountRow,TMap<FString,uint32> & OutCultureWordCounts)
```

AST · строки 409–443

```
412 Объявляет — bool IsRowValid = [&]() -> bool { if (WordCountRow.Num() != MandatoryColumnNames.Num() + CultureNames.Num()) { return false; } return true; }();
422 Если (!IsRowValid)
424   Возвращает false
428 Объявляет — FDateTime TimeStamp;
429 Если (!FDateTime::Parse(WordCountRow[0], TimeStamp))
431   Возвращает false
435 Цикл — for (int32 j = MandatoryColumnNames.Num(); j < WordCountRow.Num(); ++j)
437   Объявляет — const uint32 WordCount = static_cast<uint32>( FCString::Atoi(WordCountRow[j]) );
438   Объявляет — const int32 CultureIndex = j - MandatoryColumnNames.Num();
439   Записывает в OutCultureWordCounts.FindOrAdd(CultureNames[CultureIndex]) значение WordCount
442 Возвращает true
```

<a id="sym-953415"></a>

## __anon28954e320f11::FWordCountCSVParser::ParseWordCountRow::__anon28954e321102

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 413 · function

```
bool __anon28954e320f11::FWordCountCSVParser::ParseWordCountRow::__anon28954e321102()
```

Лямбда AST · строки 413–420

```
412 Захват лямбды — [&]
414 Если (WordCountRow.Num() != MandatoryColumnNames.Num() + CultureNames.Num())
416   Возвращает false
419 Возвращает true
```

<a id="sym-953416"></a>

## ULocalizationTarget::ULocalizationTarget

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 451 · function

```
ULocalizationTarget::ULocalizationTarget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 451–457

```
453 Если (IsTemplate())
455   Записывает в Settings.Guid значение FGuid()
```

<a id="sym-953417"></a>

## ULocalizationTarget::PostEditChangeProperty

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 460 · function

```
void ULocalizationTarget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 460–470

```
462 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
465 Объявляет — ULocalizationTargetSet* const LocalizationTargetSet = Cast<ULocalizationTargetSet>(GetOuter());
466 Если (LocalizationTargetSet)
468   Вызывает LocalizationTargetSet->PostEditChange()
```

<a id="sym-953418"></a>

## ULocalizationTarget::IsMemberOfEngineTargetSet

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 473 · function

```
bool ULocalizationTarget::IsMemberOfEngineTargetSet() const
```

AST · строки 473–477

```
475 Объявляет — ULocalizationTargetSet* const TargetSet = CastChecked<ULocalizationTargetSet>(GetOuter());
476 Возвращает TargetSet == ULocalizationSettings::GetEngineTargetSet()
```

<a id="sym-953419"></a>

## ULocalizationTarget::UpdateWordCountsFromCSV

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 479 · function

```
bool ULocalizationTarget::UpdateWordCountsFromCSV()
```

AST · строки 479–491

```
481 Объявляет — const FString CSVFilePath = LocalizationConfigurationScript::GetWordCountCSVPath(this);
482 Объявляет — const bool Succeeded = FWordCountCSVParser::Execute(Settings, CSVFilePath);
483 Если (!Succeeded)
485   Перебор — for (FCultureStatistics& CultureStatistics : Settings.SupportedCulturesStatistics)
487     Записывает в CultureStatistics.WordCount значение 0
490 Возвращает Succeeded
```

<a id="sym-953420"></a>

## ULocalizationTarget::UpdateStatusFromConflictReport

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 493 · function

```
void ULocalizationTarget::UpdateStatusFromConflictReport()
```

AST · строки 493–513

```
495 Объявляет — const FString ConflictReportFilePath = LocalizationConfigurationScript::GetConflictReportPath(this);
496 Объявляет — const int64 ConflictReportFileSize = IFileManager::Get().FileSize(*ConflictReportFilePath);
498 Выбор ветви — switch (ConflictReportFileSize)
500   Ветка INDEX_NONE
502     Записывает в Settings.ConflictStatus значение ELocalizationTargetConflictStatus::Unknown
503     Выходит из ближайшего цикла или switch — break;
504   Ветка 0
506     Записывает в Settings.ConflictStatus значение ELocalizationTargetConflictStatus::Clear
507     Выходит из ближайшего цикла или switch — break;
508   Ветка default
510     Записывает в Settings.ConflictStatus значение ELocalizationTargetConflictStatus::ConflictsPresent
511     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-953421"></a>

## ULocalizationTarget::RenameTargetAndFiles

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 515 · function

```
bool ULocalizationTarget::RenameTargetAndFiles(const FString & NewName)
```

AST · строки 515–638

```
517 Объявляет — bool HasCompletelySucceeded = true;
518 Объявляет — ISourceControlModule& SourceControl = ISourceControlModule::Get();
519 Объявляет — ISourceControlProvider& SourceControlProvider = SourceControl.GetProvider();
520 Объявляет — const bool CanUseSourceControl = SourceControl.IsEnabled() && SourceControlProvider.IsEnabled() && SourceControlProvider.IsAvailable();
522 Объявляет — const auto& TryDelete = [&](const FString& Path) -> bool { const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(*Path, EStateCacheUsage::Use); // Should only use source control if the file is actually under source control. if (CanUseSourceControl && SourceControlState.IsValid() && !SourceControlState->CanAdd()) { // File is already marked for deletion. if (SourceControlState->IsDeleted()) { return true; } else { // File is in some modified source control state, needs to be reverted. if (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut()) { if (SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), *Path) != ECommandResult::Succeeded) { return false; } } // File needs to be deleted. if (SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), *Path) == ECommandResult::Succeeded) { return true; } } } // Attempt local deletion. else if (IFileManager::Get().Delete(*Path, false, true)) { return true; } return false; };
562 Объявляет — const TArray<FString>& ScriptPaths = LocalizationConfigurationScript::GetConfigPaths(this);
563 Перебор — for (const FString& ScriptPath : ScriptPaths)
565   Если (!TryDelete(ScriptPath))
567     Записывает в HasCompletelySucceeded значение false
571 Объявляет — const TArray<FString> OldPaths = LocalizationConfigurationScript::GetOutputFilePaths(this);
574 Записывает в Settings.Name значение NewName
576 Объявляет — const TArray<FString> NewPaths = LocalizationConfigurationScript::GetOutputFilePaths(this);
579 Вызывает check(OldPaths.Num() == NewPaths.Num())
580 Цикл — for (int32 i = 0; i < OldPaths.Num(); ++i)
582   Если (IFileManager::Get().Move(*NewPaths[i], *OldPaths[i], true, true, false, true))
584     Если (CanUseSourceControl)
587       Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), *NewPaths[i]) != ECommandResult::Succeeded)
589         Записывает в HasCompletelySucceeded значение false
593     Объявляет — bool ShouldUseSourceControl = false;
595     Если (CanUseSourceControl)
597       Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(*OldPaths[i], EStateCacheUsage::Use);
598       Если (SourceControlState->IsSourceControlled())
600         Записывает в ShouldUseSourceControl значение true
605     Если (ShouldUseSourceControl)
608       Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), *OldPaths[i]) != ECommandResult::Succeeded)
610         Записывает в HasCompletelySucceeded значение false
614     Иначе
617       Если ( (FPaths::DirectoryExists(OldPaths[i]) && !IFileManager::Get().DeleteDirectory(*OldPaths[i], false, true)) || (FPaths::FileExists(OldPaths[i]) && !IFileManager::Get().Delete(*OldPaths[i], false, true)) )
620         Записывает в HasCompletelySucceeded значение false
627 Вызывает LocalizationConfigurationScript::GenerateAllConfigFiles(this)
637 Возвращает HasCompletelySucceeded
```

<a id="sym-953422"></a>

## ULocalizationTarget::RenameTargetAndFiles::__anon28954e321202

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 523 · function

```
bool ULocalizationTarget::RenameTargetAndFiles::__anon28954e321202(const FString& Path)
```

Лямбда AST · строки 523–559

```
522 Захват лямбды — [&]
524 Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(*Path, EStateCacheUsage::Use);
527 Если (CanUseSourceControl && SourceControlState.IsValid() && !SourceControlState->CanAdd())
530   Если (SourceControlState->IsDeleted())
532     Возвращает true
534   Иначе
537     Если (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut())
539       Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), *Path) != ECommandResult::Succeeded)
541         Возвращает false
546     Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), *Path) == ECommandResult::Succeeded)
548       Возвращает true
553 Иначе
553   Если (IFileManager::Get().Delete(*Path, false, true))
555     Возвращает true
558 Возвращает false
```

<a id="sym-953423"></a>

## ULocalizationTarget::DeleteFiles

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 640 · function

```
bool ULocalizationTarget::DeleteFiles(const FString * const Culture) const
```

AST · строки 640–743

```
642 Объявляет — bool HasCompletelySucceeded = true;
643 Объявляет — ISourceControlModule& SourceControl = ISourceControlModule::Get();
644 Объявляет — ISourceControlProvider& SourceControlProvider = SourceControl.GetProvider();
646 Объявляет — const FString DataDirectory = LocalizationConfigurationScript::GetDataDirectory(this) / (Culture ? *Culture : FString());
650 Объявляет — TArray<FString> FilesInDataDirectory;
651 Вызывает IFileManager::Get().FindFilesRecursive(FilesInDataDirectory, *DataDirectory, TEXT("*"), true, false)
653 Объявляет — TArray<FSourceControlStateRef> SourceControlStates;
654 Объявляет — ECommandResult::Type Result = SourceControlProvider.GetState( FilesInDataDirectory, SourceControlStates, EStateCacheUsage::ForceUpdate );
655 Если (Result == ECommandResult::Succeeded)
657   Объявляет — TArray<FString> FilesToRevert;
658   Объявляет — TArray<FString> FilesToDelete;
660   Перебор — for (const FSourceControlStateRef& SourceControlState : SourceControlStates)
663     Если (SourceControlState->IsAdded())
665       Вызывает FilesToRevert.Add(SourceControlState->GetFilename())
668     Иначе
668       Если (SourceControlState->IsCheckedOut())
670         Вызывает FilesToRevert.Add(SourceControlState->GetFilename())
671         Вызывает FilesToDelete.Add(SourceControlState->GetFilename())
674       Иначе
674         Если (SourceControlState->IsSourceControlled() && !SourceControlState->IsDeleted())
676           Вызывает FilesToDelete.Add(SourceControlState->GetFilename())
680   Объявляет — const bool WasSuccessfullyReverted = FilesToRevert.Num() == 0 || SourceControlProvider.Execute( ISourceControlOperation::Create<FRevert>(), FilesToRevert ) == ECommandResult::Succeeded;
681   Объявляет — const bool WasSuccessfullyDeleted = FilesToDelete.Num() == 0 || SourceControlProvider.Execute( ISourceControlOperation::Create<FDelete>(), FilesToDelete ) == ECommandResult::Succeeded;
682   Записывает в HasCompletelySucceeded значение HasCompletelySucceeded && WasSuccessfullyReverted && WasSuccessfullyDeleted
687 Если (!IFileManager::Get().DeleteDirectory(*DataDirectory, false, true))
689   Записывает в HasCompletelySucceeded значение false
693 Если (!Culture)
695   Объявляет — const TArray<FString>& ScriptPaths = LocalizationConfigurationScript::GetConfigPaths(this);
699   Объявляет — TArray<FSourceControlStateRef> SourceControlStates;
700   Объявляет — ECommandResult::Type Result = SourceControlProvider.GetState( ScriptPaths, SourceControlStates, EStateCacheUsage::ForceUpdate );
701   Если (Result == ECommandResult::Succeeded)
703     Объявляет — TArray<FString> FilesToRevert;
704     Объявляет — TArray<FString> FilesToDelete;
706     Перебор — for (const FSourceControlStateRef& SourceControlState : SourceControlStates)
709       Если (SourceControlState->IsAdded())
711         Вызывает FilesToRevert.Add(SourceControlState->GetFilename())
714       Иначе
714         Если (SourceControlState->IsCheckedOut())
716           Вызывает FilesToRevert.Add(SourceControlState->GetFilename())
717           Вызывает FilesToDelete.Add(SourceControlState->GetFilename())
720         Иначе
720           Если (SourceControlState->IsSourceControlled() && !SourceControlState->IsDeleted())
722             Вызывает FilesToDelete.Add(SourceControlState->GetFilename())
726     Объявляет — const bool WasSuccessfullyReverted = FilesToRevert.Num() == 0 || SourceControlProvider.Execute( ISourceControlOperation::Create<FRevert>(), FilesToRevert ) == ECommandResult::Succeeded;
727     Объявляет — const bool WasSuccessfullyDeleted = FilesToDelete.Num() == 0 || SourceControlProvider.Execute( ISourceControlOperation::Create<FDelete>(), FilesToDelete ) == ECommandResult::Succeeded;
728     Записывает в HasCompletelySucceeded значение HasCompletelySucceeded && WasSuccessfullyReverted && WasSuccessfullyDeleted
733   Перебор — for (const FString& ScriptPath : ScriptPaths)
735     Если (!IFileManager::Get().Delete(*ScriptPath, false, true))
737       Записывает в HasCompletelySucceeded значение false
742 Возвращает HasCompletelySucceeded
```

<a id="sym-953424"></a>

## ULocalizationTargetSet::PostEditChangeProperty

Source/Developer/Localization/Private/LocalizationTargetTypes.cpp, строка 746 · function

```
void ULocalizationTargetSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 746–756

```
748 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
751 Объявляет — ULocalizationSettings* const LocalizationSettings = Cast<ULocalizationSettings>(GetOuter());
752 Если (LocalizationSettings)
754   Вызывает LocalizationSettings->PostEditChange()
```

<a id="sym-953425"></a>

## GetPluralForm

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 16 · function

```
const TCHAR * GetPluralForm(const TCHAR * InCulture)
```

AST · строки 16–196

```
18 Операция — struct FPOCulturePluralForm { const TCHAR* CultureName; const TCHAR* PluralForm; }
24 Объявляет — static const FPOCulturePluralForm POCulturePluralForms[] = { { TEXT("ach"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("af"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ak"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("aln"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("am"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("am_ET"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("an"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ar"), TEXT("nplurals=6; plural=(n==0 ? 0 : n==1 ? 1 : n==2 ? 2 : n%100>=3 && n%100<=10 ? 3 : n%100>=11 && n%100<=99 ? 4 : 5);") }, { TEXT("ar_SA"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("arn"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("as"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ast"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ay"), TEXT("nplurals=1; plural=0;") }, { TEXT("az"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("bal"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("be"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("bg"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("bn"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("bo"), TEXT("nplurals=1; plural=0;") }, { TEXT("br"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("brx"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("bs"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("ca"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("cgg"), TEXT("nplurals=1; plural=0;") }, { TEXT("crh"), TEXT("nplurals=1; plural=0;") }, { TEXT("cs"), TEXT("nplurals=3; plural=(n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2;") }, { TEXT("csb"), TEXT("nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2;") }, { TEXT("cy"), TEXT("nplurals=4; plural=(n==1) ? 0 : (n==2) ? 1 : (n != 8 && n != 11) ? 2 : 3;") }, { TEXT("da"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("de"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("doi"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("dz"), TEXT("nplurals=1; plural=0;") }, { TEXT("el"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("en"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("eo"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("es"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("es_ar"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("et"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("eu"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("fa"), TEXT("nplurals=1; plural=0;") }, { TEXT("fi"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("fil"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("fo"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("fr"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("frp"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("fur"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("fy"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ga"), TEXT("nplurals=5; plural=(n==1 ? 0 : n==2 ? 1 : n<7 ? 2 : n<11 ? 3 : 4);") }, { TEXT("gd"), TEXT("nplurals=3; plural=(n < 2 ? 0 : n == 2 ? 1 : 2);") }, { TEXT("gl"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("gu"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("gun"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("ha"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("he"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("hi"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("hne"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("hr"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("hsb"), TEXT("nplurals=4; plural=(n%100==1 ? 0 : n%100==2 ? 1 : n%100==3 || n%100==4 ? 2 : 3);") }, { TEXT("ht"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("hu"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("hy"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ia"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("id"), TEXT("nplurals=1; plural=0;") }, { TEXT("ig"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ilo"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("is"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("it"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ja"), TEXT("nplurals=1; plural=0;") }, { TEXT("jv"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ka"), TEXT("nplurals=1; plural=0;") }, { TEXT("kk"), TEXT("nplurals=1; plural=0;") }, { TEXT("km"), TEXT("nplurals=1; plural=0;") }, { TEXT("kn"), TEXT("nplurals=1; plural=0;") }, { TEXT("ko"), TEXT("nplurals=1; plural=0;") }, { TEXT("ks"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ku"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("kw"), TEXT("nplurals=4; plural=(n==1) ? 0 : (n==2) ? 1 : (n == 3) ? 2 : 3;") }, { TEXT("ky"), TEXT("nplurals=1; plural=0;") }, { TEXT("la"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("lb"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("li"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ln"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("lo"), TEXT("nplurals=1; plural=0;") }, { TEXT("lt"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("lv"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n != 0 ? 1 : 2);") }, { TEXT("mai"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("mg"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("mi"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("mk"), TEXT("nplurals=2; plural=(n % 10 == 1 && n % 100 != 11) ? 0 : 1;") }, { TEXT("ml"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("mn"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("mr"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ms"), TEXT("nplurals=1; plural=0;") }, { TEXT("mt"), TEXT("nplurals=4; plural=(n==1 ? 0 : n==0 || ( n%100>1 && n%100<11) ? 1 : (n%100>10 && n%100<20 ) ? 2 : 3);") }, { TEXT("my"), TEXT("nplurals=1; plural=0;") }, { TEXT("nah"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nap"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nb"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nds"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ne"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nl"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nn"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("no"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("nr"), TEXT("nplurals=1; plural=0;") }, { TEXT("nso"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("oc"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("or"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("pa"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("pap"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("pl"), TEXT("nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("pms"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ps"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("pt"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("pt_BR"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("rm"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ro"), TEXT("nplurals=3; plural=(n==1?0:(((n%100>19)||((n%100==0)&&(n!=0)))?2:1));") }, { TEXT("ru"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("rw"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("sc"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("sco"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("se"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("si"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("sk"), TEXT("nplurals=3; plural=(n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2;") }, { TEXT("sl"), TEXT("nplurals=4; plural=(n%100==1 ? 0 : n%100==2 ? 1 : n%100==3 || n%100==4 ? 2 : 3);") }, { TEXT("sm"), TEXT("nplurals=1; plural=0;") }, { TEXT("sn"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("so"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("son"), TEXT("nplurals=1; plural=0;") }, { TEXT("sq"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("sr"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("st"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("su"), TEXT("nplurals=1; plural=0;") }, { TEXT("sv"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("sw"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("ta"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("te"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("tg"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("th"), TEXT("nplurals=1; plural=0;") }, { TEXT("ti"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("tk"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("tl"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("tlh"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("to"), TEXT("nplurals=1; plural=0;") }, { TEXT("tr"), TEXT("nplurals=1; plural=0;") }, { TEXT("tt"), TEXT("nplurals=1; plural=0;") }, { TEXT("udm"), TEXT("nplurals=1; plural=0;") }, { TEXT("ug"), TEXT("nplurals=1; plural=0;") }, { TEXT("uk"), TEXT("nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);") }, { TEXT("ur"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("uz"), TEXT("nplurals=1; plural=0;") }, { TEXT("ve"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("vi"), TEXT("nplurals=1; plural=0;") }, { TEXT("vls"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("wa"), TEXT("nplurals=2; plural=(n > 1);") }, { TEXT("wo"), TEXT("nplurals=1; plural=0;") }, { TEXT("xh"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("yi"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("yo"), TEXT("nplurals=2; plural=(n != 1);") }, { TEXT("zh"), TEXT("nplurals=1; plural=0;") }, { TEXT("zu"), TEXT("nplurals=2; plural=(n != 1);") }, };
187 Перебор — for (const FPOCulturePluralForm& POCulturePluralForm : POCulturePluralForms)
189   Если (FCString::Stricmp(POCulturePluralForm.CultureName, InCulture) == 0)
191     Возвращает POCulturePluralForm.PluralForm
195 Возвращает nullptr
```

<a id="sym-953426"></a>

## FindDelimitedString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 198 · function

```
bool FindDelimitedString(const FString & InStr,const FString & LeftDelim,const FString & RightDelim,FString & Result)
```

AST · строки 198–217

```
200 Объявляет — int32 Start = InStr.Find(LeftDelim, ESearchCase::CaseSensitive);
201 Объявляет — int32 End = InStr.Find(RightDelim, ESearchCase::CaseSensitive, ESearchDir::FromEnd);
202 Если (Start == INDEX_NONE || !(End > Start))
204   Возвращает false
206 Обновляет Start операцией += с LeftDelim.Len()
207 Если (Start >= End)
209   Записывает в Result значение TEXT("")
211 Иначе
213   Записывает в Result значение InStr.Mid(Start, End - Start)
216 Возвращает true
```

<a id="sym-953427"></a>

## FPortableObjectCulture::FPortableObjectCulture

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 219 · function

```
FPortableObjectCulture::FPortableObjectCulture(const FString & LangCode,const FString & PluralForms)
```

AST · строки 219–225

```
220 Инициализирует — : LanguageCode( LangCode ) , LanguagePluralForms( PluralForms ) , Culture( FInternationalization::Get().GetCulture( LangCode ) )
223 Пустое тело функции.
```

<a id="sym-953428"></a>

## FPortableObjectCulture::SetLanguageCode

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 227 · function

```
void FPortableObjectCulture::SetLanguageCode(const FString & LangCode)
```

AST · строки 227–231

```
229 Записывает в LanguageCode значение LangCode
230 Записывает в Culture значение FInternationalization::Get().GetCulture( LangCode )
```

<a id="sym-953429"></a>

## FPortableObjectCulture::Language

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 233 · function

```
FString FPortableObjectCulture::Language() const
```

AST · строки 233–243

```
235 Объявляет — FString Result;
236 Если ( Culture.IsValid() )
239   Записывает в Result значение Culture->GetTwoLetterISOLanguageName()
241 Возвращает Result
```

<a id="sym-953430"></a>

## FPortableObjectCulture::Country

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 245 · function

```
FString FPortableObjectCulture::Country() const
```

AST · строки 245–253

```
247 Объявляет — FString Result;
248 Если ( Culture.IsValid() )
250   Записывает в Result значение Culture->GetRegion()
252 Возвращает Result
```

<a id="sym-953431"></a>

## FPortableObjectCulture::Variant

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 255 · function

```
FString FPortableObjectCulture::Variant() const
```

AST · строки 255–263

```
257 Объявляет — FString Result;
258 Если ( Culture.IsValid() )
260   Записывает в Result значение Culture->GetVariant()
262 Возвращает Result
```

<a id="sym-953432"></a>

## FPortableObjectCulture::DisplayName

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 265 · function

```
FString FPortableObjectCulture::DisplayName() const
```

AST · строки 265–273

```
267 Объявляет — FString Result;
268 Если ( Culture.IsValid() )
270   Записывает в Result значение Culture->GetDisplayName()
272 Возвращает Result
```

<a id="sym-953433"></a>

## FPortableObjectCulture::EnglishName

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 275 · function

```
FString FPortableObjectCulture::EnglishName() const
```

AST · строки 275–283

```
277 Объявляет — FString Result;
278 Если ( Culture.IsValid() )
280   Записывает в Result значение Culture->GetEnglishName()
282 Возвращает Result
```

<a id="sym-953434"></a>

## FPortableObjectCulture::GetPluralForms

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 285 · function

```
FString FPortableObjectCulture::GetPluralForms() const
```

AST · строки 285–292

```
287 Если ( !LanguagePluralForms.IsEmpty() )
289   Возвращает LanguagePluralForms
291 Возвращает GetDefaultPluralForms()
```

<a id="sym-953435"></a>

## FPortableObjectCulture::GetDefaultPluralForms

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 294 · function

```
FString FPortableObjectCulture::GetDefaultPluralForms() const
```

AST · строки 294–332

```
296 Объявляет — FString Result;
297 Если ( LanguageCode.IsEmpty() )
299   Возвращает Result
302 Если ( const TCHAR* LanguageCodePair = GetPluralForm( *GetLanguageCode() ) )
304   Записывает в Result значение LanguageCodePair
306 Иначе
306   Если ( const TCHAR* LangCountryVariantPair = GetPluralForm( *( Language() + TEXT("_") + Country() + TEXT("@") + Variant() ) ) )
308     Записывает в Result значение LangCountryVariantPair
310   Иначе
310     Если ( const TCHAR* LangCountryPair = GetPluralForm( *( Language() + TEXT("_") + Country() ) ) )
312       Записывает в Result значение LangCountryPair
314     Иначе
314       Если ( const TCHAR* LangPair = GetPluralForm( *Language() ) )
316         Записывает в Result значение LangPair
318       Иначе
320         Объявляет — const TCHAR* Fallback = GetPluralForm( TEXT("en") );
321         Если ( Fallback )
323           Записывает в Result значение Fallback
325         Иначе
327           Записывает в Result значение TEXT("nplurals=2; plural=(n != 1);")
331 Возвращает Result
```

<a id="sym-953436"></a>

## FPortableObjectHeader::ToString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 335 · function

```
FString FPortableObjectHeader::ToString() const
```

AST · строки 335–354

```
337 Объявляет — FString Result;
338 Перебор — for( const FString& Comment : Comments )
340   Обновляет Result операцией += с FString::Printf(TEXT("# %s%s"), *Comment, NewLineDelimiter)
343 Обновляет Result операцией += с FString::Printf(TEXT("msgid \"\"%s"), NewLineDelimiter)
344 Обновляет Result операцией += с FString::Printf(TEXT("msgstr \"\"%s"), NewLineDelimiter)
346 Перебор — for( auto Entry : HeaderEntries )
348   Объявляет — const FString& Key = Entry.Key;
349   Объявляет — const FString& Value = Entry.Value;
350   Обновляет Result операцией += с FString::Printf( TEXT("\"%s: %s\\n\"%s"), *Key, *Value, NewLineDelimiter )
353 Возвращает Result
```

<a id="sym-953437"></a>

## FPortableObjectHeader::FromLocPOEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 356 · function

```
bool FPortableObjectHeader::FromLocPOEntry(const TSharedRef<const FPortableObjectEntry> LocEntry)
```

AST · строки 356–383

```
358 Если ( !LocEntry->MsgId.IsEmpty() || LocEntry->MsgStr.Num() != 1 )
360   Возвращает false
362 Вызывает Clear()
364 Записывает в Comments значение LocEntry->TranslatorComments
367 Объявляет — TArray<FString> HeaderLinesToProcess;
368 Вызывает LocEntry->MsgStr[0].ReplaceEscapedCharWithChar().ParseIntoArray( HeaderLinesToProcess, NewLineDelimiter, true )
370 Перебор — for( const FString& PotentialHeaderEntry : HeaderLinesToProcess )
372   Объявляет — int32 SplitIndex;
373   Если ( PotentialHeaderEntry.FindChar( TCHAR(':'), SplitIndex ) )
376     Объявляет — const FString& Key = PotentialHeaderEntry.LeftChop( PotentialHeaderEntry.Len() - SplitIndex ).TrimStartAndEnd();
377     Объявляет — FString Value = PotentialHeaderEntry.RightChop( SplitIndex+1 ).TrimStartAndEnd();
379     Вызывает HeaderEntries.Emplace( Key, MoveTemp(Value) )
382 Возвращает true
```

<a id="sym-953438"></a>

## FPortableObjectHeader::FindEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 385 · function

```
FPortableObjectHeader::FPOHeaderEntry * FPortableObjectHeader::FindEntry(const FString & EntryKey)
```

AST · строки 385–395

```
387 Перебор — for( auto& Entry : HeaderEntries )
389   Если ( Entry.Key == EntryKey )
391     Возвращает &Entry
394 Возвращает NULL
```

<a id="sym-953439"></a>

## FPortableObjectHeader::FindEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 397 · function

```
const FPortableObjectHeader::FPOHeaderEntry * FPortableObjectHeader::FindEntry(const FString & EntryKey) const
```

AST · строки 397–407

```
399 Перебор — for( auto& Entry : HeaderEntries )
401   Если ( Entry.Key == EntryKey )
403     Возвращает &Entry
406 Возвращает NULL
```

<a id="sym-953440"></a>

## FPortableObjectHeader::GetEntryValue

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 409 · function

```
FString FPortableObjectHeader::GetEntryValue(const FString & EntryKey) const
```

AST · строки 409–418

```
411 Объявляет — FString Result;
412 Объявляет — const FPOHeaderEntry* Entry = FindEntry( EntryKey );
413 Если ( Entry )
415   Записывает в Result значение Entry->Value
417 Возвращает Result
```

<a id="sym-953441"></a>

## FPortableObjectHeader::HasEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 420 · function

```
bool FPortableObjectHeader::HasEntry(const FString & EntryKey) const
```

AST · строки 420–423

```
422 Возвращает ( FindEntry( EntryKey ) != NULL)
```

<a id="sym-953442"></a>

## FPortableObjectHeader::SetEntryValue

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 425 · function

```
void FPortableObjectHeader::SetEntryValue(const FString & EntryKey,const FString & EntryValue)
```

AST · строки 425–436

```
427 Объявляет — FPOHeaderEntry* Entry = FindEntry( EntryKey );
428 Если ( Entry )
430   Записывает в Entry->Value значение EntryValue
432 Иначе
434   Вызывает HeaderEntries.Emplace( EntryKey, EntryValue )
```

<a id="sym-953443"></a>

## FPortableObjectHeader::UpdateTimeStamp

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 438 · function

```
void FPortableObjectHeader::UpdateTimeStamp()
```

AST · строки 438–445

```
441 Объявляет — FString Time = *FDateTime::UtcNow().ToString(TEXT("%Y-%m-%d %H:%M"));
443 Вызывает SetEntryValue( TEXT("POT-Creation-Date"), Time )
444 Вызывает SetEntryValue( TEXT("PO-Revision-Date"), Time )
```

<a id="sym-953444"></a>

## FPortableObjectFormatDOM::ToString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 447 · function

```
FString FPortableObjectFormatDOM::ToString()
```

AST · строки 447–452

```
449 Объявляет — FString Result;
450 Вызывает ToString(Result)
451 Возвращает Result
```

<a id="sym-953445"></a>

## FPortableObjectFormatDOM::ToString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 454 · function

```
void FPortableObjectFormatDOM::ToString(FString & OutString)
```

AST · строки 454–468

```
456 Вызывает OutString.Reset()
458 Вызывает Header.UpdateTimeStamp()
460 Обновляет OutString операцией += с Header.ToString()
461 Обновляет OutString операцией += с NewLineDelimiter
463 Перебор — for( const auto& EntryPair : Entries )
465   Обновляет OutString операцией += с EntryPair.Value->ToString()
466   Обновляет OutString операцией += с NewLineDelimiter
```

<a id="sym-953446"></a>

## FPortableObjectFormatDOM::FromString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 470 · function

```
bool FPortableObjectFormatDOM::FromString(const FString & InStr,FText * OutErrorMsg)
```

AST · строки 470–759

```
472 Объявляет — auto SetErrorMsg = [OutErrorMsg](const FText& InErrorMsg) { if (OutErrorMsg) { *OutErrorMsg = InErrorMsg; } };
480 Если ( InStr.IsEmpty() )
482   Вызывает SetErrorMsg(LOCTEXT("Error_EmptyPOFile", "The PO/POT source was empty."))
483   Возвращает false
486 Объявляет — FString ParseString = InStr;
487 Вызывает ParseString.ReplaceInline(TEXT("\r\n"), NewLineDelimiter, ESearchCase::CaseSensitive)
489 Объявляет — TArray<FString> LinesToProcess;
490 Вызывает ParseString.ParseIntoArray( LinesToProcess, NewLineDelimiter, false )
492 Объявляет — TSharedRef<FPortableObjectEntry> ProcessedEntry = MakeShareable( new FPortableObjectEntry );
493 Объявляет — bool bHasMsgId = false;
495 Объявляет — uint32 NumFileLines = LinesToProcess.Num();
496 Цикл — for( uint32 LineIdx = 0; LineIdx < NumFileLines; ++LineIdx )
498   Объявляет — const FString& Line = LinesToProcess[LineIdx];
500   Объявляет — auto SetFailedToParseQuoteDelimitedStringErrorMsg = [&SetErrorMsg, LineIdx, &Line]() { SetErrorMsg(FText::Format(LOCTEXT("Error_FailedToParseQuoteDelimitedString", "Failed to parse a quote-delimited string from line {0}: {1}"), LineIdx + 1, FText::AsCultureInvariant(Line))); };
505   Если ( Line.IsEmpty() )
511     Если ( bHasMsgId && ProcessedEntry->MsgStr.Num() > 0 )
514       Если ( ProcessedEntry->MsgId.IsEmpty() && ProcessedEntry->MsgStr.Num() == 1 )
517         Объявляет — bool bAddedHeader = Header.FromLocPOEntry( ProcessedEntry );
518         Если ( !bAddedHeader )
520           Вызывает SetErrorMsg(LOCTEXT("Error_FailedToAddHeader", "Failed to add PO/POT header information to the DOM."))
521           Возвращает false
523         Записывает в ProjectName значение Header.GetEntryValue(TEXT("Project-Id-Version"))
525       Иначе
527         Объявляет — bool bAddEntry = AddEntry( ProcessedEntry );
528         Если ( !bAddEntry )
530           Вызывает SetErrorMsg(LOCTEXT("Error_FailedToAddEntry", "Failed to add PO/POT entry information to the DOM."))
531           Возвращает false
537     Записывает в ProcessedEntry значение MakeShareable( new FPortableObjectEntry )
538     Записывает в bHasMsgId значение false
540   Иначе
540     Если ( Line.StartsWith( TEXT("#,") ) )
543       Объявляет — FString Flag;
544       Если ( FindDelimitedString(Line, TEXT("#,"), NewLineDelimiter, Flag ) )
546         Если ( !Flag.IsEmpty() )
548           Вызывает ProcessedEntry->Flags.Add( Flag )
552     Иначе
552       Если ( Line.StartsWith( TEXT("#.") ) )
555         Объявляет — FString Comment;
556         Вызывает ProcessedEntry->ExtractedComments.Add( Line.RightChop( FString(TEXT("#. ")).Len() ) )
558       Иначе
558         Если ( Line.StartsWith( TEXT("#:") ) )
561           Объявляет — FString Reference;
562           Вызывает ProcessedEntry->AddReference( Line.RightChop( FString(TEXT("#: ")).Len() ) )
564         Иначе
564           Если ( Line.StartsWith( TEXT(":|") ) )
567             Вызывает ProcessedEntry->UnknownElements.Add( Line )
569           Иначе
569             Если ( Line.StartsWith( TEXT("# ") ) || Line.StartsWith( TEXT("#\t") ) )
571               Объявляет — FString Comment;
572               Вызывает ProcessedEntry->TranslatorComments.Add( Line.RightChop( FString(TEXT("# ")).Len() ) )
574             Иначе
574               Если ( Line == TEXT("#") )
576                 Вызывает ProcessedEntry->TranslatorComments.Add( TEXT("") )
578               Иначе
578                 Если ( Line.StartsWith( TEXT("msgctxt") ) )
580                   Объявляет — FString RawMsgCtxt;
581                   Если ( !FindDelimitedString(Line, TEXT("\""), TEXT("\""), RawMsgCtxt ) )
583                     Вызывает SetFailedToParseQuoteDelimitedStringErrorMsg()
584                     Возвращает false
586                   Цикл — for( uint32 NextLineIdx = LineIdx + 1; NextLineIdx < NumFileLines && LinesToProcess[NextLineIdx].TrimStartAndEnd().StartsWith(TEXT("\"")); ++NextLineIdx)
588                     Объявляет — FString Tmp;
589                     Если (FindDelimitedString(Line, TEXT("\""), TEXT("\""), Tmp))
591                       Обновляет RawMsgCtxt операцией += с Tmp
596                   Объявляет — uint32 NextLineIdx = LineIdx + 1;
597                   Цикл с условием — while( NextLineIdx < NumFileLines )
599                     Вызывает LinesToProcess[NextLineIdx].TrimStartAndEndInline()
600                     Объявляет — const FString& NextLine = LinesToProcess[NextLineIdx];
601                     Если ( NextLine.StartsWith("\"") && NextLine.EndsWith("\"") )
603                       Обновляет RawMsgCtxt операцией += с NextLine.Mid( 1, NextLine.Len()-2 )
605                     Иначе
607                       Выходит из ближайшего цикла или switch — break;
609                     Записывает в LineIdx значение NextLineIdx
610                     Операция — NextLineIdx++
613                   Записывает в ProcessedEntry->MsgCtxt значение RawMsgCtxt
615                 Иначе
615                   Если ( Line.StartsWith( TEXT("msgid") ) )
617                     Объявляет — FString RawMsgId;
618                     Если ( !FindDelimitedString(Line, TEXT("\""), TEXT("\""), RawMsgId ) )
620                       Вызывает SetFailedToParseQuoteDelimitedStringErrorMsg()
621                       Возвращает false
624                     Объявляет — uint32 NextLineIdx = LineIdx + 1;
625                     Цикл с условием — while( NextLineIdx < NumFileLines )
627                       Вызывает LinesToProcess[NextLineIdx].TrimStartAndEndInline()
628                       Объявляет — const FString& NextLine = LinesToProcess[NextLineIdx];
629                       Если ( NextLine.StartsWith("\"") && NextLine.EndsWith("\"") )
631                         Обновляет RawMsgId операцией += с NextLine.Mid( 1, NextLine.Len()-2 )
633                       Иначе
635                         Выходит из ближайшего цикла или switch — break;
637                       Записывает в LineIdx значение NextLineIdx
638                       Операция — NextLineIdx++
640                     Записывает в ProcessedEntry->MsgId значение RawMsgId
641                     Записывает в bHasMsgId значение true
643                   Иначе
643                     Если ( Line.StartsWith( TEXT("msgid_plural") ) )
645                       Объявляет — FString RawMsgIdPlural;
646                       Если ( !FindDelimitedString(Line, TEXT("\""), TEXT("\""), RawMsgIdPlural ) )
648                         Вызывает SetFailedToParseQuoteDelimitedStringErrorMsg()
649                         Возвращает false
652                       Объявляет — uint32 NextLineIdx = LineIdx + 1;
653                       Цикл с условием — while( NextLineIdx < NumFileLines )
655                         Вызывает LinesToProcess[NextLineIdx].TrimStartAndEndInline()
656                         Объявляет — const FString& NextLine = LinesToProcess[NextLineIdx];
657                         Если ( NextLine.StartsWith("\"") && NextLine.EndsWith("\"") )
659                           Обновляет RawMsgIdPlural операцией += с NextLine.Mid( 1, NextLine.Len()-2 )
661                         Иначе
663                           Выходит из ближайшего цикла или switch — break;
665                         Записывает в LineIdx значение NextLineIdx
666                         Операция — NextLineIdx++
668                       Записывает в ProcessedEntry->MsgIdPlural значение RawMsgIdPlural
670                     Иначе
670                       Если ( Line.StartsWith( TEXT("msgstr[") ) )
672                         Объявляет — FString IndexStr;
673                         Если ( !FindDelimitedString(Line, TEXT("["), TEXT("]"), IndexStr ) )
675                           Вызывает SetErrorMsg(FText::Format(LOCTEXT("Error_FailedToParseSquareBracketDelimitedString", "Failed to parse a square bracket-delimited string from line {0}: {1}"), LineIdx + 1, FText::AsCultureInvariant(Line)))
676                           Возвращает false
678                         Объявляет — int32 Index = -1;
679                         Вызывает TTypeFromString<int32>::FromString(Index, *IndexStr )
681                         Вызывает check(Index >= 0)
683                         Объявляет — FString RawMsgStr;
684                         Если ( !FindDelimitedString(Line, TEXT("\""), TEXT("\""), RawMsgStr ) )
686                           Вызывает SetFailedToParseQuoteDelimitedStringErrorMsg()
687                           Возвращает false
690                         Объявляет — uint32 NextLineIdx = LineIdx + 1;
691                         Цикл с условием — while( NextLineIdx < NumFileLines )
693                           Вызывает LinesToProcess[NextLineIdx].TrimStartAndEndInline()
694                           Объявляет — const FString& NextLine = LinesToProcess[NextLineIdx];
695                           Если ( NextLine.StartsWith("\"") && NextLine.EndsWith("\"") )
697                             Обновляет RawMsgStr операцией += с NextLine.Mid( 1, NextLine.Len()-2 )
699                           Иначе
701                             Выходит из ближайшего цикла или switch — break;
703                           Записывает в LineIdx значение NextLineIdx
704                           Операция — NextLineIdx++
707                         Если ( ProcessedEntry->MsgStr.Num() > Index )
709                           Записывает в ProcessedEntry->MsgStr[Index] значение RawMsgStr
711                         Иначе
713                           Вызывает ProcessedEntry->MsgStr.Insert( RawMsgStr, Index )
716                       Иначе
716                         Если ( Line.StartsWith( TEXT("msgstr") ) )
718                           Объявляет — FString RawMsgStr;
719                           Если ( !FindDelimitedString(Line, TEXT("\""), TEXT("\""), RawMsgStr ) )
721                             Вызывает SetFailedToParseQuoteDelimitedStringErrorMsg()
722                             Возвращает false
725                           Объявляет — uint32 NextLineIdx = LineIdx + 1;
726                           Цикл с условием — while( NextLineIdx < NumFileLines )
728                             Вызывает LinesToProcess[NextLineIdx].TrimStartAndEndInline()
729                             Объявляет — const FString& NextLine = LinesToProcess[NextLineIdx];
730                             Если ( NextLine.StartsWith("\"") && NextLine.EndsWith("\"") )
732                               Обновляет RawMsgStr операцией += с NextLine.Mid( 1, NextLine.Len()-2 )
734                             Иначе
736                               Выходит из ближайшего цикла или switch — break;
738                             Записывает в LineIdx значение NextLineIdx
739                             Операция — NextLineIdx++
742                           Объявляет — FString MsgStr = RawMsgStr;
743                           Если ( ProcessedEntry->MsgStr.Num() > 0 )
745                             Записывает в ProcessedEntry->MsgStr[0] значение MsgStr
747                           Иначе
749                             Вызывает ProcessedEntry->MsgStr.Add( MsgStr )
752                         Иначе
754                           Вызывает ProcessedEntry->UnknownElements.Add( Line )
758 Возвращает true
```

<a id="sym-953447"></a>

## FPortableObjectFormatDOM::FromString::__anoned7b4c860102

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 473 · function

```
FPortableObjectFormatDOM::FromString::__anoned7b4c860102(const FText& InErrorMsg)
```

Лямбда AST · строки 473–478

```
472 Захват лямбды — [OutErrorMsg]
474 Если (OutErrorMsg)
476   Записывает в *OutErrorMsg значение InErrorMsg
```

<a id="sym-953448"></a>

## FPortableObjectFormatDOM::FromString::__anoned7b4c860202

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 501 · function

```
FPortableObjectFormatDOM::FromString::__anoned7b4c860202()
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [&SetErrorMsg, LineIdx, &Line]
502 Вызывает SetErrorMsg(FText::Format(LOCTEXT("Error_FailedToParseQuoteDelimitedString", "Failed to parse a quote-delimited string from line {0}: {1}"), LineIdx + 1, FText::AsCultureInvariant(Line)))
```

<a id="sym-953449"></a>

## FPortableObjectFormatDOM::CreateNewHeader

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 761 · function

```
void FPortableObjectFormatDOM::CreateNewHeader(const FString & InCopyrightNotice)
```

AST · строки 761–803

```
784 Вызывает Header.Clear()
786 Вызывает Header.SetEntryValue( TEXT("Project-Id-Version"), *GetProjectName() )
789 Вызывает Header.UpdateTimeStamp()
790 Вызывает Header.SetEntryValue( TEXT("Language-Team"), TEXT("") )
791 Вызывает Header.SetEntryValue( TEXT("Language"), Language.GetLanguageCode() )
792 Вызывает Header.SetEntryValue( TEXT("MIME-Version"), TEXT("1.0") )
793 Вызывает Header.SetEntryValue( TEXT("Content-Type"), TEXT("text/plain; charset=UTF-8") )
794 Вызывает Header.SetEntryValue( TEXT("Content-Transfer-Encoding"), TEXT("8bit") )
795 Вызывает Header.SetEntryValue( TEXT("Plural-Forms"), Language.GetPluralForms() )
797 Вызывает Header.Comments.Add( FString::Printf(TEXT("%s %s translation."), *GetProjectName(), *Language.EnglishName() ) )
798 Если (!InCopyrightNotice.IsEmpty())
800   Вызывает Header.Comments.Add(InCopyrightNotice)
802 Вызывает Header.Comments.Add( FString(TEXT("")) )
```

<a id="sym-953450"></a>

## FPortableObjectFormatDOM::SetHeaderValue

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 805 · function

```
void FPortableObjectFormatDOM::SetHeaderValue(const FString & EntryKey,const FString & EntryValue)
```

Передаёт управление Header.SetEntryValue с аргументами EntryKey, EntryValue. Сам вызов записан как отдельная инструкция.

AST · строки 805–808

```
807 Вызывает Header.SetEntryValue(EntryKey, EntryValue)
```

<a id="sym-953451"></a>

## FPortableObjectFormatDOM::SetLanguage

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 810 · function

```
bool FPortableObjectFormatDOM::SetLanguage(const FString & LanguageCode,const FString & LangPluralForms)
```

AST · строки 810–819

```
812 Объявляет — FPortableObjectCulture NewLang( LanguageCode, LangPluralForms );
813 Если ( NewLang.IsValid() )
815   Записывает в Language значение NewLang
816   Возвращает true
818 Возвращает false
```

<a id="sym-953452"></a>

## FPortableObjectFormatDOM::AddEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 821 · function

```
bool FPortableObjectFormatDOM::AddEntry(const TSharedRef<FPortableObjectEntry> LocEntry)
```

AST · строки 821–839

```
823 Объявляет — TSharedPtr<FPortableObjectEntry> ExistingEntry = FindEntry( LocEntry );
824 Если ( ExistingEntry.IsValid() )
826   Вызывает ExistingEntry->AddReferences( LocEntry->ReferenceComments )
827   Вызывает ExistingEntry->AddExtractedComments( LocEntry->ExtractedComments )
830   Вызывает check( LocEntry->TranslatorComments == ExistingEntry->TranslatorComments )
832 Иначе
834   Вызывает Entries.Add( *LocEntry, LocEntry )
837 Возвращает true
```

<a id="sym-953453"></a>

## FPortableObjectFormatDOM::FindEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 841 · function

```
TSharedPtr<FPortableObjectEntry> FPortableObjectFormatDOM::FindEntry(const TSharedRef<const FPortableObjectEntry> LocEntry) const
```

Возвращает результат Entries.FindRef с аргументами *LocEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–844

```
843 Возвращает Entries.FindRef(*LocEntry)
```

<a id="sym-953454"></a>

## FPortableObjectFormatDOM::FindEntry

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 846 · function

```
TSharedPtr<FPortableObjectEntry> FPortableObjectFormatDOM::FindEntry(const FString & MsgId,const FString & MsgIdPlural,const FString & MsgCtxt) const
```

AST · строки 846–849

```
848 Возвращает Entries.FindRef(FPortableObjectEntryKey(MsgId, MsgIdPlural, MsgCtxt))
```

<a id="sym-953455"></a>

## FPortableObjectFormatDOM::SortEntries

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 851 · function

```
void FPortableObjectFormatDOM::SortEntries()
```

AST · строки 851–943

```
854 Перебор — for( const auto& EntryPair : Entries )
856   Вызывает EntryPair.Value->ReferenceComments.Sort()
860 Объявляет — auto SortingPredicate = [](const TSharedPtr<FPortableObjectEntry>& A, const TSharedPtr<FPortableObjectEntry>& B) -> bool { // compare reference comment const int32 ReferenceCommentCount = FMath::Max(A->ReferenceComments.Num(), B->ReferenceComments.Num()); for (int32 index = 0; index < ReferenceCommentCount; ++index) { // If A has no more comments, it is before B. if (!A->ReferenceComments.IsValidIndex(index) && B->ReferenceComments.IsValidIndex(index)) { return true; } // If B has no more comments, it is before A. if (A->ReferenceComments.IsValidIndex(index) && !B->ReferenceComments.IsValidIndex(index)) { return false; } check(A->ReferenceComments.IsValidIndex(index) && B->ReferenceComments.IsValidIndex(index)); // If A's reference is lexicographically less, it is before B.
			if (A->ReferenceComments[index] < B->ReferenceComments[index])
			{
				return true;
			}
			// If B's comment is lexicographically less, it is before A. if (A->ReferenceComments[index] > B->ReferenceComments[index]) { return false; } } // Compare namespace if (A->MsgCtxt < B->MsgCtxt) { return true; } else if (A->MsgCtxt > B->MsgCtxt) { return false; } // Compare keys const int32 ExtractedCommentCount = FMath::Max(A->ExtractedComments.Num(), B->ExtractedComments.Num()); for (int32 i = 0; i < ExtractedCommentCount; ++i) { // If A has no more comments, it is before B. if (!A->ExtractedComments.IsValidIndex(i) && B->ExtractedComments.IsValidIndex(i)) { return true; } // If B has no more comments, it is before A. if (A->ExtractedComments.IsValidIndex(i) && !B->ExtractedComments.IsValidIndex(i)) { return false; } check(A->ExtractedComments.IsValidIndex(i) && B->ExtractedComments.IsValidIndex(i)); // If A's comment is lexicographically less, it is before B.
			if (A->ExtractedComments[i] < B->ExtractedComments[i])
			{
				return true;
			}
			// If B's comment is lexicographically less, it is before A. if (A->ExtractedComments[i] > B->ExtractedComments[i]) { return false; } } // Compare source string if (A->MsgId < B->MsgId) { return true; } else if (A->MsgId > B->MsgId) { return false; } return A.Get() < B.Get(); };
942 Вызывает Entries.ValueSort(SortingPredicate)
```

<a id="sym-953456"></a>

## FPortableObjectFormatDOM::SortEntries::__anoned7b4c860302

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 861 · function

```
bool FPortableObjectFormatDOM::SortEntries::__anoned7b4c860302(const TSharedPtr<FPortableObjectEntry>& A, const TSharedPtr<FPortableObjectEntry>& B)
```

Лямбда AST · строки 861–941

```
860 Захват лямбды — []
863 Объявляет — const int32 ReferenceCommentCount = FMath::Max(A->ReferenceComments.Num(), B->ReferenceComments.Num());
864 Цикл — for (int32 index = 0; index < ReferenceCommentCount; ++index)
867   Если (!A->ReferenceComments.IsValidIndex(index) && B->ReferenceComments.IsValidIndex(index))
869     Возвращает true
872   Если (A->ReferenceComments.IsValidIndex(index) && !B->ReferenceComments.IsValidIndex(index))
874     Возвращает false
877   Вызывает check(A->ReferenceComments.IsValidIndex(index) && B->ReferenceComments.IsValidIndex(index))
880   Если (A->ReferenceComments[index] < B->ReferenceComments[index])
882     Возвращает true
885   Если (A->ReferenceComments[index] > B->ReferenceComments[index])
887     Возвращает false
892 Если (A->MsgCtxt < B->MsgCtxt)
894   Возвращает true
896 Иначе
896   Если (A->MsgCtxt > B->MsgCtxt)
898     Возвращает false
902 Объявляет — const int32 ExtractedCommentCount = FMath::Max(A->ExtractedComments.Num(), B->ExtractedComments.Num());
903 Цикл — for (int32 i = 0; i < ExtractedCommentCount; ++i)
906   Если (!A->ExtractedComments.IsValidIndex(i) && B->ExtractedComments.IsValidIndex(i))
908     Возвращает true
911   Если (A->ExtractedComments.IsValidIndex(i) && !B->ExtractedComments.IsValidIndex(i))
913     Возвращает false
916   Вызывает check(A->ExtractedComments.IsValidIndex(i) && B->ExtractedComments.IsValidIndex(i))
919   Если (A->ExtractedComments[i] < B->ExtractedComments[i])
921     Возвращает true
924   Если (A->ExtractedComments[i] > B->ExtractedComments[i])
926     Возвращает false
931 Если (A->MsgId < B->MsgId)
933   Возвращает true
935 Иначе
935   Если (A->MsgId > B->MsgId)
937     Возвращает false
940 Возвращает A.Get() < B.Get()
```

<a id="sym-953457"></a>

## FPortableObjectEntry::AddExtractedComment

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 945 · function

```
void FPortableObjectEntry::AddExtractedComment(const FString & InComment)
```

AST · строки 945–951

```
947 Если (!InComment.IsEmpty())
949   Вызывает ExtractedComments.AddUnique(InComment)
```

<a id="sym-953458"></a>

## FPortableObjectEntry::AddExtractedComments

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 953 · function

```
void FPortableObjectEntry::AddExtractedComments(const TArray<FString> & InComments)
```

AST · строки 953–959

```
955 Перебор — for( const FString& ExtractedComment : InComments )
957   Вызывает AddExtractedComment( ExtractedComment )
```

<a id="sym-953459"></a>

## FPortableObjectEntry::AddTranslatorComment

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 961 · function

```
void FPortableObjectEntry::AddTranslatorComment(const FString & InComment)
```

AST · строки 961–967

```
963 Если (!InComment.IsEmpty())
965   Вызывает TranslatorComments.AddUnique(InComment)
```

<a id="sym-953460"></a>

## FPortableObjectEntry::AddTranslatorComments

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 969 · function

```
void FPortableObjectEntry::AddTranslatorComments(const TArray<FString> & InComments)
```

AST · строки 969–975

```
971 Перебор — for (const FString& TranslatorComment : InComments)
973   Вызывает AddTranslatorComment(TranslatorComment)
```

<a id="sym-953461"></a>

## FPortableObjectEntry::AddReference

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 977 · function

```
void FPortableObjectEntry::AddReference(const FString & InReference)
```

AST · строки 977–983

```
979 Если (!InReference.IsEmpty())
981   Вызывает ReferenceComments.AddUnique(InReference)
```

<a id="sym-953462"></a>

## FPortableObjectEntry::AddReferences

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 985 · function

```
void FPortableObjectEntry::AddReferences(const TArray<FString> & InReferences)
```

AST · строки 985–991

```
987 Перебор — for( const FString& Reference : InReferences )
989   Вызывает AddReference( Reference )
```

<a id="sym-953463"></a>

## FPortableObjectEntry::ToString

Source/Developer/Localization/Private/PortableObjectFormatDOM.cpp, строка 993 · function

```
FString FPortableObjectEntry::ToString() const
```

AST · строки 993–1044

```
995 Вызывает check( !MsgId.IsEmpty() )
997 Объявляет — FString Result;
999 Перебор — for( const FString& TranslatorComment : TranslatorComments )
1001   Обновляет Result операцией += с FString::Printf( TEXT("# %s%s"), *TranslatorComment, NewLineDelimiter )
1004 Перебор — for( const FString& Comment : ExtractedComments )
1006   Если ( !Comment.IsEmpty() )
1008     Обновляет Result операцией += с FString::Printf( TEXT("#. %s%s"), *Comment, NewLineDelimiter )
1010   Иначе
1012     Обновляет Result операцией += с FString::Printf( TEXT("#.%s"), NewLineDelimiter )
1016 Перебор — for( const FString& ReferenceComment : ReferenceComments )
1018   Обновляет Result операцией += с FString::Printf( TEXT("#: %s%s"), *ReferenceComment, NewLineDelimiter )
1021 Если ( !MsgCtxt.IsEmpty() )
1023   Обновляет Result операцией += с FString::Printf(TEXT("msgctxt \"%s\"%s"), *MsgCtxt, NewLineDelimiter)
1026 Обновляет Result операцией += с FString::Printf(TEXT("msgid \"%s\"%s"), *MsgId, NewLineDelimiter)
1028 Если ( MsgStr.Num() == 0)
1030   Обновляет Result операцией += с FString::Printf(TEXT("msgstr \"\"%s"), NewLineDelimiter)
1032 Иначе
1032   Если ( MsgStr.Num() == 1 )
1034     Обновляет Result операцией += с FString::Printf(TEXT("msgstr \"%s\"%s"), *MsgStr[0], NewLineDelimiter)
1036   Иначе
1038     Цикл — for( int32 Idx = 0; Idx < MsgStr.Num(); ++Idx )
1040       Обновляет Result операцией += с FString::Printf(TEXT("msgstr[%d] \"%s\"%s"), Idx, *MsgStr[Idx], NewLineDelimiter)
1043 Возвращает Result
```

<a id="sym-953464"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPortableObjectPipeline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953465"></a>

## __anonf37e0f930111::FLocKeyPair::FLocKeyPair

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 24 · function

```
__anonf37e0f930111::FLocKeyPair::FLocKeyPair(FLocKey InFirst,FLocKey InSecond)
```

AST · строки 24–28

```
25 Инициализирует — : First(MoveTemp(InFirst)) , Second(MoveTemp(InSecond))
27 Пустое тело функции.
```

<a id="sym-953466"></a>

## __anonf37e0f930111::FLocKeyPair::operator ==

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 30 · function

```
bool __anonf37e0f930111::FLocKeyPair::operator ==(const FLocKeyPair & Other) const
```

AST · строки 30–33

```
32 Возвращает First == Other.First && Second == Other.Second
```

<a id="sym-953467"></a>

## __anonf37e0f930111::FLocKeyPair::operator !=

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 35 · function

```
bool __anonf37e0f930111::FLocKeyPair::operator !=(const FLocKeyPair & Other) const
```

AST · строки 35–38

```
37 Возвращает First != Other.First || Second != Other.Second
```

<a id="sym-953468"></a>

## __anonf37e0f930111::GetTypeHash

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 40 · function

```
uint32 __anonf37e0f930111::GetTypeHash(const FLocKeyPair & Id)
```

AST · строки 40–43

```
42 Возвращает HashCombine(GetTypeHash(Id.First), GetTypeHash(Id.Second))
```

<a id="sym-953469"></a>

## __anonf37e0f930111::FLocComments::FLocComments

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 61 · function

```
__anonf37e0f930111::FLocComments::FLocComments(TArray<FString> InExtracted,TArray<FString> InTranslator)
```

AST · строки 61–65

```
62 Инициализирует — : ExtractedComments(MoveTemp(InExtracted)) , TranslatorComments(MoveTemp(InTranslator))
64 Пустое тело функции.
```

<a id="sym-953470"></a>

## __anonf37e0f930111::BuildCollapsedManifest

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 71 · function

```
void __anonf37e0f930111::BuildCollapsedManifest(FLocTextHelper & InLocTextHelper,const ELocalizedTextCollapseMode InTextCollapseMode,FCollapsedData & OutCollapsedData,TSharedPtr<FInternationalizationManifest> & OutPlatformAgnosticManifest,TMap<FName,TSharedRef<FInternationalizationManifest>> & OutPerPlatformManifests)
```

AST · строки 71–172

```
74 Записывает в OutPlatformAgnosticManifest значение MakeShared<FInternationalizationManifest>()
75 Перебор — for (const FString& SplitPlatformName : InLocTextHelper.GetPlatformsToSplit())
77   Вызывает OutPerPlatformManifests.Add(*SplitPlatformName, MakeShared<FInternationalizationManifest>())
80 Вызывает InLocTextHelper.EnumerateSourceTexts([&](TSharedRef<FManifestEntry> InManifestEntry) -> bool { const FLocKey CollapsedNamespace = InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalPackageIdTextIdAndSource ? InManifestEntry->Namespace : TextNamespaceUtil::StripPackageNamespace(InManifestEntry->Namespace.GetString()); for (const FManifestContext& Context : InManifestEntry->Contexts) { bool bAddedContext = false; TSharedPtr<FInternationalizationManifest> ManifestToUpdate = OutPlatformAgnosticManifest; if (!Context.PlatformName.IsNone()) { if (TSharedRef<FInternationalizationManifest>* PerPlatformManifest = OutPerPlatformManifests.Find(Context.PlatformName)) { ManifestToUpdate = *PerPlatformManifest; } } check(ManifestToUpdate.IsValid()); // Check if the entry already exists in the manifest TSharedPtr<FManifestEntry> ExistingEntry = ManifestToUpdate->FindEntryByContext(CollapsedNamespace, Context); if (ExistingEntry.IsValid()) { if (InManifestEntry->Source.IsExactMatch(ExistingEntry->Source)) { bAddedContext = true; } else { // Grab the source location of the conflicting context const FManifestContext* ConflictingContext = ExistingEntry->FindContext(Context.Key, Context.KeyMetadataObj); const FString Message = FLocTextHelper::SanitizeLogOutput( FString::Printf(TEXT("Found previously entered localized string: %s [%s] %s %s=\"%s\" %s. It was previously \"%s\" %s in %s."), *Context.SourceLocation, *CollapsedNamespace.GetString(), *Context.Key.GetString(), *FJsonInternationalizationMetaDataSerializer::MetadataToString(Context.KeyMetadataObj), *InManifestEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(InManifestEntry->Source.MetadataObj), *ExistingEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(ExistingEntry->Source.MetadataObj), *ConflictingContext->SourceLocation ) ); UE_LOGF(LogPortableObjectPipeline, Warning, "%ls", *Message); InLocTextHelper.AddConflict(CollapsedNamespace, Context.Key, Context.KeyMetadataObj, InManifestEntry->Source, Context.SourceLocation); InLocTextHelper.AddConflict(CollapsedNamespace, Context.Key, Context.KeyMetadataObj, ExistingEntry->Source, ConflictingContext->SourceLocation); } } else { if (ManifestToUpdate->AddSource(CollapsedNamespace, InManifestEntry->Source, Context)) { bAddedContext = true; } else { UE_LOGF(LogPortableObjectPipeline, Error, "Could not process localized string: %ls [%ls] %ls=\"%ls\" %ls.", *Context.SourceLocation, *CollapsedNamespace.GetString(), *Context.Key.GetString(), *InManifestEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(InManifestEntry->Source.MetadataObj) ); } } if (bAddedContext) { // Add this collapsed namespace/key pair to our mapping so we can expand it again during import OutCollapsedData.CollapsedNSKeyToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, Context.Key), FLocKeyPair(InManifestEntry->Namespace, Context.Key)); // Add this collapsed namespace/source string pair to our mapping so we expand it again during import (also map it against any native "translation" as that's what foreign imports will use as their source for translations) if (!Context.KeyMetadataObj.IsValid()) { OutCollapsedData.CollapsedNSSourceStringToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, InManifestEntry->Source.Text), FLocKeyPair(InManifestEntry->Namespace, Context.Key)); if (InLocTextHelper.HasNativeArchive()) { TSharedPtr<FArchiveEntry> NativeTranslation = InLocTextHelper.FindTranslation(InLocTextHelper.GetNativeCulture(), InManifestEntry->Namespace, Context.Key, nullptr); if (NativeTranslation.IsValid() && !NativeTranslation->Translation.Text.Equals(InManifestEntry->Source.Text)) { OutCollapsedData.CollapsedNSSourceStringToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, NativeTranslation->Translation.Text), FLocKeyPair(InManifestEntry->Namespace, Context.Key)); } } } } } return true; // continue enumeration }, true)
```

<a id="sym-953471"></a>

## __anonf37e0f930111::BuildCollapsedManifest::__anonf37e0f930202

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 81 · function

```
bool __anonf37e0f930111::BuildCollapsedManifest::__anonf37e0f930202(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 81–171

```
80 Захват лямбды — [&]
82 Объявляет — const FLocKey CollapsedNamespace = InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalPackageIdTextIdAndSource ? InManifestEntry->Namespace : TextNamespaceUtil::StripPackageNamespace(InManifestEntry->Namespace.GetString());
84 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
86   Объявляет — bool bAddedContext = false;
88   Объявляет — TSharedPtr<FInternationalizationManifest> ManifestToUpdate = OutPlatformAgnosticManifest;
89   Если (!Context.PlatformName.IsNone())
91     Если (TSharedRef<FInternationalizationManifest>* PerPlatformManifest = OutPerPlatformManifests.Find(Context.PlatformName))
93       Записывает в ManifestToUpdate значение *PerPlatformManifest
96   Вызывает check(ManifestToUpdate.IsValid())
99   Объявляет — TSharedPtr<FManifestEntry> ExistingEntry = ManifestToUpdate->FindEntryByContext(CollapsedNamespace, Context);
100   Если (ExistingEntry.IsValid())
102     Если (InManifestEntry->Source.IsExactMatch(ExistingEntry->Source))
104       Записывает в bAddedContext значение true
106     Иначе
109       Объявляет — const FManifestContext* ConflictingContext = ExistingEntry->FindContext(Context.Key, Context.KeyMetadataObj);
111       Объявляет — const FString Message = FLocTextHelper::SanitizeLogOutput( FString::Printf(TEXT("Found previously entered localized string: %s [%s] %s %s=\"%s\" %s. It was previously \"%s\" %s in %s."), *Context.SourceLocation, *CollapsedNamespace.GetString(), *Context.Key.GetString(), *FJsonInternationalizationMetaDataSerializer::MetadataToString(Context.KeyMetadataObj), *InManifestEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(InManifestEntry->Source.MetadataObj), *ExistingEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(ExistingEntry->Source.MetadataObj), *ConflictingContext->SourceLocation ) );
124       Вызывает UE_LOGF(LogPortableObjectPipeline, Warning, "%ls", *Message)
126       Вызывает InLocTextHelper.AddConflict(CollapsedNamespace, Context.Key, Context.KeyMetadataObj, InManifestEntry->Source, Context.SourceLocation)
127       Вызывает InLocTextHelper.AddConflict(CollapsedNamespace, Context.Key, Context.KeyMetadataObj, ExistingEntry->Source, ConflictingContext->SourceLocation)
130   Иначе
132     Если (ManifestToUpdate->AddSource(CollapsedNamespace, InManifestEntry->Source, Context))
134       Записывает в bAddedContext значение true
136     Иначе
138       Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "Could not process localized string: %ls [%ls] %ls=\"%ls\" %ls.", *Context.SourceLocation, *CollapsedNamespace.GetString(), *Context.Key.GetString(), *InManifestEntry->Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(InManifestEntry->Source.MetadataObj) )
148   Если (bAddedContext)
151     Вызывает OutCollapsedData.CollapsedNSKeyToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, Context.Key), FLocKeyPair(InManifestEntry->Namespace, Context.Key))
154     Если (!Context.KeyMetadataObj.IsValid())
156       Вызывает OutCollapsedData.CollapsedNSSourceStringToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, InManifestEntry->Source.Text), FLocKeyPair(InManifestEntry->Namespace, Context.Key))
158       Если (InLocTextHelper.HasNativeArchive())
160         Объявляет — TSharedPtr<FArchiveEntry> NativeTranslation = InLocTextHelper.FindTranslation(InLocTextHelper.GetNativeCulture(), InManifestEntry->Namespace, Context.Key, nullptr);
161         Если (NativeTranslation.IsValid() && !NativeTranslation->Translation.Text.Equals(InManifestEntry->Source.Text))
163           Вызывает OutCollapsedData.CollapsedNSSourceStringToExpandedNSKey.AddUnique(FLocKeyPair(CollapsedNamespace, NativeTranslation->Translation.Text), FLocKeyPair(InManifestEntry->Namespace, Context.Key))
170 Возвращает true
```

<a id="sym-953472"></a>

## __anonf37e0f930111::ExtractPreservedPOComments

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 174 · function

```
TMap<FPortableObjectEntryKey,FLocComments> __anonf37e0f930111::ExtractPreservedPOComments(const FPortableObjectFormatDOM & InPortableObject)
```

AST · строки 174–193

```
176 Объявляет — TMap<FPortableObjectEntryKey, FLocComments> POEntryToCommentMap;
177 Цикл — for (auto EntryPairIterator = InPortableObject.GetEntriesIterator(); EntryPairIterator; ++EntryPairIterator)
179   Объявляет — const TSharedPtr< FPortableObjectEntry >& Entry = EntryPairIterator->Value;
182   Объявляет — const TArray<FString> CommentsToPreserve = Entry->ExtractedComments.FilterByPredicate([](const FString& ExtractedComment) -> bool { return !ExtractedComment.StartsWith(TEXT("Key:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("SourceLocation:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("InfoMetaData:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("DevNotes:"), ESearchCase::CaseSensitive); });
187   Если (CommentsToPreserve.Num() || Entry->TranslatorComments.Num())
189     Вызывает POEntryToCommentMap.Add(FPortableObjectEntryKey(Entry->MsgId, Entry->MsgIdPlural, Entry->MsgCtxt), FLocComments(CommentsToPreserve, Entry->TranslatorComments))
192 Возвращает POEntryToCommentMap
```

<a id="sym-953473"></a>

## __anonf37e0f930111::ExtractPreservedPOComments::__anonf37e0f930302

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 183 · function

```
bool __anonf37e0f930111::ExtractPreservedPOComments::__anonf37e0f930302(const FString& ExtractedComment)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает !ExtractedComment.StartsWith(TEXT("Key:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("SourceLocation:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("InfoMetaData:"), ESearchCase::CaseSensitive) && !ExtractedComment.StartsWith(TEXT("DevNotes:"), ESearchCase::CaseSensitive)
```

<a id="sym-953474"></a>

## __anonf37e0f930111::LoadPOFile

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 195 · function

```
bool __anonf37e0f930111::LoadPOFile(const FString & POFilePath,FPortableObjectFormatDOM & OutPortableObject)
```

AST · строки 195–218

```
197 Если (!FPaths::FileExists(POFilePath))
199   Вызывает UE_LOGF(LogPortableObjectPipeline, Log, "Could not find file %ls", *POFilePath)
200   Возвращает false
203 Объявляет — FString POFileContents;
204 Если (!FFileHelper::LoadFileToString(POFileContents, *POFilePath))
206   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "Failed to load file %ls.", *POFilePath)
207   Возвращает false
210 Объявляет — FText POErrorMsg;
211 Если (!OutPortableObject.FromString(POFileContents, &POErrorMsg))
213   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "Failed to parse Portable Object file %ls: %ls", *POFilePath, *POErrorMsg.ToString())
214   Возвращает false
217 Возвращает true
```

<a id="sym-953475"></a>

## __anonf37e0f930111::ImportPortableObject

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 220 · function

```
bool __anonf37e0f930111::ImportPortableObject(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const FCollapsedData & InCollapsedData)
```

AST · строки 220–332

```
222 Объявляет — using namespace PortableObjectPipeline;
224 Если (!FPaths::FileExists(InPOFilePath))
226   Вызывает UE_LOGF(LogPortableObjectPipeline, Log, "Could not find file %ls", *InPOFilePath)
227   Возвращает true
230 Объявляет — FPortableObjectFormatDOM PortableObject;
231 Если (!LoadPOFile(InPOFilePath, PortableObject))
233   Возвращает false
236 Объявляет — bool bModifiedArchive = false;
238 Цикл — for (auto EntryPairIter = PortableObject.GetEntriesIterator(); EntryPairIter; ++EntryPairIter)
240   Объявляет — auto POEntry = EntryPairIter->Value;
241   Если (POEntry->MsgId.IsEmpty() || POEntry->MsgStr.Num() == 0 || POEntry->MsgStr[0].IsEmpty())
244     Переходит к следующей итерации — continue;
248   Если (!POEntry->MsgIdPlural.IsEmpty() || POEntry->MsgStr.Num() > 1)
250     Вызывает UE_LOGF(LogPortableObjectPipeline, Warning, "Portable Object entry has plural form we did not process.  File: %ls  MsgCtxt: %ls  MsgId: %ls", *InPOFilePath, *POEntry->MsgCtxt, *POEntry->MsgId)
253   Объявляет — FString SourceText;
254   Объявляет — FString Translation;
255   Объявляет — TArray<FLocKeyPair> NamespacesAndKeys;
257   Объявляет — FString ParsedNamespace;
258   Объявляет — FString ParsedKey;
259   Вызывает ParseBasicPOFileEntry(*POEntry, ParsedNamespace, ParsedKey, SourceText, Translation, InTextCollapseMode, InPOFormat)
261   Если (ParsedKey.IsEmpty())
264     Вызывает InCollapsedData.CollapsedNSSourceStringToExpandedNSKey.MultiFind(FLocKeyPair(ParsedNamespace, SourceText), NamespacesAndKeys)
266   Иначе
269     Вызывает InCollapsedData.CollapsedNSKeyToExpandedNSKey.MultiFind(FLocKeyPair(ParsedNamespace, ParsedKey), NamespacesAndKeys)
273   Если (NamespacesAndKeys.Num() == 0)
275     Вызывает UE_LOGF(LogPortableObjectPipeline, Log, "Could not import PO entry as it did not map to any known entries in the collapsed manifest data.  File: %ls  MsgCtxt: %ls  MsgId: %ls", *InPOFilePath, *POEntry->MsgCtxt, *POEntry->MsgId)
276     Переходит к следующей итерации — continue;
279   Перебор — for (const FLocKeyPair& NamespaceAndKey : NamespacesAndKeys)
282     Объявляет — const FLocKey& Namespace = NamespaceAndKey.First;
283     Объявляет — const FLocKey& Key = NamespaceAndKey.Second;
286     Объявляет — TSharedPtr<FManifestEntry> ManifestEntry = InLocTextHelper.FindSourceText(Namespace, Key);
287     Объявляет — const FManifestContext* ItemContext = ManifestEntry ? ManifestEntry->FindContextByKey(Key) : nullptr;
294     Если (SourceText.IsEmpty())
297       Объявляет — FLocItem ExportedSource;
298       Объявляет — FLocItem ExportedTranslation;
299       Вызывает InLocTextHelper.GetExportText(InCulture, Namespace, Key, ItemContext ? ItemContext->KeyMetadataObj : nullptr, ELocTextExportSourceMethod::NativeText, ManifestEntry ? ManifestEntry->Source : FLocItem(), ExportedSource, ExportedTranslation)
300       Записывает в SourceText значение ExportedSource.Text
304     Объявляет — const TSharedPtr<FArchiveEntry> FoundEntry = InLocTextHelper.FindTranslation(InCulture, Namespace, Key, ItemContext ? ItemContext->KeyMetadataObj : nullptr);
305     Если (!FoundEntry.IsValid() || !FoundEntry->Source.Text.Equals(SourceText, ESearchCase::CaseSensitive) || !FoundEntry->Translation.Text.Equals(Translation, ESearchCase::CaseSensitive))
307       Если (InLocTextHelper.ImportTranslation(InCulture, Namespace, Key, ItemContext ? ItemContext->KeyMetadataObj : nullptr, FLocItem(SourceText), FLocItem(Translation), ItemContext && ItemContext->bIsOptional))
309         Записывает в bModifiedArchive значение true
316 Вызывает UE_LOGF(LogPortableObjectPipeline, Log, "Imported file %ls", *InPOFilePath)
318 Если (bModifiedArchive)
321   Вызывает InLocTextHelper.TrimArchive(InCulture)
323   Объявляет — FText SaveError;
324   Если (!InLocTextHelper.SaveArchive(InCulture, &SaveError))
326     Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "%ls", *SaveError.ToString())
327     Возвращает false
331 Возвращает true
```

<a id="sym-953476"></a>

## __anonf37e0f930111::ExportPortableObject

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 334 · function

```
bool __anonf37e0f930111::ExportPortableObject(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,TSharedRef<FInternationalizationManifest> InCollapsedManifest,const FCollapsedData & InCollapsedData,const bool bShouldPersistComments)
```

AST · строки 334–445

```
336 Объявляет — using namespace PortableObjectPipeline;
338 Объявляет — FPortableObjectFormatDOM NewPortableObject;
340 Объявляет — FString LocLang;
341 Если (!NewPortableObject.SetLanguage(InCulture))
343   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "Skipping export of culture %ls because it is not recognized PO language.", *InCulture)
344   Возвращает false
347 Вызывает NewPortableObject.SetProjectName(FPaths::GetBaseFilename(InPOFilePath))
348 Вызывает NewPortableObject.CreateNewHeader(InLocTextHelper.GetCopyrightNotice())
349 Вызывает UpdatePOFileHeaderForSettings(NewPortableObject, InTextCollapseMode, InPOFormat)
352 Цикл — for (FManifestEntryByStringContainer::TConstIterator ManifestIterator = InCollapsedManifest->GetEntriesBySourceTextIterator(); ManifestIterator; ++ManifestIterator)
354   Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = ManifestIterator.Value();
357   Перебор — for (const FManifestContext& Context : ManifestEntry->Contexts)
359     Объявляет — TSharedRef<FPortableObjectEntry> PoEntry = MakeShareable(new FPortableObjectEntry());
362     Объявляет — const FLocKeyPair& ExportNamespaceKeyPair = InCollapsedData.CollapsedNSKeyToExpandedNSKey.FindChecked(FLocKeyPair(ManifestEntry->Namespace, Context.Key));
365     Объявляет — FLocItem ExportedSource;
366     Объявляет — FLocItem ExportedTranslation;
367     Вызывает InLocTextHelper.GetExportText(InCulture, ExportNamespaceKeyPair.First, ExportNamespaceKeyPair.Second, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, ManifestEntry->Source, ExportedSource, ExportedTranslation)
369     Вызывает PopulateBasicPOFileEntry(*PoEntry, ManifestEntry->Namespace.GetString(), Context.Key.GetString(), Context.KeyMetadataObj, ExportedSource.Text, ExportedTranslation.Text, InTextCollapseMode, InPOFormat)
372     Вызывает PoEntry->AddReference(Context.SourceLocation)
374     Вызывает PoEntry->AddExtractedComment(GetConditionedKeyForExtractedComment(Context.Key.GetString()))
375     Вызывает PoEntry->AddExtractedComment(GetConditionedReferenceForExtractedComment(Context.SourceLocation))
376     Ветка препроцессора — #if WITH_EDITORONLY_DATA
377       Если (!Context.DevNotes.IsEmpty())
379         Вызывает PoEntry->AddExtractedComment(GetConditionedDevNotesForExtractedComment(Context.DevNotes))
383     Объявляет — TArray<FString> InfoMetaDataStrings;
384     Если (Context.InfoMetadataObj.IsValid())
386       Перебор — for (auto InfoMetaDataPair : Context.InfoMetadataObj->Values)
388         Объявляет — const FString KeyName = InfoMetaDataPair.Key;
389         Объявляет — const TSharedPtr<FLocMetadataValue> Value = InfoMetaDataPair.Value;
390         Вызывает InfoMetaDataStrings.Add(GetConditionedInfoMetaDataForExtractedComment(KeyName, ConditionArchiveStrForPO(Value->ToString())))
393     Если (InfoMetaDataStrings.Num())
395       Вызывает PoEntry->AddExtractedComments(InfoMetaDataStrings)
398     Вызывает NewPortableObject.AddEntry(PoEntry)
403 Если (bShouldPersistComments)
406   Объявляет — TMap<FPortableObjectEntryKey, FLocComments> POEntryToCommentMap;
408   Объявляет — FPortableObjectFormatDOM ExistingPortableObject;
409   Если (LoadPOFile(InPOFilePath, ExistingPortableObject))
411     Записывает в POEntryToCommentMap значение ExtractPreservedPOComments(ExistingPortableObject)
416   Перебор — for (const auto& Pair : POEntryToCommentMap)
418     Объявляет — const TSharedPtr<FPortableObjectEntry> FoundEntry = NewPortableObject.FindEntry(Pair.Key.MsgId, Pair.Key.MsgIdPlural, Pair.Key.MsgCtxt);
419     Если (FoundEntry.IsValid())
421       Вызывает FoundEntry->AddExtractedComments(Pair.Value.ExtractedComments)
422       Вызывает FoundEntry->AddTranslatorComments(Pair.Value.TranslatorComments)
427 Вызывает NewPortableObject.SortEntries()
429 Объявляет — const bool bPOFileSaved = UE::Localization::FileUtil::WriteFileIfModified(InPOFilePath, [&NewPortableObject](const FString& Filename) { //@TODO We force UTF8 at the moment but we want this to be based on the format found in the header info. return FFileHelper::SaveStringToFile(NewPortableObject.ToString(), *Filename, FFileHelper::EEncodingOptions::ForceUTF8); }, &UE::Localization::FileUtil::PortableObjectHash, InLocTextHelper.GetLocFileNotifies());
436 Если (!bPOFileSaved)
438   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "Could not write file %ls", *InPOFilePath)
439   Возвращает false
442 Вызывает UE_LOGF(LogPortableObjectPipeline, Log, "Exported file %ls", *InPOFilePath)
444 Возвращает true
```

<a id="sym-953477"></a>

## __anonf37e0f930111::ExportPortableObject::__anonf37e0f930402

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 431 · function

```
__anonf37e0f930111::ExportPortableObject::__anonf37e0f930402(const FString& Filename)
```

Лямбда AST · строки 431–434

```
430 Захват лямбды — [&NewPortableObject]
433 Возвращает FFileHelper::SaveStringToFile(NewPortableObject.ToString(), *Filename, FFileHelper::EEncodingOptions::ForceUTF8)
```

<a id="sym-953478"></a>

## PortableObjectPipeline::Import

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 448 · function

```
bool PortableObjectPipeline::Import(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

AST · строки 448–464

```
451 Если (InLocTextHelper.ShouldSplitPlatformData())
453   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "PortableObjectPipeline::Import may only be used when not splitting platform data.")
454   Возвращает false
458 Объявляет — FCollapsedData CollapsedData;
459 Объявляет — TSharedPtr<FInternationalizationManifest> PlatformAgnosticManifest;
460 Объявляет — TMap<FName, TSharedRef<FInternationalizationManifest>> PerPlatformManifests;
461 Вызывает BuildCollapsedManifest(InLocTextHelper, InTextCollapseMode, CollapsedData, PlatformAgnosticManifest, PerPlatformManifests)
463 Возвращает ImportPortableObject(InLocTextHelper, InCulture, InPOFilePath, InTextCollapseMode, InPOFormat, CollapsedData)
```

<a id="sym-953479"></a>

## PortableObjectPipeline::ImportAll

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 466 · function

```
bool PortableObjectPipeline::ImportAll(FLocTextHelper & InLocTextHelper,const FString & InPOCultureRootPath,const FString & InPOFilename,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bUseCultureDirectory)
```

AST · строки 466–539

```
469 Объявляет — const bool bSingleCultureMode = !bUseCultureDirectory;
470 Объявляет — const TArray<FString> Cultures = InLocTextHelper.GetAllCultures(bSingleCultureMode);
471 Если (bSingleCultureMode && (Cultures.Num() != 1 || InLocTextHelper.ShouldSplitPlatformData()))
473   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "bUseCultureDirectory may only be used with a single culture when not splitting platform data.")
474   Возвращает false
478 Объявляет — FCollapsedData CollapsedData;
479 Объявляет — TSharedPtr<FInternationalizationManifest> PlatformAgnosticManifest;
480 Объявляет — TMap<FName, TSharedRef<FInternationalizationManifest>> PerPlatformManifests;
481 Вызывает BuildCollapsedManifest(InLocTextHelper, InTextCollapseMode, CollapsedData, PlatformAgnosticManifest, PerPlatformManifests)
483 Объявляет — TSharedPtr<ILocFileNotifies> LocFileNotifies = InLocTextHelper.GetLocFileNotifies();
485 Если (LocFileNotifies)
487   Вызывает LocFileNotifies->BeginParallelTasks()
491 Объявляет — std::atomic<bool> bSuccess = true;
492 Вызывает ParallelFor(TEXT("PortableObjectPipeline::ImportAll"), Cultures.Num(), 1, [&](int32 Index) { const FString& CultureName = Cultures[Index]; auto ImportSinglePortableObject = [&](const FName InPlatformName) -> bool { // Which path should we use for the PO? FString POFilePath; if (bUseCultureDirectory) { // Platforms splits are only supported when exporting all cultures (see the error at the start of this function) if (InPlatformName.IsNone()) { POFilePath = InPOCultureRootPath / CultureName / InPOFilename; } else { POFilePath = InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename; } } else { POFilePath = InPOCultureRootPath / InPOFilename; } return ImportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, CollapsedData); }; if (!ImportSinglePortableObject(FName())) { bSuccess = false; } for (const auto& PerPlatformManifestPair : PerPlatformManifests) { if (!ImportSinglePortableObject(PerPlatformManifestPair.Key)) { bSuccess = false; } } })
533 Если (LocFileNotifies)
535   Вызывает LocFileNotifies->EndParallelTasks()
538 Возвращает bSuccess
```

<a id="sym-953480"></a>

## PortableObjectPipeline::ImportAll::__anonf37e0f930502

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 493 · function

```
PortableObjectPipeline::ImportAll::__anonf37e0f930502(int32 Index)
```

Лямбда AST · строки 493–531

```
492 Захват лямбды — [&]
494 Объявляет — const FString& CultureName = Cultures[Index];
496 Объявляет — auto ImportSinglePortableObject = [&](const FName InPlatformName) -> bool { // Which path should we use for the PO? FString POFilePath; if (bUseCultureDirectory) { // Platforms splits are only supported when exporting all cultures (see the error at the start of this function) if (InPlatformName.IsNone()) { POFilePath = InPOCultureRootPath / CultureName / InPOFilename; } else { POFilePath = InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename; } } else { POFilePath = InPOCultureRootPath / InPOFilename; } return ImportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, CollapsedData); };
520 Если (!ImportSinglePortableObject(FName()))
522   Записывает в bSuccess значение false
524 Перебор — for (const auto& PerPlatformManifestPair : PerPlatformManifests)
526   Если (!ImportSinglePortableObject(PerPlatformManifestPair.Key))
528     Записывает в bSuccess значение false
```

<a id="sym-953481"></a>

## PortableObjectPipeline::ImportAll::__anonf37e0f930502::__anonf37e0f930602

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 497 · function

```
bool PortableObjectPipeline::ImportAll::__anonf37e0f930502::__anonf37e0f930602(const FName InPlatformName)
```

Лямбда AST · строки 497–518

```
496 Захват лямбды — [&]
499 Объявляет — FString POFilePath;
500 Если (bUseCultureDirectory)
503   Если (InPlatformName.IsNone())
505     Записывает в POFilePath значение InPOCultureRootPath / CultureName / InPOFilename
507   Иначе
509     Записывает в POFilePath значение InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename
512 Иначе
514   Записывает в POFilePath значение InPOCultureRootPath / InPOFilename
517 Возвращает ImportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, CollapsedData)
```

<a id="sym-953482"></a>

## PortableObjectPipeline::Export

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 541 · function

```
bool PortableObjectPipeline::Export(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bShouldPersistComments)
```

AST · строки 541–557

```
544 Если (InLocTextHelper.ShouldSplitPlatformData())
546   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "PortableObjectPipeline::Export may only be used when not splitting platform data.")
547   Возвращает false
551 Объявляет — FCollapsedData CollapsedData;
552 Объявляет — TSharedPtr<FInternationalizationManifest> PlatformAgnosticManifest;
553 Объявляет — TMap<FName, TSharedRef<FInternationalizationManifest>> PerPlatformManifests;
554 Вызывает BuildCollapsedManifest(InLocTextHelper, InTextCollapseMode, CollapsedData, PlatformAgnosticManifest, PerPlatformManifests)
556 Возвращает ExportPortableObject(InLocTextHelper, InCulture, InPOFilePath, InTextCollapseMode, InPOFormat, PlatformAgnosticManifest.ToSharedRef(), CollapsedData, bShouldPersistComments)
```

<a id="sym-953483"></a>

## PortableObjectPipeline::ExportAll

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 559 · function

```
bool PortableObjectPipeline::ExportAll(FLocTextHelper & InLocTextHelper,const FString & InPOCultureRootPath,const FString & InPOFilename,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bShouldPersistComments,const bool bUseCultureDirectory)
```

AST · строки 559–639

```
562 Объявляет — const bool bSingleCultureMode = !bUseCultureDirectory;
563 Объявляет — const TArray<FString> Cultures = InLocTextHelper.GetAllCultures(bSingleCultureMode);
564 Если (bSingleCultureMode && (Cultures.Num() != 1 || InLocTextHelper.ShouldSplitPlatformData()))
566   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "bUseCultureDirectory may only be used with a single culture when not splitting platform data.")
567   Возвращает false
571 Если (InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalPackageIdTextIdAndSource)
573   Вызывает UE_LOGF(LogPortableObjectPipeline, Error, "The export mode 'ELocalizedTextCollapseMode::IdenticalPackageIdTextIdAndSource' is no longer supported (it was deprecated in 4.15 and removed in 4.17). Please use 'ELocalizedTextCollapseMode::IdenticalTextIdAndSource' instead.")
574   Возвращает false
578 Объявляет — FCollapsedData CollapsedData;
579 Объявляет — TSharedPtr<FInternationalizationManifest> PlatformAgnosticManifest;
580 Объявляет — TMap<FName, TSharedRef<FInternationalizationManifest>> PerPlatformManifests;
581 Вызывает BuildCollapsedManifest(InLocTextHelper, InTextCollapseMode, CollapsedData, PlatformAgnosticManifest, PerPlatformManifests)
583 Объявляет — TSharedPtr<ILocFileNotifies> LocFileNotifies = InLocTextHelper.GetLocFileNotifies();
585 Если (LocFileNotifies)
587   Вызывает LocFileNotifies->BeginParallelTasks()
591 Объявляет — std::atomic<bool> bSuccess = true;
592 Вызывает ParallelFor(TEXT("PortableObjectPipeline::ExportAll"), Cultures.Num(), 1, [&](int32 Index) { const FString& CultureName = Cultures[Index]; auto ExportSinglePortableObject = [&](const TSharedRef<FInternationalizationManifest>& InCollapsedManifest, const FName InPlatformName) -> bool { // Which path should we use for the PO? FString POFilePath; if (bUseCultureDirectory) { // Platforms splits are only supported when exporting all cultures (see the error at the start of this function) if (InPlatformName.IsNone()) { POFilePath = InPOCultureRootPath / CultureName / InPOFilename; } else { POFilePath = InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename; } } else { POFilePath = InPOCultureRootPath / InPOFilename; } return ExportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, InCollapsedManifest, CollapsedData, bShouldPersistComments); }; if (!ExportSinglePortableObject(PlatformAgnosticManifest.ToSharedRef(), FName())) { bSuccess = false; } for (const auto& PerPlatformManifestPair : PerPlatformManifests) { if (!ExportSinglePortableObject(PerPlatformManifestPair.Value, PerPlatformManifestPair.Key)) { bSuccess = false; } } })
633 Если (LocFileNotifies)
635   Вызывает LocFileNotifies->EndParallelTasks()
638 Возвращает bSuccess
```

<a id="sym-953484"></a>

## PortableObjectPipeline::ExportAll::__anonf37e0f930702

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 593 · function

```
PortableObjectPipeline::ExportAll::__anonf37e0f930702(int32 Index)
```

Лямбда AST · строки 593–631

```
592 Захват лямбды — [&]
594 Объявляет — const FString& CultureName = Cultures[Index];
596 Объявляет — auto ExportSinglePortableObject = [&](const TSharedRef<FInternationalizationManifest>& InCollapsedManifest, const FName InPlatformName) -> bool { // Which path should we use for the PO? FString POFilePath; if (bUseCultureDirectory) { // Platforms splits are only supported when exporting all cultures (see the error at the start of this function) if (InPlatformName.IsNone()) { POFilePath = InPOCultureRootPath / CultureName / InPOFilename; } else { POFilePath = InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename; } } else { POFilePath = InPOCultureRootPath / InPOFilename; } return ExportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, InCollapsedManifest, CollapsedData, bShouldPersistComments); };
620 Если (!ExportSinglePortableObject(PlatformAgnosticManifest.ToSharedRef(), FName()))
622   Записывает в bSuccess значение false
624 Перебор — for (const auto& PerPlatformManifestPair : PerPlatformManifests)
626   Если (!ExportSinglePortableObject(PerPlatformManifestPair.Value, PerPlatformManifestPair.Key))
628     Записывает в bSuccess значение false
```

<a id="sym-953485"></a>

## PortableObjectPipeline::ExportAll::__anonf37e0f930702::__anonf37e0f930802

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 597 · function

```
bool PortableObjectPipeline::ExportAll::__anonf37e0f930702::__anonf37e0f930802(const TSharedRef<FInternationalizationManifest>& InCollapsedManifest, const FName InPlatformName)
```

Лямбда AST · строки 597–618

```
596 Захват лямбды — [&]
599 Объявляет — FString POFilePath;
600 Если (bUseCultureDirectory)
603   Если (InPlatformName.IsNone())
605     Записывает в POFilePath значение InPOCultureRootPath / CultureName / InPOFilename
607   Иначе
609     Записывает в POFilePath значение InPOCultureRootPath / FPaths::GetPlatformLocalizationFolderName() / InPlatformName.ToString() / CultureName / InPOFilename
612 Иначе
614   Записывает в POFilePath значение InPOCultureRootPath / InPOFilename
617 Возвращает ExportPortableObject(InLocTextHelper, CultureName, POFilePath, InTextCollapseMode, InPOFormat, InCollapsedManifest, CollapsedData, bShouldPersistComments)
```

<a id="sym-953486"></a>

## PortableObjectPipeline::ConditionIdentityForPO

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 641 · function

```
FString PortableObjectPipeline::ConditionIdentityForPO(const FString & Namespace,const FString & Key,const TSharedPtr<FLocMetadataObject> & KeyMetaData,const ELocalizedTextCollapseMode InTextCollapseMode)
```

AST · строки 641–656

```
643 Объявляет — auto EscapeMsgCtxtParticleInline = [](FString& InStr) { InStr.ReplaceInline(TEXT(","), TEXT("\\,"), ESearchCase::CaseSensitive); };
648 Объявляет — FString EscapedNamespace = Namespace;
649 Вызывает EscapeMsgCtxtParticleInline(EscapedNamespace)
651 Объявляет — FString EscapedKey = Key;
652 Вызывает EscapeMsgCtxtParticleInline(EscapedKey)
654 Объявляет — const bool bAppendKey = InTextCollapseMode != ELocalizedTextCollapseMode::IdenticalNamespaceAndSource || KeyMetaData.IsValid();
655 Возвращает ConditionArchiveStrForPO(bAppendKey ? FString::Printf(TEXT("%s,%s"), *EscapedNamespace, *EscapedKey) : EscapedNamespace)
```

<a id="sym-953487"></a>

## PortableObjectPipeline::ConditionIdentityForPO::__anonf37e0f930902

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 644 · function

```
PortableObjectPipeline::ConditionIdentityForPO::__anonf37e0f930902(FString& InStr)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Вызывает InStr.ReplaceInline(TEXT(","), TEXT("\\,"), ESearchCase::CaseSensitive)
```

<a id="sym-953488"></a>

## PortableObjectPipeline::ParseIdentityFromPO

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 658 · function

```
void PortableObjectPipeline::ParseIdentityFromPO(const FString & InIdentity,FString & OutNamespace,FString & OutKey)
```

AST · строки 658–709

```
660 Объявляет — auto UnescapeMsgCtxtParticleInline = [](FString& InStr) { InStr.ReplaceInline(TEXT("\\,"), TEXT(","), ESearchCase::CaseSensitive); };
665 Объявляет — FString ConditionedIdentity = ConditionPOStringForArchive(InIdentity);
668 Объявляет — int32 CommaIndex = INDEX_NONE;
670 Объявляет — bool bIsEscaped = false;
671 Цикл — for (int32 Index = 0; Index < ConditionedIdentity.Len(); ++Index)
673   Если (bIsEscaped)
676     Записывает в bIsEscaped значение false
677     Переходит к следующей итерации — continue;
680   Если (ConditionedIdentity[Index] == TEXT(','))
683     Записывает в CommaIndex значение Index
684     Выходит из ближайшего цикла или switch — break;
687   Если (ConditionedIdentity[Index] == TEXT('\\'))
690     Записывает в bIsEscaped значение true
691     Переходит к следующей итерации — continue;
696 Если (CommaIndex == INDEX_NONE)
698   Записывает в OutNamespace значение MoveTemp(ConditionedIdentity)
699   Вызывает OutKey.Reset()
701 Иначе
703   Записывает в OutNamespace значение ConditionedIdentity.Mid(0, CommaIndex)
704   Записывает в OutKey значение ConditionedIdentity.Mid(CommaIndex + 1)
707 Вызывает UnescapeMsgCtxtParticleInline(OutNamespace)
708 Вызывает UnescapeMsgCtxtParticleInline(OutKey)
```

<a id="sym-953489"></a>

## PortableObjectPipeline::ParseIdentityFromPO::__anonf37e0f930a02

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 661 · function

```
PortableObjectPipeline::ParseIdentityFromPO::__anonf37e0f930a02(FString& InStr)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — []
662 Вызывает InStr.ReplaceInline(TEXT("\\,"), TEXT(","), ESearchCase::CaseSensitive)
```

<a id="sym-953490"></a>

## PortableObjectPipeline::ConditionArchiveStrForPO

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 711 · function

```
FString PortableObjectPipeline::ConditionArchiveStrForPO(const FString & InStr)
```

AST · строки 711–720

```
713 Объявляет — FString Result = InStr;
714 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("\\\\"), ESearchCase::CaseSensitive)
715 Вызывает Result.ReplaceInline(TEXT("\""), TEXT("\\\""), ESearchCase::CaseSensitive)
716 Вызывает Result.ReplaceInline(TEXT("\r"), TEXT("\\r"), ESearchCase::CaseSensitive)
717 Вызывает Result.ReplaceInline(TEXT("\n"), TEXT("\\n"), ESearchCase::CaseSensitive)
718 Вызывает Result.ReplaceInline(TEXT("\t"), TEXT("\\t"), ESearchCase::CaseSensitive)
719 Возвращает Result
```

<a id="sym-953491"></a>

## PortableObjectPipeline::ConditionPOStringForArchive

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 722 · function

```
FString PortableObjectPipeline::ConditionPOStringForArchive(const FString & InStr)
```

AST · строки 722–731

```
724 Объявляет — FString Result = InStr;
725 Вызывает Result.ReplaceInline(TEXT("\\t"), TEXT("\t"), ESearchCase::CaseSensitive)
726 Вызывает Result.ReplaceInline(TEXT("\\n"), TEXT("\n"), ESearchCase::CaseSensitive)
727 Вызывает Result.ReplaceInline(TEXT("\\r"), TEXT("\r"), ESearchCase::CaseSensitive)
728 Вызывает Result.ReplaceInline(TEXT("\\\""), TEXT("\""), ESearchCase::CaseSensitive)
729 Вызывает Result.ReplaceInline(TEXT("\\\\"), TEXT("\\"), ESearchCase::CaseSensitive)
730 Возвращает Result
```

<a id="sym-953492"></a>

## PortableObjectPipeline::GetConditionedKeyForExtractedComment

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 733 · function

```
FString PortableObjectPipeline::GetConditionedKeyForExtractedComment(const FString & Key)
```

AST · строки 733–736

```
735 Возвращает FString::Printf(TEXT("Key:\t%s"), *Key)
```

<a id="sym-953493"></a>

## PortableObjectPipeline::GetConditionedReferenceForExtractedComment

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 738 · function

```
FString PortableObjectPipeline::GetConditionedReferenceForExtractedComment(const FString & PORefString)
```

AST · строки 738–741

```
740 Возвращает FString::Printf(TEXT("SourceLocation:\t%s"), *PORefString)
```

<a id="sym-953494"></a>

## PortableObjectPipeline::GetConditionedDevNotesForExtractedComment

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 743 · function

```
FString PortableObjectPipeline::GetConditionedDevNotesForExtractedComment(const FString & DevNotes)
```

AST · строки 743–746

```
745 Возвращает FString::Printf(TEXT("DevNotes:\t%s"), *ConditionArchiveStrForPO(DevNotes))
```

<a id="sym-953495"></a>

## PortableObjectPipeline::GetConditionedInfoMetaDataForExtractedComment

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 748 · function

```
FString PortableObjectPipeline::GetConditionedInfoMetaDataForExtractedComment(const FString & KeyName,const FString & ValueString)
```

AST · строки 748–751

```
750 Возвращает FString::Printf(TEXT("InfoMetaData:\t\"%s\" : \"%s\""), *KeyName, *ValueString)
```

<a id="sym-953496"></a>

## PortableObjectPipeline::UpdatePOFileHeaderForSettings

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 753 · function

```
void PortableObjectPipeline::UpdatePOFileHeaderForSettings(FPortableObjectFormatDOM & PortableObject,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

AST · строки 753–759

```
755 Если (InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalTextIdAndSource && InPOFormat == EPortableObjectFormat::Crowdin)
757   Вызывает PortableObject.SetHeaderValue(TEXT("X-Crowdin-SourceKey"), TEXT("msgstr"))
```

<a id="sym-953497"></a>

## PortableObjectPipeline::PopulateBasicPOFileEntry

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 761 · function

```
void PortableObjectPipeline::PopulateBasicPOFileEntry(FPortableObjectEntry & POEntry,const FString & InNamespace,const FString & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetaData,const FString & InSourceString,const FString & InTranslation,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

AST · строки 761–775

```
763 Если (InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalTextIdAndSource && InPOFormat == EPortableObjectFormat::Crowdin)
765   Вызывает POEntry.MsgCtxt.Reset()
766   Записывает в POEntry.MsgId значение ConditionIdentityForPO(InNamespace, InKey, InKeyMetaData, InTextCollapseMode)
767   Вызывает POEntry.MsgStr.Add(ConditionArchiveStrForPO(InTranslation))
769 Иначе
771   Записывает в POEntry.MsgCtxt значение ConditionIdentityForPO(InNamespace, InKey, InKeyMetaData, InTextCollapseMode)
772   Записывает в POEntry.MsgId значение ConditionArchiveStrForPO(InSourceString)
773   Вызывает POEntry.MsgStr.Add(ConditionArchiveStrForPO(InTranslation))
```

<a id="sym-953498"></a>

## PortableObjectPipeline::ParseBasicPOFileEntry

Source/Developer/Localization/Private/PortableObjectPipeline.cpp, строка 777 · function

```
void PortableObjectPipeline::ParseBasicPOFileEntry(const FPortableObjectEntry & POEntry,FString & OutNamespace,FString & OutKey,FString & OutSourceString,FString & OutTranslation,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

AST · строки 777–791

```
779 Если (InTextCollapseMode == ELocalizedTextCollapseMode::IdenticalTextIdAndSource && InPOFormat == EPortableObjectFormat::Crowdin)
781   Вызывает ParseIdentityFromPO(POEntry.MsgId, OutNamespace, OutKey)
782   Вызывает OutSourceString.Reset()
783   Записывает в OutTranslation значение ConditionPOStringForArchive(POEntry.MsgStr[0])
785 Иначе
787   Вызывает ParseIdentityFromPO(POEntry.MsgCtxt, OutNamespace, OutKey)
788   Записывает в OutSourceString значение ConditionPOStringForArchive(POEntry.MsgId)
789   Записывает в OutTranslation значение ConditionPOStringForArchive(POEntry.MsgStr[0])
```

<a id="sym-953499"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInternationalizationArchiveSerializer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953500"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromString

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 30 · function

```
bool FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromString(const FString & InStr,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

AST · строки 30–48

```
32 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Document = UE::Json::Parse(InStr);
34 Если (Document.HasError())
36   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to parse archive. %ls.", *Document.GetError().CreateMessage(InStr))
37   Возвращает false
40 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(Document.GetValue());
41 Если (!RootObject.IsSet())
43   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to parse archive. No root object.")
44   Возвращает false
47 Возвращает DeserializeInternal(*RootObject, InArchive, InManifest, InNativeArchive)
```

<a id="sym-953501"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 51 · function

```
bool FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile(const FString & InJsonFile,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

AST · строки 51–81

```
54 Объявляет — FString FileContents;
55 Если (!FFileHelper::LoadFileToString(FileContents, *InJsonFile))
57   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to load archive '%ls'.", *InJsonFile)
58   Возвращает false
62 Объявляет — TArray<TCHAR> FileData = MoveTemp(FileContents.GetCharArray());
63 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Document = UE::Json::ParseInPlace(FileData);
65 Если (Document.HasError())
68   Вызывает ensure(FFileHelper::LoadFileToString(FileContents, *InJsonFile))
69   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to parse archive '%ls'. %ls.", *InJsonFile, *Document.GetError().CreateMessage(FileContents))
70   Возвращает false
73 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(Document.GetValue());
74 Если (!RootObject.IsSet())
76   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to parse archive '%ls'. No root object.", *InJsonFile)
77   Возвращает false
80 Возвращает DeserializeInternal(*RootObject, InArchive, InManifest, InNativeArchive)
```

<a id="sym-953502"></a>

## FJsonInternationalizationArchiveSerializer::SerializeArchiveToString

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 84 · function

```
bool FJsonInternationalizationArchiveSerializer::SerializeArchiveToString(TSharedRef<const FInternationalizationArchive> InArchive,FString & Str)
```

AST · строки 84–95

```
86 Объявляет — UE::Json::FDocument Document(rapidjson::kObjectType);
88 Если (SerializeInternal(InArchive, Document.GetObject(), Document.GetAllocator()))
90   Записывает в Str значение UE::Json::WritePretty(Document)
91   Возвращает true
94 Возвращает false
```

<a id="sym-953503"></a>

## FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 98 · function

```
bool FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile(TSharedRef<const FInternationalizationArchive> InArchive,const FString & InJsonFile)
```

AST · строки 98–116

```
100 Объявляет — FString JsonString;
101 Если (!SerializeArchiveToString(InArchive, JsonString))
103   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to serialize archive '%ls'.", *InJsonFile)
104   Возвращает false
109 Если (!FFileHelper::SaveStringToFile(JsonString, *InJsonFile, FFileHelper::EEncodingOptions::ForceUnicode))
111   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Error, "Failed to save archive '%ls'.", *InJsonFile)
112   Возвращает false
115 Возвращает true
```

<a id="sym-953504"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeInternal

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 119 · function

```
bool FJsonInternationalizationArchiveSerializer::DeserializeInternal(UE::Json::FConstObject InJsonObj,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

AST · строки 119–150

```
121 Если (TOptional<int32> FormatVersion = UE::Json::GetInt32Field(InJsonObj, *TAG_FORMATVERSION))
123   Если (*FormatVersion > (int32)FInternationalizationArchive::EFormatVersion::Latest)
126     Возвращает false
129   Вызывает InArchive->SetFormatVersion(static_cast<FInternationalizationArchive::EFormatVersion>(*FormatVersion))
131 Иначе
133   Вызывает InArchive->SetFormatVersion(FInternationalizationArchive::EFormatVersion::Initial)
136 Если (InArchive->GetFormatVersion() < FInternationalizationArchive::EFormatVersion::AddedKeys && !InManifest.IsValid())
139   Возвращает false
142 Если (JsonObjToArchive(InJsonObj, FString(), InArchive, InManifest, InNativeArchive))
145   Вызывает InArchive->SetFormatVersion(FInternationalizationArchive::EFormatVersion::Latest)
146   Возвращает true
149 Возвращает false
```

<a id="sym-953505"></a>

## FJsonInternationalizationArchiveSerializer::SerializeInternal

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 153 · function

```
bool FJsonInternationalizationArchiveSerializer::SerializeInternal(TSharedRef<const FInternationalizationArchive> InArchive,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

AST · строки 153–172

```
155 Объявляет — TSharedPtr<FStructuredArchiveEntry> RootElement = MakeShared<FStructuredArchiveEntry>(FString());
158 Вызывает GenerateStructuredData(InArchive, RootElement)
160 Вызывает SortStructuredData(RootElement)
163 Вызывает JsonObj.RemoveAllMembers()
166 Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_FORMATVERSION), UE::Json::FValue((int32)InArchive->GetFormatVersion()), Allocator)
169 Вызывает StructuredDataToJsonObj(RootElement, JsonObj, Allocator)
171 Возвращает true
```

<a id="sym-953506"></a>

## FJsonInternationalizationArchiveSerializer::JsonObjToArchive

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 175 · function

```
bool FJsonInternationalizationArchiveSerializer::JsonObjToArchive(UE::Json::FConstObject InJsonObj,const FString & ParentNamespace,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

AST · строки 175–344

```
177 Объявляет — FString AccumulatedNamespace = ParentNamespace;
179 Если (TOptional<FStringView> Namespace = UE::Json::GetStringField(InJsonObj, *TAG_NAMESPACE))
181   Если (!AccumulatedNamespace.IsEmpty())
183     Обновляет AccumulatedNamespace операцией += с NAMESPACE_DELIMITER
185   Обновляет AccumulatedNamespace операцией += с *Namespace
187 Иначе
189   Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Warning, "Encountered an object with a missing namespace while converting to Internationalization archive.")
190   Возвращает false
194 Если (TOptional<UE::Json::FConstArray> ChildrenArray = UE::Json::GetArrayField(InJsonObj, *TAG_CHILDREN))
196   Перебор — for (const UE::Json::FValue& ChildEntry : *ChildrenArray)
198     Если (!ChildEntry.IsObject())
200       Возвращает false
203     Объявляет — UE::Json::FConstObject ChildJSONObject = ChildEntry.GetObject();
205     Объявляет — FString SourceText;
206     Объявляет — TSharedPtr< FLocMetadataObject > SourceMetadata;
207     Если (TOptional<UE::Json::FConstObject> SourceJSONObject = UE::Json::GetObjectField(ChildJSONObject, *TAG_SOURCE))
209       Если (TOptional<FStringView> SourceTextValue = UE::Json::GetStringField(*SourceJSONObject, *TAG_SOURCE_TEXT))
211         Записывает в SourceText значение *SourceTextValue
214         Если (SourceJSONObject->MemberCount() > 1)
217           Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*SourceJSONObject, SourceMetadata)
218           Если (SourceMetadata)
220             Вызывает SourceMetadata->Values.Remove(TAG_SOURCE_TEXT)
224       Иначе
226         Возвращает false
229     Иначе
229       Если (TOptional<FStringView> DefaultText = UE::Json::GetStringField(ChildJSONObject, *TAG_DEPRECATED_DEFAULTTEXT))
231         Записывает в SourceText значение *DefaultText
233       Иначе
235         Возвращает false
238     Объявляет — FString TranslationText;
239     Объявляет — TSharedPtr< FLocMetadataObject > TranslationMetadata;
240     Если (TOptional<UE::Json::FConstObject> TranslationJSONObject = UE::Json::GetObjectField(ChildJSONObject, *TAG_TRANSLATION))
242       Если (TOptional<FStringView> TranslationTextValue = UE::Json::GetStringField(*TranslationJSONObject, *TAG_TRANSLATION_TEXT))
244         Записывает в TranslationText значение *TranslationTextValue
247         Если (TranslationJSONObject->MemberCount() > 1)
250           Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*TranslationJSONObject, TranslationMetadata)
251           Если (TranslationMetadata)
253             Вызывает TranslationMetadata->Values.Remove(TAG_TRANSLATION_TEXT)
257       Иначе
257         Если (TOptional<FStringView> TranslatedText = UE::Json::GetStringField(ChildJSONObject, *TAG_DEPRECATED_TRANSLATEDTEXT))
259           Записывает в TranslationText значение *TranslatedText
261         Иначе
263           Возвращает false
266     Иначе
268       Возвращает false
271     Объявляет — FLocItem Source(SourceText);
272     Записывает в Source.MetadataObj значение SourceMetadata
274     Объявляет — FLocItem Translation(TranslationText);
275     Записывает в Translation.MetadataObj значение TranslationMetadata
277     Объявляет — bool bIsOptional = false;
278     Если (TOptional<bool> IsOptionalValue = UE::Json::GetBoolField(ChildJSONObject, *TAG_OPTIONAL))
280       Записывает в bIsOptional значение *IsOptionalValue
283     Объявляет — TArray<FLocKey> Keys;
284     Объявляет — TSharedPtr< FLocMetadataObject > KeyMetadataNode;
285     Если (InArchive->GetFormatVersion() < FInternationalizationArchive::EFormatVersion::AddedKeys)
288       Если (TOptional<UE::Json::FConstObject> MetaDataKeyJSONObject = UE::Json::GetObjectField(ChildJSONObject, *TAG_METADATA_KEY))
290         Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*MetaDataKeyJSONObject, KeyMetadataNode)
293       Если (InManifest)
296         Вызывает FLocTextHelper::FindKeysForLegacyTranslation(InManifest.ToSharedRef(), InNativeArchive, AccumulatedNamespace, SourceText, KeyMetadataNode, Keys)
299     Иначе
301       Если (TOptional<FStringView> KeyValue = UE::Json::GetStringField(ChildJSONObject, *TAG_KEY))
303         Вызывает Keys.Add(FString(*KeyValue))
306       Если (TOptional<UE::Json::FConstObject> MetaDataJSONObject = UE::Json::GetObjectField(ChildJSONObject, *TAG_METADATA))
308         Если (TOptional<UE::Json::FConstObject> MetaDataKeyJSONObject = UE::Json::GetObjectField(*MetaDataJSONObject, *TAG_METADATA_KEY))
310           Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*MetaDataKeyJSONObject, KeyMetadataNode)
315     Перебор — for (const FLocKey& Key : Keys)
317       Объявляет — const bool bAddSuccessful = InArchive->AddEntry(AccumulatedNamespace, Key, Source, Translation, KeyMetadataNode, bIsOptional);
318       Если (!bAddSuccessful)
320         Вызывает UE_LOGF(LogInternationalizationArchiveSerializer, Warning, "Could not add JSON entry to the Internationalization archive: Namespace:%ls Key:%ls DefaultText:%ls", *AccumulatedNamespace, *Key.GetString(), *SourceText)
326 Если (TOptional<UE::Json::FConstArray> SubnamespaceArray = UE::Json::GetArrayField(InJsonObj, *TAG_SUBNAMESPACES))
328   Перебор — for (const UE::Json::FValue& SubnamespaceEntry : *SubnamespaceArray)
330     Если (!SubnamespaceEntry.IsObject())
332       Возвращает false
335     Объявляет — UE::Json::FConstObject SubnamespaceJSONObject = SubnamespaceEntry.GetObject();
336     Если (!JsonObjToArchive(SubnamespaceJSONObject, AccumulatedNamespace, InArchive, InManifest, InNativeArchive))
338       Возвращает false
343 Возвращает true
```

<a id="sym-953507"></a>

## FJsonInternationalizationArchiveSerializer::GenerateStructuredData

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 347 · function

```
void FJsonInternationalizationArchiveSerializer::GenerateStructuredData(TSharedRef<const FInternationalizationArchive> InArchive,TSharedPtr<FStructuredArchiveEntry> RootElement)
```

AST · строки 347–376

```
350 Объявляет — TArray<FString> NamespaceTokens;
351 Цикл — for (FArchiveEntryByStringContainer::TConstIterator It(InArchive->GetEntriesBySourceTextIterator()); It; ++It)
353   Объявляет — const TSharedRef<FArchiveEntry> UnstructuredArchiveEntry = It.Value();
356   Вызывает NamespaceTokens.Reset()
357   Вызывает UnstructuredArchiveEntry->Namespace.GetString().ParseIntoArray(NamespaceTokens, *NAMESPACE_DELIMITER, true)
359   Объявляет — TSharedPtr<FStructuredArchiveEntry> StructuredArchiveEntry = RootElement;
363   Перебор — for (const FString& NamespaceToken : NamespaceTokens)
365     Объявляет — TSharedPtr<FStructuredArchiveEntry> FoundNamespaceEntry = StructuredArchiveEntry->SubNamespaces.FindRef(NamespaceToken);
366     Если (!FoundNamespaceEntry)
368       Записывает в FoundNamespaceEntry значение StructuredArchiveEntry->SubNamespaces.Add(NamespaceToken, MakeShared<FStructuredArchiveEntry>(NamespaceToken))
370     Записывает в StructuredArchiveEntry значение MoveTemp(FoundNamespaceEntry)
374   Вызывает StructuredArchiveEntry->ArchiveEntries.Add(UnstructuredArchiveEntry)
```

<a id="sym-953508"></a>

## FJsonInternationalizationArchiveSerializer::SortStructuredData

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 379 · function

```
void FJsonInternationalizationArchiveSerializer::SortStructuredData(TSharedPtr<FStructuredArchiveEntry> InElement)
```

AST · строки 379–422

```
381 Если ( !InElement.IsValid() )
383   Завершает вызов без значения
387 Вызывает InElement->ArchiveEntries.Sort( [](const TSharedPtr<FArchiveEntry>& A, const TSharedPtr<FArchiveEntry>& B) { if (A->Source == B->Source) { if (A->Key == B->Key) { if (A->KeyMetadataObj.IsValid() != B->KeyMetadataObj.IsValid()) { return B->KeyMetadataObj.IsValid(); } if (A->KeyMetadataObj.IsValid() && B->KeyMetadataObj.IsValid()) { return (*A->KeyMetadataObj < *B->KeyMetadataObj); } } return A->Key < B->Key; } return A->Source < B->Source; })
409 Вызывает InElement->SubNamespaces.KeySort( [](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::CaseSensitive) < 0; })
416 Цикл — for( auto Iter = InElement->SubNamespaces.CreateIterator(); Iter; ++Iter )
418   Объявляет — TSharedPtr< FStructuredArchiveEntry > SubElement = Iter->Value;
420   Вызывает SortStructuredData( SubElement )
```

<a id="sym-953509"></a>

## FJsonInternationalizationArchiveSerializer::SortStructuredData::__anon8065da260102

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 389 · function

```
FJsonInternationalizationArchiveSerializer::SortStructuredData::__anon8065da260102(const TSharedPtr<FArchiveEntry>& A, const TSharedPtr<FArchiveEntry>& B)
```

Лямбда AST · строки 389–406

```
388 Захват лямбды — []
390 Если (A->Source == B->Source)
392   Если (A->Key == B->Key)
394     Если (A->KeyMetadataObj.IsValid() != B->KeyMetadataObj.IsValid())
396       Возвращает B->KeyMetadataObj.IsValid()
398     Если (A->KeyMetadataObj.IsValid() && B->KeyMetadataObj.IsValid())
400       Возвращает (*A->KeyMetadataObj < *B->KeyMetadataObj)
403   Возвращает A->Key < B->Key
405 Возвращает A->Source < B->Source
```

<a id="sym-953510"></a>

## FJsonInternationalizationArchiveSerializer::SortStructuredData::__anon8065da260202

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 411 · function

```
FJsonInternationalizationArchiveSerializer::SortStructuredData::__anon8065da260202(const FString& A, const FString& B)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — []
412 Возвращает A.Compare(B, ESearchCase::CaseSensitive) < 0
```

<a id="sym-953511"></a>

## FJsonInternationalizationArchiveSerializer::StructuredDataToJsonObj

Source/Developer/Localization/Private/Serialization/JsonInternationalizationArchiveSerializer.cpp, строка 425 · function

```
void FJsonInternationalizationArchiveSerializer::StructuredDataToJsonObj(TSharedPtr<const FStructuredArchiveEntry> InElement,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

AST · строки 425–513

```
427 Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_NAMESPACE), UE::Json::MakeStringValue(InElement->Namespace, Allocator), Allocator)
430 Объявляет — UE::Json::FValue EntryJSONArray(rapidjson::kArrayType);
431 Перебор — for (const TSharedPtr<FArchiveEntry>& Entry : InElement->ArchiveEntries)
433   Объявляет — UE::Json::FValue EntryJSONObject(rapidjson::kObjectType);
436   Объявляет — UE::Json::FValue SourceJSONObject(rapidjson::kObjectType);
438   Если (Entry->Source.MetadataObj)
440     Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(Entry->Source.MetadataObj.ToSharedRef(), SourceJSONObject, Allocator)
443   Вызывает SourceJSONObject.AddMember(UE::Json::MakeStringRef(TAG_SOURCE_TEXT), UE::Json::MakeStringValue(Entry->Source.Text, Allocator), Allocator)
445   Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_SOURCE), MoveTemp(SourceJSONObject), Allocator)
449   Объявляет — UE::Json::FValue TranslationJSONObject(rapidjson::kObjectType);
451   Если (Entry->Translation.MetadataObj)
453     Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(Entry->Translation.MetadataObj.ToSharedRef(), TranslationJSONObject, Allocator)
456   Вызывает TranslationJSONObject.AddMember(UE::Json::MakeStringRef(TAG_TRANSLATION_TEXT), UE::Json::MakeStringValue(Entry->Translation.Text, Allocator), Allocator)
458   Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_TRANSLATION), MoveTemp(TranslationJSONObject), Allocator)
461   Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_KEY), UE::Json::MakeStringValue(Entry->Key.GetString(), Allocator), Allocator)
463   Если (Entry->KeyMetadataObj)
465     Объявляет — UE::Json::FValue MetaDataJSONObject(rapidjson::kObjectType);
468     Объявляет — UE::Json::FValue KeyDataJSONObject(rapidjson::kObjectType);
469     Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(Entry->KeyMetadataObj.ToSharedRef(), KeyDataJSONObject, Allocator)
470     Если (KeyDataJSONObject.MemberCount() > 0)
472       Вызывает MetaDataJSONObject.AddMember(UE::Json::MakeStringRef(TAG_METADATA_KEY), MoveTemp(KeyDataJSONObject), Allocator)
476     Если (MetaDataJSONObject.MemberCount() > 0)
478       Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_METADATA), MoveTemp(MetaDataJSONObject), Allocator)
483   Если (Entry->bIsOptional)
485     Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_OPTIONAL), UE::Json::FValue(Entry->bIsOptional), Allocator)
488   Вызывает EntryJSONArray.PushBack(MoveTemp(EntryJSONObject), Allocator)
492 Объявляет — UE::Json::FValue NamespaceJSONArray(rapidjson::kArrayType);
493 Перебор — for (const TTuple<FString, TSharedPtr<FStructuredArchiveEntry>>& SubElementPair : InElement->SubNamespaces)
495   Если (SubElementPair.Value)
497     Объявляет — UE::Json::FValue SubJSONObject(rapidjson::kObjectType);
498     Вызывает StructuredDataToJsonObj(SubElementPair.Value, SubJSONObject.GetObject(), Allocator)
500     Вызывает NamespaceJSONArray.PushBack(MoveTemp(SubJSONObject), Allocator)
504 Если (EntryJSONArray.Size() > 0)
506   Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_CHILDREN), MoveTemp(EntryJSONArray), Allocator)
509 Если (NamespaceJSONArray.Size() > 0)
511   Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_SUBNAMESPACES), MoveTemp(NamespaceJSONArray), Allocator)
```

<a id="sym-953512"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInternationalizationManifestSerializer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953513"></a>

## FJsonInternationalizationManifestSerializer::DeserializeManifestFromString

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 30 · function

```
bool FJsonInternationalizationManifestSerializer::DeserializeManifestFromString(const FString & InStr,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

AST · строки 30–48

```
32 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Document = UE::Json::Parse(InStr);
34 Если (Document.HasError())
36   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to parse manifest. %ls.", *Document.GetError().CreateMessage(InStr))
37   Возвращает false
40 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(Document.GetValue());
41 Если (!RootObject.IsSet())
43   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to parse manifest. No root object.")
44   Возвращает false
47 Возвращает DeserializeInternal(*RootObject, Manifest, PlatformName)
```

<a id="sym-953514"></a>

## FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 51 · function

```
bool FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile(const FString & InJsonFile,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

AST · строки 51–81

```
54 Объявляет — FString FileContents;
55 Если (!FFileHelper::LoadFileToString(FileContents, *InJsonFile))
57   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to load manifest '%ls'.", *InJsonFile)
58   Возвращает false
62 Объявляет — TArray<TCHAR> FileData = MoveTemp(FileContents.GetCharArray());
63 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Document = UE::Json::ParseInPlace(FileData);
65 Если (Document.HasError())
68   Вызывает ensure(FFileHelper::LoadFileToString(FileContents, *InJsonFile))
69   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to parse manifest '%ls'. %ls.", *InJsonFile, *Document.GetError().CreateMessage(FileContents))
70   Возвращает false
73 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(Document.GetValue());
74 Если (!RootObject.IsSet())
76   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to parse manifest '%ls'. No root object.", *InJsonFile)
77   Возвращает false
80 Возвращает DeserializeInternal(*RootObject, Manifest, PlatformName)
```

<a id="sym-953515"></a>

## FJsonInternationalizationManifestSerializer::SerializeManifestToString

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 84 · function

```
bool FJsonInternationalizationManifestSerializer::SerializeManifestToString(TSharedRef<const FInternationalizationManifest> Manifest,FString & Str)
```

AST · строки 84–95

```
86 Объявляет — UE::Json::FDocument Document(rapidjson::kObjectType);
88 Если (SerializeInternal(Manifest, Document.GetObject(), Document.GetAllocator()))
90   Записывает в Str значение UE::Json::WritePretty(Document)
91   Возвращает true
94 Возвращает false
```

<a id="sym-953516"></a>

## FJsonInternationalizationManifestSerializer::SerializeManifestToFile

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 98 · function

```
bool FJsonInternationalizationManifestSerializer::SerializeManifestToFile(TSharedRef<const FInternationalizationManifest> Manifest,const FString & InJsonFile)
```

AST · строки 98–116

```
100 Объявляет — FString JsonString;
101 Если (!SerializeManifestToString(Manifest, JsonString))
103   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to serialize manifest '%ls'.", *InJsonFile)
104   Возвращает false
109 Если (!FFileHelper::SaveStringToFile(JsonString, *InJsonFile, FFileHelper::EEncodingOptions::ForceUnicode))
111   Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Error, "Failed to save manifest '%ls'.", *InJsonFile)
112   Возвращает false
115 Возвращает true
```

<a id="sym-953517"></a>

## FJsonInternationalizationManifestSerializer::SortManifest

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 119 · function

```
void FJsonInternationalizationManifestSerializer::SortManifest(const TSharedRef<FInternationalizationManifest> & Manifest)
```

AST · строки 119–130

```
121 Объявляет — TSharedRef<FStructuredEntry> RootElement = MakeShared<FStructuredEntry>(FString());
124 Вызывает GenerateStructuredData(Manifest, RootElement)
125 Вызывает SortStructuredData(RootElement)
128 Вызывает Manifest->ClearEntries()
129 Вызывает StructuredDataToManifest(RootElement, Manifest)
```

<a id="sym-953518"></a>

## FJsonInternationalizationManifestSerializer::DeserializeInternal

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 133 · function

```
bool FJsonInternationalizationManifestSerializer::DeserializeInternal(UE::Json::FConstObject InJsonObj,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

AST · строки 133–158

```
135 Если (TOptional<int32> FormatVersion = UE::Json::GetInt32Field(InJsonObj, *TAG_FORMATVERSION))
137   Если (*FormatVersion > (int32)FInternationalizationManifest::EFormatVersion::Latest)
140     Возвращает false
143   Вызывает Manifest->SetFormatVersion(static_cast<FInternationalizationManifest::EFormatVersion>(*FormatVersion))
145 Иначе
147   Вызывает Manifest->SetFormatVersion(FInternationalizationManifest::EFormatVersion::Initial)
150 Если (JsonObjToManifest(InJsonObj, FString(), Manifest, PlatformName))
153   Вызывает Manifest->SetFormatVersion(FInternationalizationManifest::EFormatVersion::Latest)
154   Возвращает true
157 Возвращает false
```

<a id="sym-953519"></a>

## FJsonInternationalizationManifestSerializer::SerializeInternal

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 161 · function

```
bool FJsonInternationalizationManifestSerializer::SerializeInternal(TSharedRef<const FInternationalizationManifest> InManifest,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

AST · строки 161–181

```
163 Объявляет — TSharedPtr< FStructuredEntry > RootElement = MakeShared<FStructuredEntry>(FString());
166 Вызывает GenerateStructuredData( InManifest, RootElement )
169 Вызывает SortStructuredData( RootElement )
172 Вызывает JsonObj.RemoveAllMembers()
175 Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_FORMATVERSION), UE::Json::FValue((int32)InManifest->GetFormatVersion()), Allocator)
178 Вызывает StructuredDataToJsonObj( RootElement, JsonObj, Allocator )
180 Возвращает true
```

<a id="sym-953520"></a>

## FJsonInternationalizationManifestSerializer::JsonObjToManifest

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 184 · function

```
bool FJsonInternationalizationManifestSerializer::JsonObjToManifest(UE::Json::FConstObject InJsonObj,FString ParentNamespace,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

AST · строки 184–343

```
186 Объявляет — FString AccumulatedNamespace = ParentNamespace;
188 Если (TOptional<FStringView> Namespace = UE::Json::GetStringField(InJsonObj, *TAG_NAMESPACE))
190   Если (!AccumulatedNamespace.IsEmpty())
192     Обновляет AccumulatedNamespace операцией += с NAMESPACE_DELIMITER
194   Обновляет AccumulatedNamespace операцией += с *Namespace
196 Иначе
199   Возвращает false
203 Если (TOptional<UE::Json::FConstArray> ChildrenArray = UE::Json::GetArrayField(InJsonObj, *TAG_CHILDREN))
205   Перебор — for (const UE::Json::FValue& ChildEntry : *ChildrenArray)
207     Если (!ChildEntry.IsObject())
209       Возвращает false
212     Объявляет — UE::Json::FConstObject ChildJSONObject = ChildEntry.GetObject();
214     Объявляет — FString SourceText;
215     Объявляет — TSharedPtr< FLocMetadataObject > SourceMetadata;
216     Если (TOptional<UE::Json::FConstObject> SourceJSONObject = UE::Json::GetObjectField(ChildJSONObject, *TAG_SOURCE))
218       Если (TOptional<FStringView> SourceTextValue = UE::Json::GetStringField(*SourceJSONObject, *TAG_SOURCE_TEXT))
220         Записывает в SourceText значение *SourceTextValue
223         Если (SourceJSONObject->MemberCount() > 1)
226           Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*SourceJSONObject, SourceMetadata)
227           Если (SourceMetadata)
229             Вызывает SourceMetadata->Values.Remove(TAG_SOURCE_TEXT)
233       Иначе
235         Возвращает false
238     Иначе
238       Если (TOptional<FStringView> DefaultText = UE::Json::GetStringField(ChildJSONObject, *TAG_DEPRECATED_DEFAULTTEXT))
240         Записывает в SourceText значение *DefaultText
242       Иначе
244         Возвращает false
247     Объявляет — FLocItem Source(SourceText);
248     Записывает в Source.MetadataObj значение SourceMetadata
250     Если (TOptional<UE::Json::FConstArray> ContextArray = UE::Json::GetArrayField(ChildJSONObject, *TAG_KEYCOLLECTION))
252       Перебор — for (const UE::Json::FValue& ContextEntry : *ContextArray)
254         Если (!ContextEntry.IsObject())
256           Возвращает false
259         Объявляет — UE::Json::FConstObject ContextJSONObject = ContextEntry.GetObject();
261         Если (TOptional<FStringView> Key = UE::Json::GetStringField(ContextJSONObject, *TAG_KEY))
263           Объявляет — TOptional<FStringView> SourceLocation = UE::Json::GetStringField(ContextJSONObject, *TAG_PATH);
265           Объявляет — FManifestContext CommandContext;
266           Записывает в CommandContext.Key значение FString(*Key)
267           Записывает в CommandContext.SourceLocation значение SourceLocation.Get(FString())
268           Записывает в CommandContext.PlatformName значение PlatformName
269           Записывает в CommandContext.DevNotes значение UE::Json::GetStringField(ContextJSONObject, *TAG_DEVNOTES).Get(TEXTVIEW(""))
271           Если (TOptional<bool> IsOptionalValue = UE::Json::GetBoolField(ContextJSONObject, *TAG_OPTIONAL))
273             Записывает в CommandContext.bIsOptional значение *IsOptionalValue
276           Если (TOptional<UE::Json::FConstObject> MetaDataJSONObject = UE::Json::GetObjectField(ContextJSONObject, *TAG_METADATA))
278             Если (TOptional<UE::Json::FConstObject> MetaDataInfoJSONObject = UE::Json::GetObjectField(*MetaDataJSONObject, *TAG_METADATA_INFO))
280               Объявляет — TSharedPtr< FLocMetadataObject > MetadataNode;
281               Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*MetaDataInfoJSONObject, MetadataNode)
282               Если (MetadataNode)
284                 Записывает в CommandContext.InfoMetadataObj значение MetadataNode
288             Если (TOptional<UE::Json::FConstObject> MetaDataKeyJSONObject = UE::Json::GetObjectField(*MetaDataJSONObject, *TAG_METADATA_KEY))
290               Объявляет — TSharedPtr< FLocMetadataObject > MetadataNode;
291               Вызывает FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(*MetaDataKeyJSONObject, MetadataNode)
292               Если (MetadataNode)
294                 Записывает в CommandContext.KeyMetadataObj значение MetadataNode
299           Объявляет — bool bAddSuccessful = Manifest->AddSource(AccumulatedNamespace, Source, CommandContext);
300           Если (!bAddSuccessful)
302             Вызывает UE_LOGF(LogInternationalizationManifestSerializer, Warning, "Could not add JSON entry to the Internationalization manifest: Namespace:%ls SourceText:%ls SourceData:%ls", *AccumulatedNamespace, *Source.Text, *FJsonInternationalizationMetaDataSerializer::MetadataToString(Source.MetadataObj))
308         Иначе
311           Возвращает false
316     Иначе
319       Возвращает false
325 Если (TOptional<UE::Json::FConstArray> SubnamespaceArray = UE::Json::GetArrayField(InJsonObj, *TAG_SUBNAMESPACES))
327   Перебор — for (const UE::Json::FValue& SubnamespaceEntry : *SubnamespaceArray)
329     Если (!SubnamespaceEntry.IsObject())
331       Возвращает false
334     Объявляет — UE::Json::FConstObject SubnamespaceJSONObject = SubnamespaceEntry.GetObject();
335     Если (!JsonObjToManifest(SubnamespaceJSONObject, AccumulatedNamespace, Manifest, PlatformName))
337       Возвращает false
342 Возвращает true
```

<a id="sym-953521"></a>

## FJsonInternationalizationManifestSerializer::GenerateStructuredData

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 346 · function

```
void FJsonInternationalizationManifestSerializer::GenerateStructuredData(TSharedRef<const FInternationalizationManifest> InManifest,TSharedPtr<FStructuredEntry> RootElement)
```

AST · строки 346–375

```
349 Объявляет — TArray<FString> NamespaceTokens;
350 Цикл — for (FManifestEntryByStringContainer::TConstIterator It(InManifest->GetEntriesBySourceTextIterator()); It; ++It)
352   Объявляет — const TSharedRef<FManifestEntry> UnstructuredManifestEntry = It.Value();
355   Вызывает NamespaceTokens.Reset()
356   Вызывает UnstructuredManifestEntry->Namespace.GetString().ParseIntoArray(NamespaceTokens, *NAMESPACE_DELIMITER, true)
358   Объявляет — TSharedPtr<FStructuredEntry> StructuredManifestEntry = RootElement;
362   Перебор — for (const FString& NamespaceToken : NamespaceTokens)
364     Объявляет — TSharedPtr<FStructuredEntry> FoundNamespaceEntry = StructuredManifestEntry->SubNamespaces.FindRef(NamespaceToken);
365     Если (!FoundNamespaceEntry)
367       Записывает в FoundNamespaceEntry значение StructuredManifestEntry->SubNamespaces.Add(NamespaceToken, MakeShared<FStructuredEntry>(NamespaceToken))
369     Записывает в StructuredManifestEntry значение MoveTemp(FoundNamespaceEntry)
373   Вызывает StructuredManifestEntry->ManifestEntries.Add(UnstructuredManifestEntry)
```

<a id="sym-953522"></a>

## FJsonInternationalizationManifestSerializer::SortStructuredData

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 378 · function

```
void FJsonInternationalizationManifestSerializer::SortStructuredData(TSharedPtr<FStructuredEntry> InElement)
```

AST · строки 378–424

```
380 Если ( !InElement.IsValid() )
382   Завершает вызов без значения
386 Вызывает InElement->ManifestEntries.Sort( [](const TSharedPtr< FManifestEntry >& A, const TSharedPtr< FManifestEntry >& B) { return A->Source < B->Source; })
393 Цикл — for( TArray< TSharedPtr< FManifestEntry > >::TIterator Iter( InElement->ManifestEntries.CreateIterator() ); Iter; ++Iter)
395   Объявляет — TSharedPtr< FManifestEntry > SubEntry = *Iter;
396   Если ( SubEntry.IsValid())
398     Вызывает SubEntry->Contexts.Sort( [](const FManifestContext& A, const FManifestContext& B) { if (A == B) { return A.SourceLocation.Compare(B.SourceLocation, ESearchCase::CaseSensitive) < 0; } return A < B; })
411 Вызывает InElement->SubNamespaces.KeySort( [](const FString& A, const FString& B) { return A.Compare(B, ESearchCase::CaseSensitive) < 0; })
418 Цикл — for( auto Iter = InElement->SubNamespaces.CreateIterator(); Iter; ++Iter )
420   Объявляет — TSharedPtr< FStructuredEntry > SubElement = Iter->Value;
422   Вызывает SortStructuredData( SubElement )
```

<a id="sym-953523"></a>

## FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0102

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 388 · function

```
FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0102(const TSharedPtr< FManifestEntry >& A, const TSharedPtr< FManifestEntry >& B)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — []
389 Возвращает A->Source < B->Source
```

<a id="sym-953524"></a>

## FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0202

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 400 · function

```
FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0202(const FManifestContext& A, const FManifestContext& B)
```

Лямбда AST · строки 400–406

```
399 Захват лямбды — []
401 Если (A == B)
403   Возвращает A.SourceLocation.Compare(B.SourceLocation, ESearchCase::CaseSensitive) < 0
405 Возвращает A < B
```

<a id="sym-953525"></a>

## FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0302

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 413 · function

```
FJsonInternationalizationManifestSerializer::SortStructuredData::__anon96e7b43b0302(const FString& A, const FString& B)
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — []
414 Возвращает A.Compare(B, ESearchCase::CaseSensitive) < 0
```

<a id="sym-953526"></a>

## FJsonInternationalizationManifestSerializer::StructuredDataToManifest

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 427 · function

```
void FJsonInternationalizationManifestSerializer::StructuredDataToManifest(const TSharedPtr<const FStructuredEntry> & InElement,const TSharedRef<FInternationalizationManifest> & Manifest)
```

AST · строки 427–446

```
429 Если (!InElement)
431   Завершает вызов без значения
434 Перебор — for (const TSharedPtr<FManifestEntry>& Entry : InElement->ManifestEntries)
436   Перебор — for (const FManifestContext& Context : Entry->Contexts)
438     Вызывает Manifest->AddSource(Entry->Namespace, Entry->Source, Context)
442 Перебор — for (const TTuple<FString, TSharedPtr<FStructuredEntry>>& SubElementPair : InElement->SubNamespaces)
444   Вызывает StructuredDataToManifest(SubElementPair.Value, Manifest)
```

<a id="sym-953527"></a>

## FJsonInternationalizationManifestSerializer::StructuredDataToJsonObj

Source/Developer/Localization/Private/Serialization/JsonInternationalizationManifestSerializer.cpp, строка 449 · function

```
void FJsonInternationalizationManifestSerializer::StructuredDataToJsonObj(TSharedPtr<const FStructuredEntry> InElement,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

AST · строки 449–554

```
451 Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_NAMESPACE), UE::Json::MakeStringValue(InElement->Namespace, Allocator), Allocator)
454 Объявляет — UE::Json::FValue EntryJSONArray(rapidjson::kArrayType);
455 Перебор — for (const TSharedPtr<FManifestEntry>& Entry : InElement->ManifestEntries)
457   Объявляет — UE::Json::FValue EntryJSONObject(rapidjson::kObjectType);
460   Объявляет — UE::Json::FValue SourceJSONObject(rapidjson::kObjectType);
462   Если (Entry->Source.MetadataObj)
464     Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(Entry->Source.MetadataObj.ToSharedRef(), SourceJSONObject, Allocator)
467   Вызывает SourceJSONObject.AddMember(UE::Json::MakeStringRef(TAG_SOURCE_TEXT), UE::Json::MakeStringValue(Entry->Source.Text, Allocator), Allocator)
469   Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_SOURCE), MoveTemp(SourceJSONObject), Allocator)
472   Объявляет — UE::Json::FValue KeyJSONArray(rapidjson::kArrayType);
474   Перебор — for (const FManifestContext& AContext : Entry->Contexts)
476     Объявляет — FString ProcessedText = AContext.SourceLocation;
477     Вызывает ProcessedText.ReplaceInline( TEXT("\\"), TEXT("/"))
478     Вызывает ProcessedText.ReplaceInline( *FPaths::RootDir(), TEXT("/"))
480     Объявляет — UE::Json::FValue KeyJSONObject(rapidjson::kObjectType);
482     Вызывает KeyJSONObject.AddMember(UE::Json::MakeStringRef(TAG_KEY), UE::Json::MakeStringValue(AContext.Key.GetString(), Allocator), Allocator)
483     Вызывает KeyJSONObject.AddMember(UE::Json::MakeStringRef(TAG_PATH), UE::Json::MakeStringValue(ProcessedText, Allocator), Allocator)
484     Если (!AContext.DevNotes.IsEmpty())
486       Вызывает KeyJSONObject.AddMember(UE::Json::MakeStringRef(TAG_DEVNOTES), UE::Json::MakeStringValue(AContext.DevNotes, Allocator), Allocator)
490     Если (AContext.bIsOptional)
492       Вызывает KeyJSONObject.AddMember(UE::Json::MakeStringRef(TAG_OPTIONAL), UE::Json::FValue(AContext.bIsOptional), Allocator)
496     Объявляет — UE::Json::FValue MetaDataJSONObject(rapidjson::kObjectType);
498     Если (AContext.InfoMetadataObj)
500       Объявляет — UE::Json::FValue InfoDataJSONObject(rapidjson::kObjectType);
501       Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(AContext.InfoMetadataObj.ToSharedRef(), InfoDataJSONObject, Allocator)
502       Если (InfoDataJSONObject.MemberCount() > 0)
504         Вызывает MetaDataJSONObject.AddMember(UE::Json::MakeStringRef(TAG_METADATA_INFO), MoveTemp(InfoDataJSONObject), Allocator)
508     Если (AContext.KeyMetadataObj)
510       Объявляет — UE::Json::FValue KeyDataJSONObject(rapidjson::kObjectType);
511       Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(AContext.KeyMetadataObj.ToSharedRef(), KeyDataJSONObject, Allocator)
512       Если (KeyDataJSONObject.MemberCount() > 0)
514         Вызывает MetaDataJSONObject.AddMember(UE::Json::MakeStringRef(TAG_METADATA_KEY), MoveTemp(KeyDataJSONObject), Allocator)
518     Если (MetaDataJSONObject.MemberCount() > 0)
520       Вызывает KeyJSONObject.AddMember(UE::Json::MakeStringRef(TAG_METADATA), MoveTemp(MetaDataJSONObject), Allocator)
524     Вызывает KeyJSONArray.PushBack(MoveTemp(KeyJSONObject), Allocator)
527   Вызывает EntryJSONObject.AddMember(UE::Json::MakeStringRef(TAG_KEYCOLLECTION), MoveTemp(KeyJSONArray), Allocator)
529   Вызывает EntryJSONArray.PushBack(MoveTemp(EntryJSONObject), Allocator)
533 Объявляет — UE::Json::FValue NamespaceJSONArray(rapidjson::kArrayType);
534 Перебор — for (const TTuple<FString, TSharedPtr<FStructuredEntry>>& SubElementPair : InElement->SubNamespaces)
536   Если (SubElementPair.Value)
538     Объявляет — UE::Json::FValue SubJSONObject(rapidjson::kObjectType);
539     Вызывает StructuredDataToJsonObj(SubElementPair.Value, SubJSONObject.GetObject(), Allocator)
541     Вызывает NamespaceJSONArray.PushBack(MoveTemp(SubJSONObject), Allocator)
545 Если (EntryJSONArray.Size() > 0)
547   Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_CHILDREN), MoveTemp(EntryJSONArray), Allocator)
550 Если (NamespaceJSONArray.Size() > 0)
552   Вызывает JsonObj.AddMember(UE::Json::MakeStringRef(TAG_SUBNAMESPACES), MoveTemp(NamespaceJSONArray), Allocator)
```

<a id="sym-953528"></a>

## FCompareLocMetadataValue::operator ()

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 8 · function

```
bool FCompareLocMetadataValue::operator ()(TSharedPtr<FLocMetadataValue> A,TSharedPtr<FLocMetadataValue> B) const
```

AST · строки 8–19

```
10 Если ( A.IsValid() && B.IsValid() )
12   Возвращает (*A < *B)
14 Иначе
14   Если ( A.IsValid() != B.IsValid() )
16     Возвращает B.IsValid()
18 Возвращает false
```

<a id="sym-953529"></a>

## JsonValueToLocMetaDataValue

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 23 · function

```
TSharedPtr<FLocMetadataValue> JsonValueToLocMetaDataValue(const UE::Json::FValue & JsonValue)
```

AST · строки 23–78

```
25 Выбор ветви — switch (JsonValue.GetType())
27   Ветка rapidjson::kFalseType
28   Ветка rapidjson::kTrueType
30     Возвращает MakeShared<FLocMetadataValueBoolean>(JsonValue.GetBool())
33   Ветка rapidjson::kStringType
35     Возвращает MakeShared<FLocMetadataValueString>(FString(UE::Json::ValueAsStringView(JsonValue)))
38   Ветка rapidjson::kArrayType
40     Объявляет — TArray<TSharedPtr<FLocMetadataValue>> MetadataArray;
41     Объявляет — UE::Json::FConstArray JsonArray = JsonValue.GetArray();
42     Перебор — for (const UE::Json::FValue& Item : JsonArray)
44       Если (TSharedPtr<FLocMetadataValue> Entry = JsonValueToLocMetaDataValue(Item))
46         Вызывает MetadataArray.Add(Entry)
49     Если (MetadataArray.Num() > 0)
51       Возвращает MakeShared<FLocMetadataValueArray>(MoveTemp(MetadataArray))
54     Выходит из ближайшего цикла или switch — break;
56   Ветка rapidjson::kObjectType
58     Объявляет — TSharedPtr<FLocMetadataObject> MetadataSubObject = MakeShared<FLocMetadataObject>();
59     Объявляет — UE::Json::FConstObject JsonObject = JsonValue.GetObject();
60     Перебор — for (const UE::Json::FMember& ValueIter : JsonObject)
62       Если (TSharedPtr<FLocMetadataValue> MetadataValue = JsonValueToLocMetaDataValue(ValueIter.value))
64         Вызывает MetadataSubObject->SetField(FString(UE::Json::ValueAsStringView(ValueIter.name)), MetadataValue)
67     Возвращает MakeShared<FLocMetadataValueObject>(MoveTemp(MetadataSubObject))
70   Ветка default
74     Выходит из ближайшего цикла или switch — break;
77 Возвращает nullptr
```

<a id="sym-953530"></a>

## LocMetaDataValueToJsonValue

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 81 · function

```
TOptional<UE::Json::FValue> LocMetaDataValueToJsonValue(const TSharedRef<FLocMetadataValue> MetadataValue,UE::Json::FValue * OutTopLevelObjectValuePtr,UE::Json::FAllocator & Allocator)
```

AST · строки 81–153

```
83 Выбор ветви — switch (MetadataValue->GetType())
85   Ветка ELocMetadataType::Boolean
87     Возвращает UE::Json::FValue(MetadataValue->AsBool())
90   Ветка ELocMetadataType::String
92     Возвращает UE::Json::MakeStringValue(MetadataValue->AsString(), Allocator)
95   Ветка ELocMetadataType::Array
97     Объявляет — TArray< TSharedPtr< FLocMetadataValue > > MetaDataArray = MetadataValue->AsArray();
98     Вызывает MetaDataArray.Sort(FCompareLocMetadataValue())
100     Объявляет — UE::Json::FValue JsonArrayVals(rapidjson::kArrayType);
101     Перебор — for (const TSharedPtr<FLocMetadataValue>& Item : MetaDataArray)
103       Если (Item)
105         Если (TOptional<UE::Json::FValue> Entry = LocMetaDataValueToJsonValue(Item.ToSharedRef(), nullptr, Allocator))
107           Вызывает JsonArrayVals.PushBack(MoveTemp(*Entry), Allocator)
112     Если (JsonArrayVals.Size() > 0)
114       Возвращает JsonArrayVals
117     Выходит из ближайшего цикла или switch — break;
119   Ветка ELocMetadataType::Object
121     Объявляет — TMap<FString, TSharedPtr<FLocMetadataValue>> MetaDataMap = MetadataValue->AsObject()->Values;
124     Вызывает MetaDataMap.KeySort(TLess<FString>())
126     Объявляет — TOptional<UE::Json::FValue> JsonSubObject;
127     Если (!OutTopLevelObjectValuePtr)
129       Вызывает JsonSubObject.Emplace(rapidjson::kObjectType)
132     Объявляет — UE::Json::FValue& JsonObject = OutTopLevelObjectValuePtr ? *OutTopLevelObjectValuePtr : JsonSubObject.GetValue();
133     Вызывает check(JsonObject.IsObject())
134     Перебор — for (const TTuple<FString, TSharedPtr<FLocMetadataValue>>& MetaDataPair : MetaDataMap)
136       Если (MetaDataPair.Value)
138         Если (TOptional<UE::Json::FValue> JsonValue = LocMetaDataValueToJsonValue(MetaDataPair.Value.ToSharedRef(), nullptr, Allocator))
140           Вызывает JsonObject.AddMember(UE::Json::MakeStringValue(MetaDataPair.Key, Allocator), MoveTemp(*JsonValue), Allocator)
145     Возвращает JsonSubObject
148   Ветка default
149     Выходит из ближайшего цикла или switch — break;
152 Возвращает {}
```

<a id="sym-953531"></a>

## FJsonInternationalizationMetaDataSerializer::DeserializeMetadata

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 156 · function

```
void FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(UE::Json::FConstObject JsonObj,TSharedPtr<FLocMetadataObject> & OutMetaDataObj)
```

AST · строки 156–159

```
158 Записывает в OutMetaDataObj значение JsonValueToLocMetaDataValue(JsonObj)->AsObject()
```

<a id="sym-953532"></a>

## FJsonInternationalizationMetaDataSerializer::SerializeMetadata

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 162 · function

```
void FJsonInternationalizationMetaDataSerializer::SerializeMetadata(const TSharedRef<FLocMetadataObject> MetaData,UE::Json::FValue & OutJsonObj,UE::Json::FAllocator & Allocator)
```

AST · строки 162–166

```
164 Вызывает check(OutJsonObj.IsObject())
165 Вызывает LocMetaDataValueToJsonValue(MakeShared<FLocMetadataValueObject>(MetaData), &OutJsonObj, Allocator)
```

<a id="sym-953533"></a>

## FJsonInternationalizationMetaDataSerializer::MetadataToString

Source/Developer/Localization/Private/Serialization/JsonInternationalizationMetadataSerializer.cpp, строка 169 · function

```
FString FJsonInternationalizationMetaDataSerializer::MetadataToString(const TSharedPtr<FLocMetadataObject> Metadata)
```

AST · строки 169–186

```
171 Объявляет — FString StringMetadata;
172 Если (Metadata)
174   Объявляет — UE::Json::FDocument Document(rapidjson::kObjectType);
176   Вызывает FJsonInternationalizationMetaDataSerializer::SerializeMetadata(Metadata.ToSharedRef(), Document, Document.GetAllocator())
177   Если (Document.MemberCount() > 0)
179     Записывает в StringMetadata значение UE::Json::WritePretty(Document)
180     Вызывает StringMetadata.ReplaceInline(TEXT("\t"), TEXT(" "))
181     Вызывает StringMetadata.ReplaceInline(TEXT("\r\n"), TEXT(" "))
182     Вызывает StringMetadata.ReplaceInline(TEXT("\n"), TEXT(" "))
185 Возвращает StringMetadata
```

<a id="sym-953534"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextLocalizationResourceGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953535"></a>

## UE::TextLocalizationResourceGenerator::Private::CountRichTextTags

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 22 · function

```
void UE::TextLocalizationResourceGenerator::Private::CountRichTextTags(const FStringView & InText,int & OutOpeningRichTextTagCount,int & OutClosingRighTextTagCount)
```

AST · строки 22–66

```
24 Объявляет — TCHAR PreviousChar = 0;
25 Объявляет — TCHAR CurrentChar = 0;
26 Объявляет — int TagLength = 0;
27 Объявляет — bool bTagOpen = false;
28 Цикл — for (int CharacterIndex = 0; CharacterIndex < InText.Len(); ++CharacterIndex)
30   Записывает в CurrentChar значение InText[CharacterIndex]
31   Если (CurrentChar == TEXT('<'))
34     Записывает в bTagOpen значение true
35     Записывает в TagLength значение 0
37   Иначе
37     Если (bTagOpen)
39       Если (CurrentChar == TEXT('>'))
41         Если (InText[CharacterIndex - 1] == TEXT('/'))
43           Если (TagLength == 1)
45             Операция — OutClosingRighTextTagCount++
49         Иначе
53           Объявляет — bool bIsBRTag = (TagLength == 2 && InText[CharacterIndex - 2] == 'b' && InText[CharacterIndex - 1] == 'r');
55           Если (!bIsBRTag)
57             Операция — OutOpeningRichTextTagCount++
61         Записывает в bTagOpen значение false
63       Операция — TagLength++
```

<a id="sym-953536"></a>

## UE::TextLocalizationResourceGenerator::Private::ValidateRichTextTags

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 69 · function

```
bool UE::TextLocalizationResourceGenerator::Private::ValidateRichTextTags(const FStringView & InSource,const FStringView & InTranslation)
```

AST · строки 69–91

```
71 Объявляет — int TranslationRichTextOpeningTagCount = 0;
72 Объявляет — int TranslationRichTextClosingTagCount = 0;
73 Вызывает CountRichTextTags(InTranslation, TranslationRichTextOpeningTagCount, TranslationRichTextClosingTagCount)
74 Если (TranslationRichTextOpeningTagCount != TranslationRichTextClosingTagCount)
78   Объявляет — int SourceRichTextOpenTagCount = 0;
79   Объявляет — int SourceRichTextClosedTagCount = 0;
80   Вызывает CountRichTextTags(InSource, SourceRichTextOpenTagCount, SourceRichTextClosedTagCount)
82   Объявляет — bool SourceHasTheSameCount = SourceRichTextOpenTagCount == TranslationRichTextOpeningTagCount && SourceRichTextClosedTagCount == TranslationRichTextClosingTagCount;
83   Если (!SourceHasTheSameCount)
86     Возвращает false
90 Возвращает true
```

<a id="sym-953537"></a>

## FTextLocalizationResourceGenerator::GenerateLocMeta

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 94 · function

```
bool FTextLocalizationResourceGenerator::GenerateLocMeta(const FLocTextHelper & InLocTextHelper,const FString & InResourceName,FTextLocalizationMetaDataResource & OutLocMeta)
```

AST · строки 94–103

```
97 Записывает в OutLocMeta.NativeCulture значение InLocTextHelper.GetNativeCulture()
98 Записывает в OutLocMeta.NativeLocRes значение OutLocMeta.NativeCulture / InResourceName
99 Записывает в OutLocMeta.CompiledCultures значение InLocTextHelper.GetAllCultures()
100 Вызывает OutLocMeta.CompiledCultures.Sort()
102 Возвращает true
```

<a id="sym-953538"></a>

## FTextLocalizationResourceGenerator::GenerateLocRes

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 105 · function

```
bool FTextLocalizationResourceGenerator::GenerateLocRes(const FLocTextHelper & InLocTextHelper,const FString & InCultureToGenerate,const EGenerateLocResFlags InGenerateFlags,const FTextKey & InLocResID,FTextLocalizationResource & OutPlatformAgnosticLocRes,TMap<FName,TSharedRef<FTextLocalizationResource>> & OutPerPlatformLocRes,const int32 InPriority)
```

AST · строки 105–248

```
107 Объявляет — const bool bIsNativeCulture = InCultureToGenerate == InLocTextHelper.GetNativeCulture();
108 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(InCultureToGenerate);
110 Если (!Culture)
112   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "'{cultureCode}' did not resolve to a known culture", ("cultureCode", InCultureToGenerate), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
116   Возвращает false
119 Объявляет — TArray<FString> InheritedCultures = Culture->GetPrioritizedParentCultureNames();
120 Вызывает InheritedCultures.Remove(Culture->GetName())
123 Перебор — for (const FString& SplitPlatformName : InLocTextHelper.GetPlatformsToSplit())
125   Объявляет — const FName SplitPlatformFName = *SplitPlatformName;
126   Если (!OutPerPlatformLocRes.Contains(SplitPlatformFName))
128     Вызывает OutPerPlatformLocRes.Add(SplitPlatformFName, MakeShared<FTextLocalizationResource>())
133 Объявляет — const int32 LocalizationTargetPathID = TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId(InLocResID);
136 Вызывает InLocTextHelper.EnumerateSourceTexts([&InLocTextHelper, &InCultureToGenerate, InGenerateFlags, &InLocResID, LocalizationTargetPathID, &OutPlatformAgnosticLocRes, &OutPerPlatformLocRes, InPriority, bIsNativeCulture, Culture, &InheritedCultures](TSharedRef<FManifestEntry> InManifestEntry) -> bool { // For each context, we may need to create a different or even multiple LocRes entries. for (const FManifestContext& Context : InManifestEntry->Contexts) { // Find the correct translation based upon the native source text FLocItem TranslationText; InLocTextHelper.GetRuntimeText(InCultureToGenerate, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, TranslationText, EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::AllowStaleTranslations)); // Is this entry considered translated? Native entries are always translated bool bIsTranslated = bIsNativeCulture || !InManifestEntry->Source.IsExactMatch(TranslationText); if (!bIsTranslated && InheritedCultures.Num() > 0) { // If this entry has parent languages then we also need to test whether the current translation is different from any parent that we have translations for, // as it may be that the translation was explicitly changed back to being the native text for some reason (eg, es-419 needs something in English that es translates) for (const FString& InheritedCulture : InheritedCultures) { if (InLocTextHelper.HasArchive(InheritedCulture)) { FLocItem InheritedText; InLocTextHelper.GetRuntimeText(InheritedCulture, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, InheritedText, EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::AllowStaleTranslations)); if (!InheritedText.IsExactMatch(TranslationText)) { bIsTranslated = true; break; } } } } if (bIsTranslated) { // Validate translations that look like they could be format patterns if (EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateFormatPatterns) && TranslationText.Text.Contains(TEXT("{"), ESearchCase::CaseSensitive)) { const FTextFormat FmtPattern = FTextFormat::FromString(TranslationText.Text); TArray<FString> ValidationErrors; if (!FmtPattern.ValidatePattern(Culture, ValidationErrors)) { FString ValidationErrorsText = TEXT(""); for (const FString& ValidationError : ValidationErrors) { ValidationErrorsText += FString::Printf(TEXT("\n  - %s"), *ValidationError); } UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "{location}: Format pattern '{text}' ({locNamespace},{locKey}) generated the following validation errors for '{cultureCode}': {error}", ("location", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")), ("cultureCode", *InCultureToGenerate), ("locNamespace", *InManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)), ("error", *FLocTextHelper::SanitizeLogOutput(ValidationErrorsText)), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) ); } } // Validate that text doesn't have leading or trailing whitespace
				if (EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateSafeWhitespace) && TranslationText.Text.Len() > 0)
				{
					auto IsUnsafeWhitespace = [](const TCHAR InChar)
						{
							// Unsafe whitespace is any whitespace character, except new-lines
							return FTextChar::IsWhitespace(InChar) && !(InChar == TEXT('\r') || InChar == TEXT('\n'));
						};

					if (IsUnsafeWhitespace(TranslationText.Text[0]) || IsUnsafeWhitespace(TranslationText.Text[TranslationText.Text.Len() - 1]))
					{
						UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "{location}: Translation '{text}' ({locNamespace},{locKey}) has leading or trailing whitespace for '{cultureCode}'.",
							("location", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")),
							("cultureCode", *InCultureToGenerate),
							("locNamespace", *InManifestEntry->Namespace.GetString()),
							("locKey", *Context.Key.GetString()),
							("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)),
							("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier)
						);
					}
				}

				if (!bIsNativeCulture && EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateRichTextTags) &&
					!UE::TextLocalizationResourceGenerator::Private::ValidateRichTextTags(InManifestEntry->Source.Text, TranslationText.Text))
				{
					UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "Broken Rich Text Tag detected in a translation. An unbalanced tag (a complete/incomplet opening rich text tag (i.e. <TagName>) with an incomplet/complete closing tag(</>)) was detected in a translation but not in its source text. Find the problematic tag in the translation and fix the translation to remove this warning. Translation File:'{translationFile}' Namespace And Key:'{locNamespace},{locKey}' Translation Text To Fix:'{text}'.",
						("cultureCode", *InCultureToGenerate),
						("locNamespace", *InManifestEntry->Namespace.GetString()),
						("locKey", *Context.Key.GetString()),
						("translationFile", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")),
						("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)),
						("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) ); } } // Find the LocRes to update FTextLocalizationResource* LocResToUpdate = &OutPlatformAgnosticLocRes; if (!Context.PlatformName.IsNone()) { if (TSharedRef<FTextLocalizationResource>* PerPlatformLocRes = OutPerPlatformLocRes.Find(Context.PlatformName)) { LocResToUpdate = &PerPlatformLocRes->Get(); } } check(LocResToUpdate); // Add this entry to the LocRes LocResToUpdate->AddEntry(InManifestEntry->Namespace.GetString(), Context.Key.GetString(), InManifestEntry->Source.Text, TranslationText.Text, InPriority, InLocResID, LocalizationTargetPathID); } return true; // continue enumeration }, true)
247 Возвращает true
```

<a id="sym-953539"></a>

## FTextLocalizationResourceGenerator::GenerateLocRes::__anon142d214a0102

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 137 · function

```
bool FTextLocalizationResourceGenerator::GenerateLocRes::__anon142d214a0102(TSharedRef<FManifestEntry> InManifestEntry)
```

Лямбда AST · строки 137–245

```
136 Захват лямбды — [&InLocTextHelper, &InCultureToGenerate, InGenerateFlags, &InLocResID, LocalizationTargetPathID, &OutPlatformAgnosticLocRes, &OutPerPlatformLocRes, InPriority, bIsNativeCulture, Culture, &InheritedCultures]
139 Перебор — for (const FManifestContext& Context : InManifestEntry->Contexts)
142   Объявляет — FLocItem TranslationText;
143   Вызывает InLocTextHelper.GetRuntimeText(InCultureToGenerate, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, TranslationText, EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::AllowStaleTranslations))
146   Объявляет — bool bIsTranslated = bIsNativeCulture || !InManifestEntry->Source.IsExactMatch(TranslationText);
147   Если (!bIsTranslated && InheritedCultures.Num() > 0)
151     Перебор — for (const FString& InheritedCulture : InheritedCultures)
153       Если (InLocTextHelper.HasArchive(InheritedCulture))
155         Объявляет — FLocItem InheritedText;
156         Вызывает InLocTextHelper.GetRuntimeText(InheritedCulture, InManifestEntry->Namespace, Context.Key, Context.KeyMetadataObj, ELocTextExportSourceMethod::NativeText, InManifestEntry->Source, InheritedText, EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::AllowStaleTranslations))
157         Если (!InheritedText.IsExactMatch(TranslationText))
159           Записывает в bIsTranslated значение true
160           Выходит из ближайшего цикла или switch — break;
166   Если (bIsTranslated)
169     Если (EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateFormatPatterns) && TranslationText.Text.Contains(TEXT("{"), ESearchCase::CaseSensitive))
171       Объявляет — const FTextFormat FmtPattern = FTextFormat::FromString(TranslationText.Text);
173       Объявляет — TArray<FString> ValidationErrors;
174       Если (!FmtPattern.ValidatePattern(Culture, ValidationErrors))
176         Объявляет — FString ValidationErrorsText = TEXT("");
177         Перебор — for (const FString& ValidationError : ValidationErrors)
179           Обновляет ValidationErrorsText операцией += с FString::Printf(TEXT("\n  - %s"), *ValidationError)
181         Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "{location}: Format pattern '{text}' ({locNamespace},{locKey}) generated the following validation errors for '{cultureCode}': {error}", ("location", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")), ("cultureCode", *InCultureToGenerate), ("locNamespace", *InManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)), ("error", *FLocTextHelper::SanitizeLogOutput(ValidationErrorsText)), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
194     Если (EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateSafeWhitespace) && TranslationText.Text.Len() > 0)
196       Объявляет — auto IsUnsafeWhitespace = [](const TCHAR InChar) { // Unsafe whitespace is any whitespace character, except new-lines return FTextChar::IsWhitespace(InChar) && !(InChar == TEXT('\r') || InChar == TEXT('\n')); };
202       Если (IsUnsafeWhitespace(TranslationText.Text[0]) || IsUnsafeWhitespace(TranslationText.Text[TranslationText.Text.Len() - 1]))
204         Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "{location}: Translation '{text}' ({locNamespace},{locKey}) has leading or trailing whitespace for '{cultureCode}'.", ("location", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")), ("cultureCode", *InCultureToGenerate), ("locNamespace", *InManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
215     Если (!bIsNativeCulture && EnumHasAnyFlags(InGenerateFlags, EGenerateLocResFlags::ValidateRichTextTags) && !UE::TextLocalizationResourceGenerator::Private::ValidateRichTextTags(InManifestEntry->Source.Text, TranslationText.Text))
218       Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "Broken Rich Text Tag detected in a translation. An unbalanced tag (a complete/incomplet opening rich text tag (i.e. <TagName>) with an incomplet/complete closing tag(</>)) was detected in a translation but not in its source text. Find the problematic tag in the translation and fix the translation to remove this warning. Translation File:'{translationFile}' Namespace And Key:'{locNamespace},{locKey}' Translation Text To Fix:'{text}'.", ("cultureCode", *InCultureToGenerate), ("locNamespace", *InManifestEntry->Namespace.GetString()), ("locKey", *Context.Key.GetString()), ("translationFile", *InLocTextHelper.GetTargetPath() + FString("/") + InCultureToGenerate + FString("/") + *InLocTextHelper.GetTargetName() + FString(".archive")), ("text", *FLocTextHelper::SanitizeLogOutput(TranslationText.Text)), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
230   Объявляет — FTextLocalizationResource* LocResToUpdate = &OutPlatformAgnosticLocRes;
231   Если (!Context.PlatformName.IsNone())
233     Если (TSharedRef<FTextLocalizationResource>* PerPlatformLocRes = OutPerPlatformLocRes.Find(Context.PlatformName))
235       Записывает в LocResToUpdate значение &PerPlatformLocRes->Get()
238   Вызывает check(LocResToUpdate)
241   Вызывает LocResToUpdate->AddEntry(InManifestEntry->Namespace.GetString(), Context.Key.GetString(), InManifestEntry->Source.Text, TranslationText.Text, InPriority, InLocResID, LocalizationTargetPathID)
244 Возвращает true
```

<a id="sym-953540"></a>

## FTextLocalizationResourceGenerator::GenerateLocRes::__anon142d214a0102::__anon142d214a0202

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 197 · function

```
FTextLocalizationResourceGenerator::GenerateLocRes::__anon142d214a0102::__anon142d214a0202(const TCHAR InChar)
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — []
199 Возвращает FTextChar::IsWhitespace(InChar) && !(InChar == TEXT('\r') || InChar == TEXT('\n'))
```

<a id="sym-953541"></a>

## FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig

Source/Developer/Localization/Private/TextLocalizationResourceGenerator.cpp, строка 250 · function

```
bool FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig(const FString & InConfigFilePath,const EGenerateLocResFlags InGenerateFlags)
```

AST · строки 250–388

```
252 Объявляет — FInternationalization& I18N = FInternationalization::Get();
254 Объявляет — const FString SectionName = TEXT("RegenerateResources");
257 Объявляет — FString NativeCulture;
258 Если (!GConfig->GetString(*SectionName, TEXT("NativeCulture"), NativeCulture, InConfigFilePath))
260   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No native culture specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
263   Возвращает false
267 Объявляет — FString SourcePath;
268 Если (!GConfig->GetString(*SectionName, TEXT("SourcePath"), SourcePath, InConfigFilePath))
270   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No source path specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
273   Возвращает false
277 Объявляет — FString DestinationPath;
278 Если (!GConfig->GetString(*SectionName, TEXT("DestinationPath"), DestinationPath, InConfigFilePath))
280   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No destination path specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
283   Возвращает false
287 Объявляет — FString ManifestName;
288 Если (!GConfig->GetString(*SectionName, TEXT("ManifestName"), ManifestName, InConfigFilePath))
290   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No manifest name specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
293   Возвращает false
297 Объявляет — FString ArchiveName;
298 Если (!GConfig->GetString(*SectionName, TEXT("ArchiveName"), ArchiveName, InConfigFilePath))
300   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No archive name specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
303   Возвращает false
307 Объявляет — FString ResourceName;
308 Если (!GConfig->GetString(*SectionName, TEXT("ResourceName"), ResourceName, InConfigFilePath))
310   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No resource name specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
313   Возвращает false
317 Объявляет — const FString ConfigFullPath = FPaths::ConvertRelativePathToFull(InConfigFilePath);
318 Объявляет — const FString EngineFullPath = FPaths::ConvertRelativePathToFull(FPaths::EngineConfigDir());
319 Объявляет — const bool IsEngineManifest = ConfigFullPath.StartsWith(EngineFullPath);
321 Если (IsEngineManifest)
323   Записывает в SourcePath значение FPaths::Combine(*FPaths::EngineDir(), *SourcePath)
324   Записывает в DestinationPath значение FPaths::Combine(*FPaths::EngineDir(), *DestinationPath)
326 Иначе
328   Записывает в SourcePath значение FPaths::Combine(*FPaths::ProjectDir(), *SourcePath)
329   Записывает в DestinationPath значение FPaths::Combine(*FPaths::ProjectDir(), *DestinationPath)
332 Объявляет — TArray<FString> CulturesToGenerate;
334 Объявляет — const FString CultureName = I18N.GetCurrentCulture()->GetName();
335 Объявляет — const TArray<FString> PrioritizedCultures = I18N.GetPrioritizedCultureNames(CultureName);
336 Перебор — for (const FString& PrioritizedCulture : PrioritizedCultures)
338   Если (FPaths::FileExists(SourcePath / PrioritizedCulture / ArchiveName))
340     Вызывает CulturesToGenerate.Add(PrioritizedCulture)
345 Если (CulturesToGenerate.Num() == 0)
347   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "No cultures to generate were specified.", ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
350   Возвращает false
354 Объявляет — FLocTextHelper LocTextHelper(SourcePath, ManifestName, ArchiveName, NativeCulture, CulturesToGenerate, nullptr);
356 Объявляет — FText LoadError;
357 Если (!LocTextHelper.LoadAll(ELocTextHelperLoadFlags::Load, &LoadError))
359   Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Warning, "Load error: {error}", ("error", *LoadError.ToString()), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
363   Возвращает false
367 Объявляет — FTextLocalizationResource TextLocalizationResource;
368 Объявляет — TMap<FName, TSharedRef<FTextLocalizationResource>> Unused_PerPlatformLocRes;
369 Цикл — for (int32 CultureIndex = 0; CultureIndex < CulturesToGenerate.Num(); ++CultureIndex)
371   Объявляет — const FString& CultureName = CulturesToGenerate[CultureIndex];
373   Объявляет — const FString CulturePath = DestinationPath / CultureName;
374   Объявляет — const FString ResourceFilePath = FPaths::ConvertRelativePathToFull(CulturePath / ResourceName);
376   Если (!GenerateLocRes(LocTextHelper, CultureName, InGenerateFlags, FTextKey(ResourceFilePath), TextLocalizationResource, Unused_PerPlatformLocRes, CultureIndex))
378     Вызывает UE_LOGFMT(LogTextLocalizationResourceGenerator, Error, "Failed to generate localization resource for culture '{cultureName}'.", ("cultureName", *CultureName), ("id", TextLocalizationResourceGenerator::LocalizationLogIdentifier) )
382     Возвращает false
385 Вызывает FTextLocalizationManager::Get().UpdateFromLocalizationResource(TextLocalizationResource)
387 Возвращает true
```

<a id="sym-953542"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUGCLocalization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-953543"></a>

## FUserGeneratedContentLocalizationDescriptor::InitializeFromProject

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 43 · function

```
void FUserGeneratedContentLocalizationDescriptor::InitializeFromProject(const ELocalizedTextSourceCategory LocalizationCategory)
```

AST · строки 43–81

```
45 Объявляет — ELocalizationLoadFlags LoadFlags = ELocalizationLoadFlags::None;
46 Выбор ветви — switch (LocalizationCategory)
48   Ветка ELocalizedTextSourceCategory::Game
49     Обновляет LoadFlags операцией |= с ELocalizationLoadFlags::Game
50     Выходит из ближайшего цикла или switch — break;
52   Ветка ELocalizedTextSourceCategory::Engine
53     Обновляет LoadFlags операцией |= с ELocalizationLoadFlags::Engine
54     Выходит из ближайшего цикла или switch — break;
56   Ветка ELocalizedTextSourceCategory::Editor
57     Обновляет LoadFlags операцией |= с ELocalizationLoadFlags::Editor
58     Выходит из ближайшего цикла или switch — break;
60   Ветка default
61     Вызывает checkf(false, TEXT("Unexpected ELocalizedTextSourceCategory!"))
62     Выходит из ближайшего цикла или switch — break;
65 Записывает в NativeCulture значение FTextLocalizationManager::Get().GetNativeCultureName(LocalizationCategory)
66 Если (NativeCulture.IsEmpty())
68   Записывает в NativeCulture значение TEXT("en")
70 Записывает в CulturesToGenerate значение FTextLocalizationManager::Get().GetLocalizedCultureNames(LoadFlags)
74 Объявляет — const FCultureFilter CultureFilter(EBuildConfiguration::Shipping, ELocalizationLoadFlags::Engine | LoadFlags);
75 Вызывает CulturesToGenerate.RemoveAll([&CultureFilter](const FString& Culture) { return !CultureFilter.IsCultureAllowed(Culture) || GetDefault<UUserGeneratedContentLocalizationSettings>()->CulturesToDisable.Contains(Culture); })
```

<a id="sym-953544"></a>

## FUserGeneratedContentLocalizationDescriptor::InitializeFromProject::__anonf9da9bdf0102

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 76 · function

```
FUserGeneratedContentLocalizationDescriptor::InitializeFromProject::__anonf9da9bdf0102(const FString& Culture)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&CultureFilter]
77 Возвращает !CultureFilter.IsCultureAllowed(Culture) || GetDefault<UUserGeneratedContentLocalizationSettings>()->CulturesToDisable.Contains(Culture)
```

<a id="sym-953545"></a>

## FUserGeneratedContentLocalizationDescriptor::Validate

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 83 · function

```
bool FUserGeneratedContentLocalizationDescriptor::Validate(const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor)
```

AST · строки 83–99

```
85 Объявляет — int32 NumCulturesFixed = 0;
87 Если (!DefaultDescriptor.CulturesToGenerate.Contains(NativeCulture))
89   Операция — ++NumCulturesFixed
90   Записывает в NativeCulture значение DefaultDescriptor.NativeCulture
93 Обновляет NumCulturesFixed операцией += с CulturesToGenerate.RemoveAll([&DefaultDescriptor](const FString& Culture) { return !DefaultDescriptor.CulturesToGenerate.Contains(Culture); })
98 Возвращает NumCulturesFixed == 0
```

<a id="sym-953546"></a>

## FUserGeneratedContentLocalizationDescriptor::Validate::__anonf9da9bdf0202

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 94 · function

```
FUserGeneratedContentLocalizationDescriptor::Validate::__anonf9da9bdf0202(const FString& Culture)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&DefaultDescriptor]
95 Возвращает !DefaultDescriptor.CulturesToGenerate.Contains(Culture)
```

<a id="sym-953547"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonObject

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 101 · function

```
bool FUserGeneratedContentLocalizationDescriptor::ToJsonObject(TSharedPtr<FJsonObject> & OutJsonObject) const
```

AST · строки 101–105

```
103 Записывает в OutJsonObject значение FJsonObjectConverter::UStructToJsonObject(*this)
104 Возвращает OutJsonObject.IsValid()
```

<a id="sym-953548"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonString

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 107 · function

```
bool FUserGeneratedContentLocalizationDescriptor::ToJsonString(FString & OutJsonString) const
```

Возвращает результат FJsonObjectConverter::UStructToJsonObjectString с аргументами *this, OutJsonString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FJsonObjectConverter::UStructToJsonObjectString(*this, OutJsonString)
```

<a id="sym-953549"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonFile

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 112 · function

```
bool FUserGeneratedContentLocalizationDescriptor::ToJsonFile(const TCHAR * InFilename) const
```

AST · строки 112–117

```
114 Объявляет — FString UGCLocDescData;
115 Возвращает ToJsonString(UGCLocDescData) && FFileHelper::SaveStringToFile(UGCLocDescData, InFilename, FFileHelper::EEncodingOptions::ForceUTF8)
```

<a id="sym-953550"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonObject

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 119 · function

```
bool FUserGeneratedContentLocalizationDescriptor::FromJsonObject(TSharedRef<const FJsonObject> InJsonObject)
```

AST · строки 119–122

```
121 Возвращает FJsonObjectConverter::JsonObjectToUStruct(ConstCastSharedRef<FJsonObject>(InJsonObject), this)
```

<a id="sym-953551"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonString

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 124 · function

```
bool FUserGeneratedContentLocalizationDescriptor::FromJsonString(const FString & InJsonString)
```

Возвращает результат FJsonObjectConverter::JsonObjectStringToUStruct с аргументами InJsonString, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FJsonObjectConverter::JsonObjectStringToUStruct(InJsonString, this)
```

<a id="sym-953552"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonFile

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 129 · function

```
bool FUserGeneratedContentLocalizationDescriptor::FromJsonFile(const TCHAR * InFilename)
```

AST · строки 129–134

```
131 Объявляет — FString UGCLocDescData;
132 Возвращает FFileHelper::LoadFileToString(UGCLocDescData, InFilename) && FromJsonString(UGCLocDescData)
```

<a id="sym-953553"></a>

## UserGeneratedContentLocalization::GetLocalizationScratchDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 139 · function

```
FString UserGeneratedContentLocalization::GetLocalizationScratchDirectory()
```

AST · строки 139–142

```
141 Возвращает FPaths::Combine(FPaths::ProjectIntermediateDir(), TEXT("Localization"))
```

<a id="sym-953554"></a>

## UserGeneratedContentLocalization::GetLocalizationScratchDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 144 · function

```
FString UserGeneratedContentLocalization::GetLocalizationScratchDirectory(const FString & LocalizationTargetName)
```

AST · строки 144–147

```
146 Возвращает FPaths::Combine(GetLocalizationScratchDirectory(), LocalizationTargetName)
```

<a id="sym-953555"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetNameFieldName

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 149 · function

```
FStringView UserGeneratedContentLocalization::GetLocalizationTargetNameFieldName()
```

Возвращает результат TEXTVIEW с аргументами "UGCLocalizationTargetName". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает TEXTVIEW("UGCLocalizationTargetName")
```

<a id="sym-953556"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetName

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 154 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetName(const TSharedRef<IPlugin> & Plugin)
```

AST с фрагментами · строки 154–185

```
156 Объявляет — FString LocalizationTargetName;
158 Ветка препроцессора — #if WITH_EDITOR
159   Если (const TSharedPtr<FJsonObject>& CachedDescriptorJson = Plugin->GetDescriptorJson())
161     Вызывает CachedDescriptorJson->TryGetStringField(GetLocalizationTargetNameFieldName(), LocalizationTargetName)
163   Фрагмент с неоднозначным синтаксисом — else
166 Объявляет — FString FileContents;
167 Если (FFileHelper::LoadFileToString(FileContents, *Plugin->GetDescriptorFileName()))
169   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
170   Объявляет — TSharedPtr<FJsonObject> DescriptorJson;
171   Если (FJsonSerializer::Deserialize(Reader, DescriptorJson) && DescriptorJson.IsValid())
173     Вызывает DescriptorJson->TryGetStringField(GetLocalizationTargetNameFieldName(), LocalizationTargetName)
178 Если (!LocalizationTargetName.IsEmpty())
180   Возвращает LocalizationTargetName
184 Возвращает Plugin->GetName()
```

<a id="sym-953557"></a>

## UserGeneratedContentLocalization::SetLocalizationTargetName

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 189 · function

```
bool UserGeneratedContentLocalization::SetLocalizationTargetName(const TSharedRef<IPlugin> & Plugin,const FString & LocalizationTargetName,bool bUseSourceControl,FText & OutFailReason)
```

AST · строки 189–207

```
191 Объявляет — FPluginDescriptor PluginDescriptor = Plugin->GetDescriptor();
192 Если (!LocalizationTargetName.IsEmpty())
194   Вызывает PluginDescriptor.AdditionalFieldsToWrite.Emplace(GetLocalizationTargetNameFieldName(), MakeShared<FJsonValueString>(LocalizationTargetName))
196 Иначе
198   Вызывает PluginDescriptor.AdditionalFieldsToRemove.Emplace(GetLocalizationTargetNameFieldName())
201 Объявляет — FLocFileSCCNotifies LocFileNotifies = CreateLocFileNotifies(bUseSourceControl);
203 Вызывает LocFileNotifies.PreFileWrite(Plugin->GetDescriptorFileName())
204 Объявляет — const bool bResult = Plugin->UpdateDescriptor(PluginDescriptor, OutFailReason);
205 Вызывает LocFileNotifies.PostFileWrite(Plugin->GetDescriptorFileName())
206 Возвращает bResult
```

<a id="sym-953558"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 211 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const TSharedRef<IPlugin> & Plugin)
```

AST · строки 211–214

```
213 Возвращает GetLocalizationTargetDirectory(GetLocalizationTargetName(Plugin), Plugin->GetContentDir())
```

<a id="sym-953559"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 216 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const TSharedRef<IPlugin> & Plugin,const FString & LocalizationTargetRootDirectoryOverride)
```

AST · строки 216–219

```
218 Возвращает GetLocalizationTargetDirectory(GetLocalizationTargetName(Plugin), Plugin->GetContentDir(), LocalizationTargetRootDirectoryOverride)
```

<a id="sym-953560"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 221 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const FString & LocalizationTargetName,const FString & PluginContentDirectory)
```

AST · строки 221–224

```
223 Возвращает FPaths::Combine(PluginContentDirectory, TEXT("Localization"), LocalizationTargetName)
```

<a id="sym-953561"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 226 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const FString & LocalizationTargetName,const FString & PluginContentDirectory,const FString & LocalizationTargetRootDirectoryOverride)
```

AST · строки 226–231

```
228 Возвращает LocalizationTargetRootDirectoryOverride.IsEmpty() ? GetLocalizationTargetDirectory(LocalizationTargetName, PluginContentDirectory) : FPaths::Combine(LocalizationTargetRootDirectoryOverride, LocalizationTargetName)
```

<a id="sym-953562"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetUGCLocFile

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 233 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetUGCLocFile(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory)
```

AST · строки 233–236

```
235 Возвращает FPaths::Combine(LocalizationTargetDirectory, LocalizationTargetName + TEXT(".ugcloc"))
```

<a id="sym-953563"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetPOFile

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 238 · function

```
FString UserGeneratedContentLocalization::GetLocalizationTargetPOFile(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory,const FString & Culture)
```

AST · строки 238–241

```
240 Возвращает FPaths::Combine(LocalizationTargetDirectory, Culture, LocalizationTargetName + TEXT(".po"))
```

<a id="sym-953564"></a>

## UserGeneratedContentLocalization::PreWriteFileWithSCC

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 243 · function

```
void UserGeneratedContentLocalization::PreWriteFileWithSCC(const FString & Filename,const bool bUseSourceControl)
```

AST · строки 243–269

```
245 Если (bUseSourceControl && USourceControlHelpers::IsAvailable())
249   Если (FPaths::FileExists(Filename))
251     Если (USourceControlHelpers::CheckOutOrAddFile(Filename, /*bSilent*/true))
254       Если (IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); PlatformFile.IsReadOnly(*Filename))
257         Если (!PlatformFile.SetReadOnly(*Filename, false))
259           Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to make file '%ls' writable", *Filename)
263     Иначе
265       Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to check out or add file '%ls'. %ls", *Filename, *USourceControlHelpers::LastErrorMsg().ToString())
```

<a id="sym-953565"></a>

## UserGeneratedContentLocalization::PostWriteFileWithSCC

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 271 · function

```
void UserGeneratedContentLocalization::PostWriteFileWithSCC(const FString & Filename,const bool bUseSourceControl)
```

AST · строки 271–286

```
273 Если (bUseSourceControl && USourceControlHelpers::IsAvailable())
276   Если (USourceControlHelpers::CheckOutOrAddFile(Filename, /*bSilent*/true))
279     Вызывает USourceControlHelpers::RevertUnchangedFile(Filename, /*bSilent*/true)
281   Иначе
283     Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to check out or add file '%ls'. %ls", *Filename, *USourceControlHelpers::LastErrorMsg().ToString())
```

<a id="sym-953566"></a>

## UserGeneratedContentLocalization::CreateLocFileNotifies

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 288 · function

```
FLocFileSCCNotifies UserGeneratedContentLocalization::CreateLocFileNotifies(const bool bUseSourceControl)
```

AST · строки 288–296

```
290 Объявляет — TSharedPtr<FLocalizationSCC> SourceControlInfo;
291 Если (bUseSourceControl)
293   Записывает в SourceControlInfo значение FLocalizationSCC::CreateIfSCCEnabled(FLocalizationSCC::EInitSCC::Never)
295 Возвращает FLocFileSCCNotifies{ SourceControlInfo }
```

<a id="sym-953567"></a>

## UserGeneratedContentLocalization::GetLocalizationFileHashes

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 298 · function

```
void UserGeneratedContentLocalization::GetLocalizationFileHashes(const FString & BaseDirectory,TMap<FString,uint64> & OutFileHashes)
```

AST · строки 298–331

```
301 Объявляет — TArray<TTuple<FString, uint64>> FilesToHash;
302 Вызывает IFileManager::Get().IterateDirectoryRecursively(*BaseDirectory, [&FilesToHash](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { if (FStringView FileExtension = FPathViews::GetExtension(FilenameOrDirectory); FileExtension == TEXTVIEW("po") || FileExtension == TEXTVIEW("ugcloc")) { FilesToHash.Add(MakeTuple(FilenameOrDirectory, 0)); } } return true; })
316 Вызывает ParallelFor(TEXT("UserGeneratedContentLocalization.GetLocalizationFileHashes"), FilesToHash.Num(), 1, [&FilesToHash](int32 Index) { TTuple<FString, uint64>& FileToHashPair = FilesToHash[Index]; FileToHashPair.Value = FPathViews::GetExtension(FileToHashPair.Key) == TEXTVIEW("po") ? UE::Localization::FileUtil::PortableObjectHash(FileToHashPair.Key) : UE::Localization::FileUtil::TextHash(FileToHashPair.Key); })
326 Вызывает OutFileHashes.Reserve(OutFileHashes.Num() + FilesToHash.Num())
327 Перебор — for (TTuple<FString, uint64>& FileToHashPair : FilesToHash)
329   Вызывает OutFileHashes.Add(MoveTemp(FileToHashPair.Key), MoveTemp(FileToHashPair.Value))
```

<a id="sym-953568"></a>

## UserGeneratedContentLocalization::GetLocalizationFileHashes::__anonf9da9bdf0302

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 303 · function

```
UserGeneratedContentLocalization::GetLocalizationFileHashes::__anonf9da9bdf0302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 303–313

```
302 Захват лямбды — [&FilesToHash]
304 Если (!bIsDirectory)
306   Если (FStringView FileExtension = FPathViews::GetExtension(FilenameOrDirectory); FileExtension == TEXTVIEW("po") || FileExtension == TEXTVIEW("ugcloc"))
309     Вызывает FilesToHash.Add(MakeTuple(FilenameOrDirectory, 0))
312 Возвращает true
```

<a id="sym-953569"></a>

## UserGeneratedContentLocalization::GetLocalizationFileHashes::__anonf9da9bdf0402

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 317 · function

```
UserGeneratedContentLocalization::GetLocalizationFileHashes::__anonf9da9bdf0402(int32 Index)
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — [&FilesToHash]
318 Объявляет — TTuple<FString, uint64>& FileToHashPair = FilesToHash[Index];
320 Записывает в FileToHashPair.Value значение FPathViews::GetExtension(FileToHashPair.Key) == TEXTVIEW("po") ? UE::Localization::FileUtil::PortableObjectHash(FileToHashPair.Key) : UE::Localization::FileUtil::TextHash(FileToHashPair.Key)
```

<a id="sym-953570"></a>

## UserGeneratedContentLocalization::ExportLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 333 · function

```
bool UserGeneratedContentLocalization::ExportLocalization(TArrayView<const TSharedRef<IPlugin>> Plugins,const FExportLocalizationOptions & ExportOptions,TFunctionRef<int32 (const FString &,FString &)> CommandletExecutor)
```

AST с фрагментами · строки 333–723

```
335 Если (ExportOptions.UGCLocDescriptor.NativeCulture.IsEmpty())
337   Вызывает UE_LOGF(LogUGCLocalization, Error, "Localization export options did not have a 'NativeCulture' set")
338   Возвращает false
341 Объявляет — IFileManager& FileManager = IFileManager::Get();
344 Объявляет — const FString RootLocalizationScratchDirectory = GetLocalizationScratchDirectory();
345 Вызывает FileManager.MakeDirectory(*RootLocalizationScratchDirectory, /*bTree*/true)
346 Операция — ON_SCOPE_EXIT { if (ExportOptions.bAutoCleanup) { // Delete the entire scratch directory FileManager.DeleteDirectory(*RootLocalizationScratchDirectory, /*bRequireExists*/false, /*bTree*/true); } }
356 Объявляет — TArray<FString> CulturesToGenerate = ExportOptions.UGCLocDescriptor.CulturesToGenerate;
357 Вызывает CulturesToGenerate.AddUnique(ExportOptions.UGCLocDescriptor.NativeCulture)
360 Объявляет — TArray<FString, TInlineAllocator<1>> GatherConfigFilenames;
361 Объявляет — TMap<FString, TMap<FString, uint64>> PerTargetLocalizationFileHashes;
362 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
364   Объявляет — const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin);
365   Объявляет — const FString PluginLocalizationScratchDirectory = GetLocalizationScratchDirectory(PluginLocalizationTargetName);
366   Объявляет — const FString PluginLocalizationTargetDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir(), ExportOptions.LocalizationTargetRootDirectoryOverride);
369   Объявляет — TMap<FString, uint64>& LocalizationFileHashes = PerTargetLocalizationFileHashes.FindOrAdd(PluginLocalizationTargetName);
370   Вызывает GetLocalizationFileHashes(PluginLocalizationTargetDirectory, LocalizationFileHashes)
373   Перебор — for (const TTuple<FString, uint64>& LocalizationFileHashPair : LocalizationFileHashes)
375     Объявляет — const FString& SourceFilename = LocalizationFileHashPair.Key;
376     Объявляет — FString DestinationFilename = SourceFilename;
377     Если (DestinationFilename.ReplaceInline(*PluginLocalizationTargetDirectory, *PluginLocalizationScratchDirectory) > 0)
379       Если (FileManager.Copy(*DestinationFilename, *SourceFilename) == COPY_OK)
382         Вызывает FileManager.SetTimeStamp(*DestinationFilename, FileManager.GetTimeStamp(*SourceFilename))
383         Вызывает UE_LOGF(LogUGCLocalization, Display, "Imported existing file for '%ls': %ls", *PluginLocalizationTargetName, *SourceFilename)
385       Иначе
387         Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to import existing file for '%ls': %ls", *PluginLocalizationTargetName, *SourceFilename)
388         Возвращает false
392   Если (!ExportOptions.LocalizationTargetRootDirectoryOverride.IsEmpty() && ExportOptions.MergeProjectDataWithRootDirectoryOverrideData.IsSet())
394     Объявляет — const FString PluginLocalizationSourceDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir());
395     Если (!MergeLocalization(PluginLocalizationTargetName, PluginLocalizationSourceDirectory, PluginLocalizationTargetName, PluginLocalizationScratchDirectory, ExportOptions.MergeProjectDataWithRootDirectoryOverrideData.GetValue(), /*bOnlyIfSourceFileNewer*/true, /*bUseSourceControl*/false))
397       Возвращает false
408   Объявляет — FLocalizationConfigurationScript GatherConfig;
409   Объявляет — int32 GatherStepIndex = 0;
413   Объявляет — FConfigSection ConfigSection;
415   Вызывает ConfigSection.Add(TEXT("SourcePath"), FPaths::ConvertRelativePathToFull(PluginLocalizationScratchDirectory))
416   Вызывает ConfigSection.Add(TEXT("DestinationPath"), FPaths::ConvertRelativePathToFull(PluginLocalizationScratchDirectory))
418   Вызывает ConfigSection.Add(TEXT("ManifestName"), FString::Printf(TEXT("%s.manifest"), *PluginLocalizationTargetName))
419   Вызывает ConfigSection.Add(TEXT("ArchiveName"), FString::Printf(TEXT("%s.archive"), *PluginLocalizationTargetName))
420   Вызывает ConfigSection.Add(TEXT("PortableObjectName"), FString::Printf(TEXT("%s.po"), *PluginLocalizationTargetName))
422   Вызывает ConfigSection.Add(TEXT("GatheredSourceBasePath"), FPaths::ConvertRelativePathToFull(Plugin->GetBaseDir()))
424   Вызывает ConfigSection.Add(TEXT("CopyrightNotice"), ExportOptions.CopyrightNotice)
426   Вызывает ConfigSection.Add(TEXT("NativeCulture"), ExportOptions.UGCLocDescriptor.NativeCulture)
427   Перебор — for (const FString& CultureToGenerate : CulturesToGenerate)
429     Вызывает ConfigSection.Add(TEXT("CulturesToGenerate"), *CultureToGenerate)
432   Вызывает GatherConfig.AddCommonSettings(MoveTemp(ConfigSection))
436   Если (ExportOptions.bGatherSource)
438     Объявляет — const FString PluginConfigDir = FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Config")));
439     Объявляет — const FString PluginSourceDir = FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Source")));
441     Объявляет — TArray<FString, TInlineAllocator<2>> SearchDirectoryPaths;
442     Если (FPaths::DirectoryExists(PluginConfigDir))
444       Вызывает SearchDirectoryPaths.Add(PluginConfigDir)
446     Если (FPaths::DirectoryExists(PluginSourceDir))
448       Вызывает SearchDirectoryPaths.Add(PluginSourceDir)
452     Если (SearchDirectoryPaths.Num() > 0)
454       Объявляет — FConfigSection ConfigSection;
455       Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("GatherTextFromSource"))
457       Вызывает ConfigSection.Add(TEXT("FileNameFilters"), TEXT("*.h"))
458       Вызывает ConfigSection.Add(TEXT("FileNameFilters"), TEXT("*.cpp"))
459       Вызывает ConfigSection.Add(TEXT("FileNameFilters"), TEXT("*.inl"))
460       Вызывает ConfigSection.Add(TEXT("FileNameFilters"), TEXT("*.ini"))
462       Перебор — for (const FString& SearchDirectoryPath : SearchDirectoryPaths)
464         Вызывает ConfigSection.Add(TEXT("SearchDirectoryPaths"), SearchDirectoryPath)
467       Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
472   Если (ExportOptions.bGatherAssets && Plugin->CanContainContent())
474     Объявляет — FConfigSection ConfigSection;
475     Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("GatherTextFromAssets"))
477     Вызывает ConfigSection.Add(TEXT("PackageFileNameFilters"), TEXT("*.uasset"))
478     Вызывает ConfigSection.Add(TEXT("PackageFileNameFilters"), TEXT("*.umap"))
480     Вызывает ConfigSection.Add(TEXT("IncludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetContentDir(), TEXT("*"))))
482     Вызывает ConfigSection.Add(TEXT("ExcludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetContentDir(), TEXT("Localization"), TEXT("*"))))
483     Вызывает ConfigSection.Add(TEXT("ExcludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetContentDir(), TEXT("L10N"), TEXT("*"))))
485     Если (const FString* CollectionFilter = ExportOptions.PluginNameToCollectionNameFilter.Find(Plugin->GetName()))
487       Вызывает ConfigSection.Add(TEXT("CollectionFilters"), *CollectionFilter)
490     Вызывает ConfigSection.Add(TEXT("SearchAllAssets"), TEXT("false"))
491     Вызывает ConfigSection.Add(TEXT("ApplyRedirectorsToCollections"), TEXT("false"))
493     Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
497   Если (ExportOptions.bGatherVerse && Plugin->CanContainVerse())
499     Объявляет — FConfigSection ConfigSection;
500     Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("GatherTextFromVerse"))
502     Вызывает ConfigSection.Add(TEXT("IncludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetBaseDir(), TEXT("*"))))
504     Вызывает ConfigSection.Add(TEXT("ExcludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetContentDir(), TEXT("Localization"), TEXT("*"))))
505     Вызывает ConfigSection.Add(TEXT("ExcludePathFilters"), FPaths::ConvertRelativePathToFull(FPaths::Combine(Plugin->GetContentDir(), TEXT("L10N"), TEXT("*"))))
507     Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
512   Объявляет — FConfigSection ConfigSection;
513   Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("GenerateGatherManifest"))
514   Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
519   Объявляет — FConfigSection ConfigSection;
520   Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("GenerateGatherArchive"))
521   Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
527   Объявляет — FUserGeneratedContentLocalizationDescriptor UGCLocDescriptorForImport;
529   Объявляет — const FString UGCLocFilename = GetLocalizationTargetUGCLocFile(PluginLocalizationTargetName, PluginLocalizationTargetDirectory);
530   Если (!UGCLocDescriptorForImport.FromJsonFile(*UGCLocFilename))
532     Записывает в UGCLocDescriptorForImport значение ExportOptions.UGCLocDescriptor
536   Объявляет — FConfigSection ConfigSection;
537   Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("InternationalizationExport"))
539   Вызывает ConfigSection.Add(TEXT("bImportLoc"), TEXT("true"))
541   Вызывает ConfigSection.Add(TEXT("POFormat"), StaticEnum<EPortableObjectFormat>()->GetNameStringByValue((int64)UGCLocDescriptorForImport.PoFormat))
543   Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
548   Объявляет — FConfigSection ConfigSection;
549   Вызывает ConfigSection.Add(TEXT("CommandletClass"), TEXT("InternationalizationExport"))
551   Вызывает ConfigSection.Add(TEXT("bExportLoc"), TEXT("true"))
553   Вызывает ConfigSection.Add(TEXT("POFormat"), StaticEnum<EPortableObjectFormat>()->GetNameStringByValue((int64)ExportOptions.UGCLocDescriptor.PoFormat))
555   Вызывает ConfigSection.Add(TEXT("ShouldPersistCommentsOnExport"), TEXT("true"))
557   Вызывает GatherConfig.AddGatherTextStep(GatherStepIndex++, MoveTemp(ConfigSection))
562   Записывает в GatherConfig.Dirty значение true
564   Объявляет — FString GatherConfigFilename = FPaths::ConvertRelativePathToFull(RootLocalizationScratchDirectory / FString::Printf(TEXT("%s.ini"), *PluginLocalizationTargetName));
565   Если (GatherConfig.Write(GatherConfigFilename))
567     Вызывает GatherConfigFilenames.Add(MoveTemp(GatherConfigFilename))
569   Иначе
571     Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to write gather config for '%ls': %ls", *PluginLocalizationTargetName, *GatherConfigFilename)
572     Возвращает false
579 Если (GatherConfigFilenames.Num() > 0)
581   Объявляет — FString CommandletOutput;
582   Объявляет — const int32 ReturnCode = CommandletExecutor(FString::Join(GatherConfigFilenames, TEXT(";")), CommandletOutput);
585   Объявляет — bool bGatherFailed = true;
586   Если (ReturnCode == 0)
588     Записывает в bGatherFailed значение false
590   Иначе
594     Если (CommandletOutput.Contains(TEXT("GatherText completed with exit code 0"), ESearchCase::CaseSensitive))
596       Записывает в bGatherFailed значение false
597       Вызывает UE_LOGF(LogUGCLocalization, Warning, "Localization commandlet finished with a non-zero exit code, but GatherText finished with a zero exit code. Considering the export a success, but there may be errors or omissions in the exported data.")
603   Вызывает UE_LOGF(LogUGCLocalization, Display, "Localization commandlet finished with exit code %d", ReturnCode)
605   Если (bGatherFailed || UserGeneratedContentLocalization::bAlwaysExportFullGatherLog)
607     Объявляет — TArray<FString> CommandletOutputLines;
608     Вызывает CommandletOutput.ParseIntoArrayLines(CommandletOutputLines)
610     Перебор — for (const FString& CommandletOutputLine : CommandletOutputLines)
612       Вызывает UE_LOGF(LogUGCLocalization, Display, "    %ls", *CommandletOutputLine)
618   Если (bGatherFailed)
620     Возвращает false
624 Объявляет — FLocFileSCCNotifies LocFileNotifies = CreateLocFileNotifies(ExportOptions.LocalizationTargetRootDirectoryOverride.IsEmpty());
626 Вызывает LocFileNotifies.BeginParallelTasks()
627 Операция — ON_SCOPE_EXIT { LocFileNotifies.EndParallelTasks(); // End the SCC batch }
633 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
635   Объявляет — const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin);
636   Объявляет — const FString PluginLocalizationScratchDirectory = GetLocalizationScratchDirectory(PluginLocalizationTargetName);
637   Объявляет — const FString PluginLocalizationTargetDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir(), ExportOptions.LocalizationTargetRootDirectoryOverride);
641   Если (const FString UGCLocFilename = GetLocalizationTargetUGCLocFile(PluginLocalizationTargetName, PluginLocalizationScratchDirectory); !ExportOptions.UGCLocDescriptor.ToJsonFile(*UGCLocFilename))
644     Вызывает UE_LOGF(LogUGCLocalization, Warning, "Failed to write updated .ugcloc file for '%ls': %ls", *PluginLocalizationTargetName, *UGCLocFilename)
648   Объявляет — TMap<FString, uint64> ScratchLocalizationFileHashes;
649   Вызывает GetLocalizationFileHashes(PluginLocalizationScratchDirectory, ScratchLocalizationFileHashes)
651   Объявляет — const TMap<FString, uint64>& SourceLocalizationFileHashes = PerTargetLocalizationFileHashes.FindChecked(PluginLocalizationTargetName);
652   Перебор — for (const TTuple<FString, uint64>& LocalizationFileHashPair : ScratchLocalizationFileHashes)
654     Объявляет — const FString& SourceFilename = LocalizationFileHashPair.Key;
655     Объявляет — FString DestinationFilename = SourceFilename;
656     Если (DestinationFilename.ReplaceInline(*PluginLocalizationScratchDirectory, *PluginLocalizationTargetDirectory) > 0)
659       Если (const uint64* SourceFileHash = SourceLocalizationFileHashes.Find(DestinationFilename); !SourceFileHash || *SourceFileHash != LocalizationFileHashPair.Value)
662         Вызывает LocFileNotifies.PreFileWrite(DestinationFilename)
663         Если (FileManager.Copy(*DestinationFilename, *SourceFilename) == COPY_OK)
665           Вызывает LocFileNotifies.PostFileWrite(DestinationFilename)
666           Вызывает UE_LOGF(LogUGCLocalization, Display, "Updated file for '%ls': %ls", *PluginLocalizationTargetName, *DestinationFilename)
668         Иначе
670           Вызывает UE_LOGF(LogUGCLocalization, Warning, "Failed to update file for '%ls': %ls", *PluginLocalizationTargetName, *DestinationFilename)
676   Если (ExportOptions.bUpdatePluginDescriptor && ExportOptions.LocalizationTargetRootDirectoryOverride.IsEmpty())
678     Объявляет — FPluginDescriptor PluginDescriptor = Plugin->GetDescriptor();
679     Если (!PluginDescriptor.LocalizationTargets.ContainsByPredicate([&PluginLocalizationTargetName](const FLocalizationTargetDescriptor& LocalizationTargetDescriptor) { return LocalizationTargetDescriptor.Name == PluginLocalizationTargetName; }))
681       Объявляет — FLocalizationTargetDescriptor& LocalizationTargetDescriptor = PluginDescriptor.LocalizationTargets.AddDefaulted_GetRef();
682       Записывает в LocalizationTargetDescriptor.Name значение PluginLocalizationTargetName
683       Выбор ветви — switch (ExportOptions.LocalizationCategory)
685         Ветка ELocalizedTextSourceCategory::Game
686           Записывает в LocalizationTargetDescriptor.LoadingPolicy значение ELocalizationTargetDescriptorLoadingPolicy::Game
687           Выходит из ближайшего цикла или switch — break;
689         Ветка ELocalizedTextSourceCategory::Engine
690           Записывает в LocalizationTargetDescriptor.LoadingPolicy значение ELocalizationTargetDescriptorLoadingPolicy::Always
691           Выходит из ближайшего цикла или switch — break;
693         Ветка ELocalizedTextSourceCategory::Editor
694           Записывает в LocalizationTargetDescriptor.LoadingPolicy значение ELocalizationTargetDescriptorLoadingPolicy::Editor
695           Выходит из ближайшего цикла или switch — break;
697         Ветка default
698           Вызывает checkf(false, TEXT("Unexpected ELocalizedTextSourceCategory!"))
699           Выходит из ближайшего цикла или switch — break;
702       Объявляет — FText DescriptorUpdateFailureReason;
703       Вызывает LocFileNotifies.PreFileWrite(Plugin->GetDescriptorFileName())
704       Если (Plugin->UpdateDescriptor(PluginDescriptor, DescriptorUpdateFailureReason))
706         Вызывает LocFileNotifies.PostFileWrite(Plugin->GetDescriptorFileName())
707         Вызывает UE_LOGF(LogUGCLocalization, Display, "Updated .uplugin file for '%ls'", *PluginLocalizationTargetName)
709       Иначе
711         Вызывает UE_LOGF(LogUGCLocalization, Warning, "Failed to update .uplugin file for '%ls': %ls", *PluginLocalizationTargetName, *DescriptorUpdateFailureReason.ToString())
716   Если (ExportOptions.LocalizationTargetRootDirectoryOverride.IsEmpty())
718     Вызывает LocalizationDelegates::OnLocalizationTargetDataUpdated.Broadcast(PluginLocalizationTargetDirectory)
722 Возвращает true
```

<a id="sym-953571"></a>

## UserGeneratedContentLocalization::ExportLocalization::__anonf9da9bdf0502

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 679 · function

```
UserGeneratedContentLocalization::ExportLocalization::__anonf9da9bdf0502(const FLocalizationTargetDescriptor& LocalizationTargetDescriptor)
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — [&PluginLocalizationTargetName]
679 Возвращает LocalizationTargetDescriptor.Name == PluginLocalizationTargetName
```

<a id="sym-953572"></a>

## UserGeneratedContentLocalization::CompileLocalizationTarget

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 725 · function

```
bool UserGeneratedContentLocalization::CompileLocalizationTarget(const FString & LocalizationTargetDirectory,const FLocTextHelper & LocTextHelper)
```

AST · строки 725–793

```
727 Объявляет — const FString LocMetaName = FString::Printf(TEXT("%s.locmeta"), *LocTextHelper.GetTargetName());
728 Объявляет — const FString LocResName = FString::Printf(TEXT("%s.locres"), *LocTextHelper.GetTargetName());
732 Объявляет — FTextLocalizationMetaDataResource LocMeta;
733 Если (FTextLocalizationResourceGenerator::GenerateLocMeta(LocTextHelper, LocResName, LocMeta))
735   Записывает в LocMeta.bIsUGC значение true
736   Если (!LocMeta.SaveToFile(LocalizationTargetDirectory / LocMetaName))
738     Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to save LocMeta file for '%ls'", *LocTextHelper.GetTargetName())
739     Возвращает false
742 Иначе
744   Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to generate LocMeta file for '%ls'", *LocTextHelper.GetTargetName())
745   Возвращает false
750 Объявляет — std::atomic<bool> bAnySaveFailed{false};
752 Объявляет — const TArray<FString>& AllCultures = LocTextHelper.GetAllCultures();
753 Объявляет — const int32 NumCultures = AllCultures.Num();
754 Вызывает ParallelFor (NumCultures, [&bAnySaveFailed, &AllCultures, &LocTextHelper, &LocalizationTargetDirectory, &LocResName](const int32 Index) { if (bAnySaveFailed.load(std::memory_order_relaxed)) { return; } const FString& CultureToGenerate = AllCultures[Index]; FTextLocalizationResource LocRes; TMap<FName, TSharedRef<FTextLocalizationResource>> PerPlatformLocRes; if (FTextLocalizationResourceGenerator::GenerateLocRes(LocTextHelper, CultureToGenerate, EGenerateLocResFlags::None, LocalizationTargetDirectory / CultureToGenerate / LocResName, LocRes, PerPlatformLocRes)) { checkf(PerPlatformLocRes.Num() == 0, TEXT("UGC localization does not support per-platform LocRes!")); if (!LocRes.SaveToFile(LocalizationTargetDirectory / CultureToGenerate / LocResName)) { UE_LOGF(LogUGCLocalization, Error, "Failed to save LocRes file for '%ls' (culture '%ls')", *LocTextHelper.GetTargetName(), *CultureToGenerate); bAnySaveFailed.store(true, std::memory_order_relaxed); return; } } else { UE_LOGF(LogUGCLocalization, Error, "Failed to generate LocRes file for '%ls' (culture '%ls')", *LocTextHelper.GetTargetName(), *CultureToGenerate); bAnySaveFailed.store(true, std::memory_order_relaxed); return; } })
784 Если (bAnySaveFailed.load(std::memory_order_relaxed))
786   Возвращает false
790 Вызывает LocalizationDelegates::OnLocalizationTargetDataUpdated.Broadcast(LocalizationTargetDirectory)
792 Возвращает true
```

<a id="sym-953573"></a>

## UserGeneratedContentLocalization::CompileLocalizationTarget::__anonf9da9bdf0602

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 755 · function

```
UserGeneratedContentLocalization::CompileLocalizationTarget::__anonf9da9bdf0602(const int32 Index)
```

Лямбда AST · строки 755–782

```
754 Захват лямбды — [&bAnySaveFailed, &AllCultures, &LocTextHelper, &LocalizationTargetDirectory, &LocResName]
756 Если (bAnySaveFailed.load(std::memory_order_relaxed))
758   Завершает вызов без значения
761 Объявляет — const FString& CultureToGenerate = AllCultures[Index];
763 Объявляет — FTextLocalizationResource LocRes;
764 Объявляет — TMap<FName, TSharedRef<FTextLocalizationResource>> PerPlatformLocRes;
765 Если (FTextLocalizationResourceGenerator::GenerateLocRes(LocTextHelper, CultureToGenerate, EGenerateLocResFlags::None, LocalizationTargetDirectory / CultureToGenerate / LocResName, LocRes, PerPlatformLocRes))
767   Вызывает checkf(PerPlatformLocRes.Num() == 0, TEXT("UGC localization does not support per-platform LocRes!"))
769   Если (!LocRes.SaveToFile(LocalizationTargetDirectory / CultureToGenerate / LocResName))
771     Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to save LocRes file for '%ls' (culture '%ls')", *LocTextHelper.GetTargetName(), *CultureToGenerate)
772     Вызывает bAnySaveFailed.store(true, std::memory_order_relaxed)
773     Завершает вызов без значения
776 Иначе
778   Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to generate LocRes file for '%ls' (culture '%ls')", *LocTextHelper.GetTargetName(), *CultureToGenerate)
779   Вызывает bAnySaveFailed.store(true, std::memory_order_relaxed)
780   Завершает вызов без значения
```

<a id="sym-953574"></a>

## UserGeneratedContentLocalization::CompileLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 795 · function

```
bool UserGeneratedContentLocalization::CompileLocalization(TArrayView<const TSharedRef<IPlugin>> Plugins,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor)
```

AST · строки 795–809

```
798 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
800   Объявляет — const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin);
801   Объявляет — const FString PluginLocalizationTargetDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir());
802   Если (!CompileLocalization(PluginLocalizationTargetName, PluginLocalizationTargetDirectory, PluginLocalizationTargetDirectory, DefaultDescriptor))
804     Возвращает false
808 Возвращает true
```

<a id="sym-953575"></a>

## UserGeneratedContentLocalization::CompileLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 811 · function

```
bool UserGeneratedContentLocalization::CompileLocalization(const FString & LocalizationTargetName,const FString & LocalizationTargetInputDirectory,const FString & LocalizationTargetOutputDirectory,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor)
```

AST · строки 811–829

```
814 Объявляет — TSharedPtr<FLocTextHelper> LocTextHelper;
815 Объявляет — const ELoadLocalizationResult LoadResult = LoadLocalization(LocalizationTargetName, LocalizationTargetInputDirectory, LocTextHelper, DefaultDescriptor);
816 Если (LoadResult == ELoadLocalizationResult::NoData)
819   Возвращает true
821 Если (LoadResult == ELoadLocalizationResult::Failed)
824   Возвращает false
826 Вызывает check(LoadResult == ELoadLocalizationResult::Success)
828 Возвращает CompileLocalizationTarget(LocalizationTargetOutputDirectory, *LocTextHelper)
```

<a id="sym-953576"></a>

## UserGeneratedContentLocalization::ImportPortableObject

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 831 · function

```
bool UserGeneratedContentLocalization::ImportPortableObject(const FString & LocalizationTargetDirectory,const FString & CultureToLoad,const EPortableObjectFormat PoFormat,FLocTextHelper & LocTextHelper)
```

AST · строки 831–893

```
833 Объявляет — const bool bIsNativeCulture = CultureToLoad == LocTextHelper.GetNativeCulture();
835 Объявляет — const FString POFilename = GetLocalizationTargetPOFile(LocTextHelper.GetTargetName(), LocalizationTargetDirectory, CultureToLoad);
837 Объявляет — FString POFileData;
838 Объявляет — FPortableObjectFormatDOM POFile;
839 Если (!FFileHelper::LoadFileToString(POFileData, *POFilename) || !POFile.FromString(POFileData))
841   Возвращает false
845 Цикл — for (auto EntryPairIter = POFile.GetEntriesIterator(); EntryPairIter; ++EntryPairIter)
847   Объявляет — const TSharedPtr<FPortableObjectEntry>& POEntry = EntryPairIter->Value;
848   Если (POEntry->MsgId.IsEmpty() || POEntry->MsgStr.Num() == 0 || POEntry->MsgStr[0].IsEmpty())
851     Переходит к следующей итерации — continue;
854   Объявляет — FString Namespace;
855   Объявляет — FString Key;
856   Объявляет — FString SourceText;
857   Объявляет — FString Translation;
858   Вызывает PortableObjectPipeline::ParseBasicPOFileEntry(*POEntry, Namespace, Key, SourceText, Translation, ELocalizedTextCollapseMode::IdenticalTextIdAndSource, PoFormat)
862   Объявляет — TSharedPtr<FLocMetadataObject> KeyMetadataObj = nullptr;
866   Если (SourceText.IsEmpty())
868     Если (bIsNativeCulture)
870       Записывает в SourceText значение Translation
872     Иначе
872       Если (const TSharedPtr<FArchiveEntry> NativeEntry = LocTextHelper.FindTranslation(LocTextHelper.GetNativeCulture(), Namespace, Key, KeyMetadataObj))
874         Записывает в SourceText значение NativeEntry->Translation.Text
879   Если (bIsNativeCulture)
881     Объявляет — FManifestContext ManifestContext;
882     Записывает в ManifestContext.SourceLocation значение POEntry->ReferenceComments.Num() > 0 ? POEntry->ReferenceComments[0] : FString()
883     Записывает в ManifestContext.Key значение Key
884     Записывает в ManifestContext.KeyMetadataObj значение KeyMetadataObj
885     Вызывает LocTextHelper.AddSourceText(Namespace, FLocItem(SourceText), ManifestContext)
889   Вызывает LocTextHelper.AddTranslation(CultureToLoad, Namespace, Key, KeyMetadataObj, FLocItem(SourceText), FLocItem(Translation), /*bIsOptional*/false)
892 Возвращает true
```

<a id="sym-953577"></a>

## UserGeneratedContentLocalization::LoadLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 895 · function

```
ELoadLocalizationResult UserGeneratedContentLocalization::LoadLocalization(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory,TSharedPtr<FLocTextHelper> & OutLocTextHelper,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor)
```

AST · строки 895–1000

```
897 Объявляет — const FString UGCLocFilename = GetLocalizationTargetUGCLocFile(LocalizationTargetName, LocalizationTargetDirectory);
898 Если (!FPaths::FileExists(UGCLocFilename))
901   Возвращает ELoadLocalizationResult::NoData
905 Объявляет — FUserGeneratedContentLocalizationDescriptor UGCLocDescriptor;
906 Если (!UGCLocDescriptor.FromJsonFile(*UGCLocFilename))
908   Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to load localization descriptor for '%ls'", *LocalizationTargetName)
909   Возвращает ELoadLocalizationResult::Failed
914 Если (DefaultDescriptor)
916   Вызывает UGCLocDescriptor.Validate(*DefaultDescriptor)
920 Записывает в OutLocTextHelper значение MakeShared<FLocTextHelper>(LocalizationTargetDirectory, FString::Printf(TEXT("%s.manifest"), *LocalizationTargetName), FString::Printf(TEXT("%s.archive"), *LocalizationTargetName), UGCLocDescriptor.NativeCulture, UGCLocDescriptor.CulturesToGenerate, nullptr)
921 Вызывает OutLocTextHelper->LoadAll(ELocTextHelperLoadFlags::Create)
926 Объявляет — const TArray<FString>& AllCultures = OutLocTextHelper->GetAllCultures();
928 Объявляет — bool bHasPOFiles = false;
929 Перебор — for (const FString& CultureToGenerate : AllCultures)
931   Если (const FString POFilename = GetLocalizationTargetPOFile(OutLocTextHelper->GetTargetName(), LocalizationTargetDirectory, CultureToGenerate); FPaths::FileExists(POFilename))
934     Записывает в bHasPOFiles значение true
935     Выходит из ближайшего цикла или switch — break;
938 Если (!bHasPOFiles)
940   Возвращает ELoadLocalizationResult::NoData
944 Объявляет — const FString NativeCulture = OutLocTextHelper->GetNativeCulture();
947 Если (const FString POFilename = GetLocalizationTargetPOFile(OutLocTextHelper->GetTargetName(), LocalizationTargetDirectory, NativeCulture); !FPaths::FileExists(POFilename))
950   Вызывает UE_LOGF(LogUGCLocalization, Warning, "Missing PO file for '%ls' (culture '%ls')", *OutLocTextHelper->GetTargetName(), *NativeCulture)
951   Возвращает ELoadLocalizationResult::NoData
956 Если (!ImportPortableObject(LocalizationTargetDirectory, OutLocTextHelper->GetNativeCulture(), UGCLocDescriptor.PoFormat, *OutLocTextHelper))
958   Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to load PO file for '%ls' (culture '%ls')", *OutLocTextHelper->GetTargetName(), *NativeCulture)
959   Возвращает ELoadLocalizationResult::Failed
963 Объявляет — std::atomic<bool> bAnyImportFailed{false};
964 Объявляет — const FString& OutLocTargetName = OutLocTextHelper->GetTargetName();
965 Вызывает ParallelFor(AllCultures.Num(), [&bAnyImportFailed, &AllCultures, &NativeCulture, &OutLocTargetName, &OutLocTextHelper, &LocalizationTargetDirectory, &UGCLocDescriptor](const int32 Index) { // this is a simple early-out flag so 'relaxed' is sufficient if (bAnyImportFailed.load(std::memory_order_relaxed)) { return; } const FString& Culture = AllCultures[Index]; if (Culture == NativeCulture) { return; } // Quick existence check (fast) const FString POFilename = GetLocalizationTargetPOFile(OutLocTargetName, LocalizationTargetDirectory, Culture); if (!FPaths::FileExists(POFilename)) { UE_LOGF(LogUGCLocalization, Warning, "Missing PO file for '%ls' (culture '%ls')", *OutLocTargetName, *Culture); return; } if (!ImportPortableObject(LocalizationTargetDirectory, Culture, UGCLocDescriptor.PoFormat, *OutLocTextHelper)) { UE_LOGF(LogUGCLocalization, Error, "Failed to load PO file for '%ls' (culture '%ls')", *OutLocTargetName, *Culture); bAnyImportFailed.store(true, std::memory_order_relaxed); } })
994 Если (bAnyImportFailed.load(std::memory_order_relaxed))
996   Возвращает ELoadLocalizationResult::Failed
999 Возвращает ELoadLocalizationResult::Success
```

<a id="sym-953578"></a>

## UserGeneratedContentLocalization::LoadLocalization::__anonf9da9bdf0702

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 966 · function

```
UserGeneratedContentLocalization::LoadLocalization::__anonf9da9bdf0702(const int32 Index)
```

Лямбда AST · строки 966–992

```
965 Захват лямбды — [&bAnyImportFailed, &AllCultures, &NativeCulture, &OutLocTargetName, &OutLocTextHelper, &LocalizationTargetDirectory, &UGCLocDescriptor]
968 Если (bAnyImportFailed.load(std::memory_order_relaxed))
970   Завершает вызов без значения
973 Объявляет — const FString& Culture = AllCultures[Index];
974 Если (Culture == NativeCulture)
976   Завершает вызов без значения
980 Объявляет — const FString POFilename = GetLocalizationTargetPOFile(OutLocTargetName, LocalizationTargetDirectory, Culture);
981 Если (!FPaths::FileExists(POFilename))
983   Вызывает UE_LOGF(LogUGCLocalization, Warning, "Missing PO file for '%ls' (culture '%ls')", *OutLocTargetName, *Culture)
984   Завершает вызов без значения
987 Если (!ImportPortableObject(LocalizationTargetDirectory, Culture, UGCLocDescriptor.PoFormat, *OutLocTextHelper))
989   Вызывает UE_LOGF(LogUGCLocalization, Error, "Failed to load PO file for '%ls' (culture '%ls')", *OutLocTargetName, *Culture)
990   Вызывает bAnyImportFailed.store(true, std::memory_order_relaxed)
```

<a id="sym-953579"></a>

## UserGeneratedContentLocalization::MergeLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1002 · function

```
bool UserGeneratedContentLocalization::MergeLocalization(const FString & SourceLocalizationTargetName,const FString & SourceLocalizationTargetDirectory,const FString & DestLocalizationTargetName,const FString & DestLocalizationTargetDirectory,const EMergeLocalizationMode MergeMode,const bool bOnlyIfSourceFileNewer,const bool bUseSourceControl)
```

AST с фрагментами · строки 1002–1179

```
1004 Объявляет — TMap<FString, uint64> SourceLocalizationFileHashes;
1005 Вызывает GetLocalizationFileHashes(SourceLocalizationTargetDirectory, SourceLocalizationFileHashes)
1007 Если (SourceLocalizationFileHashes.IsEmpty())
1010   Возвращает true
1013 Объявляет — TMap<FString, uint64> DestLocalizationFileHashes;
1014 Вызывает GetLocalizationFileHashes(DestLocalizationTargetDirectory, DestLocalizationFileHashes)
1016 Объявляет — IFileManager& FileManager = IFileManager::Get();
1017 Объявляет — FLocFileSCCNotifies LocFileNotifies = CreateLocFileNotifies(bUseSourceControl);
1019 Объявляет — auto SourceFilenameToDestFilename = [&SourceLocalizationTargetDirectory, &DestLocalizationTargetDirectory, SourcePOFilename = SourceLocalizationTargetName + TEXT(".po"), DestPOFilename = DestLocalizationTargetName + TEXT(".po")](const FString& SourceFilename) { FString DestFilename = SourceFilename; DestFilename.ReplaceInline(*SourceLocalizationTargetDirectory, *DestLocalizationTargetDirectory); DestFilename.ReplaceInline(*SourcePOFilename, *DestPOFilename); return DestFilename; };
1027 Объявляет — auto LoadPOFile = [](const FString& POFilename, FPortableObjectFormatDOM& OutPOFile) { FString POFileData; if (!FFileHelper::LoadFileToString(POFileData, *POFilename) || !OutPOFile.FromString(POFileData)) { UE_LOGF(LogUGCLocalization, Error, "Merge failed to load '%ls'", *POFilename); return false; } return true; };
1038 Объявляет — auto SavePOFile = [&LocFileNotifies](const FString& POFilename, FPortableObjectFormatDOM& POFile) { FString POFileData; POFile.ToString(POFileData); LocFileNotifies.PreFileWrite(POFilename); if (FFileHelper::SaveStringToFile(POFileData, *POFilename, FFileHelper::EEncodingOptions::ForceUTF8)) { LocFileNotifies.PostFileWrite(POFilename); return true; } else { UE_LOGF(LogUGCLocalization, Error, "Merge failed to save '%ls'", *POFilename); return false; } };
1056 Операция — struct FPOFileToMerge { FString SourceFilename; FString DestFilename; bool bMergeFailed = false; }
1063 Вызывает LocFileNotifies.BeginParallelTasks()
1064 Операция — ON_SCOPE_EXIT { LocFileNotifies.EndParallelTasks(); // End the SCC batch }
1069 Объявляет — TArray<FPOFileToMerge> POFilesToMerge;
1070 Перебор — for (const TTuple<FString, uint64>& SourceLocalizationFileHashPair : SourceLocalizationFileHashes)
1072   Объявляет — const FString& SourceFilename = SourceLocalizationFileHashPair.Key;
1073   Объявляет — const FString DestFilename = SourceFilenameToDestFilename(SourceFilename);
1075   Если (const uint64* DestLocalizationFileHash = DestLocalizationFileHashes.Find(DestFilename))
1077     Если (SourceLocalizationFileHashPair.Value == *DestLocalizationFileHash)
1080       Вызывает UE_LOGF(LogUGCLocalization, Log, "Merge skipped '%ls' as it is identical to '%ls'", *SourceFilename, *DestFilename)
1081       Переходит к следующей итерации — continue;
1084     Если (bOnlyIfSourceFileNewer)
1086       Объявляет — const FDateTime SourceTimestamp = FileManager.GetTimeStamp(*SourceFilename);
1087       Объявляет — const FDateTime DestTimestamp = FileManager.GetTimeStamp(*DestFilename);
1088       Если (SourceTimestamp <= DestTimestamp)
1091         Вызывает UE_LOGF(LogUGCLocalization, Log, "Merge skipped '%ls' as it is older than '%ls'", *SourceFilename, *DestFilename)
1092         Переходит к следующей итерации — continue;
1096     Если (FPathViews::GetExtension(SourceFilename) == TEXTVIEW("po"))
1099       Вызывает POFilesToMerge.Add(FPOFileToMerge{ SourceFilename, DestFilename })
1102   Иначе
1105     Вызывает LocFileNotifies.PreFileWrite(DestFilename)
1106     Если (FileManager.Copy(*DestFilename, *SourceFilename) == COPY_OK)
1108       Вызывает LocFileNotifies.PostFileWrite(DestFilename)
1109       Вызывает UE_LOGF(LogUGCLocalization, Log, "Merge copied '%ls' to '%ls'", *SourceFilename, *DestFilename)
1111     Иначе
1113       Вызывает UE_LOGF(LogUGCLocalization, Error, "Merge failed to copy '%ls' to '%ls'", *SourceFilename, *DestFilename)
1114       Возвращает false
1119 Вызывает ParallelFor(TEXT("UserGeneratedContentLocalization.MergeLocalization"), POFilesToMerge.Num(), 1, [&POFilesToMerge, &LoadPOFile, &SavePOFile, MergeMode](int32 Index) { FPOFileToMerge& POFileToMerge = POFilesToMerge[Index]; FPortableObjectFormatDOM SourcePOFile; FPortableObjectFormatDOM DestPOFile; if (!LoadPOFile(POFileToMerge.SourceFilename, SourcePOFile) || !LoadPOFile(POFileToMerge.DestFilename, DestPOFile)) { POFileToMerge.bMergeFailed = true; return; } bool bModifiedDestPOFile = false; for (auto SourceEntryPairIter = SourcePOFile.GetEntriesIterator(); SourceEntryPairIter; ++SourceEntryPairIter) { const TSharedPtr<FPortableObjectEntry>& SourcePOEntry = SourceEntryPairIter->Value; if (SourcePOEntry->MsgId.IsEmpty() || SourcePOEntry->MsgStr.Num() == 0 || SourcePOEntry->MsgStr[0].IsEmpty()) { // We ignore the header entry or entries with no translation continue; } if (TSharedPtr<FPortableObjectEntry> DestPOEntry = DestPOFile.FindEntry(SourcePOEntry.ToSharedRef())) { // Replace the entry in dest? if (MergeMode == EMergeLocalizationMode::All || DestPOEntry->MsgStr.Num() == 0 || DestPOEntry->MsgStr[0].IsEmpty()) { DestPOEntry->MsgStr = SourcePOEntry->MsgStr; bModifiedDestPOFile = true; } } else { // Add a new entry to dest DestPOFile.AddEntry(MakeShared<FPortableObjectEntry>(*SourcePOEntry)); bModifiedDestPOFile = true; } } if (bModifiedDestPOFile) { if (!SavePOFile(POFileToMerge.DestFilename, DestPOFile)) { POFileToMerge.bMergeFailed = true; return; } } })
1168 Перебор — for (FPOFileToMerge& POFileToMerge : POFilesToMerge)
1170   Если (POFileToMerge.bMergeFailed)
1172     Возвращает false
1175   Вызывает UE_LOGF(LogUGCLocalization, Log, "Merge applied '%ls' to '%ls'", *POFileToMerge.SourceFilename, *POFileToMerge.DestFilename)
1178 Возвращает true
```

<a id="sym-953580"></a>

## UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0802

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1020 · function

```
UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0802(const FString& SourceFilename)
```

Лямбда AST · строки 1020–1025

```
1019 Захват лямбды — [&SourceLocalizationTargetDirectory, &DestLocalizationTargetDirectory, SourcePOFilename = SourceLocalizationTargetName + TEXT(".po"), DestPOFilename = DestLocalizationTargetName + TEXT(".po")]
1021 Объявляет — FString DestFilename = SourceFilename;
1022 Вызывает DestFilename.ReplaceInline(*SourceLocalizationTargetDirectory, *DestLocalizationTargetDirectory)
1023 Вызывает DestFilename.ReplaceInline(*SourcePOFilename, *DestPOFilename)
1024 Возвращает DestFilename
```

<a id="sym-953581"></a>

## UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0902

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1028 · function

```
UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0902(const FString& POFilename, FPortableObjectFormatDOM& OutPOFile)
```

Лямбда AST · строки 1028–1036

```
1027 Захват лямбды — []
1029 Объявляет — FString POFileData;
1030 Если (!FFileHelper::LoadFileToString(POFileData, *POFilename) || !OutPOFile.FromString(POFileData))
1032   Вызывает UE_LOGF(LogUGCLocalization, Error, "Merge failed to load '%ls'", *POFilename)
1033   Возвращает false
1035 Возвращает true
```

<a id="sym-953582"></a>

## UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0a02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1039 · function

```
UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0a02(const FString& POFilename, FPortableObjectFormatDOM& POFile)
```

Лямбда AST · строки 1039–1054

```
1038 Захват лямбды — [&LocFileNotifies]
1040 Объявляет — FString POFileData;
1041 Вызывает POFile.ToString(POFileData)
1043 Вызывает LocFileNotifies.PreFileWrite(POFilename)
1044 Если (FFileHelper::SaveStringToFile(POFileData, *POFilename, FFileHelper::EEncodingOptions::ForceUTF8))
1046   Вызывает LocFileNotifies.PostFileWrite(POFilename)
1047   Возвращает true
1049 Иначе
1051   Вызывает UE_LOGF(LogUGCLocalization, Error, "Merge failed to save '%ls'", *POFilename)
1052   Возвращает false
```

<a id="sym-953583"></a>

## UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0b02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1120 · function

```
UserGeneratedContentLocalization::MergeLocalization::__anonf9da9bdf0b02(int32 Index)
```

Лямбда AST · строки 1120–1166

```
1119 Захват лямбды — [&POFilesToMerge, &LoadPOFile, &SavePOFile, MergeMode]
1121 Объявляет — FPOFileToMerge& POFileToMerge = POFilesToMerge[Index];
1123 Объявляет — FPortableObjectFormatDOM SourcePOFile;
1124 Объявляет — FPortableObjectFormatDOM DestPOFile;
1125 Если (!LoadPOFile(POFileToMerge.SourceFilename, SourcePOFile) || !LoadPOFile(POFileToMerge.DestFilename, DestPOFile))
1127   Записывает в POFileToMerge.bMergeFailed значение true
1128   Завершает вызов без значения
1131 Объявляет — bool bModifiedDestPOFile = false;
1132 Цикл — for (auto SourceEntryPairIter = SourcePOFile.GetEntriesIterator(); SourceEntryPairIter; ++SourceEntryPairIter)
1134   Объявляет — const TSharedPtr<FPortableObjectEntry>& SourcePOEntry = SourceEntryPairIter->Value;
1135   Если (SourcePOEntry->MsgId.IsEmpty() || SourcePOEntry->MsgStr.Num() == 0 || SourcePOEntry->MsgStr[0].IsEmpty())
1138     Переходит к следующей итерации — continue;
1141   Если (TSharedPtr<FPortableObjectEntry> DestPOEntry = DestPOFile.FindEntry(SourcePOEntry.ToSharedRef()))
1144     Если (MergeMode == EMergeLocalizationMode::All || DestPOEntry->MsgStr.Num() == 0 || DestPOEntry->MsgStr[0].IsEmpty())
1146       Записывает в DestPOEntry->MsgStr значение SourcePOEntry->MsgStr
1147       Записывает в bModifiedDestPOFile значение true
1150   Иначе
1153     Вызывает DestPOFile.AddEntry(MakeShared<FPortableObjectEntry>(*SourcePOEntry))
1154     Записывает в bModifiedDestPOFile значение true
1158 Если (bModifiedDestPOFile)
1160   Если (!SavePOFile(POFileToMerge.DestFilename, DestPOFile))
1162     Записывает в POFileToMerge.bMergeFailed значение true
1163     Завершает вызов без значения
```

<a id="sym-953584"></a>

## UserGeneratedContentLocalization::CleanupLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1181 · function

```
void UserGeneratedContentLocalization::CleanupLocalization(TArrayView<const TSharedRef<IPlugin>> PluginsToClean,const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor,const bool bSilent)
```

Передаёт управление CleanupLocalization с аргументами PluginsToClean, {}, DefaultDescriptor, bSilent. Сам вызов записан как отдельная инструкция.

AST · строки 1181–1184

```
1183 Вызывает CleanupLocalization(PluginsToClean, {}, DefaultDescriptor, bSilent)
```

<a id="sym-953585"></a>

## UserGeneratedContentLocalization::CleanupLocalization

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1186 · function

```
void UserGeneratedContentLocalization::CleanupLocalization(TArrayView<const TSharedRef<IPlugin>> PluginsToClean,TArrayView<const TSharedRef<IPlugin>> PluginsToRemove,const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor,const bool bSilent)
```

AST с фрагментами · строки 1186–1310

```
1189 Объявляет — TArray<FString> CulturesToGenerate = DefaultDescriptor.CulturesToGenerate;
1190 Если (!DefaultDescriptor.NativeCulture.IsEmpty())
1192   Вызывает CulturesToGenerate.AddUnique(DefaultDescriptor.NativeCulture)
1196 Объявляет — TArray<FString> LocalizationFilesToCleanup;
1197 Объявляет — auto ComputeLocalizationFilesToCleanup = [&LocalizationFilesToCleanup, &CulturesToGenerate](TArrayView<const TSharedRef<IPlugin>> Plugins, bool bRemoveAll) { for (const TSharedRef<IPlugin>& Plugin : Plugins) { const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin); const FString PluginLocalizationTargetDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir()); // Find any leftover PO files to cleanup const FString PluginPOFilename = PluginLocalizationTargetName + TEXT(".po"); IFileManager::Get().IterateDirectory(*PluginLocalizationTargetDirectory, [bRemoveAll, &LocalizationFilesToCleanup, &PluginPOFilename, &CulturesToGenerate](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { // Note: This looks for PO files rather than the folders, as the folders may just be empty vestiges from a P4 sync without rmdir set const FString PluginPOFile = FilenameOrDirectory / PluginPOFilename; if (FPaths::FileExists(PluginPOFile)) { const FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory); const FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder); if (bRemoveAll || !CulturesToGenerate.Contains(CanonicalName)) { LocalizationFilesToCleanup.Add(PluginPOFile); } } } return true; }); // If we aren't exporting any cultures, then also cleanup any existing descriptor file if (bRemoveAll || CulturesToGenerate.Num() == 0) { const FString PluginUGCLocFilename = GetLocalizationTargetUGCLocFile(PluginLocalizationTargetName, PluginLocalizationTargetDirectory); if (FPaths::FileExists(PluginUGCLocFilename)) { LocalizationFilesToCleanup.Add(PluginUGCLocFilename); } } } };
1236 Вызывает ComputeLocalizationFilesToCleanup(PluginsToClean, /*bRemoveAll*/false)
1237 Вызывает ComputeLocalizationFilesToCleanup(PluginsToRemove, /*bRemoveAll*/true)
1240 Если (LocalizationFilesToCleanup.Num() > 0)
1242   Объявляет — auto GetCleanupLocalizationMessage = [&LocalizationFilesToCleanup]() { FTextBuilder CleanupLocalizationMessageBuilder; CleanupLocalizationMessageBuilder.AppendLine(LOCTEXT("CleanupLocalization.Message", "Would you like to cleanup the following localization data?")); for (const FString& LeftoverPOFile : LocalizationFilesToCleanup) { CleanupLocalizationMessageBuilder.AppendLineFormat(LOCTEXT("CleanupLocalization.MessageLine", "    \u2022 {0}"), FText::AsCultureInvariant(LeftoverPOFile)); } return CleanupLocalizationMessageBuilder.ToText(); };
1253   Если (bSilent || FMessageDialog::Open(EAppMsgType::YesNo, GetCleanupLocalizationMessage(), LOCTEXT("CleanupLocalization.Title", "Cleanup localization data?")) == EAppReturnType::Yes)
1256     Если (USourceControlHelpers::IsEnabled())
1258       Вызывает USourceControlHelpers::MarkFilesForDelete(LocalizationFilesToCleanup)
1260     Иначе
1262       Перебор — for (const FString& LocalizationFileToCleanup : LocalizationFilesToCleanup)
1264         Вызывает IFileManager::Get().Delete(*LocalizationFileToCleanup)
1269     Перебор — for (const FString& LocalizationFileToCleanup : LocalizationFilesToCleanup)
1271       Объявляет — const FString LocalizationPathToCleanup = FPaths::GetPath(LocalizationFileToCleanup);
1272       Вызывает IFileManager::Get().DeleteDirectory(*LocalizationPathToCleanup)
1276     Объявляет — auto RemovePluginLocalizationReferences = [](TArrayView<const TSharedRef<IPlugin>> Plugins) { FLocFileSCCNotifies LocFileNotifies = CreateLocFileNotifies(); LocFileNotifies.BeginParallelTasks(); // Batch the below SCC operations ON_SCOPE_EXIT { LocFileNotifies.EndParallelTasks(); // End the SCC batch }; for (const TSharedRef<IPlugin>& Plugin : Plugins) { const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin); FPluginDescriptor PluginDescriptor = Plugin->GetDescriptor(); if (PluginDescriptor.LocalizationTargets.RemoveAll([&PluginLocalizationTargetName](const FLocalizationTargetDescriptor& LocalizationTargetDescriptor) { return LocalizationTargetDescriptor.Name == PluginLocalizationTargetName; }) > 0) { FText DescriptorUpdateFailureReason; LocFileNotifies.PreFileWrite(Plugin->GetDescriptorFileName()); if (Plugin->UpdateDescriptor(PluginDescriptor, DescriptorUpdateFailureReason)) { LocFileNotifies.PostFileWrite(Plugin->GetDescriptorFileName()); } } } };
1302     Если (CulturesToGenerate.Num() == 0)
1305       Вызывает RemovePluginLocalizationReferences(PluginsToClean)
1307     Вызывает RemovePluginLocalizationReferences(PluginsToRemove)
```

<a id="sym-953586"></a>

## UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0c02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1198 · function

```
UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0c02(TArrayView<const TSharedRef<IPlugin>> Plugins, bool bRemoveAll)
```

Лямбда AST · строки 1198–1235

```
1197 Захват лямбды — [&LocalizationFilesToCleanup, &CulturesToGenerate]
1199 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1201   Объявляет — const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin);
1202   Объявляет — const FString PluginLocalizationTargetDirectory = GetLocalizationTargetDirectory(PluginLocalizationTargetName, Plugin->GetContentDir());
1205   Объявляет — const FString PluginPOFilename = PluginLocalizationTargetName + TEXT(".po");
1206   Вызывает IFileManager::Get().IterateDirectory(*PluginLocalizationTargetDirectory, [bRemoveAll, &LocalizationFilesToCleanup, &PluginPOFilename, &CulturesToGenerate](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { // Note: This looks for PO files rather than the folders, as the folders may just be empty vestiges from a P4 sync without rmdir set const FString PluginPOFile = FilenameOrDirectory / PluginPOFilename; if (FPaths::FileExists(PluginPOFile)) { const FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory); const FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder); if (bRemoveAll || !CulturesToGenerate.Contains(CanonicalName)) { LocalizationFilesToCleanup.Add(PluginPOFile); } } } return true; })
1226   Если (bRemoveAll || CulturesToGenerate.Num() == 0)
1228     Объявляет — const FString PluginUGCLocFilename = GetLocalizationTargetUGCLocFile(PluginLocalizationTargetName, PluginLocalizationTargetDirectory);
1229     Если (FPaths::FileExists(PluginUGCLocFilename))
1231       Вызывает LocalizationFilesToCleanup.Add(PluginUGCLocFilename)
```

<a id="sym-953587"></a>

## UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0c02::__anonf9da9bdf0d02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1207 · function

```
bool UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0c02::__anonf9da9bdf0d02(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1207–1223

```
1206 Захват лямбды — [bRemoveAll, &LocalizationFilesToCleanup, &PluginPOFilename, &CulturesToGenerate]
1208 Если (bIsDirectory)
1211   Объявляет — const FString PluginPOFile = FilenameOrDirectory / PluginPOFilename;
1212   Если (FPaths::FileExists(PluginPOFile))
1214     Объявляет — const FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory);
1215     Объявляет — const FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder);
1216     Если (bRemoveAll || !CulturesToGenerate.Contains(CanonicalName))
1218       Вызывает LocalizationFilesToCleanup.Add(PluginPOFile)
1222 Возвращает true
```

<a id="sym-953588"></a>

## UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0e02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1243 · function

```
UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0e02()
```

Лямбда AST · строки 1243–1251

```
1242 Захват лямбды — [&LocalizationFilesToCleanup]
1244 Объявляет — FTextBuilder CleanupLocalizationMessageBuilder;
1245 Вызывает CleanupLocalizationMessageBuilder.AppendLine(LOCTEXT("CleanupLocalization.Message", "Would you like to cleanup the following localization data?"))
1246 Перебор — for (const FString& LeftoverPOFile : LocalizationFilesToCleanup)
1248   Вызывает CleanupLocalizationMessageBuilder.AppendLineFormat(LOCTEXT("CleanupLocalization.MessageLine", "    \u2022 {0}"), FText::AsCultureInvariant(LeftoverPOFile))
1250 Возвращает CleanupLocalizationMessageBuilder.ToText()
```

<a id="sym-953589"></a>

## UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0f02

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1277 · function

```
UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0f02(TArrayView<const TSharedRef<IPlugin>> Plugins)
```

Лямбда AST с фрагментами · строки 1277–1301

```
1276 Захват лямбды — []
1278 Объявляет — FLocFileSCCNotifies LocFileNotifies = CreateLocFileNotifies();
1280 Вызывает LocFileNotifies.BeginParallelTasks()
1281 Операция — ON_SCOPE_EXIT { LocFileNotifies.EndParallelTasks(); // End the SCC batch }
1286 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
1288   Объявляет — const FString PluginLocalizationTargetName = GetLocalizationTargetName(Plugin);
1290   Объявляет — FPluginDescriptor PluginDescriptor = Plugin->GetDescriptor();
1291   Если (PluginDescriptor.LocalizationTargets.RemoveAll([&PluginLocalizationTargetName](const FLocalizationTargetDescriptor& LocalizationTargetDescriptor) { return LocalizationTargetDescriptor.Name == PluginLocalizationTargetName; }) > 0)
1293     Объявляет — FText DescriptorUpdateFailureReason;
1294     Вызывает LocFileNotifies.PreFileWrite(Plugin->GetDescriptorFileName())
1295     Если (Plugin->UpdateDescriptor(PluginDescriptor, DescriptorUpdateFailureReason))
1297       Вызывает LocFileNotifies.PostFileWrite(Plugin->GetDescriptorFileName())
```

<a id="sym-953590"></a>

## UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0f02::__anonf9da9bdf1002

Source/Developer/Localization/Private/UserGeneratedContentLocalization.cpp, строка 1291 · function

```
UserGeneratedContentLocalization::CleanupLocalization::__anonf9da9bdf0f02::__anonf9da9bdf1002(const FLocalizationTargetDescriptor& LocalizationTargetDescriptor)
```

Лямбда AST · строки 1291–1291

```
1291 Захват лямбды — [&PluginLocalizationTargetName]
1291 Возвращает LocalizationTargetDescriptor.Name == PluginLocalizationTargetName
```

<a id="sym-953591"></a>

## ENUM_CLASS_FLAGS

Source/Developer/Localization/Public/LocTextHelper.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(ELocTextHelperLoadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-953592"></a>

## ILocFileNotifies::~ILocFileNotifies

Source/Developer/Localization/Public/LocTextHelper.h, строка 71 · prototype

```
ILocFileNotifies::~ILocFileNotifies()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-953593"></a>

## ILocFileNotifies::BeginParallelTasks

Source/Developer/Localization/Public/LocTextHelper.h, строка 74 · prototype

```
void ILocFileNotifies::BeginParallelTasks()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953594"></a>

## ILocFileNotifies::EndParallelTasks

Source/Developer/Localization/Public/LocTextHelper.h, строка 77 · prototype

```
void ILocFileNotifies::EndParallelTasks()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953595"></a>

## ILocFileNotifies::PreFileRead

Source/Developer/Localization/Public/LocTextHelper.h, строка 80 · prototype

```
void ILocFileNotifies::PreFileRead(const FString & InFilename)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953596"></a>

## ILocFileNotifies::PostFileRead

Source/Developer/Localization/Public/LocTextHelper.h, строка 83 · prototype

```
void ILocFileNotifies::PostFileRead(const FString & InFilename)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953597"></a>

## ILocFileNotifies::PreFileWrite

Source/Developer/Localization/Public/LocTextHelper.h, строка 86 · prototype

```
void ILocFileNotifies::PreFileWrite(const FString & InFilename)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953598"></a>

## ILocFileNotifies::PostFileWrite

Source/Developer/Localization/Public/LocTextHelper.h, строка 89 · prototype

```
void ILocFileNotifies::PostFileWrite(const FString & InFilename)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953599"></a>

## FLocTextPlatformSplitUtils::ShouldSplitPlatformData

Source/Developer/Localization/Public/LocTextHelper.h, строка 98 · prototype

```
UE_API bool FLocTextPlatformSplitUtils::ShouldSplitPlatformData(const ELocTextPlatformSplitMode & InSplitMode)
```

[Разбор связанной реализации](symbols-0954.md#sym-953170)

Комментарий исходника

```
True if the given split mode is actually splitting localization data
```

<a id="sym-953600"></a>

## FLocTextPlatformSplitUtils::GetPlatformsToSplit

Source/Developer/Localization/Public/LocTextHelper.h, строка 101 · prototype

```
UE_API const TArray<FString> & FLocTextPlatformSplitUtils::GetPlatformsToSplit(const ELocTextPlatformSplitMode & InSplitMode)
```

[Разбор связанной реализации](symbols-0954.md#sym-953171)

Комментарий исходника

```
Get the platforms names that should be split, based on the given split mode
```

<a id="sym-953601"></a>

## FLocTextConflicts::FConflict::FConflict

Source/Developer/Localization/Public/LocTextHelper.h, строка 121 · function

```
FLocTextConflicts::FConflict::FConflict(FLocKey InNamespace,FLocKey InKey,TSharedPtr<FLocMetadataObject> InKeyMetadataObj)
```

AST · строки 121–126

```
122 Инициализирует — : Namespace(MoveTemp(InNamespace)) , Key(MoveTemp(InKey)) , KeyMetadataObj(MoveTemp(InKeyMetadataObj))
125 Пустое тело функции.
```

<a id="sym-953602"></a>

## FLocTextConflicts::FConflict::Add

Source/Developer/Localization/Public/LocTextHelper.h, строка 128 · function

```
void FLocTextConflicts::FConflict::Add(const FLocItem & Source,const FString & SourceLocation)
```

Передаёт управление EntriesBySourceLocation.AddUnique с аргументами SourceLocation, Source. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает EntriesBySourceLocation.AddUnique(SourceLocation, Source)
```

<a id="sym-953603"></a>

## FLocTextConflicts::FLocTextConflicts

Source/Developer/Localization/Public/LocTextHelper.h, строка 143 · function

```
FLocTextConflicts::FLocTextConflicts()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-953604"></a>

## FLocTextConflicts::AddConflict

Source/Developer/Localization/Public/LocTextHelper.h, строка 154 · prototype

```
UE_API void FLocTextConflicts::AddConflict(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadata,const FLocItem & InSource,const FString & InSourceLocation)
```

[Разбор связанной реализации](symbols-0954.md#sym-953174)

Комментарий исходника

```
Add a new conflict entry.

@param InNamespace			The namespace of the entry.
@param InKey					The key/identifier of the entry.
@param InKeyMetadata			Entry Metadata keys.
@param InSource				The source info for the conflict.
@param InSourceLocation		The source location of the conflict.
```

<a id="sym-953605"></a>

## FLocTextConflicts::GetConflictReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 159 · prototype

```
UE_API FString FLocTextConflicts::GetConflictReport() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953176)

Комментарий исходника

```
Convert the conflicts to a string format that can be easily saved as a .txt report summary.
```

<a id="sym-953606"></a>

## FLocTextConflicts::GetConflictReportAsCSV

Source/Developer/Localization/Public/LocTextHelper.h, строка 163 · prototype

```
UE_API FString FLocTextConflicts::GetConflictReportAsCSV() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953177)

Комментарий исходника

```
Convert the conflicts to a string format that can be easily saved as a .csv report summary.
```

<a id="sym-953607"></a>

## FLocTextConflicts::FLocTextConflicts

Source/Developer/Localization/Public/LocTextHelper.h, строка 166 · prototype

```
FLocTextConflicts::FLocTextConflicts(const FLocTextConflicts &)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-953608"></a>

## FLocTextConflicts::operator =

Source/Developer/Localization/Public/LocTextHelper.h, строка 167 · prototype

```
FLocTextConflicts & FLocTextConflicts::operator =(const FLocTextConflicts &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-953609"></a>

## FLocTextConflicts::FindEntryByKey

Source/Developer/Localization/Public/LocTextHelper.h, строка 178 · prototype

```
UE_API TSharedPtr<FConflict> FLocTextConflicts::FindEntryByKey(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadata) const
```

Комментарий исходника

```
Find an existing conflict entry.

@param InNamespace			The namespace of the entry.
@param InKey					The key/identifier of the entry.
@param InKeyMetadata			Entry Metadata keys.

@return The entry, or null if there is no current entry for the given key.
```

<a id="sym-953610"></a>

## FLocTextWordCounts::FRowData::FRowData

Source/Developer/Localization/Public/LocTextHelper.h, строка 197 · function

```
FLocTextWordCounts::FRowData::FRowData()
```

AST · строки 197–202

```
198 Инициализирует — : Timestamp() , SourceWordCount(0) , PerCultureWordCounts()
201 Пустое тело функции.
```

<a id="sym-953611"></a>

## FLocTextWordCounts::FRowData::ResetWordCounts

Source/Developer/Localization/Public/LocTextHelper.h, строка 204 · prototype

```
void FLocTextWordCounts::FRowData::ResetWordCounts()
```

[Разбор связанной реализации](symbols-0954.md#sym-953178)

<a id="sym-953612"></a>

## FLocTextWordCounts::FRowData::IdenticalWordCounts

Source/Developer/Localization/Public/LocTextHelper.h, строка 206 · prototype

```
bool FLocTextWordCounts::FRowData::IdenticalWordCounts(const FRowData & InOther) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953179)

<a id="sym-953613"></a>

## FLocTextWordCounts::AddRow

Source/Developer/Localization/Public/LocTextHelper.h, строка 216 · prototype

```
UE_API FRowData & FLocTextWordCounts::AddRow(int32 * OutIndex=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953180)

Комментарий исходника

```
Add a new row and get its data.

@param OutIndex				Optional value to fill with the index of the new row.

@return The row data.
```

<a id="sym-953614"></a>

## FLocTextWordCounts::GetRow

Source/Developer/Localization/Public/LocTextHelper.h, строка 225 · prototype

```
UE_API FRowData * FLocTextWordCounts::GetRow(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0954.md#sym-953181)

Комментарий исходника

```
Get the data for a row from its index.

@param InIndex				Index of the row to find.

@return The row data, or null if no row exists with that index.
```

<a id="sym-953615"></a>

## FLocTextWordCounts::GetRow

Source/Developer/Localization/Public/LocTextHelper.h, строка 226 · prototype

```
UE_API const FRowData * FLocTextWordCounts::GetRow(const int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-953616"></a>

## FLocTextWordCounts::GetRowCount

Source/Developer/Localization/Public/LocTextHelper.h, строка 231 · prototype

```
UE_API int32 FLocTextWordCounts::GetRowCount() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953183)

Комментарий исходника

```
@return The number of rows in this report.
```

<a id="sym-953617"></a>

## FLocTextWordCounts::TrimReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 236 · prototype

```
UE_API void FLocTextWordCounts::TrimReport()
```

[Разбор связанной реализации](symbols-0954.md#sym-953184)

Комментарий исходника

```
Trim entries from the report for the cases where the word counts haven't changed between consecutive rows (as ordered by date).
```

<a id="sym-953618"></a>

## FLocTextWordCounts::FromCSV

Source/Developer/Localization/Public/LocTextHelper.h, строка 246 · prototype

```
UE_API bool FLocTextWordCounts::FromCSV(const FString & InCSVString,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953185)

Комментарий исходника

```
Populate this word count report from a CSV string (clears any existing data).

@param InCSVString			String containing the CSV data to import.
@param OutError				Optional text to be filled when an error occurs.

@return True if the CSV string was imported, false otherwise.
```

<a id="sym-953619"></a>

## FLocTextWordCounts::ToCSV

Source/Developer/Localization/Public/LocTextHelper.h, строка 253 · prototype

```
UE_API FString FLocTextWordCounts::ToCSV()
```

[Разбор связанной реализации](symbols-0954.md#sym-953186)

Комментарий исходника

```
Write this word count report to a CSV string.

@return A string containing this report in CSV format.
```

<a id="sym-953620"></a>

## FLocTextWordCounts::SortRowsByDate

Source/Developer/Localization/Public/LocTextHelper.h, строка 259 · prototype

```
void FLocTextWordCounts::SortRowsByDate()
```

[Разбор связанной реализации](symbols-0954.md#sym-953187)

Комментарий исходника

```
Sort all the rows by descending date.
```

<a id="sym-953621"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Public/LocTextHelper.h, строка 284 · prototype

```
UE_API FLocTextHelper::FLocTextHelper(FString InTargetName,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode=ELocTextPlatformSplitMode::None)
```

[Разбор связанной реализации](symbols-0954.md#sym-953189)

Комментарий исходника

```
Construct an empty helper.
@note This kind of helper is only suitable for dealing with manifests, *not* archives.

@param InLocFileNotifies		Interface for allowing source control integration (may be null).
@param InTargetName			The name of the target we're working with (eg, Game).
@param InPlatformSplitMode	Should we split localization data per-platform?
```

<a id="sym-953622"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Public/LocTextHelper.h, строка 298 · prototype

```
UE_API FLocTextHelper::FLocTextHelper(FString InTargetPath,FString InManifestName,FString InArchiveName,FString InNativeCulture,TArray<FString> InForeignCultures,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode=ELocTextPlatformSplitMode::None)
```

[Разбор связанной реализации](symbols-0954.md#sym-953190)

Комментарий исходника

```
Construct a helper for the given target information.
@note Nothing is loaded or created at this point.

@param InTargetPath			Path to the localization target (the root of this path should contain the manifest, and the archives should be under culture code directories).
@param InManifestName		Name given to the manifest file for this target (eg, Game.manifest).
@param InArchiveName			Name given to the archive files for this target (eg, Game.archive).
@param InNativeCulture		Culture code of the native culture (eg, en), or an empty string if the native culture is unknown.
@param InForeignCultures		Array of culture codes for the foreign cultures (the native culture will be removed from this array if present).
@param InLocFileNotifies		Interface for allowing source control integration (may be null).
@param InPlatformSplitMode	Should we split localization data per-platform?
```

<a id="sym-953623"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Public/LocTextHelper.h, строка 312 · prototype

```
UE_API FLocTextHelper::FLocTextHelper(TSharedPtr<FInternationalizationManifest> InLoadedManifest,FString InTargetName,FString InTargetPath,FString InNativeCulture,TArray<FString> InForeignCultures,TSharedPtr<ILocFileNotifies> InLocFileNotifies,const ELocTextPlatformSplitMode InPlatformSplitMode=ELocTextPlatformSplitMode::None)
```

[Разбор связанной реализации](symbols-0954.md#sym-953191)

Комментарий исходника

```
Initialize helper with already loaded manifest.
@note Suitable for dealing with in-memory manifest (but not limited to).

@param InLoadedManifest		A pre-loaded manifest for intrusive LocTextHelper initialization.
@param InTargetName			The name of the loc target. Used to infer ManifestName and ArchiveName.
@param InTargetPath			Path to the localization target the pre-loaded manifest refers or should be saved to.
@param InNativeCulture		Culture code of the native culture (eg, en), or an empty string if the native culture is unknown.
@param InForeignCultures		Array of culture codes for the foreign cultures (the native culture will be removed from this array if present).
@param InLocFileNotifies		Interface for allowing source control integration (may be null).
@param InPlatformSplitMode	Should we split localization data per-platform?
```

<a id="sym-953624"></a>

## FLocTextHelper::ShouldSplitPlatformData

Source/Developer/Localization/Public/LocTextHelper.h, строка 317 · prototype

```
UE_API bool FLocTextHelper::ShouldSplitPlatformData() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953192)

Комментарий исходника

```
Are we splitting localization data per-platform?
```

<a id="sym-953625"></a>

## FLocTextHelper::GetPlatformSplitMode

Source/Developer/Localization/Public/LocTextHelper.h, строка 322 · prototype

```
UE_API ELocTextPlatformSplitMode FLocTextHelper::GetPlatformSplitMode() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953193)

Комментарий исходника

```
How are we splitting localization data per-platform?
```

<a id="sym-953626"></a>

## FLocTextHelper::GetPlatformsToSplit

Source/Developer/Localization/Public/LocTextHelper.h, строка 327 · prototype

```
UE_API const TArray<FString> & FLocTextHelper::GetPlatformsToSplit() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953194)

Комментарий исходника

```
Get the platforms names that should be split, based on the active split mode.
```

<a id="sym-953627"></a>

## FLocTextHelper::GetTargetName

Source/Developer/Localization/Public/LocTextHelper.h, строка 332 · prototype

```
UE_API const FString & FLocTextHelper::GetTargetName() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953195)

Комментарий исходника

```
@return The name of the target we're working with.
```

<a id="sym-953628"></a>

## FLocTextHelper::GetTargetPath

Source/Developer/Localization/Public/LocTextHelper.h, строка 337 · prototype

```
UE_API const FString & FLocTextHelper::GetTargetPath() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953196)

Комментарий исходника

```
@return The path to the localization target (the root of this path should contain the manifest, and the archives should be under culture code directories).
```

<a id="sym-953629"></a>

## FLocTextHelper::GetLocFileNotifies

Source/Developer/Localization/Public/LocTextHelper.h, строка 342 · prototype

```
UE_API TSharedPtr<ILocFileNotifies> FLocTextHelper::GetLocFileNotifies() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953197)

Комментарий исходника

```
@return The interface that allows source control integration (may be null).
```

<a id="sym-953630"></a>

## FLocTextHelper::SetCopyrightNotice

Source/Developer/Localization/Public/LocTextHelper.h, строка 347 · prototype

```
UE_API void FLocTextHelper::SetCopyrightNotice(const FString & InCopyrightNotice)
```

[Разбор связанной реализации](symbols-0954.md#sym-953198)

Комментарий исходника

```
Set the optional copyright notice to insert into files that support it.
```

<a id="sym-953631"></a>

## FLocTextHelper::GetCopyrightNotice

Source/Developer/Localization/Public/LocTextHelper.h, строка 352 · prototype

```
UE_API const FString & FLocTextHelper::GetCopyrightNotice() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953199)

Комментарий исходника

```
@return Get the optional copyright notice to insert into files that support it.
```

<a id="sym-953632"></a>

## FLocTextHelper::GetNativeCulture

Source/Developer/Localization/Public/LocTextHelper.h, строка 357 · prototype

```
UE_API const FString & FLocTextHelper::GetNativeCulture() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953200)

Комментарий исходника

```
@return Get the culture code of the native culture (eg, en), or an empty string if the native culture is unknown.
```

<a id="sym-953633"></a>

## FLocTextHelper::GetForeignCultures

Source/Developer/Localization/Public/LocTextHelper.h, строка 362 · prototype

```
UE_API const TArray<FString> & FLocTextHelper::GetForeignCultures() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953201)

Комментарий исходника

```
@return Get an array of culture codes for the foreign cultures (does not include the native culture).
```

<a id="sym-953634"></a>

## FLocTextHelper::GetAllCultures

Source/Developer/Localization/Public/LocTextHelper.h, строка 367 · prototype

```
UE_API TArray<FString> FLocTextHelper::GetAllCultures(const bool bSingleCultureMode=false) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953202)

Комментарий исходника

```
@return Get an array of culture codes for all the cultures (native and foreign).
```

<a id="sym-953635"></a>

## FLocTextHelper::HasManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 372 · prototype

```
UE_API bool FLocTextHelper::HasManifest() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953203)

Комментарий исходника

```
Check to see whether we've loaded the manifest.
```

<a id="sym-953636"></a>

## FLocTextHelper::LoadManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 382 · prototype

```
UE_API bool FLocTextHelper::LoadManifest(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953204)

Комментарий исходника

```
Attempt to load (or create) the manifest file.

@param InLoadFlags			Flags controlling whether we should load or create the manifest file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953637"></a>

## FLocTextHelper::LoadManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 393 · prototype

```
UE_API bool FLocTextHelper::LoadManifest(const FString & InManifestFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953205)

Комментарий исходника

```
Attempt to load (or create) the manifest file from the given file path.

@param InManifestFilePath	Full file path to load the manifest from.
@param InLoadFlags			Flags controlling whether we should load or create the manifest file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953638"></a>

## FLocTextHelper::SaveManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 402 · prototype

```
UE_API bool FLocTextHelper::SaveManifest(FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953206)

Комментарий исходника

```
Attempt to save the manifest file.

@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953639"></a>

## FLocTextHelper::SaveManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 412 · prototype

```
UE_API bool FLocTextHelper::SaveManifest(const FString & InManifestFilePath,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953207)

Комментарий исходника

```
Attempt to save the manifest file to the given file path.

@param InManifestFilePath	Full file path to save the manifest to.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953640"></a>

## FLocTextHelper::TrimManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 417 · prototype

```
UE_API void FLocTextHelper::TrimManifest()
```

[Разбор связанной реализации](symbols-0954.md#sym-953208)

Комментарий исходника

```
Trim the currently loaded manifest by remove all dependency entries from it.
```

<a id="sym-953641"></a>

## FLocTextHelper::SortManifest

Source/Developer/Localization/Public/LocTextHelper.h, строка 422 · prototype

```
UE_API void FLocTextHelper::SortManifest()
```

[Разбор связанной реализации](symbols-0954.md#sym-953209)

Комментарий исходника

```
Sort the currently loaded manifest into a deterministic order (as if it had been serialized and then deserialized from JSON).
```

<a id="sym-953642"></a>

## FLocTextHelper::HasNativeArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 427 · prototype

```
UE_API bool FLocTextHelper::HasNativeArchive() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953210)

Комментарий исходника

```
Check to see whether we've loaded the native archive.
```

<a id="sym-953643"></a>

## FLocTextHelper::LoadNativeArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 439 · prototype

```
UE_API bool FLocTextHelper::LoadNativeArchive(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953211)

Комментарий исходника

```
Attempt to load (or create) the native archive file.
@note This requires that the native culture was set during construction.
@note The manifest must have been loaded prior to loading archives.

@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953644"></a>

## FLocTextHelper::LoadNativeArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 452 · prototype

```
UE_API bool FLocTextHelper::LoadNativeArchive(const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953212)

Комментарий исходника

```
Attempt to load (or create) the native archive file from the given file path.
@note This requires that the native culture was set during construction.
@note The manifest must have been loaded prior to loading archives.

@param InArchiveFilePath		Full file path to read the archive from.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953645"></a>

## FLocTextHelper::SaveNativeArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 461 · prototype

```
UE_API bool FLocTextHelper::SaveNativeArchive(FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953213)

Комментарий исходника

```
Attempt to save the native archive file.

@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953646"></a>

## FLocTextHelper::SaveNativeArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 471 · prototype

```
UE_API bool FLocTextHelper::SaveNativeArchive(const FString & InArchiveFilePath,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953214)

Комментарий исходника

```
Attempt to save the native archive file to the given file path.

@param InArchiveFilePath		Full file path to write the archive as.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953647"></a>

## FLocTextHelper::HasForeignArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 477 · prototype

```
UE_API bool FLocTextHelper::HasForeignArchive(const FString & InCulture) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953215)

Комментарий исходника

```
Check to see whether we've loaded the given foreign archive.
@note This requires that the given culture is in the list of foreign cultures set during construction.
```

<a id="sym-953648"></a>

## FLocTextHelper::LoadForeignArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 490 · prototype

```
UE_API bool FLocTextHelper::LoadForeignArchive(const FString & InCulture,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953216)

Комментарий исходника

```
Attempt to load (or create) a foreign archive file.
@note This requires that the given culture is in the list of foreign cultures set during construction.
@note The manifest and native archive (if set) must have been loaded prior to loading foreign archives.

@param InCulture				Culture code of the archive to load.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953649"></a>

## FLocTextHelper::LoadForeignArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 504 · prototype

```
UE_API bool FLocTextHelper::LoadForeignArchive(const FString & InCulture,const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953217)

Комментарий исходника

```
Attempt to load (or create) a foreign archive file from the given file path.
@note This requires that the given culture is in the list of foreign cultures set during construction.
@note The manifest and native archive (if set) must have been loaded prior to loading foreign archives.

@param InCulture				Culture code of the archive to load.
@param InArchiveFilePath		Full file path to load the archive from.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953650"></a>

## FLocTextHelper::SaveForeignArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 515 · prototype

```
UE_API bool FLocTextHelper::SaveForeignArchive(const FString & InCulture,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953218)

Комментарий исходника

```
Attempt to save a foreign archive file.
@note This requires that the given culture is in the list of foreign cultures set during construction.

@param InCulture				Culture code of the archive to load.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953651"></a>

## FLocTextHelper::SaveForeignArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 527 · prototype

```
UE_API bool FLocTextHelper::SaveForeignArchive(const FString & InCulture,const FString & InArchiveFilePath,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953219)

Комментарий исходника

```
Attempt to save a foreign archive file to the given file path.
@note This requires that the given culture is in the list of foreign cultures set during construction.

@param InCulture				Culture code of the archive to load.
@param InArchiveFilePath		Full file path to write the archive as.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953652"></a>

## FLocTextHelper::HasArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 532 · prototype

```
UE_API bool FLocTextHelper::HasArchive(const FString & InCulture) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953220)

Комментарий исходника

```
Check to see whether we've loaded the given archive (native or foreign).
```

<a id="sym-953653"></a>

## FLocTextHelper::LoadArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 545 · prototype

```
UE_API bool FLocTextHelper::LoadArchive(const FString & InCulture,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953221)

Комментарий исходника

```
Attempt to load (or create) an archive file (native or foreign).
@note This requires that the given culture is in the native culture, or in the list of foreign cultures set during construction.
@note The manifest and native archive (if set) must have been loaded prior to loading foreign archives.

@param InCulture				Culture code of the archive to load.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953654"></a>

## FLocTextHelper::LoadArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 559 · prototype

```
UE_API bool FLocTextHelper::LoadArchive(const FString & InCulture,const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953222)

Комментарий исходника

```
Attempt to load (or create) an foreign file (native or foreign) from the given file path.
@note This requires that the given culture is is in the native culture, or in the list of foreign cultures set during construction.
@note The manifest and native archive (if set) must have been loaded prior to loading foreign archives.

@param InCulture				Culture code of the archive to load.
@param InArchiveFilePath		Full file path to load the archive from.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was loaded (or created), false otherwise.
```

<a id="sym-953655"></a>

## FLocTextHelper::SaveArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 570 · prototype

```
UE_API bool FLocTextHelper::SaveArchive(const FString & InCulture,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953223)

Комментарий исходника

```
Attempt to save an archive file (native or foreign).
@note This requires that the given culture is is in the native culture, or in the list of foreign cultures set during construction.

@param InCulture				Culture code of the archive to load.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953656"></a>

## FLocTextHelper::SaveArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 582 · prototype

```
UE_API bool FLocTextHelper::SaveArchive(const FString & InCulture,const FString & InArchiveFilePath,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953224)

Комментарий исходника

```
Attempt to save an archive file (native or foreign) to the given file path.
@note This requires that the given culture is is in the native culture, or in the list of foreign cultures set during construction.

@param InCulture				Culture code of the archive to load.
@param InArchiveFilePath		Full file path to write the archive as.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953657"></a>

## FLocTextHelper::LoadAllArchives

Source/Developer/Localization/Public/LocTextHelper.h, строка 593 · prototype

```
UE_API bool FLocTextHelper::LoadAllArchives(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953225)

Комментарий исходника

```
Attempt to load (or create) all archive files.
@note The manifest must have been loaded prior to loading archives.

@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return True if the files were loaded (or created), false otherwise.
```

<a id="sym-953658"></a>

## FLocTextHelper::SaveAllArchives

Source/Developer/Localization/Public/LocTextHelper.h, строка 602 · prototype

```
UE_API bool FLocTextHelper::SaveAllArchives(FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953226)

Комментарий исходника

```
Attempt to save all (native and foreign) archive files.

@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953659"></a>

## FLocTextHelper::TrimArchive

Source/Developer/Localization/Public/LocTextHelper.h, строка 609 · prototype

```
UE_API void FLocTextHelper::TrimArchive(const FString & InCulture)
```

[Разбор связанной реализации](symbols-0954.md#sym-953227)

Комментарий исходника

```
Trim the given archive by remove any entries that no longer exist in the manifest.

@param InCulture				Culture code of the archive to load.
```

<a id="sym-953660"></a>

## FLocTextHelper::LoadAll

Source/Developer/Localization/Public/LocTextHelper.h, строка 619 · prototype

```
UE_API bool FLocTextHelper::LoadAll(const ELocTextHelperLoadFlags InLoadFlags,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953229)

Комментарий исходника

```
Attempt to load (or create) the manifest and all archive files specified during construction.

@param InLoadFlags			Flags controlling whether we should load or create the files.
@param OutError				Optional text to be filled when an error occurs.

@return True if all files were loaded (or created), false otherwise.
```

<a id="sym-953661"></a>

## FLocTextHelper::SaveAll

Source/Developer/Localization/Public/LocTextHelper.h, строка 628 · prototype

```
UE_API bool FLocTextHelper::SaveAll(FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953230)

Комментарий исходника

```
Attempt to save the manifest and all archive files specified during construction.

@param OutError				Optional text to be filled when an error occurs.

@return True if all files were saved, false otherwise.
```

<a id="sym-953662"></a>

## FLocTextHelper::AddDependency

Source/Developer/Localization/Public/LocTextHelper.h, строка 638 · prototype

```
UE_API bool FLocTextHelper::AddDependency(const FString & InDependencyFilePath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953231)

Комментарий исходника

```
Attempt to add a manifest dependency.

@param InManifestFilePath	Full path to the dependency to load.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was load, false otherwise.
```

<a id="sym-953663"></a>

## FLocTextHelper::FindDependencyEntry

Source/Developer/Localization/Public/LocTextHelper.h, строка 650 · prototype

```
UE_API TSharedPtr<FManifestEntry> FLocTextHelper::FindDependencyEntry(const FLocKey & InNamespace,const FLocKey & InKey,const FString * InSourceText=nullptr,FString * OutDependencyFilePath=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953232)

Комментарий исходника

```
Find an dependency entry using its namespace and key.

@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InSourceText			Optional source text pointer to compare against the source text in the entry.
@param OutDependencyFilePath Optional string to fill with the path to the manifest file that contained the matching dependency.

@return The entry, or null if it couldn't be found.
```

<a id="sym-953664"></a>

## FLocTextHelper::FindDependencyEntry

Source/Developer/Localization/Public/LocTextHelper.h, строка 661 · prototype

```
UE_API TSharedPtr<FManifestEntry> FLocTextHelper::FindDependencyEntry(const FLocKey & InNamespace,const FManifestContext & InContext,FString * OutDependencyFilePath=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953233)

Комментарий исходника

```
Find an existing dependency entry using its namespace and context.

@param InNamespace			Namespace of the text.
@param InContext				Context information for the text (including its key).
@param OutDependencyFilePath Optional string to fill with the path to the manifest file that contained the matching dependency

@return The entry, or null if it couldn't be found.
```

<a id="sym-953665"></a>

## FLocTextHelper::AddSourceText

Source/Developer/Localization/Public/LocTextHelper.h, строка 673 · prototype

```
UE_API bool FLocTextHelper::AddSourceText(const FLocKey & InNamespace,const FLocItem & InSource,const FManifestContext & InContext,const FString * InDescription=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953234)

Комментарий исходника

```
Add a new source text entry to the manifest.

@param InNamespace			Namespace of the source text.
@param InSource				Source text to add.
@param InContext				Context information for the source text (including its key).
@param InDescription			Optional description of the source text (for logging).

@return Returns true if it was added successfully (or if a matching entry already exists), false if a duplicate entry was found with different text (an identity conflict).
```

<a id="sym-953666"></a>

## FLocTextHelper::UpdateSourceText

Source/Developer/Localization/Public/LocTextHelper.h, строка 681 · prototype

```
UE_API void FLocTextHelper::UpdateSourceText(const TSharedRef<FManifestEntry> & InOldEntry,TSharedRef<FManifestEntry> & InNewEntry)
```

[Разбор связанной реализации](symbols-0954.md#sym-953235)

Комментарий исходника

```
Update an existing source text entry in the manifest.

@param InOldEntry			Old entry to update.
@param InNewEntry			New entry to set.
```

<a id="sym-953667"></a>

## FLocTextHelper::FindSourceText

Source/Developer/Localization/Public/LocTextHelper.h, строка 692 · prototype

```
UE_API TSharedPtr<FManifestEntry> FLocTextHelper::FindSourceText(const FLocKey & InNamespace,const FLocKey & InKey,const FString * InSourceText=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953236)

Комментарий исходника

```
Find an existing source text entry using its namespace and key.

@param InNamespace			Namespace of the source text.
@param InKey					Key of the source text.
@param InSourceText			Optional source text pointer to compare against the source text in the entry.

@return The entry, or null if it couldn't be found.
```

<a id="sym-953668"></a>

## FLocTextHelper::FindSourceText

Source/Developer/Localization/Public/LocTextHelper.h, строка 702 · prototype

```
UE_API TSharedPtr<FManifestEntry> FLocTextHelper::FindSourceText(const FLocKey & InNamespace,const FManifestContext & InContext) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953237)

Комментарий исходника

```
Find an existing source text entry using its namespace and context.

@param InNamespace			Namespace of the source text.
@param InContext				Context information for the source text (including its key).

@return The entry, or null if it couldn't be found.
```

<a id="sym-953669"></a>

## FLocTextHelper::EnumerateSourceTexts

Source/Developer/Localization/Public/LocTextHelper.h, строка 711 · prototype

```
UE_API void FLocTextHelper::EnumerateSourceTexts(const FEnumerateSourceTextsFuncPtr & InCallback,const bool InCheckDependencies) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953238)

<a id="sym-953670"></a>

## FLocTextHelper::EnumerateSourceTextsParallel

Source/Developer/Localization/Public/LocTextHelper.h, строка 721 · prototype

```
UE_API void FLocTextHelper::EnumerateSourceTextsParallel(const FEnumerateSourceTextsFuncPtr & InCallback,const bool InCheckDependencies) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953239)

Комментарий исходника

```
Enumerate in parallel all the source texts in the manifest, optionally skipping those entries from a dependent manifest.
InCallback shall be called from multiple threads so it is the calllers responsibility to guarantee thread safety inside
the callback's scope.

@param InCallback			Function to call for each source text. Returns true to continue enumeration.
@param InCheckDependencies	True to skip entries that can be found in a dependent manifest, false to include them.
```

<a id="sym-953671"></a>

## FLocTextHelper::AddTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 736 · prototype

```
UE_API bool FLocTextHelper::AddTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation,const bool InOptional)
```

[Разбор связанной реализации](symbols-0954.md#sym-953241)

Комментарий исходника

```
Add a new translation to the given archive.

@param InCulture				Culture to add the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param InSource				Source text to key against.
@param InTranslation			Translated text to set.
@param InOptional			Is this translation optional?

@return Returns true if it was added successfully, false otherwise.
```

<a id="sym-953672"></a>

## FLocTextHelper::AddTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 746 · prototype

```
UE_API bool FLocTextHelper::AddTranslation(const FString & InCulture,const TSharedRef<FArchiveEntry> & InEntry)
```

[Разбор связанной реализации](symbols-0954.md#sym-953242)

Комментарий исходника

```
Add a new translation to the given archive.

@param InCulture				Culture to add the translation for.
@param InEntry				Archive entry to add.

@return Returns true if it was added successfully, false otherwise.
```

<a id="sym-953673"></a>

## FLocTextHelper::UpdateTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 760 · prototype

```
UE_API bool FLocTextHelper::UpdateTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation)
```

[Разбор связанной реализации](symbols-0954.md#sym-953243)

Комментарий исходника

```
Update an existing translation in the given archive.

@param InCulture				Culture to update the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param InSource				Source text to key against.
@param InTranslation			Translated text to set.

@return Returns true if it was updated successfully, false otherwise.
```

<a id="sym-953674"></a>

## FLocTextHelper::UpdateTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 769 · prototype

```
UE_API void FLocTextHelper::UpdateTranslation(const FString & InCulture,const TSharedRef<FArchiveEntry> & InOldEntry,const TSharedRef<FArchiveEntry> & InNewEntry)
```

[Разбор связанной реализации](symbols-0954.md#sym-953244)

Комментарий исходника

```
Update an existing translation in the given archive.

@param InCulture				Culture to update the translation for.
@param InOldEntry			Old entry to update.
@param InNewEntry			New entry to set.
```

<a id="sym-953675"></a>

## FLocTextHelper::ImportTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 785 · prototype

```
UE_API bool FLocTextHelper::ImportTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const FLocItem & InSource,const FLocItem & InTranslation,const bool InOptional)
```

[Разбор связанной реализации](symbols-0954.md#sym-953245)

Комментарий исходника

```
Import a previously exported translation (generated using GetExportText) back into the archive.
This will either update an existing translation, or add a new one if it can't be found.

@param InCulture				Culture to update the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param InSource				Source text to key against.
@param InTranslation			Translated text to set.
@param InOptional			Is this translation optional?

@return Returns true if it was imported successfully, false otherwise.
```

<a id="sym-953676"></a>

## FLocTextHelper::FindTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 797 · prototype

```
UE_API TSharedPtr<FArchiveEntry> FLocTextHelper::FindTranslation(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953246)

Комментарий исходника

```
Find an existing translation entry from its source text.

@param InCulture				Culture to find the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.

@return The entry, or null if it couldn't be found.
```

<a id="sym-953677"></a>

## FLocTextHelper::EnumerateTranslations

Source/Developer/Localization/Public/LocTextHelper.h, строка 808 · prototype

```
UE_API void FLocTextHelper::EnumerateTranslations(const FString & InCulture,const FEnumerateTranslationsFuncPtr & InCallback,const bool InCheckDependencies) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953247)

<a id="sym-953678"></a>

## FLocTextHelper::GetExportText

Source/Developer/Localization/Public/LocTextHelper.h, строка 822 · prototype

```
UE_API void FLocTextHelper::GetExportText(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const ELocTextExportSourceMethod InSourceMethod,const FLocItem & InSource,FLocItem & OutSource,FLocItem & OutTranslation) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953249)

Комментарий исходника

```
Given some source text, work out which text should be exported (eg, when exporting to PO).

@param InCulture				Culture to find the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param InSourceMethod		What kind of "source" should we use when looking up translations?
@param InSource				The raw source text to use as a fallback.
@param OutSource				The source to export.
@param OutTranslation		The translation to export.
```

<a id="sym-953679"></a>

## FLocTextHelper::GetRuntimeText

Source/Developer/Localization/Public/LocTextHelper.h, строка 836 · prototype

```
UE_API void FLocTextHelper::GetRuntimeText(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,const ELocTextExportSourceMethod InSourceMethod,const FLocItem & InSource,FLocItem & OutTranslation,const bool bSkipSourceCheck) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953250)

Комментарий исходника

```
Given some source text, work out which text is our current "best" translation (eg, when compiling to LocRes).

@param InCulture				Culture to find the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param InSourceMethod		What kind of "source" should we use when looking up translations?
@param InSource				The raw source text to use as a fallback.
@param OutTranslation		The translation to use.
@param bSkipSourceCheck		True to skip the source check and just return any matching translation.
```

<a id="sym-953680"></a>

## FLocTextHelper::AddConflict

Source/Developer/Localization/Public/LocTextHelper.h, строка 847 · prototype

```
UE_API void FLocTextHelper::AddConflict(const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetadata,const FLocItem & InSource,const FString & InSourceLocation)
```

[Разбор связанной реализации](symbols-0954.md#sym-953251)

Комментарий исходника

```
Add a new conflict entry.

@param InNamespace			The namespace of the entry.
@param InKey					The key/identifier of the entry.
@param InKeyMetadata			Entry Metadata keys.
@param InSource				The source info for the conflict.
@param InSourceLocation		The source location of the conflict.
```

<a id="sym-953681"></a>

## FLocTextHelper::GetConflictReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 852 · prototype

```
UE_API FString FLocTextHelper::GetConflictReport() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953252)

Комментарий исходника

```
Get a conflict report that can be easily saved as a report summary.
```

<a id="sym-953682"></a>

## FLocTextHelper::SaveConflictReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 864 · prototype

```
UE_API bool FLocTextHelper::SaveConflictReport(const FString & InReportFilePath,EConflictReportFormat InConflictReportFormat,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953253)

Комментарий исходника

```
Save the conflict report summary to disk.

@param InReportFilePath		Full file path to write the report to.
@param InConflictReportFormat		The format the conflict report should be generated in.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953683"></a>

## FLocTextHelper::GetWordCountReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 874 · prototype

```
UE_API FLocTextWordCounts FLocTextHelper::GetWordCountReport(const FDateTime & InTimestamp,const TCHAR * InBaseReportFilePath=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953255)

Комментарий исходника

```
Get a word count report for the current state of the manifest and archives.

@param InTimestamp			Timestamp to use when adding this entry to the report.
@param InBaseReportFilePath	Optional string containing the file path to a report we should use as a base for this one (loads that data before adding ours to it).

@return The word count report.
```

<a id="sym-953684"></a>

## FLocTextHelper::SaveWordCountReport

Source/Developer/Localization/Public/LocTextHelper.h, строка 885 · prototype

```
UE_API bool FLocTextHelper::SaveWordCountReport(const FDateTime & InTimestamp,const FString & InReportFilePath,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953259)

Комментарий исходника

```
Save the word count report for the current state of the manifest and archives to disk.

@param InTimestamp			Timestamp to use when adding this entry to the report.
@param InReportFilePath		Full file path to write the report to (also loads any existing report data from this path before adding ours to it).
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953685"></a>

## FLocTextHelper::SanitizeLogOutput

Source/Developer/Localization/Public/LocTextHelper.h, строка 890 · prototype

```
UE_API FString FLocTextHelper::SanitizeLogOutput(FStringView InString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953261)

Комментарий исходника

```
Sanitize any output from the given string that may cause the build machine to generate erroneous errors.
```

<a id="sym-953686"></a>

## FLocTextHelper::SanitizeLogOutput

Source/Developer/Localization/Public/LocTextHelper.h, строка 891 · prototype

```
UE_API FString FLocTextHelper::SanitizeLogOutput(FString && InString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953262)

<a id="sym-953687"></a>

## FLocTextHelper::FindKeysForLegacyTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 905 · prototype

```
UE_API bool FLocTextHelper::FindKeysForLegacyTranslation(const FString & InCulture,const FLocKey & InNamespace,const FString & InSource,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,TArray<FLocKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953264)

Комментарий исходника

```
Given a culture, try and find all the keys that the source string should use by checking the manifest.
@note This should only be used to upgrade old non-keyed archive entries when importing legacy data.

@param InCulture				Culture to find the key for.
@param InNamespace			Namespace of the text.
@param InSource				The source text to find the keys for.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param OutKeys				Array to fill with the found keys.

@return True if keys were found, false otherwise.
```

<a id="sym-953688"></a>

## FLocTextHelper::FindKeysForLegacyTranslation

Source/Developer/Localization/Public/LocTextHelper.h, строка 920 · prototype

```
UE_API bool FLocTextHelper::FindKeysForLegacyTranslation(const TSharedRef<const FInternationalizationManifest> & InManifest,const TSharedPtr<const FInternationalizationArchive> & InNativeArchive,const FLocKey & InNamespace,const FString & InSource,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj,TArray<FLocKey> & OutKeys)
```

[Разбор связанной реализации](symbols-0954.md#sym-953265)

Комментарий исходника

```
Given a manifest and (optional) native archive, try and find all the keys that the source string should use by checking the manifest.
@note This should only be used to upgrade old non-keyed archive entries when importing legacy data.

@param InManifest			The manifest to find the source string in.
@param InNativeArchive		The native archive to test to see if the given source text is really a native translation.
@param InNamespace			Namespace of the text.
@param InSource				The source text to find the keys for.
@param InKeyMetadataObj		Meta-data associated with the source text key.
@param OutKeys				Array to fill with the found keys.

@return True if keys were found, false otherwise.
```

<a id="sym-953689"></a>

## FLocTextHelper::FLocTextHelper

Source/Developer/Localization/Public/LocTextHelper.h, строка 924 · prototype

```
FLocTextHelper::FLocTextHelper(const FLocTextHelper &)
```

Явное объявление · строки 924–924

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-953690"></a>

## FLocTextHelper::operator =

Source/Developer/Localization/Public/LocTextHelper.h, строка 925 · prototype

```
FLocTextHelper & FLocTextHelper::operator =(const FLocTextHelper &)
```

Явное объявление · строки 925–925

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-953691"></a>

## FLocTextHelper::LoadManifestImpl

Source/Developer/Localization/Public/LocTextHelper.h, строка 936 · prototype

```
TSharedPtr<FInternationalizationManifest> FLocTextHelper::LoadManifestImpl(const FString & InManifestFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953266)

Комментарий исходника

```
Internal implementation of loading (or creating) a manifest.

@param InManifestFilePath	Full path to the manifest file to load.
@param InLoadFlags			Flags controlling whether we should load or create the manifest file.
@param OutError				Optional text to be filled when an error occurs.

@return The file that was loaded (or created), null otherwise.
```

<a id="sym-953692"></a>

## FLocTextHelper::SaveManifestImpl

Source/Developer/Localization/Public/LocTextHelper.h, строка 947 · prototype

```
bool FLocTextHelper::SaveManifestImpl(const TSharedRef<const FInternationalizationManifest> & InManifest,const FString & InManifestFilePath,FText * OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953269)

Комментарий исходника

```
Internal implementation of saving a manifest.

@param InManifest			The manifest file to save.
@param InManifestFilePath	Full path to where the manifest file should be saved.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953693"></a>

## FLocTextHelper::LoadArchiveImpl

Source/Developer/Localization/Public/LocTextHelper.h, строка 958 · prototype

```
TSharedPtr<FInternationalizationArchive> FLocTextHelper::LoadArchiveImpl(const FString & InArchiveFilePath,const ELocTextHelperLoadFlags InLoadFlags,FText * OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953272)

Комментарий исходника

```
Internal implementation of loading (or creating) an archive.

@param InArchiveFilePath		Full path to the archive file to load.
@param InLoadFlags			Flags controlling whether we should load or create the archive file.
@param OutError				Optional text to be filled when an error occurs.

@return The file that was loaded (or created), null otherwise.
```

<a id="sym-953694"></a>

## FLocTextHelper::SaveArchiveImpl

Source/Developer/Localization/Public/LocTextHelper.h, строка 969 · prototype

```
bool FLocTextHelper::SaveArchiveImpl(const TSharedRef<const FInternationalizationArchive> & InArchive,const FString & InArchiveFilePath,FText * OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953275)

Комментарий исходника

```
Internal implementation of saving an archive.

@param InArchive				The archive file to save.
@param InArchiveFilePath		Full path to where the archive file should be saved.
@param OutError				Optional text to be filled when an error occurs.

@return True if the file was saved, false otherwise.
```

<a id="sym-953695"></a>

## FLocTextHelper::FindTranslationImpl

Source/Developer/Localization/Public/LocTextHelper.h, строка 981 · prototype

```
TSharedPtr<FArchiveEntry> FLocTextHelper::FindTranslationImpl(const FString & InCulture,const FLocKey & InNamespace,const FLocKey & InKey,const TSharedPtr<FLocMetadataObject> InKeyMetadataObj) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953279)

Комментарий исходника

```
Find an existing translation entry from its source text.

@param InCulture				Culture to find the translation for.
@param InNamespace			Namespace of the text.
@param InKey					Key of the text.
@param InKeyMetadataObj		Meta-data associated with the source text key.

@return The entry, or null if it couldn't be found.
```

<a id="sym-953696"></a>

## FLocalizationConfigurationScript::WriteWithSCC

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 18 · prototype

```
UE_API bool FLocalizationConfigurationScript::WriteWithSCC(const FString & InConfigFilename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953289)

<a id="sym-953697"></a>

## FLocalizationConfigurationScript::AddCommonSettings

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 20 · function

```
void FLocalizationConfigurationScript::AddCommonSettings(FConfigSection && Section)
```

AST · строки 20–23

```
22 Вызывает Add(TEXT("CommonSettings"), Section)
```

<a id="sym-953698"></a>

## FLocalizationConfigurationScript::AddGatherTextStep

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 25 · function

```
void FLocalizationConfigurationScript::AddGatherTextStep(const uint32 Index,FConfigSection && Section)
```

AST · строки 25–28

```
27 Вызывает Add(FString::Printf( TEXT("GatherTextStep%u"), Index), MoveTemp(Section))
```

<a id="sym-953699"></a>

## LocalizationConfigurationScript::MakePathRelativeForCommandletProcess

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 33 · prototype

```
FString LocalizationConfigurationScript::MakePathRelativeForCommandletProcess(const FString & Path,const bool IsUsingProjectFile)
```

[Разбор связанной реализации](symbols-0954.md#sym-953290)

<a id="sym-953700"></a>

## LocalizationConfigurationScript::GetConfigDirectory

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 35 · prototype

```
FString LocalizationConfigurationScript::GetConfigDirectory(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953291)

<a id="sym-953701"></a>

## LocalizationConfigurationScript::GetDataDirectory

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 36 · prototype

```
FString LocalizationConfigurationScript::GetDataDirectory(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953292)

<a id="sym-953702"></a>

## LocalizationConfigurationScript::GetConfigPaths

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 38 · prototype

```
TArray<FString> LocalizationConfigurationScript::GetConfigPaths(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953293)

<a id="sym-953703"></a>

## LocalizationConfigurationScript::GenerateAllConfigFiles

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 39 · prototype

```
void LocalizationConfigurationScript::GenerateAllConfigFiles(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953294)

<a id="sym-953704"></a>

## LocalizationConfigurationScript::GetOutputFilePaths

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 41 · prototype

```
TArray<FString> LocalizationConfigurationScript::GetOutputFilePaths(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953295)

<a id="sym-953705"></a>

## LocalizationConfigurationScript::GetManifestFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 43 · prototype

```
FString LocalizationConfigurationScript::GetManifestFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953296)

<a id="sym-953706"></a>

## LocalizationConfigurationScript::GetManifestPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 44 · prototype

```
FString LocalizationConfigurationScript::GetManifestPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953297)

<a id="sym-953707"></a>

## LocalizationConfigurationScript::GetArchiveFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 46 · prototype

```
FString LocalizationConfigurationScript::GetArchiveFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953298)

<a id="sym-953708"></a>

## LocalizationConfigurationScript::GetArchivePath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 47 · prototype

```
FString LocalizationConfigurationScript::GetArchivePath(const ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953299)

<a id="sym-953709"></a>

## LocalizationConfigurationScript::GetDefaultPOFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 49 · prototype

```
FString LocalizationConfigurationScript::GetDefaultPOFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953300)

<a id="sym-953710"></a>

## LocalizationConfigurationScript::GetDefaultPOPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 50 · prototype

```
FString LocalizationConfigurationScript::GetDefaultPOPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953301)

<a id="sym-953711"></a>

## LocalizationConfigurationScript::GetDefaultDialogueScriptFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 52 · prototype

```
FString LocalizationConfigurationScript::GetDefaultDialogueScriptFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953302)

<a id="sym-953712"></a>

## LocalizationConfigurationScript::GetDefaultDialogueScriptPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 53 · prototype

```
FString LocalizationConfigurationScript::GetDefaultDialogueScriptPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953303)

<a id="sym-953713"></a>

## LocalizationConfigurationScript::GetLocResFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 55 · prototype

```
FString LocalizationConfigurationScript::GetLocResFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953304)

<a id="sym-953714"></a>

## LocalizationConfigurationScript::GetLocResPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 56 · prototype

```
FString LocalizationConfigurationScript::GetLocResPath(const ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953305)

<a id="sym-953715"></a>

## LocalizationConfigurationScript::GetLocMetaFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 58 · prototype

```
FString LocalizationConfigurationScript::GetLocMetaFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953306)

<a id="sym-953716"></a>

## LocalizationConfigurationScript::GetLocMetaPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 59 · prototype

```
FString LocalizationConfigurationScript::GetLocMetaPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953307)

<a id="sym-953717"></a>

## LocalizationConfigurationScript::GetWordCountCSVFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 61 · prototype

```
FString LocalizationConfigurationScript::GetWordCountCSVFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953308)

<a id="sym-953718"></a>

## LocalizationConfigurationScript::GetWordCountCSVPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 62 · prototype

```
FString LocalizationConfigurationScript::GetWordCountCSVPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953309)

<a id="sym-953719"></a>

## LocalizationConfigurationScript::GetConflictReportFileName

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 64 · prototype

```
FString LocalizationConfigurationScript::GetConflictReportFileName(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953310)

<a id="sym-953720"></a>

## LocalizationConfigurationScript::GetConflictReportPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 65 · prototype

```
FString LocalizationConfigurationScript::GetConflictReportPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953311)

<a id="sym-953721"></a>

## LocalizationConfigurationScript::GenerateGatherTextConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 67 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateGatherTextConfigFile(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953312)

<a id="sym-953722"></a>

## LocalizationConfigurationScript::GetGatherTextConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 68 · prototype

```
FString LocalizationConfigurationScript::GetGatherTextConfigPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953314)

<a id="sym-953723"></a>

## LocalizationConfigurationScript::GenerateImportTextConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 70 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> (),const TOptional<FString> ImportPathOverride=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953315)

<a id="sym-953724"></a>

## LocalizationConfigurationScript::GetImportTextConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 71 · prototype

```
FString LocalizationConfigurationScript::GetImportTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953317)

<a id="sym-953725"></a>

## LocalizationConfigurationScript::GenerateExportTextConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 73 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateExportTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> (),const TOptional<FString> ExportPathOverride=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953318)

<a id="sym-953726"></a>

## LocalizationConfigurationScript::GetExportTextConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 74 · prototype

```
FString LocalizationConfigurationScript::GetExportTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953321)

<a id="sym-953727"></a>

## LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 76 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> (),const TOptional<FString> ImportPathOverride=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953322)

<a id="sym-953728"></a>

## LocalizationConfigurationScript::GetImportDialogueScriptConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 77 · prototype

```
FString LocalizationConfigurationScript::GetImportDialogueScriptConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953324)

<a id="sym-953729"></a>

## LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 79 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> (),const TOptional<FString> ExportPathOverride=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953325)

<a id="sym-953730"></a>

## LocalizationConfigurationScript::GetExportDialogueScriptConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 80 · prototype

```
FString LocalizationConfigurationScript::GetExportDialogueScriptConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953328)

<a id="sym-953731"></a>

## LocalizationConfigurationScript::GenerateImportDialogueConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 82 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateImportDialogueConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953329)

<a id="sym-953732"></a>

## LocalizationConfigurationScript::GetImportDialogueConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 83 · prototype

```
FString LocalizationConfigurationScript::GetImportDialogueConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953332)

<a id="sym-953733"></a>

## LocalizationConfigurationScript::GenerateWordCountReportConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 85 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateWordCountReportConfigFile(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953333)

<a id="sym-953734"></a>

## LocalizationConfigurationScript::GetWordCountReportConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 86 · prototype

```
FString LocalizationConfigurationScript::GetWordCountReportConfigPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953334)

<a id="sym-953735"></a>

## LocalizationConfigurationScript::GenerateCompileTextConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 88 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateCompileTextConfigFile(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953335)

<a id="sym-953736"></a>

## LocalizationConfigurationScript::GetCompileTextConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 89 · prototype

```
FString LocalizationConfigurationScript::GetCompileTextConfigPath(const ULocalizationTarget * const Target,const TOptional<FString> CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953338)

<a id="sym-953737"></a>

## LocalizationConfigurationScript::GenerateRegenerateResourcesConfigFile

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 91 · prototype

```
FLocalizationConfigurationScript LocalizationConfigurationScript::GenerateRegenerateResourcesConfigFile(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953339)

<a id="sym-953738"></a>

## LocalizationConfigurationScript::GetRegenerateResourcesConfigPath

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 92 · prototype

```
FString LocalizationConfigurationScript::GetRegenerateResourcesConfigPath(const ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-0954.md#sym-953340)

<a id="sym-953739"></a>

## LocalizationConfigurationScript::WriteConfigFileWithSCC

Source/Developer/Localization/Public/LocalizationConfigurationScript.h, строка 94 · prototype

```
bool LocalizationConfigurationScript::WriteConfigFileWithSCC(const FString & InConfigFilename,FLocalizationConfigurationScript & InConfigScript)
```

[Разбор связанной реализации](symbols-0954.md#sym-953341)

<a id="sym-953740"></a>

## UE::Localization::FileUtil::BinaryHash

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 21 · prototype

```
UE_API uint64 UE::Localization::FileUtil::BinaryHash(const FString & Filename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953343)

Комментарий исходника

```
Generic file hash, that hashes the binary representation of the file.
```

<a id="sym-953741"></a>

## UE::Localization::FileUtil::TextHash

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 26 · prototype

```
UE_API uint64 UE::Localization::FileUtil::TextHash(const FString & Filename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953345)

Комментарий исходника

```
Generic file hash, that hashes the textual representation of the file (ignoring line endings and encoding).
```

<a id="sym-953742"></a>

## UE::Localization::FileUtil::PortableObjectHash

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 31 · prototype

```
UE_API uint64 UE::Localization::FileUtil::PortableObjectHash(const FString & Filename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953347)

Комментарий исходника

```
Specialized file hash for PO files, that skips the transient information (like timestamps) from the PO file header.
```

<a id="sym-953743"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 41 · prototype

```
UE_API bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc)
```

[Разбор связанной реализации](symbols-0954.md#sym-953349)

Комментарий исходника

```
Utility to write a file to disk, but only if it has changed.

This function works by using WriteFunc to generate a .tmp file and then uses HashFunc to compare the contents of the .tmp file against the contents of Filename (if it exists).
If the hash is different, then the file is atomically renamed to Filename, which ensures that we don't get a partial file write if the application crashes.

@return True if the file was modified or up-to-date, or false if the file failed to write.
```

<a id="sym-953744"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 42 · prototype

```
UE_API bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc,const TSharedPtr<FLocalizationSCC> & SourceControlInfo)
```

[Разбор связанной реализации](symbols-0954.md#sym-953350)

<a id="sym-953745"></a>

## UE::Localization::FileUtil::WriteFileIfModified

Source/Developer/Localization/Public/LocalizationFileUtil.h, строка 43 · prototype

```
UE_API bool UE::Localization::FileUtil::WriteFileIfModified(const FString & Filename,TFunctionRef<bool (const FString &)> WriteFunc,TFunctionRef<uint64 (const FString &)> HashFunc,const TSharedPtr<ILocFileNotifies> & LocFileNotifies)
```

[Разбор связанной реализации](symbols-0954.md#sym-953351)

<a id="sym-953746"></a>

## ILocalizationModule::HandleRegenLocCommand

Source/Developer/Localization/Public/LocalizationModule.h, строка 18 · prototype

```
bool ILocalizationModule::HandleRegenLocCommand(const FString & InConfigFilePath)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953747"></a>

## ILocalizationModule::GetLocalizationTargetByName

Source/Developer/Localization/Public/LocalizationModule.h, строка 20 · prototype

```
ULocalizationTarget * ILocalizationModule::GetLocalizationTargetByName(FString TargetName,bool bIsEngineTarget)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-953748"></a>

## ILocalizationModule::Get

Source/Developer/Localization/Public/LocalizationModule.h, строка 22 · function

```
ILocalizationModule & ILocalizationModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<ILocalizationModule>("Localization")
```

<a id="sym-953749"></a>

## ULocalizationSettings::ULocalizationSettings

Source/Developer/Localization/Public/LocalizationSettings.h, строка 28 · prototype

```
UE_API ULocalizationSettings::ULocalizationSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0954.md#sym-953355)

<a id="sym-953750"></a>

## ULocalizationSettings::PostInitProperties

Source/Developer/Localization/Public/LocalizationSettings.h, строка 45 · prototype

```
UE_API void ULocalizationSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0954.md#sym-953356)

<a id="sym-953751"></a>

## ULocalizationSettings::PostEditChangeProperty

Source/Developer/Localization/Public/LocalizationSettings.h, строка 46 · prototype

```
UE_API void ULocalizationSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0954.md#sym-953357)

<a id="sym-953752"></a>

## ULocalizationSettings::GetEngineTargetSet

Source/Developer/Localization/Public/LocalizationSettings.h, строка 49 · prototype

```
UE_API ULocalizationTargetSet * ULocalizationSettings::GetEngineTargetSet()
```

[Разбор связанной реализации](symbols-0954.md#sym-953358)

<a id="sym-953753"></a>

## ULocalizationSettings::GetGameTargetSet

Source/Developer/Localization/Public/LocalizationSettings.h, строка 50 · prototype

```
UE_API ULocalizationTargetSet * ULocalizationSettings::GetGameTargetSet()
```

[Разбор связанной реализации](symbols-0954.md#sym-953359)

<a id="sym-953754"></a>

## FLocalizationSourceControlSettings::IsSourceControlAvailable

Source/Developer/Localization/Public/LocalizationSettings.h, строка 58 · prototype

```
UE_API bool FLocalizationSourceControlSettings::IsSourceControlAvailable()
```

[Разбор связанной реализации](symbols-0954.md#sym-953360)

Комментарий исходника

```
Checks to see whether source control is available based upon the current editor SCC settings.
```

<a id="sym-953755"></a>

## FLocalizationSourceControlSettings::IsSourceControlEnabled

Source/Developer/Localization/Public/LocalizationSettings.h, строка 61 · prototype

```
UE_API bool FLocalizationSourceControlSettings::IsSourceControlEnabled()
```

[Разбор связанной реализации](symbols-0954.md#sym-953361)

Комментарий исходника

```
Check to see whether we should use SCC when running the localization commandlets. This should be used to optionally pass "-EnableSCC" to the commandlet.
```

<a id="sym-953756"></a>

## FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled

Source/Developer/Localization/Public/LocalizationSettings.h, строка 64 · prototype

```
UE_API bool FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled()
```

[Разбор связанной реализации](symbols-0954.md#sym-953362)

Комментарий исходника

```
Check to see whether we should automatically submit changed files after running the commandlet. This should be used to optionally pass "-DisableSCCSubmit" to the commandlet.
```

<a id="sym-953757"></a>

## FLocalizationSourceControlSettings::SetSourceControlEnabled

Source/Developer/Localization/Public/LocalizationSettings.h, строка 67 · prototype

```
UE_API void FLocalizationSourceControlSettings::SetSourceControlEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0954.md#sym-953363)

Комментарий исходника

```
Set whether we should use SCC when running the localization commandlets.
```

<a id="sym-953758"></a>

## FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled

Source/Developer/Localization/Public/LocalizationSettings.h, строка 70 · prototype

```
UE_API void FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0954.md#sym-953364)

Комментарий исходника

```
Set whether we should automatically submit changed files after running the commandlet.
```

<a id="sym-953759"></a>

## FLocalizationSCC::FLocalizationSCC

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 26 · prototype

```
UE_API FLocalizationSCC::FLocalizationSCC(const EInitSCC InitSCC=EInitSCC::Commandlet)
```

[Разбор связанной реализации](symbols-0954.md#sym-953366)

<a id="sym-953760"></a>

## FLocalizationSCC::~FLocalizationSCC

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 27 · prototype

```
UE_API FLocalizationSCC::~FLocalizationSCC()
```

[Разбор связанной реализации](symbols-0954.md#sym-953367)

<a id="sym-953761"></a>

## FLocalizationSCC::CreateIfSCCEnabled

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 30 · prototype

```
UE_API TSharedPtr<FLocalizationSCC> FLocalizationSCC::CreateIfSCCEnabled(const EInitSCC InitSCC)
```

[Разбор связанной реализации](symbols-0954.md#sym-953368)

Комментарий исходника

```
Create a FLocalizationSCC, but only if a SCC provider is enabled
```

<a id="sym-953762"></a>

## FLocalizationSCC::BeginParallelTasks

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 33 · prototype

```
UE_API void FLocalizationSCC::BeginParallelTasks()
```

[Разбор связанной реализации](symbols-0954.md#sym-953369)

Комментарий исходника

```
Start a block of parallel tasks (may be nested); this will defer check-out requests until the final EndParallelTasks is called
```

<a id="sym-953763"></a>

## FLocalizationSCC::EndParallelTasks

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 35 · prototype

```
UE_API bool FLocalizationSCC::EndParallelTasks(FText & OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953370)

Комментарий исходника

```
Stop a block of parallel tasks; this will attempt to perform any check-outs deferred during the block
```

<a id="sym-953764"></a>

## FLocalizationSCC::CheckOutFile

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 38 · prototype

```
UE_API bool FLocalizationSCC::CheckOutFile(const FString & InFile,FText & OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953371)

Комментарий исходника

```
Attempt to check-out the given file; if called during a parallel tasks block, the file will be made writable and the check-out request deferred
```

<a id="sym-953765"></a>

## FLocalizationSCC::CheckinFiles

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 40 · prototype

```
UE_API bool FLocalizationSCC::CheckinFiles(const FText & InChangeDescription,FText & OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953372)

Комментарий исходника

```
Attempt to check-in every file that is currently tracked as checked-out; this cannot be called during a parallel tasks block
```

<a id="sym-953766"></a>

## FLocalizationSCC::CleanUp

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 42 · prototype

```
UE_API bool FLocalizationSCC::CleanUp(FText & OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953373)

Комментарий исходника

```
Attempt to revert every file that is currently tracked as checked-out; this cannot be called during a parallel tasks block
```

<a id="sym-953767"></a>

## FLocalizationSCC::RevertFile

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 44 · prototype

```
UE_API bool FLocalizationSCC::RevertFile(const FString & InFile,FText & OutError)
```

[Разбор связанной реализации](symbols-0954.md#sym-953375)

Комментарий исходника

```
Attempt to revert the given file; this cannot be called during a parallel tasks block
```

<a id="sym-953768"></a>

## FLocalizationSCC::IsReady

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 46 · prototype

```
UE_API bool FLocalizationSCC::IsReady(FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953374)

Комментарий исходника

```
Check whether SCC is ready to be used; this cannot be called during a parallel tasks block
```

<a id="sym-953769"></a>

## FLocFileSCCNotifies::FLocFileSCCNotifies

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 64 · function

```
FLocFileSCCNotifies::FLocFileSCCNotifies(const TSharedPtr<FLocalizationSCC> & InSourceControlInfo)
```

AST · строки 64–67

```
65 Инициализирует — : SourceControlInfo(InSourceControlInfo)
66 Пустое тело функции.
```

<a id="sym-953770"></a>

## FLocFileSCCNotifies::~FLocFileSCCNotifies

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 70 · prototype

```
FLocFileSCCNotifies::~FLocFileSCCNotifies()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-953771"></a>

## FLocFileSCCNotifies::BeginParallelTasks

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 73 · prototype

```
UE_API void FLocFileSCCNotifies::BeginParallelTasks()
```

[Разбор связанной реализации](symbols-0954.md#sym-953376)

Комментарий исходника

```
~ ILocFileNotifies interface
```

<a id="sym-953772"></a>

## FLocFileSCCNotifies::EndParallelTasks

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 74 · prototype

```
UE_API void FLocFileSCCNotifies::EndParallelTasks()
```

[Разбор связанной реализации](symbols-0954.md#sym-953377)

<a id="sym-953773"></a>

## FLocFileSCCNotifies::PreFileRead

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 75 · function

```
void FLocFileSCCNotifies::PreFileRead(const FString & InFilename)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-953774"></a>

## FLocFileSCCNotifies::PostFileRead

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 76 · function

```
void FLocFileSCCNotifies::PostFileRead(const FString & InFilename)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-953775"></a>

## FLocFileSCCNotifies::PreFileWrite

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 77 · prototype

```
UE_API void FLocFileSCCNotifies::PreFileWrite(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953378)

<a id="sym-953776"></a>

## FLocFileSCCNotifies::PostFileWrite

Source/Developer/Localization/Public/LocalizationSourceControlUtil.h, строка 78 · prototype

```
UE_API void FLocFileSCCNotifies::PostFileWrite(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953379)

<a id="sym-953777"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRootToken

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 52 · prototype

```
UE_API FString FLocalizationGatherPathRootUtil::GetResolvedPathRootToken(const ELocalizationGatherPathRoot InPathRoot)
```

[Разбор связанной реализации](symbols-0954.md#sym-953380)

Комментарий исходника

```
Get the resolved placeholder token of the path root ("%LOCENGINEROOT%" for Engine or "%LOCPROJECTROOT%" for Project; empty for Auto)
```

<a id="sym-953778"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRoot

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 55 · prototype

```
UE_API FString FLocalizationGatherPathRootUtil::GetResolvedPathRoot(const ELocalizationGatherPathRoot InPathRoot,const bool bIsEngineTarget)
```

[Разбор связанной реализации](symbols-0954.md#sym-953381)

Комментарий исходника

```
Get the path name of the resolved path root (either FPaths::EngineDir() or FPaths::ProjectDir() depending on the setting and target type
```

<a id="sym-953779"></a>

## FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 58 · prototype

```
UE_API FText FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName(const ELocalizationGatherPathRoot InPathRoot,const bool bIsEngineTarget)
```

[Разбор связанной реализации](symbols-0954.md#sym-953382)

Комментарий исходника

```
Get the display name of the resolved path root (either "Engine/" or "{ProjectName/" depending on the setting and target type
```

<a id="sym-953780"></a>

## FGatherTextSearchDirectory::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 64 · prototype

```
FGatherTextSearchDirectory::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953781"></a>

## FGatherTextSearchDirectory::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 72 · prototype

```
bool FGatherTextSearchDirectory::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953384)

<a id="sym-953782"></a>

## FGatherTextIncludePath::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 78 · prototype

```
FGatherTextIncludePath::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953783"></a>

## FGatherTextIncludePath::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 86 · prototype

```
bool FGatherTextIncludePath::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953385)

<a id="sym-953784"></a>

## FGatherTextExcludePath::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 92 · prototype

```
FGatherTextExcludePath::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953785"></a>

## FGatherTextExcludePath::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 100 · prototype

```
bool FGatherTextExcludePath::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953386)

<a id="sym-953786"></a>

## FGatherTextFileExtension::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 106 · prototype

```
FGatherTextFileExtension::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953787"></a>

## FGatherTextFileExtension::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 111 · prototype

```
bool FGatherTextFileExtension::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953387)

<a id="sym-953788"></a>

## FMetaDataTextKeyPattern::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 117 · prototype

```
FMetaDataTextKeyPattern::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953789"></a>

## FMetaDataTextKeyPattern::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 122 · prototype

```
bool FMetaDataTextKeyPattern::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953401)

<a id="sym-953790"></a>

## FMetaDataTextKeyPattern::GetPossiblePlaceHolders

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 124 · prototype

```
const TArray<FString> & FMetaDataTextKeyPattern::GetPossiblePlaceHolders()
```

[Разбор связанной реализации](symbols-0954.md#sym-953402)

<a id="sym-953791"></a>

## FMetaDataKeyName::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 130 · prototype

```
FMetaDataKeyName::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953792"></a>

## FMetaDataKeyName::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 135 · prototype

```
bool FMetaDataKeyName::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953404)

<a id="sym-953793"></a>

## FMetaDataKeyGatherSpecification::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 141 · prototype

```
FMetaDataKeyGatherSpecification::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953794"></a>

## FMetaDataKeyGatherSpecification::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 158 · prototype

```
bool FMetaDataKeyGatherSpecification::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953405)

<a id="sym-953795"></a>

## FGatherTextFromTextFilesConfiguration::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 164 · prototype

```
FGatherTextFromTextFilesConfiguration::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953796"></a>

## FGatherTextFromTextFilesConfiguration::FGatherTextFromTextFilesConfiguration

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 168 · function

```
FGatherTextFromTextFilesConfiguration::FGatherTextFromTextFilesConfiguration()
```

AST · строки 168–173

```
169 Инициализирует — : IsEnabled(true) , FileExtensions(GetDefaultTextFileExtensions()) , ShouldGatherFromEditorOnlyData(false)
172 Пустое тело функции.
```

<a id="sym-953797"></a>

## FGatherTextFromTextFilesConfiguration::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 195 · prototype

```
bool FGatherTextFromTextFilesConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953392)

<a id="sym-953798"></a>

## FGatherTextFromPackagesConfiguration::GENERATED_USTRUCT_BODY

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 202 · prototype

```
FGatherTextFromPackagesConfiguration::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-953799"></a>

## FGatherTextFromPackagesConfiguration::FGatherTextFromPackagesConfiguration

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 206 · function

```
FGatherTextFromPackagesConfiguration::FGatherTextFromPackagesConfiguration()
```

AST · строки 206–218

```
207 Инициализирует — : IsEnabled(true) , FileExtensions(GetDefaultPackageFileExtensions()) , ShouldExcludeDerivedClasses(false) , ShouldGatherFromEditorOnlyData(false) , SkipGatherCache(false)
214 Объявляет — FGatherTextExcludePath L10NPath;
215 Записывает в L10NPath.Pattern значение TEXT("Content/L10N/*")
216 Вызывает ExcludePathWildcards.Add(L10NPath)
```

<a id="sym-953800"></a>

## FGatherTextFromPackagesConfiguration::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 291 · prototype

```
bool FGatherTextFromPackagesConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953396)

<a id="sym-953801"></a>

## FGatherTextFromMetaDataConfiguration::FGatherTextFromMetaDataConfiguration

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 299 · function

```
GENERATED_USTRUCT_BODY () FGatherTextFromMetaDataConfiguration::FGatherTextFromMetaDataConfiguration()
```

AST · строки 299–303

```
300 Инициализирует — : IsEnabled(false) , ShouldGatherFromEditorOnlyData(false)
302 Пустое тело функции.
```

<a id="sym-953802"></a>

## FGatherTextFromMetaDataConfiguration::Validate

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 349 · prototype

```
bool FGatherTextFromMetaDataConfiguration::Validate(const bool bIsEngineTarget,FText & OutError) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953406)

<a id="sym-953803"></a>

## FLocalizationExportingSettings::FLocalizationExportingSettings

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 357 · function

```
FLocalizationExportingSettings::FLocalizationExportingSettings()
```

AST · строки 357–363

```
358 Инициализирует — : CollapseMode(ELocalizedTextCollapseMode::IdenticalTextIdAndSource) , POFormat(EPortableObjectFormat::Unreal) , ShouldPersistCommentsOnExport(false) , ShouldAddSourceLocationsAsComments(true)
362 Пустое тело функции.
```

<a id="sym-953804"></a>

## FLocalizationCompilationSettings::FLocalizationCompilationSettings

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 387 · function

```
FLocalizationCompilationSettings::FLocalizationCompilationSettings()
```

AST · строки 387–393

```
388 Инициализирует — : SkipSourceCheck(false) , ValidateFormatPatterns(true) , ValidateSafeWhitespace(false) , ValidateRichTextTags(false)
392 Пустое тело функции.
```

<a id="sym-953805"></a>

## FLocalizationImportDialogueSettings::FLocalizationImportDialogueSettings

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 417 · function

```
FLocalizationImportDialogueSettings::FLocalizationImportDialogueSettings()
```

AST · строки 417–421

```
418 Инициализирует — : ImportedDialogueFolder(TEXT("ImportedDialogue")) , bImportNativeAsSource(false)
420 Пустое тело функции.
```

<a id="sym-953806"></a>

## FCultureStatistics::FCultureStatistics

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 441 · function

```
GENERATED_USTRUCT_BODY () FCultureStatistics::FCultureStatistics()
```

AST · строки 441–444

```
442 Инициализирует — : WordCount(0)
443 Пустое тело функции.
```

<a id="sym-953807"></a>

## FCultureStatistics::FCultureStatistics

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 446 · function

```
FCultureStatistics::FCultureStatistics(const FString & InCultureName)
```

AST · строки 446–450

```
447 Инициализирует — : CultureName(InCultureName) , WordCount(0)
449 Пустое тело функции.
```

<a id="sym-953808"></a>

## FLocalizationTargetSettings::FLocalizationTargetSettings

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 484 · function

```
GENERATED_USTRUCT_BODY () FLocalizationTargetSettings::FLocalizationTargetSettings()
```

AST · строки 484–489

```
485 Инициализирует — : Guid(FGuid::NewGuid()) , ConflictStatus(ELocalizationTargetConflictStatus::Unknown) , NativeCultureIndex(INDEX_NONE)
488 Пустое тело функции.
```

<a id="sym-953809"></a>

## ULocalizationTarget::ULocalizationTarget

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 553 · prototype

```
UE_API ULocalizationTarget::ULocalizationTarget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0954.md#sym-953416)

<a id="sym-953810"></a>

## ULocalizationTarget::PostEditChangeProperty

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 560 · prototype

```
UE_API void ULocalizationTarget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0954.md#sym-953417)

<a id="sym-953811"></a>

## ULocalizationTarget::IsMemberOfEngineTargetSet

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 563 · prototype

```
UE_API bool ULocalizationTarget::IsMemberOfEngineTargetSet() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953418)

<a id="sym-953812"></a>

## ULocalizationTarget::UpdateWordCountsFromCSV

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 564 · prototype

```
UE_API bool ULocalizationTarget::UpdateWordCountsFromCSV()
```

[Разбор связанной реализации](symbols-0954.md#sym-953419)

<a id="sym-953813"></a>

## ULocalizationTarget::UpdateStatusFromConflictReport

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 565 · prototype

```
UE_API void ULocalizationTarget::UpdateStatusFromConflictReport()
```

[Разбор связанной реализации](symbols-0954.md#sym-953420)

<a id="sym-953814"></a>

## ULocalizationTarget::RenameTargetAndFiles

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 566 · prototype

```
UE_API bool ULocalizationTarget::RenameTargetAndFiles(const FString & NewName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953421)

<a id="sym-953815"></a>

## ULocalizationTarget::DeleteFiles

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 567 · prototype

```
UE_API bool ULocalizationTarget::DeleteFiles(const FString * const Culture=nullptr) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953423)

<a id="sym-953816"></a>

## ULocalizationTargetSet::PostEditChangeProperty

Source/Developer/Localization/Public/LocalizationTargetTypes.h, строка 581 · prototype

```
UE_API void ULocalizationTargetSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0954.md#sym-953424)

<a id="sym-953817"></a>

## FPortableObjectCulture::FPortableObjectCulture

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 25 · function

```
FPortableObjectCulture::FPortableObjectCulture()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-953818"></a>

## FPortableObjectCulture::FPortableObjectCulture

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 28 · prototype

```
UE_API FPortableObjectCulture::FPortableObjectCulture(const FString & LangCode,const FString & PluralForms=TEXT (""))
```

[Разбор связанной реализации](symbols-0954.md#sym-953427)

<a id="sym-953819"></a>

## FPortableObjectCulture::IsValid

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 33 · function

```
bool FPortableObjectCulture::IsValid() const
```

AST · строки 33–33

```
33 Возвращает !LanguageCode.IsEmpty() && Culture.IsValid()
```

<a id="sym-953820"></a>

## FPortableObjectCulture::SetLanguageCode

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 38 · prototype

```
UE_API void FPortableObjectCulture::SetLanguageCode(const FString & LangCode)
```

[Разбор связанной реализации](symbols-0954.md#sym-953428)

Комментарий исходника

```
Sets the language code
```

<a id="sym-953821"></a>

## FPortableObjectCulture::GetLanguageCode

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 43 · function

```
const FString & FPortableObjectCulture::GetLanguageCode() const
```

Границы Ctags · строки 43–43

```
43 Возвращает LanguageCode
```

<a id="sym-953822"></a>

## FPortableObjectCulture::SetPluralForms

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 48 · function

```
void FPortableObjectCulture::SetPluralForms(const FString & InPluralForms)
```

Выполняет присваивание LanguagePluralForms из InPluralForms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в LanguagePluralForms значение InPluralForms
```

<a id="sym-953823"></a>

## FPortableObjectCulture::GetPluralForms

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 53 · prototype

```
UE_API FString FPortableObjectCulture::GetPluralForms() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953434)

Комментарий исходника

```
Retrieves the language plural forms.
```

<a id="sym-953824"></a>

## FPortableObjectCulture::Language

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 58 · prototype

```
UE_API FString FPortableObjectCulture::Language() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953429)

Комментарий исходника

```
Retrieves the two or three letter language code for the culture
```

<a id="sym-953825"></a>

## FPortableObjectCulture::Country

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 63 · prototype

```
UE_API FString FPortableObjectCulture::Country() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953430)

Комментарий исходника

```
Retrieves the country info of the culture
```

<a id="sym-953826"></a>

## FPortableObjectCulture::Variant

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 68 · prototype

```
UE_API FString FPortableObjectCulture::Variant() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953431)

Комментарий исходника

```
Retrieves the variant info for the culture
```

<a id="sym-953827"></a>

## FPortableObjectCulture::DisplayName

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 73 · prototype

```
UE_API FString FPortableObjectCulture::DisplayName() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953432)

Комментарий исходника

```
Retrieves the display name for the language.
```

<a id="sym-953828"></a>

## FPortableObjectCulture::EnglishName

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 78 · prototype

```
UE_API FString FPortableObjectCulture::EnglishName() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953433)

Комментарий исходника

```
Retrieves the English name for the language.
```

<a id="sym-953829"></a>

## FPortableObjectCulture::GetDefaultPluralForms

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 85 · prototype

```
UE_API FString FPortableObjectCulture::GetDefaultPluralForms() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953435)

Комментарий исходника

```
Retrieves the language default plural forms.  If no plural forms are provided for this language we use this to pull from a set of defaults if available.
```

<a id="sym-953830"></a>

## FPortableObjectEntryKey::FPortableObjectEntryKey

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 101 · function

```
FPortableObjectEntryKey::FPortableObjectEntryKey()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-953831"></a>

## FPortableObjectEntryKey::FPortableObjectEntryKey

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 105 · function

```
FPortableObjectEntryKey::FPortableObjectEntryKey(const FString & InMsgId,const FString & InMsgIdPlural,const FString & InMsgCtxt)
```

AST · строки 105–110

```
106 Инициализирует — : MsgId(InMsgId) , MsgIdPlural(InMsgIdPlural) , MsgCtxt(InMsgCtxt)
109 Пустое тело функции.
```

<a id="sym-953832"></a>

## FPortableObjectEntryKey::operator ==

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 112 · function

```
bool FPortableObjectEntryKey::operator ==(const FPortableObjectEntryKey & Other) const
```

AST · строки 112–117

```
114 Возвращает MsgId.Equals(Other.MsgId, ESearchCase::CaseSensitive) && MsgIdPlural.Equals(Other.MsgIdPlural, ESearchCase::CaseSensitive) && MsgCtxt.Equals(Other.MsgCtxt, ESearchCase::CaseSensitive)
```

<a id="sym-953833"></a>

## GetTypeHash

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 119 · function

```
uint32 GetTypeHash(const FPortableObjectEntryKey & Key)
```

AST · строки 119–126

```
121 Объявляет — uint32 Hash = 0;
122 Записывает в Hash значение FLocKey::ProduceHash(Key.MsgId, Hash)
123 Записывает в Hash значение FLocKey::ProduceHash(Key.MsgIdPlural, Hash)
124 Записывает в Hash значение FLocKey::ProduceHash(Key.MsgCtxt, Hash)
125 Возвращает Hash
```

<a id="sym-953834"></a>

## FPortableObjectEntry::FPortableObjectEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 144 · function

```
FPortableObjectEntry::FPortableObjectEntry()
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-953835"></a>

## FPortableObjectEntry::AddExtractedComment

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 153 · prototype

```
UE_API void FPortableObjectEntry::AddExtractedComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-0954.md#sym-953457)

Комментарий исходника

```
Helper function that adds to the extracted comments.

@param InComment		String representing an extracted comment entry.
```

<a id="sym-953836"></a>

## FPortableObjectEntry::AddExtractedComments

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 160 · prototype

```
UE_API void FPortableObjectEntry::AddExtractedComments(const TArray<FString> & InComments)
```

[Разбор связанной реализации](symbols-0954.md#sym-953458)

Комментарий исходника

```
Helper function that adds to the extracted comments.

@param InComments	String array representing extracted comment entries.
```

<a id="sym-953837"></a>

## FPortableObjectEntry::AddTranslatorComment

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 167 · prototype

```
UE_API void FPortableObjectEntry::AddTranslatorComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-0954.md#sym-953459)

Комментарий исходника

```
Helper function that adds to the translator comments.

@param InComment		String representing a translator comment entry.
```

<a id="sym-953838"></a>

## FPortableObjectEntry::AddTranslatorComments

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 174 · prototype

```
UE_API void FPortableObjectEntry::AddTranslatorComments(const TArray<FString> & InComments)
```

[Разбор связанной реализации](symbols-0954.md#sym-953460)

Комментарий исходника

```
Helper function that adds to the translator comments.

@param InComments	String array representing the translator's notes.
```

<a id="sym-953839"></a>

## FPortableObjectEntry::AddReference

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 181 · prototype

```
UE_API void FPortableObjectEntry::AddReference(const FString & InReference)
```

[Разбор связанной реализации](symbols-0954.md#sym-953461)

Комментарий исходника

```
Helper function that adds to the reference comments.

@param InReference	String representing reference comment entries of the following form: "File/path/file.cpp:20 File/path/file.cpp:21 File/path/file2.cpp:5".
```

<a id="sym-953840"></a>

## FPortableObjectEntry::AddReferences

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 188 · prototype

```
UE_API void FPortableObjectEntry::AddReferences(const TArray<FString> & InReferences)
```

[Разбор связанной реализации](symbols-0954.md#sym-953462)

Комментарий исходника

```
Helper function that adds to the reference comments.

@param InReferences	String array representing reference comment entries of the following form: "File/path/file.cpp:20 File/path/file.cpp:21 File/path/file2.cpp:5".
```

<a id="sym-953841"></a>

## FPortableObjectEntry::ToString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 195 · prototype

```
UE_API FString FPortableObjectEntry::ToString() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953463)

Комментарий исходника

```
Function to convert the entry to a string.

@return	String representing the entry that can be written directly to the .po file.
```

<a id="sym-953842"></a>

## FPortableObjectHeader::FPortableObjectHeader

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 251 · function

```
FPortableObjectHeader::FPortableObjectHeader()
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-953843"></a>

## FPortableObjectHeader::ToString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 260 · prototype

```
UE_API FString FPortableObjectHeader::ToString() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953436)

Комментарий исходника

```
Creates a string representation of the Portable Object header.

@return	String representing the header that can be written directly to the .po file.
```

<a id="sym-953844"></a>

## FPortableObjectHeader::FromString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 268 · function

```
bool FPortableObjectHeader::FromString(const FString & InStr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-953845"></a>

## FPortableObjectHeader::FromLocPOEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 276 · prototype

```
UE_API bool FPortableObjectHeader::FromLocPOEntry(const TSharedRef<const FPortableObjectEntry> LocEntry)
```

[Разбор связанной реализации](symbols-0954.md#sym-953437)

Комментарий исходника

```
Parses out header info from a FPortableObjectEntry with an empty ID.

@param LocEntry	The Portable Object entry with an empty ID
@return	Returns true if successful, false otherwise.
```

<a id="sym-953846"></a>

## FPortableObjectHeader::HasEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 279 · prototype

```
UE_API bool FPortableObjectHeader::HasEntry(const FString & EntryKey) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953441)

Комментарий исходника

```
Checks if a header entry exists with the given key
```

<a id="sym-953847"></a>

## FPortableObjectHeader::GetEntryValue

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 282 · prototype

```
UE_API FString FPortableObjectHeader::GetEntryValue(const FString & EntryKey) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953440)

Комментарий исходника

```
Gets the header entry value for the given key or the empty string if the key does not exist
```

<a id="sym-953848"></a>

## FPortableObjectHeader::SetEntryValue

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 285 · prototype

```
UE_API void FPortableObjectHeader::SetEntryValue(const FString & EntryKey,const FString & EntryValue)
```

[Разбор связанной реализации](symbols-0954.md#sym-953442)

Комментарий исходника

```
Sets a header entry value
```

<a id="sym-953849"></a>

## FPortableObjectHeader::UpdateTimeStamp

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 290 · prototype

```
UE_API void FPortableObjectHeader::UpdateTimeStamp()
```

[Разбор связанной реализации](symbols-0954.md#sym-953443)

Комментарий исходника

```
Puts the current time into POT-Creation-Date and PO-Revision-Date entries
```

<a id="sym-953850"></a>

## FPortableObjectHeader::Clear

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 295 · function

```
void FPortableObjectHeader::Clear()
```

AST · строки 295–295

```
295 Вызывает HeaderEntries.Empty()
295 Вызывает Comments.Empty()
```

<a id="sym-953851"></a>

## FPortableObjectHeader::FindEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 298 · prototype

```
UE_API FPortableObjectHeader::FPOHeaderEntry * FPortableObjectHeader::FindEntry(const FString & EntryKey)
```

[Разбор связанной реализации](symbols-0954.md#sym-953438)

<a id="sym-953852"></a>

## FPortableObjectHeader::FindEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 299 · prototype

```
UE_API const FPortableObjectHeader::FPOHeaderEntry * FPortableObjectHeader::FindEntry(const FString & EntryKey) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953439)

<a id="sym-953853"></a>

## FPortableObjectFormatDOM::FPortableObjectFormatDOM

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 315 · function

```
FPortableObjectFormatDOM::FPortableObjectFormatDOM()
```

AST · строки 315–317

```
316 Пустое тело функции.
```

<a id="sym-953854"></a>

## FPortableObjectFormatDOM::FPortableObjectFormatDOM

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 319 · function

```
FPortableObjectFormatDOM::FPortableObjectFormatDOM(const FString & LanguageCode)
```

AST · строки 319–322

```
320 Инициализирует — : Language( LanguageCode )
321 Пустое тело функции.
```

<a id="sym-953855"></a>

## FPortableObjectFormatDOM::FPortableObjectFormatDOM

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 325 · prototype

```
FPortableObjectFormatDOM::FPortableObjectFormatDOM(const FPortableObjectFormatDOM &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-953856"></a>

## FPortableObjectFormatDOM::operator =

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 326 · prototype

```
FPortableObjectFormatDOM & FPortableObjectFormatDOM::operator =(const FPortableObjectFormatDOM &)
```

Явное объявление · строки 326–326

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-953857"></a>

## FPortableObjectFormatDOM::ToString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 333 · prototype

```
UE_API FString FPortableObjectFormatDOM::ToString()
```

[Разбор связанной реализации](symbols-0954.md#sym-953444)

Комментарий исходника

```
Creates a string representation of the Portable Object.

@return	String representing the Portable Object that can be written directly to a file.
```

<a id="sym-953858"></a>

## FPortableObjectFormatDOM::ToString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 334 · prototype

```
UE_API void FPortableObjectFormatDOM::ToString(FString & OutString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953445)

<a id="sym-953859"></a>

## FPortableObjectFormatDOM::FromString

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 343 · prototype

```
UE_API bool FPortableObjectFormatDOM::FromString(const FString & InStr,FText * OutErrorMsg=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953446)

Комментарий исходника

```
Parses Portable Object elements from a string.

@param InStr	String representing a Portable Object file(.PO) or Portable Object Template file(.POT).
@param OutErrorMsg Optional Text to be filled with error information.
@return	Returns true if successful, false otherwise.
```

<a id="sym-953860"></a>

## FPortableObjectFormatDOM::CreateNewHeader

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 346 · prototype

```
UE_API void FPortableObjectFormatDOM::CreateNewHeader(const FString & InCopyrightNotice=FString ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953449)

Комментарий исходника

```
Creates a header entry based on the project and language info.
```

<a id="sym-953861"></a>

## FPortableObjectFormatDOM::SetHeaderValue

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 352 · prototype

```
UE_API void FPortableObjectFormatDOM::SetHeaderValue(const FString & EntryKey,const FString & EntryValue)
```

[Разбор связанной реализации](symbols-0954.md#sym-953450)

Комментарий исходника

```
Sets a header entry value.
@note Must be called after CreateNewHeader.
```

<a id="sym-953862"></a>

## FPortableObjectFormatDOM::SetLanguage

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 361 · prototype

```
UE_API bool FPortableObjectFormatDOM::SetLanguage(const FString & LanguageCode,const FString & LangPluralForms=TEXT (""))
```

[Разбор связанной реализации](symbols-0954.md#sym-953451)

Комментарий исходника

```
Sets the language.

@param LanguageCode	String representing a Portable Object language code.
@param LangPluralForms	Optional plural forms for the language.  If not provided, defaults will be used if found.
@return	Returns true if the function was able to successfully set the language code and pair it with a known culture, false otherwise.
```

<a id="sym-953863"></a>

## FPortableObjectFormatDOM::AddEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 369 · prototype

```
UE_API bool FPortableObjectFormatDOM::AddEntry(const TSharedRef<FPortableObjectEntry> LocEntry)
```

[Разбор связанной реализации](symbols-0954.md#sym-953452)

Комментарий исходника

```
Adds a translation entry to the Portable Object.

@param LocEntry	The LocPOEntry to add.
@return	Returns true if successful, false otherwise.
```

<a id="sym-953864"></a>

## FPortableObjectFormatDOM::FindEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 372 · prototype

```
UE_API TSharedPtr<FPortableObjectEntry> FPortableObjectFormatDOM::FindEntry(const TSharedRef<const FPortableObjectEntry> LocEntry) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953453)

Комментарий исходника

```
Returns the Portable Object entry that matches the passed in entry or NULL if not found
```

<a id="sym-953865"></a>

## FPortableObjectFormatDOM::FindEntry

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 375 · prototype

```
UE_API TSharedPtr<FPortableObjectEntry> FPortableObjectFormatDOM::FindEntry(const FString & MsgId,const FString & MsgIdPlural,const FString & MsgCtxt) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953454)

Комментарий исходника

```
Returns the Portable Object file entry that matches the passed in parameters or NULL if not found
```

<a id="sym-953866"></a>

## FPortableObjectFormatDOM::SetProjectName

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 378 · function

```
void FPortableObjectFormatDOM::SetProjectName(const FString & ProjName)
```

Выполняет присваивание ProjectName из ProjName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–378

```
378 Записывает в ProjectName значение ProjName
```

<a id="sym-953867"></a>

## FPortableObjectFormatDOM::GetProjectName

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 381 · function

```
FString FPortableObjectFormatDOM::GetProjectName() const
```

AST · строки 381–381

```
381 Возвращает ProjectName
```

<a id="sym-953868"></a>

## FPortableObjectFormatDOM::GetEntriesIterator

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 383 · function

```
FPortableObjectEntries::TConstIterator FPortableObjectFormatDOM::GetEntriesIterator() const
```

Возвращает результат Entries.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает Entries.CreateConstIterator()
```

<a id="sym-953869"></a>

## FPortableObjectFormatDOM::SortEntries

Source/Developer/Localization/Public/PortableObjectFormatDOM.h, строка 388 · prototype

```
UE_API void FPortableObjectFormatDOM::SortEntries()
```

[Разбор связанной реализации](symbols-0954.md#sym-953455)

<a id="sym-953870"></a>

## PortableObjectPipeline::Import

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 67 · prototype

```
bool PortableObjectPipeline::Import(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

[Разбор связанной реализации](symbols-0954.md#sym-953478)

Комментарий исходника

```
Update the given LocTextHelper with the translation data imported from the PO file for the given culture
```

<a id="sym-953871"></a>

## PortableObjectPipeline::ImportAll

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 70 · prototype

```
bool PortableObjectPipeline::ImportAll(FLocTextHelper & InLocTextHelper,const FString & InPOCultureRootPath,const FString & InPOFilename,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bUseCultureDirectory)
```

[Разбор связанной реализации](symbols-0954.md#sym-953479)

Комментарий исходника

```
Update the given LocTextHelper with the translation data imported from the PO file for all cultures
```

<a id="sym-953872"></a>

## PortableObjectPipeline::Export

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 73 · prototype

```
bool PortableObjectPipeline::Export(FLocTextHelper & InLocTextHelper,const FString & InCulture,const FString & InPOFilePath,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bShouldPersistComments)
```

[Разбор связанной реализации](symbols-0954.md#sym-953482)

Комментарий исходника

```
Use the given LocTextHelper to generate a new PO file using the translation data for the given culture
```

<a id="sym-953873"></a>

## PortableObjectPipeline::ExportAll

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 76 · prototype

```
bool PortableObjectPipeline::ExportAll(FLocTextHelper & InLocTextHelper,const FString & InPOCultureRootPath,const FString & InPOFilename,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat,const bool bShouldPersistComments,const bool bUseCultureDirectory)
```

[Разбор связанной реализации](symbols-0954.md#sym-953483)

Комментарий исходника

```
Use the given LocTextHelper to generate a new PO file using the translation data for all cultures
```

<a id="sym-953874"></a>

## PortableObjectPipeline::ConditionIdentityForPO

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 79 · prototype

```
FString PortableObjectPipeline::ConditionIdentityForPO(const FString & Namespace,const FString & Key,const TSharedPtr<FLocMetadataObject> & KeyMetaData,const ELocalizedTextCollapseMode InTextCollapseMode)
```

[Разбор связанной реализации](symbols-0954.md#sym-953486)

Комментарий исходника

```
Given a namespace and key, condition this information so it can be written to the "msgctxt" or "msgid" field of a PO file
```

<a id="sym-953875"></a>

## PortableObjectPipeline::ParseIdentityFromPO

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 82 · prototype

```
void PortableObjectPipeline::ParseIdentityFromPO(const FString & InIdentity,FString & OutNamespace,FString & OutKey)
```

[Разбор связанной реализации](symbols-0954.md#sym-953488)

Комментарий исходника

```
Given the "msgctxt" or "msgid" field of a PO file, split it into the namespace and key
```

<a id="sym-953876"></a>

## PortableObjectPipeline::ConditionArchiveStrForPO

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 85 · prototype

```
FString PortableObjectPipeline::ConditionArchiveStrForPO(const FString & InStr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953490)

Комментарий исходника

```
Given a string, condition it so it can be written as a field of a PO file
```

<a id="sym-953877"></a>

## PortableObjectPipeline::ConditionPOStringForArchive

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 88 · prototype

```
FString PortableObjectPipeline::ConditionPOStringForArchive(const FString & InStr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953491)

Комментарий исходника

```
Given the field of a PO file, condition it back to a clean string
```

<a id="sym-953878"></a>

## PortableObjectPipeline::GetConditionedKeyForExtractedComment

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 91 · prototype

```
FString PortableObjectPipeline::GetConditionedKeyForExtractedComment(const FString & Key)
```

[Разбор связанной реализации](symbols-0954.md#sym-953492)

Комментарий исходника

```
Given a key string, condition it so it can be written as the extracted comment field of a PO file
```

<a id="sym-953879"></a>

## PortableObjectPipeline::GetConditionedReferenceForExtractedComment

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 94 · prototype

```
FString PortableObjectPipeline::GetConditionedReferenceForExtractedComment(const FString & PORefString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953493)

Комментарий исходника

```
Given a source location string, condition it so it can be written as the extracted comment field of a PO file
```

<a id="sym-953880"></a>

## PortableObjectPipeline::GetConditionedDevNotesForExtractedComment

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 97 · prototype

```
FString PortableObjectPipeline::GetConditionedDevNotesForExtractedComment(const FString & DevNotes)
```

[Разбор связанной реализации](symbols-0954.md#sym-953494)

Комментарий исходника

```
Given developer-entered translator context notes, condition it so it can be written as the extracted comment field of a PO file
```

<a id="sym-953881"></a>

## PortableObjectPipeline::GetConditionedInfoMetaDataForExtractedComment

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 100 · prototype

```
FString PortableObjectPipeline::GetConditionedInfoMetaDataForExtractedComment(const FString & KeyName,const FString & ValueString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953495)

Комментарий исходника

```
Given a meta-data value string, condition it so it can be written as the extracted comment field of a PO file
```

<a id="sym-953882"></a>

## PortableObjectPipeline::UpdatePOFileHeaderForSettings

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 103 · prototype

```
void PortableObjectPipeline::UpdatePOFileHeaderForSettings(FPortableObjectFormatDOM & PortableObject,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

[Разбор связанной реализации](symbols-0954.md#sym-953496)

Комментарий исходника

```
Given the collapse mode and PO format, append any extra required meta-data to the PO file header
```

<a id="sym-953883"></a>

## PortableObjectPipeline::PopulateBasicPOFileEntry

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 106 · prototype

```
void PortableObjectPipeline::PopulateBasicPOFileEntry(FPortableObjectEntry & POEntry,const FString & InNamespace,const FString & InKey,const TSharedPtr<FLocMetadataObject> & InKeyMetaData,const FString & InSourceString,const FString & InTranslation,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

[Разбор связанной реализации](symbols-0954.md#sym-953497)

Комментарий исходника

```
Populate the basic data (msgctxt, msgid, msgstr) within a PO entry
```

<a id="sym-953884"></a>

## PortableObjectPipeline::ParseBasicPOFileEntry

Source/Developer/Localization/Public/PortableObjectPipeline.h, строка 109 · prototype

```
void PortableObjectPipeline::ParseBasicPOFileEntry(const FPortableObjectEntry & POEntry,FString & OutNamespace,FString & OutKey,FString & OutSourceString,FString & OutTranslation,const ELocalizedTextCollapseMode InTextCollapseMode,const EPortableObjectFormat InPOFormat)
```

[Разбор связанной реализации](symbols-0954.md#sym-953498)

Комментарий исходника

```
Parse the basic data (msgctxt, msgid, msgstr) from a PO entry
```

<a id="sym-953885"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromString

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 37 · prototype

```
UE_API bool FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromString(const FString & InStr,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

[Разбор связанной реализации](symbols-0954.md#sym-953500)

Комментарий исходника

```
Deserializes an archive from a JSON string.

@param InStr				The JSON string to deserialize from.
@param InArchive			The archive to populate from the JSON data.
@param InManifest		The manifest associated with the archive. May be null, but you won't be able to load archives with a version < FInternationalizationArchive::EFormatVersion::AddedKeys.
@param InNativeArchive	The native archive associated with the archive. May be null.

@return true if deserialization was successful, false otherwise.
```

<a id="sym-953886"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 49 · prototype

```
UE_API bool FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile(const FString & InJsonFile,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

[Разбор связанной реализации](symbols-0954.md#sym-953501)

Комментарий исходника

```
Deserializes an archive from a JSON file.

@param InJsonFile		The path to the JSON file to deserialize from.
@param InArchive			The archive to populate from the JSON data.
@param InManifest		The manifest associated with the archive. May be null, but you won't be able to load archives with a version < FInternationalizationArchive::EFormatVersion::AddedKeys.
@param InNativeArchive	The native archive associated with the archive. May be null.

@return true if deserialization was successful, false otherwise.
```

<a id="sym-953887"></a>

## FJsonInternationalizationArchiveSerializer::SerializeArchiveToString

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 59 · prototype

```
UE_API bool FJsonInternationalizationArchiveSerializer::SerializeArchiveToString(TSharedRef<const FInternationalizationArchive> InArchive,FString & Str)
```

[Разбор связанной реализации](symbols-0954.md#sym-953502)

Комментарий исходника

```
Serializes an archive to a JSON string.

@param InArchive			The archive data to serialize.
@param Str				The string to fill with the JSON data.

@return true if serialization was successful, false otherwise.
```

<a id="sym-953888"></a>

## FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 69 · prototype

```
UE_API bool FJsonInternationalizationArchiveSerializer::SerializeArchiveToFile(TSharedRef<const FInternationalizationArchive> InArchive,const FString & InJsonFile)
```

[Разбор связанной реализации](symbols-0954.md#sym-953503)

Комментарий исходника

```
Serializes an archive to a JSON string.

@param InArchive			The archive data to serialize.
@param InJsonFile			The path to the JSON file to serialize to.

@return true if serialization was successful, false otherwise.
```

<a id="sym-953889"></a>

## FJsonInternationalizationArchiveSerializer::FStructuredArchiveEntry::FStructuredArchiveEntry

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 78 · function

```
FJsonInternationalizationArchiveSerializer::FStructuredArchiveEntry::FStructuredArchiveEntry(const FString & InNamespace)
```

AST · строки 78–81

```
79 Инициализирует — : Namespace(InNamespace)
80 Пустое тело функции.
```

<a id="sym-953890"></a>

## FJsonInternationalizationArchiveSerializer::DeserializeInternal

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 98 · prototype

```
bool FJsonInternationalizationArchiveSerializer::DeserializeInternal(UE::Json::FConstObject InJsonObj,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

[Разбор связанной реализации](symbols-0954.md#sym-953504)

Комментарий исходника

```
Deserializes an archive from a JSON object.

@param InJsonObj			The JSON object to serialize from.
@param InArchive			The archive to populate from the JSON data.
@param InManifest		The manifest associated with the archive. May be null, but you won't be able to load archives with a version < FInternationalizationArchive::EFormatVersion::AddedKeys.
@param InNativeArchive	The native archive associated with the archive. May be null.

@return true if deserialization was successful, false otherwise.
```

<a id="sym-953891"></a>

## FJsonInternationalizationArchiveSerializer::SerializeInternal

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 107 · prototype

```
bool FJsonInternationalizationArchiveSerializer::SerializeInternal(TSharedRef<const FInternationalizationArchive> InArchive,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0954.md#sym-953505)

Комментарий исходника

```
Convert a Internationalization archive to a JSON object.

@param InArchive The Internationalization archive object to serialize from.
@param JsonObj The Json object that will store the data.
@return true if serialization was successful, false otherwise.
```

<a id="sym-953892"></a>

## FJsonInternationalizationArchiveSerializer::JsonObjToArchive

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 120 · prototype

```
bool FJsonInternationalizationArchiveSerializer::JsonObjToArchive(UE::Json::FConstObject InJsonObj,const FString & ParentNamespace,TSharedRef<FInternationalizationArchive> InArchive,TSharedPtr<const FInternationalizationManifest> InManifest,TSharedPtr<const FInternationalizationArchive> InNativeArchive)
```

[Разбор связанной реализации](symbols-0954.md#sym-953506)

Комментарий исходника

```
Recursive function that will traverse the JSON object and populate an archive.

@param InJsonObj			The JSON object to serialize from.
@param ParentNamespace	The namespace of the parent JSON object.
@param InArchive			The archive to populate from the JSON data.
@param InManifest		The manifest associated with the archive. May be null, but you won't be able to load archives with a version < FInternationalizationArchive::EFormatVersion::AddedKeys.
@param InNativeArchive	The native archive associated with the archive. May be null.

@return true if successful, false otherwise.
```

<a id="sym-953893"></a>

## FJsonInternationalizationArchiveSerializer::GenerateStructuredData

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 128 · prototype

```
void FJsonInternationalizationArchiveSerializer::GenerateStructuredData(TSharedRef<const FInternationalizationArchive> InArchive,TSharedPtr<FStructuredArchiveEntry> RootElement)
```

[Разбор связанной реализации](symbols-0954.md#sym-953507)

Комментарий исходника

```
Takes a Internationalization archive and arranges the data into a hierarchy based on namespace.

@param InArchive The Internationalization archive.
@param RootElement The root element of the structured data.
```

<a id="sym-953894"></a>

## FJsonInternationalizationArchiveSerializer::SortStructuredData

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 135 · prototype

```
void FJsonInternationalizationArchiveSerializer::SortStructuredData(TSharedPtr<FStructuredArchiveEntry> InElement)
```

[Разбор связанной реализации](symbols-0954.md#sym-953508)

Комментарий исходника

```
Goes through the structured, hierarchy based, archive data and does a non-culture specific sort on namespaces and default text.

@param RootElement The root element of the structured data.
```

<a id="sym-953895"></a>

## FJsonInternationalizationArchiveSerializer::StructuredDataToJsonObj

Source/Developer/Localization/Public/Serialization/JsonInternationalizationArchiveSerializer.h, строка 143 · prototype

```
void FJsonInternationalizationArchiveSerializer::StructuredDataToJsonObj(TSharedPtr<const FStructuredArchiveEntry> InElement,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0954.md#sym-953511)

Комментарий исходника

```
Populates a JSON object from Internationalization archive data that has been structured based on namespace.

@param InElement Internationalization archive data structured based on namespace.
@param JsonObj JSON object to be populated.
```

<a id="sym-953896"></a>

## FJsonInternationalizationManifestSerializer::DeserializeManifestFromString

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 33 · prototype

```
UE_API bool FJsonInternationalizationManifestSerializer::DeserializeManifestFromString(const FString & InStr,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName=FName ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953513)

Комментарий исходника

```
Deserializes a Internationalization manifest from a JSON string.

@param InStr The JSON string to deserialize from.
@param Manifest The populated Internationalization manifest.
@return true if deserialization was successful, false otherwise.
```

<a id="sym-953897"></a>

## FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 42 · prototype

```
UE_API bool FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile(const FString & InJsonFile,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName=FName ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953514)

Комментарий исходника

```
Deserializes a Internationalization manifest from a JSON file.

@param InJsonFile The path to the JSON file to deserialize from.
@param Manifest The populated Internationalization manifest.
@return true if deserialization was successful, false otherwise.
```

<a id="sym-953898"></a>

## FJsonInternationalizationManifestSerializer::SerializeManifestToString

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 51 · prototype

```
UE_API bool FJsonInternationalizationManifestSerializer::SerializeManifestToString(TSharedRef<const FInternationalizationManifest> Manifest,FString & Str)
```

[Разбор связанной реализации](symbols-0954.md#sym-953515)

Комментарий исходника

```
Serializes a Internationalization manifest to a JSON string.

@param Manifest The Internationalization manifest data to serialize.
@param Str The string to serialize into.
@return true if serialization was successful, false otherwise.
```

<a id="sym-953899"></a>

## FJsonInternationalizationManifestSerializer::SerializeManifestToFile

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 60 · prototype

```
UE_API bool FJsonInternationalizationManifestSerializer::SerializeManifestToFile(TSharedRef<const FInternationalizationManifest> Manifest,const FString & InJsonFile)
```

[Разбор связанной реализации](symbols-0954.md#sym-953516)

Комментарий исходника

```
Serializes a Internationalization manifest to a JSON file.

@param Manifest The Internationalization manifest data to serialize.
@param InJsonFile The path to the JSON file to serialize to.
@return true if serialization was successful, false otherwise.
```

<a id="sym-953900"></a>

## FJsonInternationalizationManifestSerializer::SortManifest

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 65 · prototype

```
UE_API void FJsonInternationalizationManifestSerializer::SortManifest(const TSharedRef<FInternationalizationManifest> & Manifest)
```

[Разбор связанной реализации](symbols-0954.md#sym-953517)

Комментарий исходника

```
Sort an Internationalization manifest as if it had been serialized and then deserialized from JSON.
```

<a id="sym-953901"></a>

## FJsonInternationalizationManifestSerializer::FStructuredEntry::FStructuredEntry

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 71 · function

```
FJsonInternationalizationManifestSerializer::FStructuredEntry::FStructuredEntry(const FString & InNamespace)
```

AST · строки 71–74

```
72 Инициализирует — : Namespace(InNamespace)
73 Пустое тело функции.
```

<a id="sym-953902"></a>

## FJsonInternationalizationManifestSerializer::DeserializeInternal

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 89 · prototype

```
bool FJsonInternationalizationManifestSerializer::DeserializeInternal(UE::Json::FConstObject InJsonObj,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953518)

Комментарий исходника

```
Convert a JSON object to a Internationalization manifest.

@param InJsonObj The JSON object to serialize from.
@param Manifest The Internationalization manifest that will store the data.

@return true if deserialization was successful, false otherwise.
```

<a id="sym-953903"></a>

## FJsonInternationalizationManifestSerializer::SerializeInternal

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 99 · prototype

```
bool FJsonInternationalizationManifestSerializer::SerializeInternal(TSharedRef<const FInternationalizationManifest> InManifest,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0954.md#sym-953519)

Комментарий исходника

```
Convert a Internationalization manifest to a JSON object.

@param InManifest The Internationalization manifest object to serialize from.
@param JsonObj The Json object that will store the data.

@return true if serialization was successful, false otherwise.
```

<a id="sym-953904"></a>

## FJsonInternationalizationManifestSerializer::JsonObjToManifest

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 110 · prototype

```
bool FJsonInternationalizationManifestSerializer::JsonObjToManifest(UE::Json::FConstObject InJsonObj,FString InNamespace,TSharedRef<FInternationalizationManifest> Manifest,const FName PlatformName)
```

[Разбор связанной реализации](symbols-0954.md#sym-953520)

Комментарий исходника

```
Recursive function that will traverse the JSON object and populate a Internationalization manifest.

@param InJsonObj The JSON object.
@param InNamespace The namespace of the parent JSON object.
@param Manifest The Internationalization manifest that will store the data.

@return true if successful, false otherwise.
```

<a id="sym-953905"></a>

## FJsonInternationalizationManifestSerializer::GenerateStructuredData

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 118 · prototype

```
void FJsonInternationalizationManifestSerializer::GenerateStructuredData(TSharedRef<const FInternationalizationManifest> InManifest,TSharedPtr<FStructuredEntry> RootElement)
```

[Разбор связанной реализации](symbols-0954.md#sym-953521)

Комментарий исходника

```
Takes a Internationalization manifest and arranges the data into a hierarchy based on namespace.

@param InManifest The Internationalization manifest.
@param RootElement The root element of the structured data.
```

<a id="sym-953906"></a>

## FJsonInternationalizationManifestSerializer::SortStructuredData

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 125 · prototype

```
void FJsonInternationalizationManifestSerializer::SortStructuredData(TSharedPtr<FStructuredEntry> InElement)
```

[Разбор связанной реализации](symbols-0954.md#sym-953522)

Комментарий исходника

```
Goes through the structured, hierarchy based, manifest data and does a non-culture specific sort on namespaces, default text, and key.

@param RootElement The root element of the structured data.
```

<a id="sym-953907"></a>

## FJsonInternationalizationManifestSerializer::StructuredDataToManifest

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 133 · prototype

```
void FJsonInternationalizationManifestSerializer::StructuredDataToManifest(const TSharedPtr<const FStructuredEntry> & InElement,const TSharedRef<FInternationalizationManifest> & Manifest)
```

[Разбор связанной реализации](symbols-0954.md#sym-953526)

Комментарий исходника

```
Populates an Internationalization manifest from data that has been structured based on namespace.

@param InElement The structured data.
@param Manifest The Internationalization manifest that will store the data.
```

<a id="sym-953908"></a>

## FJsonInternationalizationManifestSerializer::StructuredDataToJsonObj

Source/Developer/Localization/Public/Serialization/JsonInternationalizationManifestSerializer.h, строка 141 · prototype

```
void FJsonInternationalizationManifestSerializer::StructuredDataToJsonObj(TSharedPtr<const FStructuredEntry> InElement,UE::Json::FObject JsonObj,UE::Json::FAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0954.md#sym-953527)

Комментарий исходника

```
Populates a JSON object from Internationalization manifest data that has been structured based on namespace.

@param InElement Internationalization manifest data structured based on namespace.
@param JsonObj JSON object to be populated.
```

<a id="sym-953909"></a>

## FJsonInternationalizationMetaDataSerializer::DeserializeMetadata

Source/Developer/Localization/Public/Serialization/JsonInternationalizationMetadataSerializer.h, строка 22 · prototype

```
UE_API void FJsonInternationalizationMetaDataSerializer::DeserializeMetadata(UE::Json::FConstObject JsonObj,TSharedPtr<FLocMetadataObject> & OutMetadataObj)
```

[Разбор связанной реализации](symbols-0954.md#sym-953531)

Комментарий исходника

```
Deserializes manifest metadata from a JSON object.

@param JsonObj The JSON object to deserialize from.
@param OutMetadataObj The resulting metadata object, or an unmodified object if the serialize is not successful.
```

<a id="sym-953910"></a>

## FJsonInternationalizationMetaDataSerializer::SerializeMetadata

Source/Developer/Localization/Public/Serialization/JsonInternationalizationMetadataSerializer.h, строка 30 · prototype

```
UE_API void FJsonInternationalizationMetaDataSerializer::SerializeMetadata(const TSharedRef<FLocMetadataObject> Metadata,UE::Json::FValue & OutJsonObj,UE::Json::FAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0954.md#sym-953532)

Комментарий исходника

```
Serializes manifest metadata object to a JSON object.

@param Metadata The Internationalization metadata to serialize.
@param OutJsonObj The resulting JSON object or an unmodified object if the serialize is not successful.
```

<a id="sym-953911"></a>

## FJsonInternationalizationMetaDataSerializer::MetadataToString

Source/Developer/Localization/Public/Serialization/JsonInternationalizationMetadataSerializer.h, строка 37 · prototype

```
UE_API FString FJsonInternationalizationMetaDataSerializer::MetadataToString(const TSharedPtr<FLocMetadataObject> Metadata)
```

[Разбор связанной реализации](symbols-0954.md#sym-953533)

Комментарий исходника

```
Utility function that will convert metadata to string using the JSON metadata serializer.

@param Metadata The Internationalization metadata to convert to string.
```

<a id="sym-953912"></a>

## ENUM_CLASS_FLAGS

Source/Developer/Localization/Public/TextLocalizationResourceGenerator.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EGenerateLocResFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-953913"></a>

## FTextLocalizationResourceGenerator::GenerateLocMeta

Source/Developer/Localization/Public/TextLocalizationResourceGenerator.h, строка 40 · prototype

```
bool FTextLocalizationResourceGenerator::GenerateLocMeta(const FLocTextHelper & InLocTextHelper,const FString & InResourceName,FTextLocalizationMetaDataResource & OutLocMeta)
```

[Разбор связанной реализации](symbols-0954.md#sym-953537)

Комментарий исходника

```
Given a loc text helper, generate a compiled LocMeta resource.
```

<a id="sym-953914"></a>

## FTextLocalizationResourceGenerator::GenerateLocRes

Source/Developer/Localization/Public/TextLocalizationResourceGenerator.h, строка 45 · prototype

```
bool FTextLocalizationResourceGenerator::GenerateLocRes(const FLocTextHelper & InLocTextHelper,const FString & InCultureToGenerate,const EGenerateLocResFlags InGenerateFlags,const FTextKey & InLocResID,FTextLocalizationResource & OutPlatformAgnosticLocRes,TMap<FName,TSharedRef<FTextLocalizationResource>> & OutPerPlatformLocRes,const int32 InPriority=0)
```

[Разбор связанной реализации](symbols-0954.md#sym-953538)

Комментарий исходника

```
Given a loc text helper, generate a compiled LocRes resource for the given culture.
```

<a id="sym-953915"></a>

## FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig

Source/Developer/Localization/Public/TextLocalizationResourceGenerator.h, строка 50 · prototype

```
bool FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig(const FString & InConfigFilePath,const EGenerateLocResFlags InGenerateFlags)
```

[Разбор связанной реализации](symbols-0954.md#sym-953541)

Комментарий исходника

```
Given a config file, generate a compiled LocRes resource for the active culture and use it to update the live-entries in the localization manager.
```

<a id="sym-953916"></a>

## FUserGeneratedContentLocalizationDescriptor::InitializeFromProject

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 68 · prototype

```
UE_API void FUserGeneratedContentLocalizationDescriptor::InitializeFromProject(const ELocalizedTextSourceCategory LocalizationCategory=ELocalizedTextSourceCategory::Game)
```

[Разбор связанной реализации](symbols-0954.md#sym-953543)

Комментарий исходника

```
Initialize the NativeCulture and CulturesToGenerate values based on the settings of the currently loaded Unreal project.
@param LocalizationCategory What category is the localization targets being used with this descriptor?
```

<a id="sym-953917"></a>

## FUserGeneratedContentLocalizationDescriptor::Validate

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 77 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::Validate(const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor)
```

[Разбор связанной реализации](symbols-0954.md#sym-953545)

Комментарий исходника

```
Validate that this descriptor isn't using cultures that aren't present in the CulturesToGenerate of the given default.
  - If the NativeCulture is invalid, reset it to the value from the default.
  - If CulturesToGenerate contains invalid entries then remove those from the array.

@return True if this descriptor was valid and no changes were made. False if this descriptor was invalid and had default changes applied.
```

<a id="sym-953918"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonObject

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 82 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::ToJsonObject(TSharedPtr<FJsonObject> & OutJsonObject) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953547)

Комментарий исходника

```
Save the settings to a JSON object/file.
```

<a id="sym-953919"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonString

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 83 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::ToJsonString(FString & OutJsonString) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953548)

<a id="sym-953920"></a>

## FUserGeneratedContentLocalizationDescriptor::ToJsonFile

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 84 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::ToJsonFile(const TCHAR * InFilename) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953549)

<a id="sym-953921"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonObject

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 89 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::FromJsonObject(TSharedRef<const FJsonObject> InJsonObject)
```

[Разбор связанной реализации](symbols-0954.md#sym-953550)

Комментарий исходника

```
Load the settings from a JSON object/file.
```

<a id="sym-953922"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonString

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 90 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::FromJsonString(const FString & InJsonString)
```

[Разбор связанной реализации](symbols-0954.md#sym-953551)

<a id="sym-953923"></a>

## FUserGeneratedContentLocalizationDescriptor::FromJsonFile

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 91 · prototype

```
UE_API bool FUserGeneratedContentLocalizationDescriptor::FromJsonFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0954.md#sym-953552)

<a id="sym-953924"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetNameFieldName

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 190 · prototype

```
FStringView UserGeneratedContentLocalization::GetLocalizationTargetNameFieldName()
```

[Разбор связанной реализации](symbols-0954.md#sym-953555)

Комментарий исходника

```
Gets the name of the custom plugin field used to store the localization target name.
```

<a id="sym-953925"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetName

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 195 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetName(const TSharedRef<IPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-0954.md#sym-953556)

Комментарий исходника

```
Utility to get the name of the UGC localization target that would be used by the given plugin.
```

<a id="sym-953926"></a>

## UserGeneratedContentLocalization::SetLocalizationTargetName

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 202 · prototype

```
bool UserGeneratedContentLocalization::SetLocalizationTargetName(const TSharedRef<IPlugin> & Plugin,const FString & LocalizationTargetName,bool bUseSourceControl,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-0954.md#sym-953557)

Комментарий исходника

```
Utility to set the name of the UGC localization target that will be used by the given plugin.
```

<a id="sym-953927"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 209 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const TSharedRef<IPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-0954.md#sym-953558)

Комментарий исходника

```
Utility to get the path of the UGC localization target directory that would be used by the given plugin.
```

<a id="sym-953928"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 214 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const TSharedRef<IPlugin> & Plugin,const FString & LocalizationTargetRootDirectoryOverride)
```

[Разбор связанной реализации](symbols-0954.md#sym-953559)

Комментарий исходника

```
Utility to get the path of the UGC localization target directory that would be used by the given plugin, based on the given root directory override (@see FExportLocalizationOptions).
```

<a id="sym-953929"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 219 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const FString & LocalizationTargetName,const FString & PluginContentDirectory)
```

[Разбор связанной реализации](symbols-0954.md#sym-953560)

Комментарий исходника

```
Utility to get the path of the UGC localization target that would be used by the given target name and directory.
```

<a id="sym-953930"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetDirectory

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 224 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetDirectory(const FString & LocalizationTargetName,const FString & PluginContentDirectory,const FString & LocalizationTargetRootDirectoryOverride)
```

[Разбор связанной реализации](symbols-0954.md#sym-953561)

Комментарий исходника

```
Utility to get the path of the UGC localization target that would be used by the given target name and directory, based on the given root directory override (@see FExportLocalizationOptions).
```

<a id="sym-953931"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetUGCLocFile

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 229 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetUGCLocFile(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory)
```

[Разбор связанной реализации](symbols-0954.md#sym-953562)

Комментарий исходника

```
Utility to get the UGCLoc file for for the given UGC localization target name and directory.
```

<a id="sym-953932"></a>

## UserGeneratedContentLocalization::GetLocalizationTargetPOFile

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 234 · prototype

```
FString UserGeneratedContentLocalization::GetLocalizationTargetPOFile(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory,const FString & Culture)
```

[Разбор связанной реализации](symbols-0954.md#sym-953563)

Комментарий исходника

```
Utility to get the PO file for for the given UGC localization target name and directory, and the given culture.
```

<a id="sym-953933"></a>

## UserGeneratedContentLocalization::PreWriteFileWithSCC

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 240 · prototype

```
void UserGeneratedContentLocalization::PreWriteFileWithSCC(const FString & Filename,const bool bUseSourceControl=true)
```

[Разбор связанной реализации](symbols-0954.md#sym-953564)

Комментарий исходника

```
Utility to prepare a SCC managed file for writing.
```

<a id="sym-953934"></a>

## UserGeneratedContentLocalization::PostWriteFileWithSCC

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 246 · prototype

```
void UserGeneratedContentLocalization::PostWriteFileWithSCC(const FString & Filename,const bool bUseSourceControl=true)
```

[Разбор связанной реализации](symbols-0954.md#sym-953565)

Комментарий исходника

```
Utility to update a SCC managed file after writing.
```

<a id="sym-953935"></a>

## UserGeneratedContentLocalization::CreateLocFileNotifies

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 251 · prototype

```
FLocFileSCCNotifies UserGeneratedContentLocalization::CreateLocFileNotifies(const bool bUseSourceControl=true)
```

[Разбор связанной реализации](symbols-0954.md#sym-953566)

Комментарий исходника

```
Create a loc file notifies helper that will use source control if currently enabled.
```

<a id="sym-953936"></a>

## UserGeneratedContentLocalization::ExportLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 263 · prototype

```
bool UserGeneratedContentLocalization::ExportLocalization(TArrayView<const TSharedRef<IPlugin>> Plugins,const FExportLocalizationOptions & ExportOptions,TFunctionRef<int32 (const FString &,FString &)> CommandletExecutor)
```

[Разбор связанной реализации](symbols-0954.md#sym-953570)

Комментарий исходника

```
Export UGC localization for the given plugins.

@param Plugins				The list of plugins to export.
@param ExportOptions			Options controlling how to export the localization data.
@param CommandletExecutor	Callback used to actually execute the gather commandlet:
								This should execute an editor with `-run=GatherText -config="..."`, where the config argument is the first argument passed to this callback.
								The second argument should be filled with the raw log output from running the commandlet process.
								The return value is the exit code of the commandlet process (where zero means success).
```

<a id="sym-953937"></a>

## UserGeneratedContentLocalization::CompileLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 271 · prototype

```
bool UserGeneratedContentLocalization::CompileLocalization(TArrayView<const TSharedRef<IPlugin>> Plugins,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953574)

Комментарий исходника

```
Compile UGC localization (if present) for the given plugins, producing LocMeta and LocRes files for consumption by the engine.

@param Plugins				The list of plugins to compile.
@param DefaultDescriptor		An optional default UGC localization descriptor to validate any loaded UGC localization descriptors against prior to compiling the localization data.
```

<a id="sym-953938"></a>

## UserGeneratedContentLocalization::CompileLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 281 · prototype

```
bool UserGeneratedContentLocalization::CompileLocalization(const FString & LocalizationTargetName,const FString & LocalizationTargetInputDirectory,const FString & LocalizationTargetOutputDirectory,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953575)

Комментарий исходника

```
Compile UGC localization (if present) for the given localization target, producing LocMeta and LocRes files for consumption by the engine.

@param LocalizationTargetName			The target name being compiled (@see GetLocalizationTargetName).
@param LocalizationTargetInputDirectory	The directory we'll read the source localization data from when compiling the plugin (@see GetLocalizationTargetDirectory).
@param LocalizationTargetOutputDirectory	The directory we'll write the LocMeta and LocRes data to when compiling the plugin.
@param DefaultDescriptor					An optional default UGC localization descriptor to validate any loaded UGC localization descriptors against prior to compiling the localization data.
```

<a id="sym-953939"></a>

## UserGeneratedContentLocalization::LoadLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 292 · prototype

```
ELoadLocalizationResult UserGeneratedContentLocalization::LoadLocalization(const FString & LocalizationTargetName,const FString & LocalizationTargetDirectory,TSharedPtr<FLocTextHelper> & OutLocTextHelper,const FUserGeneratedContentLocalizationDescriptor * DefaultDescriptor=nullptr)
```

[Разбор связанной реализации](symbols-0954.md#sym-953577)

Комментарий исходника

```
Load UGC localization source data for the given localization target.
@note This is typically only needed for compilation (which does it internally), but can also be useful if you have other processes that need to read the source data.

@param LocalizationTargetName		The target name being loaded (@see GetLocalizationTargetName).
@param LocalizationTargetDirectory	The directory we'll read the source localization data from (@see GetLocalizationTargetDirectory).
@param OutLocTextHelper				The LocTextHelper to fill with manifest/archive data, re-generated from the source data.
@param DefaultDescriptor				An optional default UGC localization descriptor to validate any loaded UGC localization descriptors against prior to loading the localization data.
```

<a id="sym-953940"></a>

## UserGeneratedContentLocalization::MergeLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 306 · prototype

```
bool UserGeneratedContentLocalization::MergeLocalization(const FString & SourceLocalizationTargetName,const FString & SourceLocalizationTargetDirectory,const FString & DestLocalizationTargetName,const FString & DestLocalizationTargetDirectory,const EMergeLocalizationMode MergeMode,const bool bOnlyIfSourceFileNewer,const bool bUseSourceControl=true)
```

[Разбор связанной реализации](symbols-0954.md#sym-953579)

Комментарий исходника

```
Merge the PO file data of two UGC localization targets together, so that any PO entries with translations from source are present in dest. Whether the translation from source is actually applied to dest depends on the MergeMode.
@note Dest does not have to currently exist prior to the merge.

@param SourceLocalizationTargetName		The name of the source localization target (@see GetLocalizationTargetName).
@param SourceLocalizationTargetDirectory	The directory of the source localization target (@see GetLocalizationTargetDirectory).
@param DestLocalizationTargetName		The name of the dest localization target (@see GetLocalizationTargetName).
@param DestLocalizationTargetDirectory	The directory of the dest localization target (@see GetLocalizationTargetDirectory).
@param MergeMode							When should an existing translation from source be applied to dest?
@param bOnlyIfSourceFileNewer			True if we should only merge from source -> dest if the source file is newer than the dest file.
@param bUseSourceControl					Pass false as an optimization if you knew for certain that DestLocalizationTargetDirectory is outside of source control, otherwise pass true.
```

<a id="sym-953941"></a>

## UserGeneratedContentLocalization::CleanupLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 316 · prototype

```
void UserGeneratedContentLocalization::CleanupLocalization(TArrayView<const TSharedRef<IPlugin>> PluginsToClean,const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-0954.md#sym-953584)

Комментарий исходника

```
Cleanup UGC localization that is no longer relevant based on the given descriptor.

@param PluginsToClean		The list of plugins to cleanup.
@param PluginsToRemove		The list of plugins to remove any localization data for, regardless of the UGC localization descriptor.
@param DefaultDescriptor		The default UGC localization descriptor to filter existing UGC localization data against (things that don't pass the filter will be cleaned).
@param bSilent				True to silently delete localization data that doesn't pass the filter, or false to confirm with the user (via a dialog).
```

<a id="sym-953942"></a>

## UserGeneratedContentLocalization::CleanupLocalization

Source/Developer/Localization/Public/UserGeneratedContentLocalization.h, строка 317 · prototype

```
void UserGeneratedContentLocalization::CleanupLocalization(TArrayView<const TSharedRef<IPlugin>> PluginsToClean,TArrayView<const TSharedRef<IPlugin>> PluginsToRemove,const FUserGeneratedContentLocalizationDescriptor & DefaultDescriptor,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-0954.md#sym-953585)

<a id="sym-953943"></a>

## FDefaultLocalizationServiceProvider::Init

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 9 · function

```
void FDefaultLocalizationServiceProvider::Init(bool bForceConnection)
```

AST · строки 9–12

```
11 Вызывает FMessageLog("LocalizationService").Info(LOCTEXT("LocalizationServiceDisabled", "Localization service is disabled"))
```

<a id="sym-953944"></a>

## FDefaultLocalizationServiceProvider::Close

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 14 · function

```
void FDefaultLocalizationServiceProvider::Close()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-953945"></a>

## FDefaultLocalizationServiceProvider::GetStatusText

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 19 · function

```
FText FDefaultLocalizationServiceProvider::GetStatusText() const
```

Возвращает результат LOCTEXT с аргументами "LocalizationServiceDisabled", "Localization service is disabled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("LocalizationServiceDisabled", "Localization service is disabled")
```

<a id="sym-953946"></a>

## FDefaultLocalizationServiceProvider::IsAvailable

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 24 · function

```
bool FDefaultLocalizationServiceProvider::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-953947"></a>

## FDefaultLocalizationServiceProvider::IsEnabled

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 29 · function

```
bool FDefaultLocalizationServiceProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-953948"></a>

## FDefaultLocalizationServiceProvider::GetName

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 34 · function

```
const FName & FDefaultLocalizationServiceProvider::GetName(void) const
```

Границы Ctags · строки 34–38

```
36 Объявляет — static FName ProviderName("None");
37 Возвращает ProviderName
```

<a id="sym-953949"></a>

## FDefaultLocalizationServiceProvider::GetDisplayName

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 40 · function

```
const FText FDefaultLocalizationServiceProvider::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DefaultLocalizationServiceProviderDisplayName", "None". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("DefaultLocalizationServiceProviderDisplayName", "None")
```

<a id="sym-953950"></a>

## FDefaultLocalizationServiceProvider::GetState

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 45 · function

```
ELocalizationServiceOperationCommandResult::Type FDefaultLocalizationServiceProvider::GetState(const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,TArray<TSharedRef<ILocalizationServiceState,ESPMode::ThreadSafe>> & OutState,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

AST · строки 45–48

```
47 Возвращает ELocalizationServiceOperationCommandResult::Failed
```

<a id="sym-953951"></a>

## FDefaultLocalizationServiceProvider::Execute

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 50 · function

```
ELocalizationServiceOperationCommandResult::Type FDefaultLocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,ELocalizationServiceOperationConcurrency::Type InConcurrency,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate)
```

AST · строки 50–53

```
52 Возвращает ELocalizationServiceOperationCommandResult::Failed
```

<a id="sym-953952"></a>

## FDefaultLocalizationServiceProvider::CanCancelOperation

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 55 · function

```
bool FDefaultLocalizationServiceProvider::CanCancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-953953"></a>

## FDefaultLocalizationServiceProvider::CancelOperation

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 60 · function

```
void FDefaultLocalizationServiceProvider::CancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-953954"></a>

## FDefaultLocalizationServiceProvider::Tick

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 64 · function

```
void FDefaultLocalizationServiceProvider::Tick()
```

AST · строки 64–67

```
65 Пустое тело функции.
```

<a id="sym-953955"></a>

## FDefaultLocalizationServiceProvider::CustomizeSettingsDetails

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 70 · function

```
void FDefaultLocalizationServiceProvider::CustomizeSettingsDetails(IDetailCategoryBuilder & DetailCategoryBuilder) const
```

AST · строки 70–73

```
71 Пустое тело функции.
```

<a id="sym-953956"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetDetails

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 75 · function

```
void FDefaultLocalizationServiceProvider::CustomizeTargetDetails(IDetailCategoryBuilder & DetailCategoryBuilder,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-953957"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetToolbar

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 80 · function

```
void FDefaultLocalizationServiceProvider::CustomizeTargetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

AST · строки 80–83

```
81 Пустое тело функции.
```

<a id="sym-953958"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetSetToolbar

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.cpp, строка 85 · function

```
void FDefaultLocalizationServiceProvider::CustomizeTargetSetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet) const
```

AST · строки 85–88

```
86 Пустое тело функции.
```

<a id="sym-953959"></a>

## FDefaultLocalizationServiceProvider::Init

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 22 · prototype

```
void FDefaultLocalizationServiceProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0954.md#sym-953943)

Комментарий исходника

```
ILocalizationServiceProvider implementation
```

<a id="sym-953960"></a>

## FDefaultLocalizationServiceProvider::Close

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 23 · prototype

```
void FDefaultLocalizationServiceProvider::Close()
```

[Разбор связанной реализации](symbols-0954.md#sym-953944)

<a id="sym-953961"></a>

## FDefaultLocalizationServiceProvider::GetStatusText

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 24 · prototype

```
FText FDefaultLocalizationServiceProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953945)

<a id="sym-953962"></a>

## FDefaultLocalizationServiceProvider::IsAvailable

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 25 · prototype

```
bool FDefaultLocalizationServiceProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953946)

<a id="sym-953963"></a>

## FDefaultLocalizationServiceProvider::IsEnabled

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 26 · prototype

```
bool FDefaultLocalizationServiceProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953947)

<a id="sym-953964"></a>

## FDefaultLocalizationServiceProvider::GetName

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 27 · prototype

```
const FName & FDefaultLocalizationServiceProvider::GetName(void) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953948)

<a id="sym-953965"></a>

## FDefaultLocalizationServiceProvider::GetDisplayName

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 28 · prototype

```
const FText FDefaultLocalizationServiceProvider::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0954.md#sym-953949)

<a id="sym-953966"></a>

## FDefaultLocalizationServiceProvider::GetState

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 29 · prototype

```
ELocalizationServiceOperationCommandResult::Type FDefaultLocalizationServiceProvider::GetState(const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,TArray<TSharedRef<ILocalizationServiceState,ESPMode::ThreadSafe>> & OutState,ELocalizationServiceCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0954.md#sym-953950)

<a id="sym-953967"></a>

## FDefaultLocalizationServiceProvider::Execute

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 30 · prototype

```
ELocalizationServiceOperationCommandResult::Type FDefaultLocalizationServiceProvider::Execute(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation,const TArray<FLocalizationServiceTranslationIdentifier> & InTranslationIds,ELocalizationServiceOperationConcurrency::Type InConcurrency=ELocalizationServiceOperationConcurrency::Synchronous,const FLocalizationServiceOperationComplete & InOperationCompleteDelegate=FLocalizationServiceOperationComplete ())
```

[Разбор связанной реализации](symbols-0954.md#sym-953951)

<a id="sym-953968"></a>

## FDefaultLocalizationServiceProvider::CanCancelOperation

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 31 · prototype

```
bool FDefaultLocalizationServiceProvider::CanCancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953952)

<a id="sym-953969"></a>

## FDefaultLocalizationServiceProvider::CancelOperation

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 32 · prototype

```
void FDefaultLocalizationServiceProvider::CancelOperation(const TSharedRef<ILocalizationServiceOperation,ESPMode::ThreadSafe> & InOperation)
```

[Разбор связанной реализации](symbols-0954.md#sym-953953)

<a id="sym-953970"></a>

## FDefaultLocalizationServiceProvider::Tick

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 33 · prototype

```
void FDefaultLocalizationServiceProvider::Tick()
```

[Разбор связанной реализации](symbols-0954.md#sym-953954)

<a id="sym-953971"></a>

## FDefaultLocalizationServiceProvider::CustomizeSettingsDetails

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 35 · prototype

```
void FDefaultLocalizationServiceProvider::CustomizeSettingsDetails(IDetailCategoryBuilder & DetailCategoryBuilder) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953955)

<a id="sym-953972"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetDetails

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 36 · prototype

```
void FDefaultLocalizationServiceProvider::CustomizeTargetDetails(IDetailCategoryBuilder & DetailCategoryBuilder,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953956)

<a id="sym-953973"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetToolbar

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 37 · prototype

```
void FDefaultLocalizationServiceProvider::CustomizeTargetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTarget> LocalizationTarget) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953957)

<a id="sym-953974"></a>

## FDefaultLocalizationServiceProvider::CustomizeTargetSetToolbar

Source/Developer/LocalizationService/Private/DefaultLocalizationServiceProvider.h, строка 38 · prototype

```
void FDefaultLocalizationServiceProvider::CustomizeTargetSetToolbar(TSharedRef<FExtender> & MenuExtender,TWeakObjectPtr<ULocalizationTargetSet> LocalizationTargetSet) const
```

[Разбор связанной реализации](symbols-0954.md#sym-953958)

<a id="sym-953975"></a>

## LocalizationServiceHelpers::GetSettingsIni

Source/Developer/LocalizationService/Private/LocalizationServiceHelpers.cpp, строка 15 · function

```
const FString & LocalizationServiceHelpers::GetSettingsIni()
```

Границы Ctags · строки 15–31

```
17 Если (ILocalizationServiceModule::Get().GetUseGlobalSettings())
19   Возвращает GetGlobalSettingsIni()
21 Иначе
23   Объявляет — static FString LocalizationServiceSettingsIni;
24   Если (LocalizationServiceSettingsIni.Len() == 0)
26     Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
27     Вызывает Context.Load(TEXT("LocalizationServiceSettings"), LocalizationServiceSettingsIni)
29   Возвращает LocalizationServiceSettingsIni
```

<a id="sym-953976"></a>

## LocalizationServiceHelpers::GetGlobalSettingsIni

Source/Developer/LocalizationService/Private/LocalizationServiceHelpers.cpp, строка 33 · function

```
const FString & LocalizationServiceHelpers::GetGlobalSettingsIni()
```

Границы Ctags · строки 33–43

```
35 Объявляет — static FString LocalizationServiceGlobalSettingsIni;
36 Если (LocalizationServiceGlobalSettingsIni.Len() == 0)
38   Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
39   Записывает в Context.GeneratedConfigDir значение FPaths::EngineSavedDir() + TEXT("Config/")
40   Вызывает Context.Load(TEXT("LocalizationServiceSettings"), LocalizationServiceGlobalSettingsIni)
42 Возвращает LocalizationServiceGlobalSettingsIni
```

<a id="sym-953977"></a>

## FScopedLocalizationService::FScopedLocalizationService

Source/Developer/LocalizationService/Private/LocalizationServiceHelpers.cpp, строка 79 · function

```
FScopedLocalizationService::FScopedLocalizationService()
```

AST · строки 79–82

```
81 Вызывает ILocalizationServiceModule::Get().GetProvider().Init()
```

<a id="sym-953978"></a>

## FScopedLocalizationService::~FScopedLocalizationService

Source/Developer/LocalizationService/Private/LocalizationServiceHelpers.cpp, строка 84 · function

```
FScopedLocalizationService::~FScopedLocalizationService()
```

AST · строки 84–87

```
86 Вызывает ILocalizationServiceModule::Get().GetProvider().Close()
```

<a id="sym-953979"></a>

## FScopedLocalizationService::GetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceHelpers.cpp, строка 89 · function

```
ILocalizationServiceProvider & FScopedLocalizationService::GetProvider()
```

Границы Ctags · строки 89–92

```
91 Возвращает ILocalizationServiceModule::Get().GetProvider()
```

<a id="sym-953980"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogLocalizationService)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-953981"></a>

## FLocalizationServiceModule::FLocalizationServiceModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 23 · function

```
FLocalizationServiceModule::FLocalizationServiceModule()
```

AST · строки 23–26

```
24 Инициализирует — : CurrentLocalizationServiceProvider(NULL)
25 Пустое тело функции.
```

<a id="sym-953982"></a>

## FLocalizationServiceModule::StartupModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 28 · function

```
void FLocalizationServiceModule::StartupModule()
```

AST · строки 28–45

```
31 Вызывает LocalizationServiceSettings.LoadSettings()
34 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &FLocalizationServiceModule::HandleModularFeatureRegistered)
35 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddRaw(this, &FLocalizationServiceModule::HandleModularFeatureUnregistered)
38 Вызывает IModularFeatures::Get().RegisterModularFeature( LocalizationServiceFeatureName, &DefaultLocalizationServiceProvider )
40 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
42   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
43   Вызывает MessageLogModule.RegisterLogListing("LocalizationService", LOCTEXT("LocalizationServiceLogLabel", "Localization Service"))
```

<a id="sym-953983"></a>

## FLocalizationServiceModule::ShutdownModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 47 · function

```
void FLocalizationServiceModule::ShutdownModule()
```

AST · строки 47–67

```
50 Вызывает GetProvider().Close()
52 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
54   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
56     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
57     Вызывает MessageLogModule.UnregisterLogListing("LocalizationService")
62 Вызывает IModularFeatures::Get().UnregisterModularFeature( LocalizationServiceFeatureName, &DefaultLocalizationServiceProvider )
65 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
66 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-953984"></a>

## FLocalizationServiceModule::SaveSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 69 · function

```
void FLocalizationServiceModule::SaveSettings()
```

Передаёт управление LocalizationServiceSettings.SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает LocalizationServiceSettings.SaveSettings()
```

<a id="sym-953985"></a>

## FLocalizationServiceModule::InitializeLocalizationServiceProviders

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 74 · function

```
void FLocalizationServiceModule::InitializeLocalizationServiceProviders()
```

AST · строки 74–101

```
76 Объявляет — int32 LocalizationServiceCount = IModularFeatures::Get().GetModularFeatureImplementationCount(LocalizationServiceFeatureName);
77 Если ( LocalizationServiceCount > 0 )
79   Объявляет — FString PreferredLocalizationServiceProvider = LocalizationServiceSettings.GetProvider();
80   Объявляет — TArray<ILocalizationServiceProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ILocalizationServiceProvider>(LocalizationServiceFeatureName);
81   Цикл — for(auto It(Providers.CreateIterator()); It; It++)
83     Объявляет — ILocalizationServiceProvider* Provider = *It;
84     Если (PreferredLocalizationServiceProvider == Provider->GetName().ToString())
86       Записывает в CurrentLocalizationServiceProvider значение Provider
87       Выходит из ближайшего цикла или switch — break;
92   Если ( CurrentLocalizationServiceProvider == NULL )
94     Записывает в CurrentLocalizationServiceProvider значение &DefaultLocalizationServiceProvider
98 Вызывает check(CurrentLocalizationServiceProvider)
100 Вызывает CurrentLocalizationServiceProvider->Init(false)
```

<a id="sym-953986"></a>

## FLocalizationServiceModule::Tick

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 103 · function

```
void FLocalizationServiceModule::Tick()
```

AST · строки 103–137

```
105 Объявляет — ILocalizationServiceProvider& Provider = GetProvider();
108 Вызывает Provider.Tick()
111 Если (Provider.IsEnabled())
```

<a id="sym-953987"></a>

## FLocalizationServiceModule::IsEnabled

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 151 · function

```
bool FLocalizationServiceModule::IsEnabled() const
```

AST · строки 151–154

```
153 Возвращает GetProvider().IsEnabled()
```

<a id="sym-953988"></a>

## FLocalizationServiceModule::GetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 156 · function

```
ILocalizationServiceProvider & FLocalizationServiceModule::GetProvider() const
```

Границы Ctags · строки 156–159

```
158 Возвращает *CurrentLocalizationServiceProvider
```

<a id="sym-953989"></a>

## FLocalizationServiceModule::SetProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 161 · function

```
void FLocalizationServiceModule::SetProvider(const FName & InName)
```

AST · строки 161–175

```
163 Объявляет — TArray<ILocalizationServiceProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ILocalizationServiceProvider>(LocalizationServiceFeatureName);
164 Цикл — for(auto It(Providers.CreateIterator()); It; It++)
166   Объявляет — ILocalizationServiceProvider* Provider = *It;
167   Если (InName == Provider->GetName())
169     Вызывает SetCurrentLocalizationServiceProvider(*Provider)
170     Завершает вызов без значения
174 Вызывает UE_LOGF(LogLocalizationService, Fatal, "Tried to set unknown translation service provider: %ls", *InName.ToString())
```

<a id="sym-953990"></a>

## FLocalizationServiceModule::ClearCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 177 · function

```
void FLocalizationServiceModule::ClearCurrentLocalizationServiceProvider()
```

AST · строки 177–184

```
179 Если ( CurrentLocalizationServiceProvider != NULL )
181   Вызывает CurrentLocalizationServiceProvider->Close()
182   Записывает в CurrentLocalizationServiceProvider значение &DefaultLocalizationServiceProvider
```

<a id="sym-953991"></a>

## FLocalizationServiceModule::GetNumLocalizationServiceProviders

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 186 · function

```
int32 FLocalizationServiceModule::GetNumLocalizationServiceProviders()
```

AST · строки 186–189

```
188 Возвращает IModularFeatures::Get().GetModularFeatureImplementationCount(LocalizationServiceFeatureName)
```

<a id="sym-953992"></a>

## FLocalizationServiceModule::SetCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 191 · function

```
void FLocalizationServiceModule::SetCurrentLocalizationServiceProvider(int32 ProviderIndex)
```

AST · строки 191–196

```
193 Объявляет — TArray<ILocalizationServiceProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ILocalizationServiceProvider>(LocalizationServiceFeatureName);
194 Вызывает check(Providers.IsValidIndex(ProviderIndex))
195 Вызывает SetCurrentLocalizationServiceProvider(*Providers[ProviderIndex])
```

<a id="sym-953993"></a>

## FLocalizationServiceModule::SetCurrentLocalizationServiceProvider

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 198 · function

```
void FLocalizationServiceModule::SetCurrentLocalizationServiceProvider(ILocalizationServiceProvider & InProvider)
```

AST · строки 198–214

```
201 Если (&InProvider == CurrentLocalizationServiceProvider)
203   Завершает вызов без значения
206 Вызывает ClearCurrentLocalizationServiceProvider()
208 Записывает в CurrentLocalizationServiceProvider значение &InProvider
209 Вызывает CurrentLocalizationServiceProvider->Init(false)
211 Вызывает LocalizationServiceSettings.SetProvider(CurrentLocalizationServiceProvider->GetName().ToString())
213 Вызывает SaveSettings()
```

<a id="sym-953994"></a>

## FLocalizationServiceModule::GetLocalizationServiceProviderName

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 216 · function

```
FName FLocalizationServiceModule::GetLocalizationServiceProviderName(int32 ProviderIndex)
```

AST · строки 216–221

```
218 Объявляет — TArray<ILocalizationServiceProvider*> Providers = IModularFeatures::Get().GetModularFeatureImplementations<ILocalizationServiceProvider>(LocalizationServiceFeatureName);
219 Вызывает check(Providers.IsValidIndex(ProviderIndex))
220 Возвращает Providers[ProviderIndex]->GetName()
```

<a id="sym-953995"></a>

## FLocalizationServiceModule::HandleModularFeatureRegistered

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 223 · function

```
void FLocalizationServiceModule::HandleModularFeatureRegistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 223–229

```
225 Если (Type == LocalizationServiceFeatureName)
227   Вызывает InitializeLocalizationServiceProviders()
```

<a id="sym-953996"></a>

## FLocalizationServiceModule::HandleModularFeatureUnregistered

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 231 · function

```
void FLocalizationServiceModule::HandleModularFeatureUnregistered(const FName & Type,IModularFeature * ModularFeature)
```

AST · строки 231–237

```
233 Если (Type == LocalizationServiceFeatureName && CurrentLocalizationServiceProvider == static_cast<ILocalizationServiceProvider*>(ModularFeature))
235   Вызывает ClearCurrentLocalizationServiceProvider()
```

<a id="sym-953997"></a>

## FLocalizationServiceModule::GetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 239 · function

```
bool FLocalizationServiceModule::GetUseGlobalSettings() const
```

Возвращает результат LocalizationServiceSettings.GetUseGlobalSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LocalizationServiceSettings.GetUseGlobalSettings()
```

<a id="sym-953998"></a>

## FLocalizationServiceModule::SetUseGlobalSettings

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 244 · function

```
void FLocalizationServiceModule::SetUseGlobalSettings(bool bIsUseGlobalSettings)
```

Передаёт управление LocalizationServiceSettings.SetUseGlobalSettings с аргументами bIsUseGlobalSettings. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает LocalizationServiceSettings.SetUseGlobalSettings(bIsUseGlobalSettings)
```

<a id="sym-953999"></a>

## IMPLEMENT_MODULE

Source/Developer/LocalizationService/Private/LocalizationServiceModule.cpp, строка 249 · prototype

```
IMPLEMENT_MODULE(FLocalizationServiceModule,LocalizationService)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-954000"></a>

## FLocalizationServiceModule::FLocalizationServiceModule

Source/Developer/LocalizationService/Private/LocalizationServiceModule.h, строка 18 · prototype

```
FLocalizationServiceModule::FLocalizationServiceModule()
```

[Разбор связанной реализации](symbols-0954.md#sym-953981)

