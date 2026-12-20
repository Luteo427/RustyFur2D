# Записи 171001–172000

[По модулям](README.md) · [Предыдущий том](symbols-0171.md) · [Следующий том](symbols-0173.md)

<a id="sym-171001"></a>

## FGameplayTagsSettingsCustomization::FGameplayTagsSettingsCustomization

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.h, строка 16 · prototype

```
FGameplayTagsSettingsCustomization::FGameplayTagsSettingsCustomization()
```

[Разбор связанной реализации](symbols-0171.md#sym-170994)

<a id="sym-171002"></a>

## FGameplayTagsSettingsCustomization::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FGameplayTagsSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0171.md#sym-170993)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-171003"></a>

## FGameplayTagsSettingsCustomization::CustomizeDetails

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/GameplayTagsSettingsCustomization.h, строка 23 · prototype

```
void FGameplayTagsSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0171.md#sym-170996)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-171004"></a>

## SAddNewGameplayTagSourceWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 16 · function

```
void SAddNewGameplayTagSourceWidget::Construct(const FArguments & InArgs)
```

AST · строки 16–106

```
18 Объявляет — FText HintText = LOCTEXT("NewSourceNameHint", "SourceName.ini");
19 Записывает в DefaultNewName значение InArgs._NewSourceName
20 Если (DefaultNewName.IsEmpty() == false)
22   Записывает в HintText значение FText::FromString(DefaultNewName)
25 Записывает в bShouldGetKeyboardFocus значение false
27 Записывает в OnGameplayTagSourceAdded значение InArgs._OnGameplayTagSourceAdded
28 Вызывает PopulateTagRoots()
30 Операция — ChildSlot [ SNew(SBox) .Padding(InArgs._Padding) [ SNew(SGridPanel) .FillColumn(1, 1.0) // Tag Name + SGridPanel::Slot(0, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SBox) .MinDesiredWidth(50.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("NewSourceName", "Name:")) ] ] + SGridPanel::Slot(1, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(250.0f) [ SAssignNew(SourceNameTextBox, SEditableTextBox) .HintText(HintText) ] ] // Tag source root + SGridPanel::Slot(0, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ConfigPathLabel", "Config Path:")) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("RootPathTooltip", "Set the base config path for added source, this includes paths from plugins and other places that call AddTagIniSearchPath")) ] + SGridPanel::Slot(1, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TagRootsComboBox, SSearchableComboBox) .OptionsSource(&TagRoots) .OnGenerateWidget(this, &SAddNewGameplayTagSourceWidget::OnGenerateTagRootsComboBox) .Content() [ SNew(STextBlock) .Text(this, &SAddNewGameplayTagSourceWidget::CreateTagRootsComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // Add Source Button + SGridPanel::Slot(0, 2) .ColumnSpan(2) .Padding(FMargin(0, 16)) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("AddNew", "Add New Source")) .OnClicked(this, &SAddNewGameplayTagSourceWidget::OnAddNewSourceButtonPressed) ] ] ]
105 Вызывает Reset()
```

<a id="sym-171005"></a>

## SAddNewGameplayTagSourceWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 108 · function

```
void SAddNewGameplayTagSourceWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 108–115

```
110 Если (bShouldGetKeyboardFocus)
112   Записывает в bShouldGetKeyboardFocus значение false
113   Вызывает FSlateApplication::Get().SetKeyboardFocus(SourceNameTextBox.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-171006"></a>

## SAddNewGameplayTagSourceWidget::Reset

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 117 · function

```
void SAddNewGameplayTagSourceWidget::Reset()
```

Передаёт управление SetSourceName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает SetSourceName()
```

<a id="sym-171007"></a>

## SAddNewGameplayTagSourceWidget::SetSourceName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 122 · function

```
void SAddNewGameplayTagSourceWidget::SetSourceName(const FText & InName)
```

AST · строки 122–125

```
124 Вызывает SourceNameTextBox->SetText(InName.IsEmpty() ? FText::FromString(DefaultNewName) : InName)
```

<a id="sym-171008"></a>

## SAddNewGameplayTagSourceWidget::PopulateTagRoots

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 127 · function

```
void SAddNewGameplayTagSourceWidget::PopulateTagRoots()
```

AST · строки 127–141

```
129 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
130 Вызывает TagRoots.Empty()
132 Объявляет — FName DefaultSource = FGameplayTagSource::GetDefaultName();
134 Объявляет — TArray<FString> TagRootStrings;
135 Вызывает Manager.GetTagSourceSearchPaths(TagRootStrings)
137 Перебор — for (const FString& TagRoot : TagRootStrings)
139   Вызывает TagRoots.Add(MakeShareable(new FString(TagRoot)))
```

<a id="sym-171009"></a>

## SAddNewGameplayTagSourceWidget::GetFriendlyPath

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 143 · function

```
FText SAddNewGameplayTagSourceWidget::GetFriendlyPath(TSharedPtr<FString> InItem) const
```

AST · строки 143–156

```
145 Если (InItem.IsValid())
147   Объявляет — FString FilePath = *InItem.Get();
149   Если (FPaths::IsUnderDirectory(FilePath, FPaths::ProjectDir()))
151     Вызывает FPaths::MakePathRelativeTo(FilePath, *FPaths::ProjectDir())
153   Возвращает FText::FromString(FilePath)
155 Возвращает FText()
```

<a id="sym-171010"></a>

## SAddNewGameplayTagSourceWidget::OnGenerateTagRootsComboBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 158 · function

```
TSharedRef<SWidget> SAddNewGameplayTagSourceWidget::OnGenerateTagRootsComboBox(TSharedPtr<FString> InItem)
```

AST · строки 158–162

```
160 Возвращает SNew(STextBlock) .Text(GetFriendlyPath(InItem))
```

<a id="sym-171011"></a>

## SAddNewGameplayTagSourceWidget::CreateTagRootsComboBoxContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 164 · function

```
FText SAddNewGameplayTagSourceWidget::CreateTagRootsComboBoxContent() const
```

AST · строки 164–176

```
166 Объявляет — const bool bHasSelectedItem = TagRootsComboBox.IsValid() && TagRootsComboBox->GetSelectedItem().IsValid();
168 Если (bHasSelectedItem)
170   Возвращает GetFriendlyPath(TagRootsComboBox->GetSelectedItem())
172 Иначе
174   Возвращает LOCTEXT("NewTagRootNotSelected", "Default")
```

<a id="sym-171012"></a>

## SAddNewGameplayTagSourceWidget::OnAddNewSourceButtonPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.cpp, строка 178 · function

```
FReply SAddNewGameplayTagSourceWidget::OnAddNewSourceButtonPressed()
```

AST · строки 178–194

```
180 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
182 Если (!SourceNameTextBox->GetText().EqualTo(FText::FromString(DefaultNewName)))
184   Объявляет — FString TagRoot;
185   Если (TagRootsComboBox->GetSelectedItem().Get())
187     Записывает в TagRoot значение *TagRootsComboBox->GetSelectedItem().Get()
190   Вызывает IGameplayTagsEditorModule::Get().AddNewGameplayTagSource(SourceNameTextBox->GetText().ToString(), TagRoot)
193 Возвращает FReply::Handled()
```

<a id="sym-171013"></a>

## SAddNewGameplayTagSourceWidget::DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 15 · prototype

```
SAddNewGameplayTagSourceWidget::DECLARE_DELEGATE_OneParam(FOnGameplayTagSourceAdded,const FString &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayTagSourceAdded,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-171014"></a>

## SAddNewGameplayTagSourceWidget::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 17 · function

```
SAddNewGameplayTagSourceWidget::SLATE_BEGIN_ARGS(SAddNewGameplayTagSourceWidget)
```

AST · строки 17–20

```
18 Инициализирует — : _NewSourceName(TEXT("")) , _Padding(FMargin(15))
20 Пустое тело функции.
```

<a id="sym-171015"></a>

## SAddNewGameplayTagSourceWidget::SLATE_EVENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 21 · prototype

```
SAddNewGameplayTagSourceWidget::SLATE_EVENT(FOnGameplayTagSourceAdded,OnGameplayTagSourceAdded)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-171016"></a>

## SAddNewGameplayTagSourceWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 26 · prototype

```
void SAddNewGameplayTagSourceWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171005)

<a id="sym-171017"></a>

## SAddNewGameplayTagSourceWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 28 · prototype

```
void SAddNewGameplayTagSourceWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171004)

<a id="sym-171018"></a>

## SAddNewGameplayTagSourceWidget::Reset

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 31 · prototype

```
void SAddNewGameplayTagSourceWidget::Reset()
```

[Разбор связанной реализации](symbols-0172.md#sym-171006)

Комментарий исходника

```
Resets all input fields
```

<a id="sym-171019"></a>

## SAddNewGameplayTagSourceWidget::SetSourceName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 36 · prototype

```
void SAddNewGameplayTagSourceWidget::SetSourceName(const FText & InName=FText ())
```

[Разбор связанной реализации](symbols-0172.md#sym-171007)

Комментарий исходника

```
Sets the name of the source. Uses the default if the name is not specified
```

<a id="sym-171020"></a>

## SAddNewGameplayTagSourceWidget::PopulateTagRoots

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 39 · prototype

```
void SAddNewGameplayTagSourceWidget::PopulateTagRoots()
```

[Разбор связанной реализации](symbols-0172.md#sym-171008)

Комментарий исходника

```
Creates a list of all root directories for tag sources
```

<a id="sym-171021"></a>

## SAddNewGameplayTagSourceWidget::OnGenerateTagRootsComboBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 42 · prototype

```
TSharedRef<SWidget> SAddNewGameplayTagSourceWidget::OnGenerateTagRootsComboBox(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0172.md#sym-171010)

Комментарий исходника

```
Populates the widget's combo box with all potential places where a tag source can be stored
```

<a id="sym-171022"></a>

## SAddNewGameplayTagSourceWidget::GetFriendlyPath

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 45 · prototype

```
FText SAddNewGameplayTagSourceWidget::GetFriendlyPath(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171009)

Комментарий исходника

```
Gets friendly version of a root path
```

<a id="sym-171023"></a>

## SAddNewGameplayTagSourceWidget::CreateTagRootsComboBoxContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 48 · prototype

```
FText SAddNewGameplayTagSourceWidget::CreateTagRootsComboBoxContent() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171011)

Комментарий исходника

```
Creates the text displayed by the combo box when an option is selected
```

<a id="sym-171024"></a>

## SAddNewGameplayTagSourceWidget::OnAddNewSourceButtonPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagSourceWidget.h, строка 51 · prototype

```
FReply SAddNewGameplayTagSourceWidget::OnAddNewSourceButtonPressed()
```

[Разбор связанной реализации](symbols-0172.md#sym-171012)

Комментарий исходника

```
Callback for when the Add New Tag button is pressed
```

<a id="sym-171025"></a>

## SAddNewGameplayTagWidget::~SAddNewGameplayTagWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 19 · function

```
SAddNewGameplayTagWidget::~SAddNewGameplayTagWidget()
```

AST · строки 19–25

```
21 Если (!GExitPurge)
23   Вызывает IGameplayTagsModule::OnTagSettingsChanged.RemoveAll(this)
```

<a id="sym-171026"></a>

## SAddNewGameplayTagWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 27 · function

```
void SAddNewGameplayTagWidget::Construct(const FArguments & InArgs)
```

AST · строки 27–161

```
29 Объявляет — FText HintText = LOCTEXT("NewTagNameHint", "X.Y.Z");
30 Записывает в DefaultNewName значение InArgs._NewTagName
31 Если (DefaultNewName.IsEmpty() == false)
33   Записывает в HintText значение FText::FromString(DefaultNewName)
36 Записывает в bAddingNewTag значение false
37 Записывает в bShouldGetKeyboardFocus значение false
38 Записывает в bRestrictedTags значение InArgs._RestrictedTags
40 Записывает в OnGameplayTagAdded значение InArgs._OnGameplayTagAdded
41 Записывает в IsValidTag значение InArgs._IsValidTag
42 Вызывает PopulateTagSources()
44 Вызывает IGameplayTagsModule::OnTagSettingsChanged.AddRaw(this, &SAddNewGameplayTagWidget::PopulateTagSources)
46 Операция — ChildSlot [ SNew(SBox) .Padding(InArgs._Padding) [ SNew(SGridPanel) .FillColumn(1, 1.0) // Tag Name + SGridPanel::Slot(0, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("NewTagName", "Name:")) ] + SGridPanel::Slot(1, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TagNameTextBox, SEditableTextBox) .HintText(HintText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SAddNewGameplayTagWidget::OnCommitNewTagName) ] // Tag Comment + SGridPanel::Slot(0, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("TagComment", "Comment:")) ] + SGridPanel::Slot(1, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TagCommentTextBox, SEditableTextBox) .HintText(LOCTEXT("TagCommentHint", "Comment")) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SAddNewGameplayTagWidget::OnCommitNewTagName) ] // Tag Location + SGridPanel::Slot(0, 2) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("CreateTagSource", "Source:")) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) ] + SGridPanel::Slot(1, 2) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(TagSourcesComboBox, SSearchableComboBox) .OptionsSource(&TagSources) .OnGenerateWidget(this, &SAddNewGameplayTagWidget::OnGenerateTagSourcesComboBox) .ToolTipText(this, &SAddNewGameplayTagWidget::CreateTagSourcesComboBoxToolTip) .Content() [ SNew(STextBlock) .Text(this, &SAddNewGameplayTagWidget::CreateTagSourcesComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0, 0, 0) .VAlign(VAlign_Center) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .Visibility(this, &SAddNewGameplayTagWidget::OnGetTagSourceFavoritesVisibility) .OnClicked(this, &SAddNewGameplayTagWidget::OnToggleTagSourceFavoriteClicked) .ToolTipText(LOCTEXT("ToggleFavoriteTooltip", "Toggle whether or not this tag source is your favorite source (new tags will go into your favorite source by default)")) .ContentPadding(0) [ SNew(SImage) .Image(this, &SAddNewGameplayTagWidget::OnGetTagSourceFavoriteImage) ] ] ] // Add Tag Button + SGridPanel::Slot(0, 3) .ColumnSpan(2) .Padding(InArgs._AddButtonPadding) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("AddNew", "Add New Tag")) .OnClicked(this, &SAddNewGameplayTagWidget::OnAddNewTagButtonPressed) ] ] ]
160 Вызывает Reset(EResetType::ResetAll)
```

<a id="sym-171027"></a>

## SAddNewGameplayTagWidget::OnGetTagSourceFavoritesVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 163 · function

```
EVisibility SAddNewGameplayTagWidget::OnGetTagSourceFavoritesVisibility() const
```

AST · строки 163–166

```
165 Возвращает (TagSources.Num() > 1) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-171028"></a>

## SAddNewGameplayTagWidget::OnToggleTagSourceFavoriteClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 168 · function

```
FReply SAddNewGameplayTagWidget::OnToggleTagSourceFavoriteClicked()
```

AST · строки 168–176

```
170 Объявляет — const FName ActiveTagSource = GetSelectedTagSource();
171 Объявляет — const bool bWasFavorite = FGameplayTagSource::GetFavoriteName() == ActiveTagSource;
173 Вызывает FGameplayTagSource::SetFavoriteName(bWasFavorite ? NAME_None : ActiveTagSource)
175 Возвращает FReply::Handled()
```

<a id="sym-171029"></a>

## SAddNewGameplayTagWidget::OnGetTagSourceFavoriteImage

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 178 · function

```
const FSlateBrush * SAddNewGameplayTagWidget::OnGetTagSourceFavoriteImage() const
```

AST · строки 178–184

```
180 Объявляет — const FName ActiveTagSource = GetSelectedTagSource();
181 Объявляет — const bool bIsFavoriteTagSource = FGameplayTagSource::GetFavoriteName() == ActiveTagSource;
183 Возвращает FAppStyle::GetBrush(bIsFavoriteTagSource ? TEXT("Icons.Star") : TEXT("PropertyWindow.Favorites_Disabled"))
```

<a id="sym-171030"></a>

## SAddNewGameplayTagWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 186 · function

```
void SAddNewGameplayTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 186–194

```
188 Если (bShouldGetKeyboardFocus)
190   Записывает в bShouldGetKeyboardFocus значение false
191   Вызывает FSlateApplication::Get().SetKeyboardFocus(TagNameTextBox.ToSharedRef(), EFocusCause::SetDirectly)
192   Вызывает FSlateApplication::Get().SetUserFocus(0, TagNameTextBox.ToSharedRef())
```

<a id="sym-171031"></a>

## SAddNewGameplayTagWidget::PopulateTagSources

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 196 · function

```
void SAddNewGameplayTagWidget::PopulateTagSources()
```

AST · строки 196–246

```
198 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
199 Вызывает TagSources.Empty()
201 Объявляет — TArray<const FGameplayTagSource*> Sources;
203 Если (bRestrictedTags)
205   Вызывает Manager.GetRestrictedTagSources(Sources)
208   Если (Sources.Num() == 0)
210     Вызывает TagSources.Add(MakeShareable(new FString()))
213   Перебор — for (const FGameplayTagSource* Source : Sources)
215     Если (Source != nullptr && !Source->SourceName.IsNone())
217       Вызывает TagSources.Add(MakeShareable(new FString(Source->SourceName.ToString())))
221 Иначе
223   Объявляет — const FName DefaultSource = FGameplayTagSource::GetDefaultName();
226   Вызывает TagSources.Add( MakeShareable( new FString( DefaultSource.ToString() ) ) )
228   Вызывает Manager.FindTagSourcesWithType(EGameplayTagSourceType::TagList, Sources)
230   Вызывает Algo::SortBy(Sources, &FGameplayTagSource::SourceName, FNameLexicalLess())
232   Перебор — for (const FGameplayTagSource* Source : Sources)
234     Если (Source != nullptr && Source->SourceName != DefaultSource)
236       Вызывает TagSources.Add(MakeShareable(new FString(Source->SourceName.ToString())))
241   Если (TagSourcesComboBox != nullptr)
243     Вызывает TagSourcesComboBox->SetSelectedItem(TagSources.Last())
```

<a id="sym-171032"></a>

## SAddNewGameplayTagWidget::Reset

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 248 · function

```
void SAddNewGameplayTagWidget::Reset(EResetType ResetType)
```

AST · строки 248–256

```
250 Вызывает SetTagName()
251 Если (ResetType != EResetType::DoNotResetSource)
253   Вызывает SelectTagSource(FGameplayTagSource::GetFavoriteName())
255 Вызывает TagCommentTextBox->SetText(FText())
```

<a id="sym-171033"></a>

## SAddNewGameplayTagWidget::SetTagName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 258 · function

```
void SAddNewGameplayTagWidget::SetTagName(const FText & InName)
```

AST · строки 258–261

```
260 Вызывает TagNameTextBox->SetText(InName.IsEmpty() ? FText::FromString(DefaultNewName) : InName)
```

<a id="sym-171034"></a>

## SAddNewGameplayTagWidget::SelectTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 263 · function

```
void SAddNewGameplayTagWidget::SelectTagSource(const FName & InSource)
```

AST · строки 263–286

```
266 Объявляет — int32 SourceIndex = INDEX_NONE;
268 Если (!InSource.IsNone())
270   Цикл — for (int32 Index = 0; Index < TagSources.Num(); ++Index)
272     Объявляет — TSharedPtr<FString> Source = TagSources[Index];
274     Если (Source.IsValid() && *Source.Get() == InSource.ToString())
276       Записывает в SourceIndex значение Index
277       Выходит из ближайшего цикла или switch — break;
282 Если (SourceIndex != INDEX_NONE && TagSourcesComboBox.IsValid())
284   Вызывает TagSourcesComboBox->SetSelectedItem(TagSources[SourceIndex])
```

<a id="sym-171035"></a>

## SAddNewGameplayTagWidget::GetSelectedTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 288 · function

```
FName SAddNewGameplayTagWidget::GetSelectedTagSource() const
```

AST · строки 288–299

```
290 Объявляет — const bool bHasSelectedItem = TagSourcesComboBox.IsValid() && TagSourcesComboBox->GetSelectedItem().IsValid();
292 Если (bHasSelectedItem)
295   Возвращает FName(**TagSourcesComboBox->GetSelectedItem().Get())
298 Возвращает NAME_None
```

<a id="sym-171036"></a>

## SAddNewGameplayTagWidget::OnCommitNewTagName

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 301 · function

```
void SAddNewGameplayTagWidget::OnCommitNewTagName(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 301–307

```
303 Если (InCommitType == ETextCommit::OnEnter)
305   Вызывает CreateNewGameplayTag()
```

<a id="sym-171037"></a>

## SAddNewGameplayTagWidget::OnAddNewTagButtonPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 309 · function

```
FReply SAddNewGameplayTagWidget::OnAddNewTagButtonPressed()
```

AST · строки 309–313

```
311 Вызывает CreateNewGameplayTag()
312 Возвращает FReply::Handled()
```

<a id="sym-171038"></a>

## SAddNewGameplayTagWidget::AddSubtagFromParent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 315 · function

```
void SAddNewGameplayTagWidget::AddSubtagFromParent(const FString & InParentTagName,const FName & InParentTagSource)
```

AST · строки 315–323

```
317 Объявляет — const FText SubtagBaseName = !InParentTagName.IsEmpty() ? FText::Format(FText::FromString(TEXT("{0}.")), FText::FromString(InParentTagName)) : FText();
319 Вызывает SetTagName(SubtagBaseName)
320 Вызывает SelectTagSource(InParentTagSource)
322 Записывает в bShouldGetKeyboardFocus значение true
```

<a id="sym-171039"></a>

## SAddNewGameplayTagWidget::AddDuplicate

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 325 · function

```
void SAddNewGameplayTagWidget::AddDuplicate(const FString & InParentTagName,const FName & InParentTagSource)
```

AST · строки 325–331

```
327 Вызывает SetTagName(FText::FromString(InParentTagName))
328 Вызывает SelectTagSource(InParentTagSource)
330 Записывает в bShouldGetKeyboardFocus значение true
```

<a id="sym-171040"></a>

## SAddNewGameplayTagWidget::CreateNewGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 333 · function

```
void SAddNewGameplayTagWidget::CreateNewGameplayTag()
```

AST · строки 333–405

```
335 Если (bRestrictedTags)
337   Вызывает ValidateNewRestrictedTag()
338   Завершает вызов без значения
341 Если (NotificationItem.IsValid())
343   Вызывает NotificationItem->SetVisibility(EVisibility::Collapsed)
346 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
349 Если (Manager.ShouldImportTagsFromINI() == false)
351   Завершает вызов без значения
354 Если (TagSourcesComboBox->GetSelectedItem().Get() == nullptr)
356   Объявляет — FNotificationInfo Info(LOCTEXT("NoTagSource", "You must specify a source file for gameplay tags."));
357   Записывает в Info.ExpireDuration значение 10.f
358   Записывает в Info.bUseSuccessFailIcons значение true
359   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Error"))
360   Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
362   Завершает вызов без значения
365 Объявляет — const FText TagNameAsText = TagNameTextBox->GetText();
366 Объявляет — FString TagName = TagNameAsText.ToString();
367 Объявляет — const FString TagComment = TagCommentTextBox->GetText().ToString();
368 Объявляет — const FName TagSource = GetSelectedTagSource();
370 Если (TagName.IsEmpty())
372   Объявляет — FNotificationInfo Info(LOCTEXT("NoTagName", "You must specify tag name."));
373   Записывает в Info.ExpireDuration значение 10.f
374   Записывает в Info.bUseSuccessFailIcons значение true
375   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Error"))
376   Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
378   Завершает вызов без значения
383 Объявляет — FText ErrorMsg;
384 Если (!UGameplayTagsManager::Get().IsValidGameplayTagString(TagName, &ErrorMsg) || (IsValidTag.IsBound() && !IsValidTag.Execute(TagName, &ErrorMsg)) )
388   Объявляет — FNotificationInfo Info(ErrorMsg);
389   Записывает в Info.ExpireDuration значение 10.f
390   Записывает в Info.bUseSuccessFailIcons значение true
391   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Error"))
392   Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
394   Завершает вызов без значения
398 Объявляет — TGuardValue<bool> Guard(bAddingNewTag, true);
400 Вызывает IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(TagName, TagComment, TagSource)
402 Вызывает OnGameplayTagAdded.ExecuteIfBound(TagName, TagComment, TagSource)
404 Вызывает Reset(EResetType::DoNotResetSource)
```

<a id="sym-171041"></a>

## SAddNewGameplayTagWidget::ValidateNewRestrictedTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 408 · function

```
void SAddNewGameplayTagWidget::ValidateNewRestrictedTag()
```

AST · строки 408–480

```
410 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
412 Объявляет — FString TagName = TagNameTextBox->GetText().ToString();
413 Объявляет — FString TagComment = TagCommentTextBox->GetText().ToString();
414 Объявляет — const FName TagSource = GetSelectedTagSource();
416 Если (TagSource == NAME_None)
418   Объявляет — FNotificationInfo Info(LOCTEXT("NoRestrictedSource", "You must specify a source file for restricted gameplay tags."));
419   Записывает в Info.ExpireDuration значение 10.f
420   Записывает в Info.bUseSuccessFailIcons значение true
421   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Error"))
423   Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
425   Завершает вызов без значения
428 Объявляет — TArray<FString> TagSourceOwners;
429 Вызывает Manager.GetOwnersForTagSource(TagSource.ToString(), TagSourceOwners)
431 Объявляет — bool bHasOwner = false;
432 Перебор — for (const FString& Owner : TagSourceOwners)
434   Если (!Owner.IsEmpty())
436     Записывает в bHasOwner значение true
437     Выходит из ближайшего цикла или switch — break;
441 Если (bHasOwner)
444   Объявляет — bool bRequiresPermission = true;
445   Объявляет — const FString& UserName = FPlatformProcess::UserName();
446   Перебор — for (const FString& Owner : TagSourceOwners)
448     Если (Owner.Equals(UserName))
450       Вызывает CreateNewRestrictedGameplayTag()
451       Записывает в bRequiresPermission значение false
455   Если (bRequiresPermission)
457     Объявляет — FString StringToDisplay = TEXT("Do you have permission from ");
458     Вызывает StringToDisplay.Append(TagSourceOwners[0])
459     Цикл — for (int Idx = 1; Idx < TagSourceOwners.Num(); ++Idx)
461       Вызывает StringToDisplay.Append(TEXT(" or "))
462       Вызывает StringToDisplay.Append(TagSourceOwners[Idx])
464     Вызывает StringToDisplay.Append(TEXT(" to modify "))
465     Вызывает StringToDisplay.Append(TagSource.ToString())
466     Вызывает StringToDisplay.Append(TEXT("?"))
468     Объявляет — FNotificationInfo Info(FText::FromString(StringToDisplay));
469     Записывает в Info.ExpireDuration значение 10.f
470     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("RestrictedTagPopupButtonAccept", "Yes"), FText(), FSimpleDelegate::CreateSP(this, &SAddNewGameplayTagWidget::CreateNewRestrictedGameplayTag), SNotificationItem::CS_None))
471     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("RestrictedTagPopupButtonReject", "No"), FText(), FSimpleDelegate::CreateSP(this, &SAddNewGameplayTagWidget::CancelNewTag), SNotificationItem::CS_None))
473     Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
476 Иначе
478   Вызывает CreateNewRestrictedGameplayTag()
```

<a id="sym-171042"></a>

## SAddNewGameplayTagWidget::CreateNewRestrictedGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 482 · function

```
void SAddNewGameplayTagWidget::CreateNewRestrictedGameplayTag()
```

AST · строки 482–515

```
484 Если (NotificationItem.IsValid())
486   Вызывает NotificationItem->SetVisibility(EVisibility::Collapsed)
489 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
492 Если (Manager.ShouldImportTagsFromINI() == false)
494   Завершает вызов без значения
497 Объявляет — const FString TagName = TagNameTextBox->GetText().ToString();
498 Объявляет — const FString TagComment = TagCommentTextBox->GetText().ToString();
499 Объявляет — const bool bAllowNonRestrictedChildren = true;
500 Объявляет — const FName TagSource = GetSelectedTagSource();
502 Если (TagName.IsEmpty())
504   Завершает вызов без значения
508 Объявляет — TGuardValue<bool> Guard(bAddingNewTag, true);
510 Вызывает IGameplayTagsEditorModule::Get().AddNewGameplayTagToINI(TagName, TagComment, TagSource, true, bAllowNonRestrictedChildren)
512 Вызывает OnGameplayTagAdded.ExecuteIfBound(TagName, TagComment, TagSource)
514 Вызывает Reset(EResetType::DoNotResetSource)
```

<a id="sym-171043"></a>

## SAddNewGameplayTagWidget::CancelNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 517 · function

```
void SAddNewGameplayTagWidget::CancelNewTag()
```

AST · строки 517–523

```
519 Если (NotificationItem.IsValid())
521   Вызывает NotificationItem->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-171044"></a>

## SAddNewGameplayTagWidget::OnGenerateTagSourcesComboBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 525 · function

```
TSharedRef<SWidget> SAddNewGameplayTagWidget::OnGenerateTagSourcesComboBox(TSharedPtr<FString> InItem)
```

AST · строки 525–529

```
527 Возвращает SNew(STextBlock) .Text(FText::AsCultureInvariant(*InItem.Get()))
```

<a id="sym-171045"></a>

## SAddNewGameplayTagWidget::CreateTagSourcesComboBoxContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 531 · function

```
FText SAddNewGameplayTagWidget::CreateTagSourcesComboBoxContent() const
```

AST · строки 531–536

```
533 Объявляет — const bool bHasSelectedItem = TagSourcesComboBox.IsValid() && TagSourcesComboBox->GetSelectedItem().IsValid();
535 Возвращает bHasSelectedItem ? FText::AsCultureInvariant(*TagSourcesComboBox->GetSelectedItem().Get()) : LOCTEXT("NewTagLocationNotSelected", "Not selected")
```

<a id="sym-171046"></a>

## SAddNewGameplayTagWidget::CreateTagSourcesComboBoxToolTip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SAddNewGameplayTagWidget.cpp, строка 538 · function

```
FText SAddNewGameplayTagWidget::CreateTagSourcesComboBoxToolTip() const
```

AST · строки 538–558

```
540 Объявляет — const FName ActiveTagSource = GetSelectedTagSource();
541 Если (!ActiveTagSource.IsNone())
543   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
544   Объявляет — const FGameplayTagSource* Source = Manager.FindTagSource(ActiveTagSource);
545   Если (Source)
547     Объявляет — FString FilePath = Source->GetConfigFileName();
549     Если (FPaths::IsUnderDirectory(FilePath, FPaths::ProjectDir()))
551       Вызывает FPaths::MakePathRelativeTo(FilePath, *FPaths::ProjectDir())
553     Возвращает FText::FromString(FilePath)
557 Возвращает FText()
```

<a id="sym-171047"></a>

## FUnusedTagItem::FUnusedTagItem

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 32 · function

```
FUnusedTagItem::FUnusedTagItem(const TSharedPtr<FGameplayTagNode> & InNode)
```

AST · строки 32–36

```
33 Инициализирует — : TagNode(InNode) , CheckState(ECheckBoxState::Checked)
35 Пустое тело функции.
```

<a id="sym-171048"></a>

## SUnusedTagListRow::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 47 · function

```
SUnusedTagListRow::SLATE_BEGIN_ARGS(SUnusedTagListRow)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-171049"></a>

## SUnusedTagListRow::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 50 · function

```
SUnusedTagListRow::SLATE_ARGUMENT(TSharedPtr<FUnusedTagItem>,Item)
```

Границы Ctags · строки 50–69

```
61 Записывает в Item значение InArgs._Item
62 Вызывает check(Item.IsValid())
64 Записывает в List значение InArgs._List
66 Вызывает SMultiColumnTableRow< TSharedPtr<FUnusedTagItem> >::Construct( FSuperRowType::FArguments() , InOwnerTableView)
```

<a id="sym-171050"></a>

## SUnusedTagListRow::GenerateWidgetForColumn

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 72 · function

```
TSharedRef<SWidget> SUnusedTagListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 72–121

```
74 Вызывает check(Item.IsValid())
76 Объявляет — TSharedPtr<SWidget> ItemContentWidget;
77 Объявляет — const FMargin RowPadding(3, 3, 3, 3);
79 Если (ColumnName == SCleanupUnusedGameplayTagsDefs::ColumnID_CheckBoxLabel)
81   Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(10, 3, 6, 3)) [ SNew(SCheckBox) .IsChecked(this, &SUnusedTagListRow::OnGetDisplayCheckState) .OnCheckStateChanged(this, &SUnusedTagListRow::OnDisplayCheckStateChanged) ]
90 Иначе
90   Если (ColumnName == SCleanupUnusedGameplayTagsDefs::ColumnID_TagLabel)
92     Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(FText::FromName(Item->TagNode->GetCompleteTagName())) ]
100   Иначе
100     Если (ColumnName == SCleanupUnusedGameplayTagsDefs::ColumnID_SourceLabel)
102       Объявляет — const TArray<FName>& SourceNames = Item->TagNode->GetAllSourceNames();
103       Объявляет — FString SourceString = SourceNames.Num() > 0 ? SourceNames[0].ToString() : FString();
104       Цикл — for (int32 SourceIdx = 1; SourceIdx < SourceNames.Num(); ++SourceIdx)
106         Обновляет SourceString операцией += с ", " + SourceNames[SourceIdx].ToString()
108       Объявляет — FText SourceText = FText::FromString(SourceString);
110       Записывает в ItemContentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(RowPadding) [ SNew(STextBlock) .Text(SourceText) .ToolTipText(SourceText) ]
120 Возвращает ItemContentWidget.ToSharedRef()
```

<a id="sym-171051"></a>

## SUnusedTagListRow::OnGetDisplayCheckState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 123 · function

```
ECheckBoxState SUnusedTagListRow::OnGetDisplayCheckState() const
```

AST · строки 123–126

```
125 Возвращает Item->CheckState
```

<a id="sym-171052"></a>

## SUnusedTagListRow::OnDisplayCheckStateChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 128 · function

```
void SUnusedTagListRow::OnDisplayCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 128–144

```
130 Записывает в Item->CheckState значение InNewState
132 Объявляет — TSharedPtr<SListView<TSharedPtr<FUnusedTagItem>>> UnusedTagsListView = List.Pin();
133 Если (UnusedTagsListView.IsValid())
135   Объявляет — TArray<TSharedPtr<FUnusedTagItem>> SelectedItems = UnusedTagsListView->GetSelectedItems();
136   Если (SelectedItems.Contains(Item))
138     Перебор — for (const TSharedPtr<FUnusedTagItem>& SelectedItem : SelectedItems)
140       Записывает в SelectedItem->CheckState значение InNewState
```

<a id="sym-171053"></a>

## SCleanupUnusedGameplayTagsWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 152 · function

```
void SCleanupUnusedGameplayTagsWidget::Construct(const FArguments & InArgs)
```

AST · строки 152–258

```
154 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
156 Записывает в CommandList значение MakeShareable(new FUICommandList)
158 Вызывает CommandList->MapAction( GenericCommands.Copy, FExecuteAction::CreateSP(this, &SCleanupUnusedGameplayTagsWidget::CopySelection))
162 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew(SHeaderRow);
164 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SCleanupUnusedGameplayTagsDefs::ColumnID_CheckBoxLabel) [ SNew(SBox) .Padding(FMargin(6, 3, 6, 3)) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SCleanupUnusedGameplayTagsWidget::GetToggleSelectedState) .OnCheckStateChanged(this, &SCleanupUnusedGameplayTagsWidget::OnToggleSelectedCheckBox) ] ] .FixedWidth(38.0f) )
179 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SCleanupUnusedGameplayTagsDefs::ColumnID_TagLabel) .DefaultLabel(LOCTEXT("TagColumnLabel", "Tag")) .SortMode(this, &SCleanupUnusedGameplayTagsWidget::GetColumnSortMode, SCleanupUnusedGameplayTagsDefs::ColumnID_TagLabel) .OnSort(this, &SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged) .FillWidth(5.0f) )
187 Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(SCleanupUnusedGameplayTagsDefs::ColumnID_SourceLabel) .DefaultLabel(LOCTEXT("SourceColumnLabel", "Source")) .SortMode(this, &SCleanupUnusedGameplayTagsWidget::GetColumnSortMode, SCleanupUnusedGameplayTagsDefs::ColumnID_SourceLabel) .OnSort(this, &SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged) .FillWidth(5.0f) )
195 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
196 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_None, FMargin(16, 8), false);
198 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(STextBlock) .Text(this, &SCleanupUnusedGameplayTagsWidget::GetDescriptionText) ] + SVerticalBox::Slot() [ SAssignNew(UnusedTagsListView, SListView<TSharedPtr<FUnusedTagItem>>) .ListItemsSource(&UnusedTags) .OnGenerateRow(this, &SCleanupUnusedGameplayTagsWidget::MakeUnusedTagListItemWidget) .HeaderRow(HeaderRowWidget) .SelectionMode(ESelectionMode::Multi) ] + SVerticalBox::Slot() .Padding(15) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("RemoveButton", "Remove Selected Tags")) .OnClicked(this, &SCleanupUnusedGameplayTagsWidget::OnRemovePressed) .IsEnabled(this, &SCleanupUnusedGameplayTagsWidget::IsRemoveEnabled) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ AssetDiscoveryIndicator ] ]
249 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
250 Если (AssetRegistry.IsLoadingAssets())
252   Вызывает AssetRegistry.OnFilesLoaded().AddSP(this, &SCleanupUnusedGameplayTagsWidget::PopulateUnusedTags)
254 Иначе
256   Вызывает PopulateUnusedTags()
```

<a id="sym-171054"></a>

## SCleanupUnusedGameplayTagsWidget::OnKeyDown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 260 · function

```
FReply SCleanupUnusedGameplayTagsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 260–268

```
262 Если (CommandList->ProcessCommandBindings(InKeyEvent))
264   Возвращает FReply::Handled()
267 Возвращает FReply::Unhandled()
```

<a id="sym-171055"></a>

## SCleanupUnusedGameplayTagsWidget::CopySelection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 270 · function

```
void SCleanupUnusedGameplayTagsWidget::CopySelection()
```

AST · строки 270–285

```
272 Объявляет — TArray<TSharedPtr<FUnusedTagItem>> SelectedItems = UnusedTagsListView->GetSelectedItems();
273 Если (SelectedItems.Num() > 0)
275   Объявляет — FString ClipboardString = SelectedItems[0]->TagNode->GetCompleteTagString();
276   Цикл — for (int32 ItemIdx = 1; ItemIdx < SelectedItems.Num(); ++ItemIdx)
278     Объявляет — const TSharedPtr<FUnusedTagItem>& Item = SelectedItems[ItemIdx];
279     Обновляет ClipboardString операцией += с LINE_TERMINATOR
280     Обновляет ClipboardString операцией += с Item->TagNode->GetCompleteTagString()
283   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-171056"></a>

## SCleanupUnusedGameplayTagsWidget::GetToggleSelectedState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 287 · function

```
ECheckBoxState SCleanupUnusedGameplayTagsWidget::GetToggleSelectedState() const
```

AST · строки 287–306

```
289 Если (UnusedTags.Num() == 0)
291   Возвращает ECheckBoxState::Checked
294 Объявляет — ECheckBoxState CommonCheckState = UnusedTags[0]->CheckState;
296 Цикл — for (int32 ItemIdx = 1; ItemIdx < UnusedTags.Num(); ++ItemIdx)
298   Если (UnusedTags[ItemIdx]->CheckState != CommonCheckState)
300     Записывает в CommonCheckState значение ECheckBoxState::Undetermined
301     Выходит из ближайшего цикла или switch — break;
305 Возвращает CommonCheckState
```

<a id="sym-171057"></a>

## SCleanupUnusedGameplayTagsWidget::OnToggleSelectedCheckBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 308 · function

```
void SCleanupUnusedGameplayTagsWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

AST · строки 308–316

```
310 Перебор — for (const TSharedPtr<FUnusedTagItem>& UnusedTag : UnusedTags)
312   Записывает в UnusedTag->CheckState значение InNewState
315 Вызывает UnusedTagsListView->RequestListRefresh()
```

<a id="sym-171058"></a>

## SCleanupUnusedGameplayTagsWidget::GetColumnSortMode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 318 · function

```
EColumnSortMode::Type SCleanupUnusedGameplayTagsWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 318–326

```
320 Если (SortByColumn != ColumnId)
322   Возвращает EColumnSortMode::None
325 Возвращает SortMode
```

<a id="sym-171059"></a>

## SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 328 · function

```
void SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 328–334

```
330 Записывает в SortByColumn значение ColumnId
331 Записывает в SortMode значение InSortMode
333 Вызывает SortTags()
```

<a id="sym-171060"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 336 · function

```
void SCleanupUnusedGameplayTagsWidget::SortTags()
```

AST · строки 336–366

```
338 Если (SortByColumn == SCleanupUnusedGameplayTagsDefs::ColumnID_TagLabel)
340   Если (SortMode == EColumnSortMode::Ascending)
342     Вызывает UnusedTags.Sort([](const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B) { return A->TagNode->GetCompleteTagName().Compare(B->TagNode->GetCompleteTagName()) < 0; })
345   Иначе
345     Если (SortMode == EColumnSortMode::Descending)
347       Вызывает UnusedTags.Sort([](const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B) { return A->TagNode->GetCompleteTagName().Compare(B->TagNode->GetCompleteTagName()) >= 0; })
351 Иначе
351   Если (SortByColumn == SCleanupUnusedGameplayTagsDefs::ColumnID_SourceLabel)
353     Если (SortMode == EColumnSortMode::Ascending)
355       Вызывает UnusedTags.Sort([](const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B) { return A->TagNode->GetFirstSourceName().Compare(B->TagNode->GetFirstSourceName()) < 0; })
358     Иначе
358       Если (SortMode == EColumnSortMode::Descending)
360         Вызывает UnusedTags.Sort([](const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B) { return A->TagNode->GetFirstSourceName().Compare(B->TagNode->GetFirstSourceName()) >= 0; })
365 Вызывает UnusedTagsListView->RequestListRefresh()
```

<a id="sym-171061"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 342 · function

```
SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30102(const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B)
```

Лямбда AST · строки 342–343

```
342 Захват лямбды — []
343 Возвращает A->TagNode->GetCompleteTagName().Compare(B->TagNode->GetCompleteTagName()) < 0
```

<a id="sym-171062"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 347 · function

```
SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30202(const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B)
```

Лямбда AST · строки 347–348

```
347 Захват лямбды — []
348 Возвращает A->TagNode->GetCompleteTagName().Compare(B->TagNode->GetCompleteTagName()) >= 0
```

<a id="sym-171063"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 355 · function

```
SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30302(const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B)
```

Лямбда AST · строки 355–356

```
355 Захват лямбды — []
356 Возвращает A->TagNode->GetFirstSourceName().Compare(B->TagNode->GetFirstSourceName()) < 0
```

<a id="sym-171064"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 360 · function

```
SCleanupUnusedGameplayTagsWidget::SortTags::__anon180fb6e30402(const TSharedPtr<FUnusedTagItem>& A, const TSharedPtr<FUnusedTagItem>& B)
```

Лямбда AST · строки 360–361

```
360 Захват лямбды — []
361 Возвращает A->TagNode->GetFirstSourceName().Compare(B->TagNode->GetFirstSourceName()) >= 0
```

<a id="sym-171065"></a>

## SCleanupUnusedGameplayTagsWidget::GetDescriptionText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 368 · function

```
FText SCleanupUnusedGameplayTagsWidget::GetDescriptionText() const
```

AST · строки 368–383

```
370 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
371 Если (AssetRegistryModule.Get().IsLoadingAssets())
373   Возвращает LOCTEXT("CleanupDescription_Discovering", "Still discovering assets. Please wait...")
375 Иначе
375   Если (UnusedTags.Num() > 0)
377     Возвращает FText::Format(LOCTEXT("CleanupDescription_UnusedTags", "The following {0} explicit gameplay tags are not used by any content."), FText::AsNumber(UnusedTags.Num()))
379   Иначе
381     Возвращает LOCTEXT("CleanupDescription_NoUnused", "All gameplay tags are in use by content.")
```

<a id="sym-171066"></a>

## SCleanupUnusedGameplayTagsWidget::MakeUnusedTagListItemWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 385 · function

```
TSharedRef<ITableRow> SCleanupUnusedGameplayTagsWidget::MakeUnusedTagListItemWidget(TSharedPtr<FUnusedTagItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 385–390

```
387 Возвращает SNew(SUnusedTagListRow, OwnerTable) .Item(Item) .List(UnusedTagsListView)
```

<a id="sym-171067"></a>

## SCleanupUnusedGameplayTagsWidget::PopulateUnusedTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 392 · function

```
void SCleanupUnusedGameplayTagsWidget::PopulateUnusedTags()
```

AST · строки 392–407

```
394 Объявляет — FScopedSlowTask SlowTask(0.f, LOCTEXT("PopulatingUnusedTags", "Populating Unused Tags"));
395 Вызывает SlowTask.MakeDialog()
397 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> UnusedTagNodes;
398 Вызывает IGameplayTagsEditorModule::Get().GetUnusedGameplayTags(UnusedTagNodes)
400 Вызывает UnusedTags.Empty(UnusedTagNodes.Num())
401 Перебор — for (const TSharedPtr<FGameplayTagNode>& Node : UnusedTagNodes)
403   Вызывает UnusedTags.Add(MakeShared<FUnusedTagItem>(Node))
406 Вызывает UnusedTagsListView->RequestListRefresh()
```

<a id="sym-171068"></a>

## SCleanupUnusedGameplayTagsWidget::IsRemoveEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 409 · function

```
bool SCleanupUnusedGameplayTagsWidget::IsRemoveEnabled() const
```

AST · строки 409–412

```
411 Возвращает UnusedTags.Num() > 0
```

<a id="sym-171069"></a>

## SCleanupUnusedGameplayTagsWidget::OnRemovePressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.cpp, строка 414 · function

```
FReply SCleanupUnusedGameplayTagsWidget::OnRemovePressed()
```

AST · строки 414–444

```
416 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> TagsToDelete;
417 Перебор — for (const TSharedPtr<FUnusedTagItem>& UnusedTag : UnusedTags)
419   Если (UnusedTag->CheckState == ECheckBoxState::Checked)
421     Вызывает TagsToDelete.Add(UnusedTag->TagNode)
425 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
426 Объявляет — FGameplayTagContainer AllTagsBeforeRemove;
427 Вызывает Manager.RequestAllGameplayTags(AllTagsBeforeRemove, true)
430 Объявляет — FScopedSlowTask SlowTask(0.f, LOCTEXT("RemovingTags", "Removing Tags"));
431 Вызывает SlowTask.MakeDialog()
432 Вызывает IGameplayTagsEditorModule::Get().DeleteTagsFromINI(TagsToDelete)
434 Вызывает PopulateUnusedTags()
437 Объявляет — FGameplayTagContainer AllTagsAfterRemove;
438 Вызывает Manager.RequestAllGameplayTags(AllTagsAfterRemove, true)
439 Объявляет — int32 NumGameplayTagNodesRemoved = AllTagsBeforeRemove.Num() - AllTagsAfterRemove.Num();
441 Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("UnusedTagsRemoved_Text", "{0} gameplay tags were removed in total."), FText::AsNumber(NumGameplayTagNodesRemoved)), LOCTEXT("UnusedTagsRemoved_Title", "Tag Removal Complete"))
443 Возвращает FReply::Handled()
```

<a id="sym-171070"></a>

## SCleanupUnusedGameplayTagsWidget::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 18 · function

```
SCleanupUnusedGameplayTagsWidget::SLATE_BEGIN_ARGS(SCleanupUnusedGameplayTagsWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-171071"></a>

## SCleanupUnusedGameplayTagsWidget::SLATE_END_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 19 · prototype

```
SCleanupUnusedGameplayTagsWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171072"></a>

## SCleanupUnusedGameplayTagsWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 21 · prototype

```
void SCleanupUnusedGameplayTagsWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171053)

<a id="sym-171073"></a>

## SCleanupUnusedGameplayTagsWidget::OnKeyDown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 25 · prototype

```
FReply SCleanupUnusedGameplayTagsWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0172.md#sym-171054)

<a id="sym-171074"></a>

## SCleanupUnusedGameplayTagsWidget::CopySelection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 28 · prototype

```
void SCleanupUnusedGameplayTagsWidget::CopySelection()
```

[Разбор связанной реализации](symbols-0172.md#sym-171055)

Комментарий исходника

```
Copies the selected tags to the clipboard
```

<a id="sym-171075"></a>

## SCleanupUnusedGameplayTagsWidget::GetToggleSelectedState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 31 · prototype

```
ECheckBoxState SCleanupUnusedGameplayTagsWidget::GetToggleSelectedState() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171056)

Комментарий исходника

```
The state of the column header checkbox that toggles the check state of all items
```

<a id="sym-171076"></a>

## SCleanupUnusedGameplayTagsWidget::OnToggleSelectedCheckBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 34 · prototype

```
void SCleanupUnusedGameplayTagsWidget::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0172.md#sym-171057)

Комментарий исходника

```
Handler for when column header checkbox that toggles the check state of all items is clicked
```

<a id="sym-171077"></a>

## SCleanupUnusedGameplayTagsWidget::GetColumnSortMode

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 37 · prototype

```
EColumnSortMode::Type SCleanupUnusedGameplayTagsWidget::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171058)

Комментарий исходника

```
The sort mode for the given column
```

<a id="sym-171078"></a>

## SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 40 · prototype

```
void SCleanupUnusedGameplayTagsWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171059)

Комментарий исходника

```
Handler for when when a column is clicked to change the sort mode
```

<a id="sym-171079"></a>

## SCleanupUnusedGameplayTagsWidget::SortTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 43 · prototype

```
void SCleanupUnusedGameplayTagsWidget::SortTags()
```

[Разбор связанной реализации](symbols-0172.md#sym-171060)

Комментарий исходника

```
Sorts the tags in the list given the current sorting mode and column
```

<a id="sym-171080"></a>

## SCleanupUnusedGameplayTagsWidget::GetDescriptionText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 46 · prototype

```
FText SCleanupUnusedGameplayTagsWidget::GetDescriptionText() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171065)

Комментарий исходника

```
Returns the text at the stop of the dialog
```

<a id="sym-171081"></a>

## SCleanupUnusedGameplayTagsWidget::MakeUnusedTagListItemWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 49 · prototype

```
TSharedRef<ITableRow> SCleanupUnusedGameplayTagsWidget::MakeUnusedTagListItemWidget(TSharedPtr<FUnusedTagItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0172.md#sym-171066)

Комментарий исходника

```
Creates the widget for a list item
```

<a id="sym-171082"></a>

## SCleanupUnusedGameplayTagsWidget::PopulateUnusedTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 52 · prototype

```
void SCleanupUnusedGameplayTagsWidget::PopulateUnusedTags()
```

[Разбор связанной реализации](symbols-0172.md#sym-171067)

Комментарий исходника

```
Updates the list
```

<a id="sym-171083"></a>

## SCleanupUnusedGameplayTagsWidget::IsRemoveEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 55 · prototype

```
bool SCleanupUnusedGameplayTagsWidget::IsRemoveEnabled() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171068)

Комментарий исходника

```
Returns true if the user can click the remove button
```

<a id="sym-171084"></a>

## SCleanupUnusedGameplayTagsWidget::OnRemovePressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SCleanupUnusedGameplayTagsWidget.h, строка 58 · prototype

```
FReply SCleanupUnusedGameplayTagsWidget::OnRemovePressed()
```

[Разбор связанной реализации](symbols-0172.md#sym-171069)

Комментарий исходника

```
Handler for when the user clicks the button to remove the selected tags
```

<a id="sym-171085"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 20 · function

```
SLATE_IMPLEMENT_WIDGET(SGameplayTagChip)
```

Границы Ctags · строки 20–32

```
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IsSelected", IsSelectedAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SGameplayTagChip&>(Widget).UpdatePillStyle(); }))
29 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ShowClearButton", ShowClearButtonAttribute, EInvalidateWidgetReason::Layout)
30 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Text", TextAttribute, EInvalidateWidgetReason::Layout)
31 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ToolTipText", ToolTipTextAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-171086"></a>

## SLATE_IMPLEMENT_WIDGET::__anoncb9890740102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 25 · function

```
SLATE_IMPLEMENT_WIDGET::__anoncb9890740102(SWidget& Widget)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Вызывает static_cast<SGameplayTagChip&>(Widget).UpdatePillStyle()
```

<a id="sym-171087"></a>

## SGameplayTagChip::SGameplayTagChip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 34 · function

```
SGameplayTagChip::SGameplayTagChip()
```

AST · строки 34–40

```
35 Инициализирует — : IsSelectedAttribute(*this) , ShowClearButtonAttribute(*this) , ToolTipTextAttribute(*this) , TextAttribute(*this)
39 Пустое тело функции.
```

<a id="sym-171088"></a>

## SGameplayTagChip::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 42 · function

```
void SGameplayTagChip::Construct(const FArguments & InArgs)
```

AST · строки 42–189

```
44 Вызывает IsSelectedAttribute.Assign(*this, InArgs._IsSelected)
45 Вызывает ShowClearButtonAttribute.Assign(*this, InArgs._ShowClearButton)
46 Вызывает ToolTipTextAttribute.Assign(*this, InArgs._ToolTipText)
47 Вызывает TextAttribute.Assign(*this, InArgs._Text)
48 Записывает в TextColor значение InArgs._TextColor
49 Записывает в OnClearPressed значение InArgs._OnClearPressed
50 Записывает в OnEditPressed значение InArgs._OnEditPressed
51 Записывает в OnNavigate значение InArgs._OnNavigate
52 Записывает в OnMenu значение InArgs._OnMenu
53 Записывает в bEnableNavigation значение InArgs._EnableNavigation
55 Объявляет — TWeakPtr<SGameplayTagChip> WeakSelf = StaticCastWeakPtr<SGameplayTagChip>(AsWeak());
57 Операция — ChildSlot [ SNew(SBox) .HeightOverride(18.0f) [ SNew(SBorder) .OnMouseButtonDown_Lambda([WeakSelf](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton)) { if (Self->OnMenu.IsBound()) { return Self->OnMenu.Execute(MouseEvent); } } return FReply::Unhandled(); }) .Padding(0.0f) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .AutoWidth() [ SAssignNew(ChipButton, SButton) .ContentPadding(0) .ButtonStyle(FGameplayTagStyle::Get(), "GameplayTags.ChipButton.Selected") .ToolTipText_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty(); }) .IsEnabled(!InArgs._ReadOnly) .OnClicked_Lambda([WeakSelf]() { if (const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin()) { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); if (Self->bEnableNavigation && ModifierKeys.IsControlDown()) { if (Self->OnNavigate.IsBound()) { return Self->OnNavigate.Execute(); } } if (Self->OnEditPressed.IsBound()) { return Self->OnEditPressed.Execute(); } } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(TagText, STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); return Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty(); }) .StrikeBrush_Lambda([WeakSelf]() { if (const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin()) { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); if (Self->bEnableNavigation && ModifierKeys.IsControlDown()) { return FGameplayTagStyle::Get().GetBrush("GameplayTags.Chip.Underline"); } } return FAppStyle::Get().GetBrush("NoBrush"); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SAssignNew(ClearButton, SButton) .IsEnabled(!InArgs._ReadOnly) .Visibility_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); return (Self.IsValid() && Self->ShowClearButtonAttribute.Get()) ? EVisibility::Visible : EVisibility::Collapsed; }) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FGameplayTagStyle::Get(), "GameplayTags.ChipClearButton") .ToolTipText(LOCTEXT("ClearTag", "Clear Tag")) .ContentPadding(FMargin(2, 0, 0, 0)) .OnClicked_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->OnClearPressed.IsBound()) { return Self->OnClearPressed.Execute(); } return FReply::Unhandled(); }) [ SNew(SImage) .ColorAndOpacity_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->ClearButton.IsValid()) { return Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground; } return FStyleColors::Foreground; }) .Image(FAppStyle::GetBrush("Icons.X")) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) ] ] ] ] ] ] ]
187 Записывает в bLastHasIsSelected значение true
188 Вызывает UpdatePillStyle()
```

<a id="sym-171089"></a>

## SGameplayTagChip::Construct::__anoncb9890740202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 64 · function

```
SGameplayTagChip::Construct::__anoncb9890740202(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 64–74

```
63 Захват лямбды — [WeakSelf]
65 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
66 Если (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
68   Если (Self->OnMenu.IsBound())
70     Возвращает Self->OnMenu.Execute(MouseEvent)
73 Возвращает FReply::Unhandled()
```

<a id="sym-171090"></a>

## SGameplayTagChip::Construct::__anoncb9890740302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 88 · function

```
SGameplayTagChip::Construct::__anoncb9890740302()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [WeakSelf]
89 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
90 Возвращает Self.IsValid() ? Self->ToolTipTextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-171091"></a>

## SGameplayTagChip::Construct::__anoncb9890740402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 94 · function

```
SGameplayTagChip::Construct::__anoncb9890740402()
```

Лямбда AST · строки 94–112

```
93 Захват лямбды — [WeakSelf]
95 Если (const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin())
97   Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
98   Если (Self->bEnableNavigation && ModifierKeys.IsControlDown())
100     Если (Self->OnNavigate.IsBound())
102       Возвращает Self->OnNavigate.Execute()
106   Если (Self->OnEditPressed.IsBound())
108     Возвращает Self->OnEditPressed.Execute()
111 Возвращает FReply::Unhandled()
```

<a id="sym-171092"></a>

## SGameplayTagChip::Construct::__anoncb9890740502

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 123 · function

```
SGameplayTagChip::Construct::__anoncb9890740502()
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [WeakSelf]
124 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
125 Возвращает Self.IsValid() ? Self->TextAttribute.Get() : FText::GetEmpty()
```

<a id="sym-171093"></a>

## SGameplayTagChip::Construct::__anoncb9890740602

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 128 · function

```
SGameplayTagChip::Construct::__anoncb9890740602()
```

Лямбда AST · строки 128–138

```
127 Захват лямбды — [WeakSelf]
129 Если (const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin())
131   Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
132   Если (Self->bEnableNavigation && ModifierKeys.IsControlDown())
134     Возвращает FGameplayTagStyle::Get().GetBrush("GameplayTags.Chip.Underline")
137 Возвращает FAppStyle::Get().GetBrush("NoBrush")
```

<a id="sym-171094"></a>

## SGameplayTagChip::Construct::__anoncb9890740702

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 148 · function

```
SGameplayTagChip::Construct::__anoncb9890740702()
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [WeakSelf]
149 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
150 Возвращает (Self.IsValid() && Self->ShowClearButtonAttribute.Get()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-171095"></a>

## SGameplayTagChip::Construct::__anoncb9890740802

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 158 · function

```
SGameplayTagChip::Construct::__anoncb9890740802()
```

Лямбда AST · строки 158–165

```
157 Захват лямбды — [WeakSelf]
159 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
160 Если (Self.IsValid() && Self->OnClearPressed.IsBound())
162   Возвращает Self->OnClearPressed.Execute()
164 Возвращает FReply::Unhandled()
```

<a id="sym-171096"></a>

## SGameplayTagChip::Construct::__anoncb9890740902

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 169 · function

```
SGameplayTagChip::Construct::__anoncb9890740902()
```

Лямбда AST · строки 169–176

```
168 Захват лямбды — [WeakSelf]
170 Объявляет — const TSharedPtr<SGameplayTagChip> Self = WeakSelf.Pin();
171 Если (Self.IsValid() && Self->ClearButton.IsValid())
173   Возвращает Self->ClearButton->IsHovered() ? FStyleColors::White : FStyleColors::Foreground
175 Возвращает FStyleColors::Foreground
```

<a id="sym-171097"></a>

## SGameplayTagChip::UpdatePillStyle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagChip.cpp, строка 191 · function

```
void SGameplayTagChip::UpdatePillStyle()
```

AST · строки 191–211

```
193 Объявляет — const bool bIsSelected = IsSelectedAttribute.Get();
194 Если (bIsSelected != bLastHasIsSelected)
196   Если (bIsSelected)
198     Вызывает ChipButton->SetButtonStyle(&FGameplayTagStyle::Get().GetWidgetStyle<FButtonStyle>("GameplayTags.ChipButton.Selected"))
200   Иначе
202     Вызывает ChipButton->SetButtonStyle(&FGameplayTagStyle::Get().GetWidgetStyle<FButtonStyle>("GameplayTags.ChipButton.Unselected"))
204   Записывает в bLastHasIsSelected значение bIsSelected
207 Если (TextColor.IsSet())
209   Вызывает TagText->SetColorAndOpacity(TextColor.GetValue())
```

<a id="sym-171098"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 21 · function

```
SLATE_IMPLEMENT_WIDGET(SGameplayTagCombo)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME с аргументами AttributeInitializer, "Tag", TagAttribute, EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 21–25

```
24 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "Tag", TagAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-171099"></a>

## SGameplayTagCombo::SGameplayTagCombo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 27 · function

```
SGameplayTagCombo::SGameplayTagCombo()
```

AST · строки 27–30

```
28 Инициализирует — : TagAttribute(*this)
29 Пустое тело функции.
```

<a id="sym-171100"></a>

## SGameplayTagCombo::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 32 · function

```
void SGameplayTagCombo::Construct(const FArguments & InArgs)
```

AST · строки 32–86

```
34 Вызывает TagAttribute.Assign(*this, InArgs._Tag)
35 Записывает в Filter значение InArgs._Filter
36 Записывает в SettingsName значение InArgs._SettingsName
37 Записывает в bIsReadOnly значение InArgs._ReadOnly
38 Записывает в bDisplayShortTagNames значение InArgs._DisplayShortTagNames
39 Записывает в OnTagChanged значение InArgs._OnTagChanged
40 Записывает в PropertyHandle значение InArgs._PropertyHandle
42 Если (PropertyHandle.IsValid())
44   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SGameplayTagCombo::RefreshTagsFromProperty))
45   Вызывает RefreshTagsFromProperty()
47   Если (Filter.IsEmpty())
49     Записывает в Filter значение UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(PropertyHandle)
51   Записывает в bIsReadOnly значение PropertyHandle->IsEditConst()
52   Обновляет bDisplayShortTagNames операцией |= с PropertyHandle->GetBoolMetaData("DisplayShortTagNames")
55 Операция — ChildSlot [ SNew(SHorizontalBox) // Extra box to make the combo hug the chip + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ComboButton, SComboButton) .ComboButtonStyle(FGameplayTagStyle::Get(), "GameplayTags.ComboButton") .HasDownArrow(true) .ContentPadding(1) .IsEnabled(this, &SGameplayTagCombo::IsValueEnabled) .Clipping(EWidgetClipping::OnDemand) .OnMenuOpenChanged(this, &SGameplayTagCombo::OnMenuOpenChanged) .OnGetMenuContent(this, &SGameplayTagCombo::OnGetMenuContent) .ButtonContent() [ SNew(SGameplayTagChip) .OnNavigate(InArgs._OnNavigate) .OnMenu(InArgs._OnMenu) .ShowClearButton(this, &SGameplayTagCombo::ShowClearButton) .EnableNavigation(InArgs._EnableNavigation) .Text(this, &SGameplayTagCombo::GetText) .ToolTipText(this, &SGameplayTagCombo::GetToolTipText) .IsSelected(this, &SGameplayTagCombo::IsSelected) .OnClearPressed(this, &SGameplayTagCombo::OnClearPressed) .OnEditPressed(this, &SGameplayTagCombo::OnEditTag) .OnMenu(this, &SGameplayTagCombo::OnTagMenu) ] ] ]
```

<a id="sym-171101"></a>

## SGameplayTagCombo::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 88 · function

```
bool SGameplayTagCombo::IsValueEnabled() const
```

AST · строки 88–96

```
90 Если (PropertyHandle.IsValid())
92   Возвращает !PropertyHandle->IsEditConst()
95 Возвращает !bIsReadOnly
```

<a id="sym-171102"></a>

## SGameplayTagCombo::OnEditTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 98 · function

```
FReply SGameplayTagCombo::OnEditTag() const
```

AST · строки 98–115

```
100 Объявляет — FReply Reply = FReply::Handled();
101 Если (ComboButton->ShouldOpenDueToClick())
103   Вызывает ComboButton->SetIsOpen(true)
104   Если (TagPicker->GetWidgetToFocusOnOpen())
106     Вызывает Reply.SetUserFocus(TagPicker->GetWidgetToFocusOnOpen().ToSharedRef())
109 Иначе
111   Вызывает ComboButton->SetIsOpen(false)
114 Возвращает Reply
```

<a id="sym-171103"></a>

## SGameplayTagCombo::ShowClearButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 117 · function

```
bool SGameplayTagCombo::ShowClearButton() const
```

AST · строки 117–131

```
120 Если (PropertyHandle.IsValid())
122   Если (bHasMultipleValues)
124     Возвращает true
126   Объявляет — const FGameplayTag GameplayTag = TagsFromProperty.IsEmpty() ? FGameplayTag() : TagsFromProperty[0];
127   Возвращает GameplayTag.IsValid()
129 Объявляет — const FGameplayTag GameplayTag = TagAttribute.Get();
130 Возвращает GameplayTag.IsValid()
```

<a id="sym-171104"></a>

## SGameplayTagCombo::GetText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 133 · function

```
FText SGameplayTagCombo::GetText() const
```

AST · строки 133–163

```
136 Если (PropertyHandle.IsValid())
138   Если (bHasMultipleValues)
140     Возвращает LOCTEXT("GameplayTagCombo_MultipleValues", "Multiple Values")
142   Объявляет — const FGameplayTag GameplayTag = TagsFromProperty.IsEmpty() ? FGameplayTag() : TagsFromProperty[0];
143   Если (PropertyHandle->HasMetaData("ShowOnlyLeafTag"))
145     Возвращает FText::FromName(GameplayTag.GetTagLeafName())
148   Если (bDisplayShortTagNames)
150     Объявляет — FString TagName = GameplayTag.GetTagName().ToString();
152     Если (TagName.Len() > Filter.Len())
154       Вызывает TagName.RemoveFromStart(Filter + TEXT("."))
157     Возвращает FText::FromString(MoveTemp(TagName))
160   Возвращает FText::FromName(GameplayTag.GetTagName())
162 Возвращает FText::FromName(TagAttribute.Get().GetTagName())
```

<a id="sym-171105"></a>

## SGameplayTagCombo::GetToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 165 · function

```
FText SGameplayTagCombo::GetToolTipText() const
```

AST · строки 165–186

```
167 Объявляет — FGameplayTag TagToDisplay;
168 Если (PropertyHandle.IsValid())
170   Записывает в TagToDisplay значение (TagsFromProperty.Num() > 0) ? TagsFromProperty[0] : FGameplayTag()
172 Иначе
174   Записывает в TagToDisplay значение TagAttribute.Get()
177 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(TagToDisplay);
178 Если (TagNode.IsValid() && !TagNode->GetDevComment().IsEmpty())
180   Возвращает FText::FromString(FString::Printf(TEXT("%s\n\n%s"), *TagToDisplay.ToString(), *TagNode->GetDevComment()))
182 Иначе
184   Возвращает FText::FromName(TagToDisplay.GetTagName())
```

<a id="sym-171106"></a>

## SGameplayTagCombo::IsSelected

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 188 · function

```
bool SGameplayTagCombo::IsSelected() const
```

AST · строки 188–202

```
191 Если (PropertyHandle.IsValid())
193   Если (bHasMultipleValues)
195     Возвращает false
197   Объявляет — const FGameplayTag GameplayTag = TagsFromProperty.IsEmpty() ? FGameplayTag() : TagsFromProperty[0];
198   Возвращает GameplayTag.IsValid()
200 Объявляет — const FGameplayTag GameplayTag = TagAttribute.Get();
201 Возвращает GameplayTag.IsValid()
```

<a id="sym-171107"></a>

## SGameplayTagCombo::OnClearPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 204 · function

```
FReply SGameplayTagCombo::OnClearPressed()
```

AST · строки 204–208

```
206 Вызывает OnClearTag()
207 Возвращает FReply::Handled()
```

<a id="sym-171108"></a>

## SGameplayTagCombo::OnMenuOpenChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 210 · function

```
void SGameplayTagCombo::OnMenuOpenChanged(const bool bOpen) const
```

AST · строки 210–219

```
212 Если (bOpen && TagPicker.IsValid())
214   Объявляет — const FGameplayTag TagToHilight = GetCommonTag();
215   Вызывает TagPicker->RequestScrollToView(TagToHilight)
217   Вызывает ComboButton->SetMenuContentWidgetToFocus(TagPicker->GetWidgetToFocusOnOpen())
```

<a id="sym-171109"></a>

## SGameplayTagCombo::OnGetMenuContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 221 · function

```
TSharedRef<SWidget> SGameplayTagCombo::OnGetMenuContent()
```

AST · строки 221–251

```
224 Объявляет — TArray<FGameplayTagContainer> TagContainers;
225 Если (!PropertyHandle.IsValid())
227   Объявляет — const FGameplayTag TagToEdit = TagAttribute.Get();
228   Вызывает TagContainers.Add(FGameplayTagContainer(TagToEdit))
231 Объявляет — const bool bIsPickerReadOnly = !IsValueEnabled();
233 Записывает в TagPicker значение SNew(SGameplayTagPicker) .Filter(Filter) .SettingsName(SettingsName) .ReadOnly(bIsPickerReadOnly) .ShowMenuItems(true) .MaxHeight(350.0f) .MultiSelect(false) .OnTagChanged(this, &SGameplayTagCombo::OnTagSelected) .Padding(2) .PropertyHandle(PropertyHandle) .TagContainers(TagContainers)
245 Если (TagPicker->GetWidgetToFocusOnOpen())
247   Вызывает ComboButton->SetMenuContentWidgetToFocus(TagPicker->GetWidgetToFocusOnOpen())
250 Возвращает TagPicker.ToSharedRef()
```

<a id="sym-171110"></a>

## SGameplayTagCombo::OnTagSelected

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 253 · function

```
void SGameplayTagCombo::OnTagSelected(const TArray<FGameplayTagContainer> & TagContainers)
```

AST · строки 253–260

```
255 Если (OnTagChanged.IsBound())
257   Объявляет — const FGameplayTag NewTag = TagContainers.IsEmpty() ? FGameplayTag() : TagContainers[0].First();
258   Вызывает OnTagChanged.Execute(NewTag)
```

<a id="sym-171111"></a>

## SGameplayTagCombo::GetCommonTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 262 · function

```
FGameplayTag SGameplayTagCombo::GetCommonTag() const
```

AST · строки 262–272

```
264 Если (PropertyHandle.IsValid())
266   Возвращает TagsFromProperty.IsEmpty() ? FGameplayTag() : TagsFromProperty[0]
268 Иначе
270   Возвращает TagAttribute.Get()
```

<a id="sym-171112"></a>

## SGameplayTagCombo::OnTagMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 274 · function

```
FReply SGameplayTagCombo::OnTagMenu(const FPointerEvent & MouseEvent)
```

AST · строки 274–327

```
276 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection=*/ true, /*CommandList=*/ nullptr);
278 Объявляет — const FGameplayTag GameplayTag = GetCommonTag();
280 Объявляет — auto IsValidTag = [GameplayTag]() { return GameplayTag.IsValid(); };
285 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagCombo_SearchForReferences", "Search For References"), FText::Format(LOCTEXT("GameplayTagCombo_SearchForReferencesTooltip", "Find references to the tag {0}"), FText::AsCultureInvariant(GameplayTag.ToString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateLambda([GameplayTag]() { // Single tag search const FName TagFName = GameplayTag.GetTagName(); if (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !TagFName.IsNone()) { TArray<FAssetIdentifier> AssetIdentifiers; AssetIdentifiers.Emplace(FGameplayTag::StaticStruct(), TagFName); FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams()); } })) )
302 Вызывает MenuBuilder.AddSeparator()
304 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "CopyProperty", "Copy"), FText::Format(LOCTEXT("GameplayTagCombo_CopyTagTooltip", "Copy tag {0} to clipboard"), FText::AsCultureInvariant(GameplayTag.ToString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagCombo::OnCopyTag, GameplayTag), FCanExecuteAction::CreateLambda(IsValidTag)))
310 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "PasteProperty", "Paste"), LOCTEXT("GameplayTagCombo_PasteTagTooltip", "Paste tags from clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagCombo::OnPasteTag),FCanExecuteAction::CreateSP(this, &SGameplayTagCombo::CanPaste)))
316 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagCombo_ClearTag", "Clear Gameplay Tag"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagCombo::OnClearTag), FCanExecuteAction::CreateLambda(IsValidTag)))
323 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
324 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
326 Возвращает FReply::Handled()
```

<a id="sym-171113"></a>

## SGameplayTagCombo::OnTagMenu::__anoncc331d200102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 281 · function

```
SGameplayTagCombo::OnTagMenu::__anoncc331d200102()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [GameplayTag]
282 Возвращает GameplayTag.IsValid()
```

<a id="sym-171114"></a>

## SGameplayTagCombo::OnTagMenu::__anoncc331d200202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 290 · function

```
SGameplayTagCombo::OnTagMenu::__anoncc331d200202()
```

Лямбда AST · строки 290–299

```
289 Захват лямбды — [GameplayTag]
292 Объявляет — const FName TagFName = GameplayTag.GetTagName();
293 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !TagFName.IsNone())
295   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
296   Вызывает AssetIdentifiers.Emplace(FGameplayTag::StaticStruct(), TagFName)
297   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-171115"></a>

## SGameplayTagCombo::OnClearTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 329 · function

```
void SGameplayTagCombo::OnClearTag()
```

AST · строки 329–338

```
331 Если (PropertyHandle.IsValid())
333   Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagCombo_ClearTag", "Clear Gameplay Tag"));
334   Вызывает PropertyHandle->SetValueFromFormattedString(UE::GameplayTags::EditorUtilities::GameplayTagExportText(FGameplayTag()))
337 Вызывает OnTagChanged.ExecuteIfBound(FGameplayTag())
```

<a id="sym-171116"></a>

## SGameplayTagCombo::OnCopyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 340 · function

```
void SGameplayTagCombo::OnCopyTag(const FGameplayTag TagToCopy) const
```

AST · строки 340–344

```
343 Вызывает FPlatformApplicationMisc::ClipboardCopy(*TagToCopy.ToString())
```

<a id="sym-171117"></a>

## SGameplayTagCombo::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 346 · function

```
void SGameplayTagCombo::OnPasteTag()
```

AST · строки 346–363

```
348 Объявляет — FString PastedText;
349 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
350 Объявляет — const FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
352 Если (PastedTag.IsValid())
354   Если (PropertyHandle.IsValid())
356     Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagCombo_PasteTag", "Paste Gameplay Tag"));
357     Вызывает PropertyHandle->SetValueFromFormattedString(PastedText)
358     Вызывает RefreshTagsFromProperty()
361   Вызывает OnTagChanged.ExecuteIfBound(PastedTag)
```

<a id="sym-171118"></a>

## SGameplayTagCombo::CanPaste

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 365 · function

```
bool SGameplayTagCombo::CanPaste() const
```

AST · строки 365–372

```
367 Объявляет — FString PastedText;
368 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
369 Объявляет — FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
371 Возвращает PastedTag.IsValid()
```

<a id="sym-171119"></a>

## SGameplayTagCombo::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 374 · function

```
void SGameplayTagCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 374–408

```
376 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
379   Завершает вызов без значения
383 Объявляет — bool bShouldUpdate = false;
385 Объявляет — TArray<const void*> RawStructData;
386 Вызывает PropertyHandle->AccessRawData(RawStructData)
388 Если (RawStructData.Num() == TagsFromProperty.Num())
390   Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
392     Если (RawStructData[Idx])
394       Объявляет — const FGameplayTag& CurrTag = *(FGameplayTag*)RawStructData[Idx];
395       Если (CurrTag != TagsFromProperty[Idx])
397         Записывает в bShouldUpdate значение true
398         Выходит из ближайшего цикла или switch — break;
404 Если (bShouldUpdate)
406   Вызывает RefreshTagsFromProperty()
```

<a id="sym-171120"></a>

## SGameplayTagCombo::RefreshTagsFromProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 410 · function

```
void SGameplayTagCombo::RefreshTagsFromProperty()
```

AST · строки 410–430

```
412 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
415   Записывает в bHasMultipleValues значение false
416   Вызывает TagsFromProperty.Reset()
418   Вызывает SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), [this](const FGameplayTagContainer& TagContainer) { const FGameplayTag TagFromProperty = TagContainer.IsEmpty() ? FGameplayTag() : TagContainer.First(); if (TagsFromProperty.Num() > 0 && TagsFromProperty[0] != TagFromProperty) { bHasMultipleValues = true; } TagsFromProperty.Add(TagFromProperty); return true; })
```

<a id="sym-171121"></a>

## SGameplayTagCombo::RefreshTagsFromProperty::__anoncc331d200302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagCombo.cpp, строка 419 · function

```
SGameplayTagCombo::RefreshTagsFromProperty::__anoncc331d200302(const FGameplayTagContainer& TagContainer)
```

Лямбда AST · строки 419–428

```
418 Захват лямбды — [this]
420 Объявляет — const FGameplayTag TagFromProperty = TagContainer.IsEmpty() ? FGameplayTag() : TagContainer.First();
421 Если (TagsFromProperty.Num() > 0 && TagsFromProperty[0] != TagFromProperty)
423   Записывает в bHasMultipleValues значение true
425 Вызывает TagsFromProperty.Add(TagFromProperty)
427 Возвращает true
```

<a id="sym-171122"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 23 · function

```
SLATE_IMPLEMENT_WIDGET(SGameplayTagContainerCombo)
```

Границы Ctags · строки 23–31

```
26 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "TagContainer", TagContainerAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SGameplayTagContainerCombo&>(Widget).RefreshTagContainers(); }))
```

<a id="sym-171123"></a>

## SLATE_IMPLEMENT_WIDGET::__anon85b8fe230102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 28 · function

```
SLATE_IMPLEMENT_WIDGET::__anon85b8fe230102(SWidget& Widget)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Вызывает static_cast<SGameplayTagContainerCombo&>(Widget).RefreshTagContainers()
```

<a id="sym-171124"></a>

## SGameplayTagContainerCombo::SGameplayTagContainerCombo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 33 · function

```
SGameplayTagContainerCombo::SGameplayTagContainerCombo()
```

AST · строки 33–36

```
34 Инициализирует — : TagContainerAttribute(*this)
35 Пустое тело функции.
```

<a id="sym-171125"></a>

## SGameplayTagContainerCombo::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 38 · function

```
void SGameplayTagContainerCombo::Construct(const FArguments & InArgs)
```

AST · строки 38–162

```
40 Записывает в Filter значение InArgs._Filter
41 Записывает в SettingsName значение InArgs._SettingsName
42 Записывает в bIsReadOnly значение InArgs._ReadOnly
43 Записывает в bDisplayShortTagNames значение InArgs._DisplayShortTagNames
44 Записывает в OnTagCleared значение InArgs._OnTagCleared
45 Записывает в OnTagContainerComboClosed значение InArgs._OnTagContainerComboClosed
46 Записывает в OnTagContainerChanged значение InArgs._OnTagContainerChanged
47 Записывает в OnGetTagTextColor значение InArgs._OnGetTagTextColor
48 Записывает в PropertyHandle значение InArgs._PropertyHandle
50 Если (PropertyHandle.IsValid())
52   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SGameplayTagContainerCombo::RefreshTagContainers))
53   Вызывает RefreshTagContainers()
55   Если (Filter.IsEmpty())
57     Записывает в Filter значение UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(PropertyHandle)
59   Записывает в bIsReadOnly значение PropertyHandle->IsEditConst()
60   Обновляет bDisplayShortTagNames операцией |= с PropertyHandle->GetBoolMetaData("DisplayShortTagNames")
62 Иначе
64   Вызывает TagContainerAttribute.Assign(*this, InArgs._TagContainer)
65   Вызывает CachedTagContainers.Add(TagContainerAttribute.Get())
68 Объявляет — TWeakPtr<SGameplayTagContainerCombo> WeakSelf = StaticCastWeakPtr<SGameplayTagContainerCombo>(AsWeak());
70 Записывает в TagListView значение SNew(SListView<TSharedPtr<FEditableItem>>) .ListItemsSource(&TagsToEdit) .SelectionMode(ESelectionMode::None) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .OnGenerateRow(this, &SGameplayTagContainerCombo::MakeTagListViewRow) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin()) { return Self->TagsToEdit.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; })
84 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SAssignNew(ComboButton, SComboButton) .ComboButtonStyle(FGameplayTagStyle::Get(), "GameplayTagsContainer.ComboButton") .IsEnabled(this, &SGameplayTagContainerCombo::IsValueEnabled) .HasDownArrow(true) .VAlign(VAlign_Top) .ContentPadding(0) .OnMenuOpenChanged(this, &SGameplayTagContainerCombo::OnMenuOpenChanged) .OnGetMenuContent(this, &SGameplayTagContainerCombo::OnGetMenuContent) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SBorder) .Padding(FMargin(6,2)) .BorderImage(FGameplayTagStyle::GetBrush("GameplayTags.Container")) .OnMouseButtonDown_Lambda([WeakSelf](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin(); if (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && Self->TagsToEdit.Num() <= 0) { return Self->OnEmptyMenu(MouseEvent); } return FReply::Unhandled(); }) [ SNew(SHorizontalBox) // Tag list + SHorizontalBox::Slot() .VAlign(VAlign_Top) .AutoWidth() [ TagListView.ToSharedRef() ] // Empty indicator + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4, 2)) [ SNew(SBox) .HeightOverride(18.0f) // Same is SGameplayTagChip height .VAlign(VAlign_Center) .Padding(0, 0, 8, 0) .Visibility_Lambda([WeakSelf]() { if (const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin()) { return Self->TagsToEdit.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("GameplayTagContainerCombo_Empty", "Empty")) .ToolTipText(LOCTEXT("GameplayTagContainerCombo_EmptyTooltip", "Empty Gameplay Tag container")) ] ] ] ] ] ] ]
```

<a id="sym-171126"></a>

## SGameplayTagContainerCombo::Construct::__anon85b8fe230202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 76 · function

```
SGameplayTagContainerCombo::Construct::__anon85b8fe230202()
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [WeakSelf]
77 Если (const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin())
79   Возвращает Self->TagsToEdit.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
81 Возвращает EVisibility::Collapsed
```

<a id="sym-171127"></a>

## SGameplayTagContainerCombo::Construct::__anon85b8fe230302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 112 · function

```
SGameplayTagContainerCombo::Construct::__anon85b8fe230302(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [WeakSelf]
113 Объявляет — const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin();
114 Если (Self.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && Self->TagsToEdit.Num() <= 0)
116   Возвращает Self->OnEmptyMenu(MouseEvent)
118 Возвращает FReply::Unhandled()
```

<a id="sym-171128"></a>

## SGameplayTagContainerCombo::Construct::__anon85b8fe230402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 142 · function

```
SGameplayTagContainerCombo::Construct::__anon85b8fe230402()
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [WeakSelf]
143 Если (const TSharedPtr<SGameplayTagContainerCombo> Self = WeakSelf.Pin())
145   Возвращает Self->TagsToEdit.Num() > 0 ? EVisibility::Collapsed : EVisibility::Visible
147 Возвращает EVisibility::Collapsed
```

<a id="sym-171129"></a>

## SGameplayTagContainerCombo::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 164 · function

```
bool SGameplayTagContainerCombo::IsValueEnabled() const
```

AST · строки 164–172

```
166 Если (PropertyHandle.IsValid())
168   Возвращает !PropertyHandle->IsEditConst()
171 Возвращает !bIsReadOnly
```

<a id="sym-171130"></a>

## SGameplayTagContainerCombo::MakeTagListViewRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 174 · function

```
TSharedRef<ITableRow> SGameplayTagContainerCombo::MakeTagListViewRow(TSharedPtr<FEditableItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 174–206

```
176 Объявляет — FString TagName = Item->Tag.GetTagName().ToString();
177 Если (bDisplayShortTagNames)
179   Если (TagName.Len() > Filter.Len())
181     Вызывает TagName.RemoveFromStart(Filter + TEXT("."))
185 Объявляет — TOptional<FSlateColor> TextColor;
186 Если (OnGetTagTextColor.IsBound())
188   Записывает в TextColor значение OnGetTagTextColor.Execute(Item->Tag)
191 Возвращает SNew(STableRow<TSharedPtr<FEditableItem>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")) .Padding(FMargin(0,2)) [ SNew(SGameplayTagChip) .ReadOnly(bIsReadOnly) .ShowClearButton(true) .Text(FText::FromString(TagName)) .TextColor(TextColor) .ToolTipText(this, &SGameplayTagContainerCombo::GetTagToolTipText, Item->Tag) .IsSelected(!Item->bMultipleValues) .OnClearPressed(this, &SGameplayTagContainerCombo::OnClearTagClicked, Item->Tag) .OnEditPressed(this, &SGameplayTagContainerCombo::OnEditClicked, Item->Tag) .OnMenu(this, &SGameplayTagContainerCombo::OnTagMenu, Item->Tag) ]
```

<a id="sym-171131"></a>

## SGameplayTagContainerCombo::OnMenuOpenChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 208 · function

```
void SGameplayTagContainerCombo::OnMenuOpenChanged(const bool bOpen)
```

AST · строки 208–224

```
210 Если (bOpen && TagPicker.IsValid())
212   Если (!TagToHilight.IsValid() && TagsToEdit.Num() > 0)
214     Записывает в TagToHilight значение TagsToEdit[0]->Tag
216   Вызывает TagPicker->RequestScrollToView(TagToHilight)
218 Иначе
220   Вызывает OnTagContainerComboClosed.ExecuteIfBound(CachedTagContainers[0])
223 Записывает в TagToHilight значение FGameplayTag()
```

<a id="sym-171132"></a>

## SGameplayTagContainerCombo::OnGetMenuContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 226 · function

```
TSharedRef<SWidget> SGameplayTagContainerCombo::OnGetMenuContent()
```

AST · строки 226–256

```
229 Объявляет — TArray<FGameplayTagContainer> TagContainersToEdit;
230 Если (!PropertyHandle.IsValid() && CachedTagContainers.Num() == 1)
232   Записывает в CachedTagContainers[0] значение TagContainerAttribute.Get()
233   Вызывает TagContainersToEdit.Add(CachedTagContainers[0])
236 Объявляет — const bool bIsPickerReadOnly = !IsValueEnabled();
238 Записывает в TagPicker значение SNew(SGameplayTagPicker) .Filter(Filter) .SettingsName(SettingsName) .ReadOnly(bIsPickerReadOnly) .ShowMenuItems(true) .MaxHeight(400.0f) .MultiSelect(true) .OnTagChanged(this, &SGameplayTagContainerCombo::OnTagChanged) .Padding(FMargin(2,0,2,0)) .PropertyHandle(PropertyHandle) .TagContainers(TagContainersToEdit)
250 Если (TagPicker->GetWidgetToFocusOnOpen())
252   Вызывает ComboButton->SetMenuContentWidgetToFocus(TagPicker->GetWidgetToFocusOnOpen())
255 Возвращает TagPicker.ToSharedRef()
```

<a id="sym-171133"></a>

## SGameplayTagContainerCombo::GetTagToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 258 · function

```
FText SGameplayTagContainerCombo::GetTagToolTipText(const FGameplayTag TagToDisplay) const
```

AST · строки 258–270

```
260 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(TagToDisplay);
262 Если (TagNode.IsValid() && !TagNode->GetDevComment().IsEmpty())
264   Возвращает FText::FromString(FString::Printf(TEXT("%s\n\n%s"), *TagToDisplay.ToString(), *TagNode->GetDevComment()))
266 Иначе
268   Возвращает FText::FromName(TagToDisplay.GetTagName())
```

<a id="sym-171134"></a>

## SGameplayTagContainerCombo::OnTagMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 272 · function

```
FReply SGameplayTagContainerCombo::OnTagMenu(const FPointerEvent & MouseEvent,const FGameplayTag GameplayTag)
```

AST · строки 272–333

```
274 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection=*/ true, /*CommandList=*/ nullptr);
276 Объявляет — TWeakPtr<SGameplayTagContainerCombo> WeakSelf = StaticCastWeakPtr<SGameplayTagContainerCombo>(AsWeak());
278 Объявляет — auto IsValidTag = [GameplayTag]() { return GameplayTag.IsValid(); };
283 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagContainerCombo_SearchForReferences", "Search For References"), FText::Format(LOCTEXT("GameplayTagContainerCombo_SearchForReferencesTooltip", "Find references to the tag {0}"), FText::AsCultureInvariant(GameplayTag.ToString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateLambda([GameplayTag]() { // Single tag search const FName TagFName = GameplayTag.GetTagName(); if (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !TagFName.IsNone()) { TArray<FAssetIdentifier> AssetIdentifiers; AssetIdentifiers.Emplace(FGameplayTag::StaticStruct(), TagFName); FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams()); } }), FCanExecuteAction::CreateLambda(IsValidTag)) )
301 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagContainerCombo_WholeContainerSearchForReferences", "Search For Any References"), LOCTEXT("GameplayTagContainerCombo_WholeContainerSearchForReferencesTooltip", "Find referencers that reference *any* of the tags in this container"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::OnSearchForAnyReferences), FCanExecuteAction::CreateLambda(IsValidTag)))
307 Вызывает MenuBuilder.AddSeparator()
309 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "CopyProperty", "Copy"), FText::Format(LOCTEXT("GameplayTagContainerCombo_CopyTagTooltip", "Copy tag {0} to clipboard"), FText::AsCultureInvariant(GameplayTag.ToString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::OnCopyTag, GameplayTag), FCanExecuteAction::CreateLambda(IsValidTag)))
315 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "PasteProperty", "Paste"), LOCTEXT("GameplayTagContainerCombo_PasteTagTooltip", "Paste tags from clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::OnPasteTag), FCanExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::CanPaste)))
321 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagContainerCombo_ClearAll", "Clear All Tags"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::OnClearAll)))
328 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
329 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
331 Возвращает FReply::Handled()
```

<a id="sym-171135"></a>

## SGameplayTagContainerCombo::OnTagMenu::__anon85b8fe230502

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 279 · function

```
SGameplayTagContainerCombo::OnTagMenu::__anon85b8fe230502()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [GameplayTag]
280 Возвращает GameplayTag.IsValid()
```

<a id="sym-171136"></a>

## SGameplayTagContainerCombo::OnTagMenu::__anon85b8fe230602

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 288 · function

```
SGameplayTagContainerCombo::OnTagMenu::__anon85b8fe230602()
```

Лямбда AST · строки 288–297

```
287 Захват лямбды — [GameplayTag]
290 Объявляет — const FName TagFName = GameplayTag.GetTagName();
291 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound() && !TagFName.IsNone())
293   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
294   Вызывает AssetIdentifiers.Emplace(FGameplayTag::StaticStruct(), TagFName)
295   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-171137"></a>

## SGameplayTagContainerCombo::OnEmptyMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 335 · function

```
FReply SGameplayTagContainerCombo::OnEmptyMenu(const FPointerEvent & MouseEvent)
```

AST · строки 335–350

```
337 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection=*/ true, /*CommandList=*/ nullptr);
339 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("PropertyView", "PasteProperty", "Paste"), LOCTEXT("GameplayTagContainerCombo_PasteTagTooltip", "Paste tags from clipboard."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::OnPasteTag), FCanExecuteAction::CreateSP(this, &SGameplayTagContainerCombo::CanPaste)))
346 Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
347 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
349 Возвращает FReply::Handled()
```

<a id="sym-171138"></a>

## SGameplayTagContainerCombo::OnSearchForAnyReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 352 · function

```
void SGameplayTagContainerCombo::OnSearchForAnyReferences() const
```

AST · строки 352–370

```
354 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound() && TagsToEdit.Num() > 0)
357   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
358   Вызывает AssetIdentifiers.Reserve(TagsToEdit.Num())
359   Перебор — for (const TSharedPtr<FEditableItem>& Item : TagsToEdit)
361     Вызывает check(Item.IsValid())
362     Объявляет — const FName TagFName = Item->Tag.GetTagName();
363     Если (!TagFName.IsNone())
365       Вызывает AssetIdentifiers.Emplace(FGameplayTag::StaticStruct(), TagFName)
368   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-171139"></a>

## SGameplayTagContainerCombo::IsOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 372 · function

```
bool SGameplayTagContainerCombo::IsOpen() const
```

AST · строки 372–375

```
374 Возвращает ComboButton.IsValid() && ComboButton->IsOpen()
```

<a id="sym-171140"></a>

## SGameplayTagContainerCombo::Open

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 377 · function

```
void SGameplayTagContainerCombo::Open(const FGameplayTag TagToFocus)
```

AST · строки 377–381

```
379 Записывает в TagToHilight значение TagToFocus
380 Вызывает ComboButton->SetIsOpen(true)
```

<a id="sym-171141"></a>

## SGameplayTagContainerCombo::OnEditClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 383 · function

```
FReply SGameplayTagContainerCombo::OnEditClicked(const FGameplayTag InTagToHilight)
```

AST · строки 383–401

```
385 Объявляет — FReply Reply = FReply::Handled();
386 Если (ComboButton->ShouldOpenDueToClick())
388   Вызывает Open(InTagToHilight)
390   Если (TagPicker.IsValid() && TagPicker->GetWidgetToFocusOnOpen())
392     Вызывает Reply.SetUserFocus(TagPicker->GetWidgetToFocusOnOpen().ToSharedRef())
395 Иначе
397   Вызывает ComboButton->SetIsOpen(false)
400 Возвращает Reply
```

<a id="sym-171142"></a>

## SGameplayTagContainerCombo::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 403 · function

```
FReply SGameplayTagContainerCombo::OnClearAllClicked()
```

AST · строки 403–407

```
405 Вызывает OnClearAll()
406 Возвращает FReply::Handled()
```

<a id="sym-171143"></a>

## SGameplayTagContainerCombo::OnTagChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 409 · function

```
void SGameplayTagContainerCombo::OnTagChanged(const TArray<FGameplayTagContainer> & TagContainers)
```

AST · строки 409–422

```
414 Записывает в CachedTagContainers значение TagContainers
416 Если (!TagContainers.IsEmpty())
418   Вызывает OnTagContainerChanged.ExecuteIfBound(TagContainers[0])
421 Вызывает RefreshTagContainers()
```

<a id="sym-171144"></a>

## SGameplayTagContainerCombo::OnClearAll

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 424 · function

```
void SGameplayTagContainerCombo::OnClearAll()
```

AST · строки 424–444

```
426 Если (PropertyHandle.IsValid())
428   Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCombo_ClearAll", "Clear All Tags"));
429   Вызывает PropertyHandle->SetValueFromFormattedString(FGameplayTagContainer().ToString())
433 Перебор — for (FGameplayTagContainer& TagContainer : CachedTagContainers)
435   Вызывает TagContainer.Reset()
438 Если (!CachedTagContainers.IsEmpty())
440   Вызывает OnTagContainerChanged.ExecuteIfBound(CachedTagContainers[0])
443 Вызывает RefreshTagContainers()
```

<a id="sym-171145"></a>

## SGameplayTagContainerCombo::OnCopyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 446 · function

```
void SGameplayTagContainerCombo::OnCopyTag(const FGameplayTag TagToCopy) const
```

AST · строки 446–450

```
449 Вызывает FPlatformApplicationMisc::ClipboardCopy(*TagToCopy.ToString())
```

<a id="sym-171146"></a>

## SGameplayTagContainerCombo::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 452 · function

```
void SGameplayTagContainerCombo::OnPasteTag()
```

AST · строки 452–520

```
454 Объявляет — FString PastedText;
455 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
456 Объявляет — bool bHandled = false;
459 Объявляет — const FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
460 Если (PastedTag.IsValid())
462   Если (PropertyHandle.IsValid())
465     Объявляет — TArray<FString> NewValues;
466     Вызывает SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), [&NewValues, PastedTag](const FGameplayTagContainer& EditableTagContainer) { FGameplayTagContainer TagContainerCopy = EditableTagContainer; TagContainerCopy.AddTag(PastedTag); NewValues.Add(TagContainerCopy.ToString()); return true; })
475     Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCombo_PasteGameplayTag", "Paste Gameplay Tag"));
476     Вызывает PropertyHandle->SetPerObjectValues(NewValues)
480   Перебор — for (FGameplayTagContainer& TagContainer : CachedTagContainers)
482     Вызывает TagContainer.AddTag(PastedTag)
485   Записывает в bHandled значение true
489 Если (!bHandled)
491   Объявляет — const FGameplayTagContainer PastedTagContainer = UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(PastedText);
492   Если (PastedTagContainer.IsValid())
494     Если (PropertyHandle.IsValid())
497       Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCombo_PasteGameplayTagContainer", "Paste Gameplay Tag Container"));
498       Вызывает PropertyHandle->SetValueFromFormattedString(PastedText)
502     Перебор — for (FGameplayTagContainer& TagContainer : CachedTagContainers)
504       Записывает в TagContainer значение PastedTagContainer
507     Записывает в bHandled значение true
511 Если (bHandled)
513   Если (!CachedTagContainers.IsEmpty())
515     Вызывает OnTagContainerChanged.ExecuteIfBound(CachedTagContainers[0])
518   Вызывает RefreshTagContainers()
```

<a id="sym-171147"></a>

## SGameplayTagContainerCombo::OnPasteTag::__anon85b8fe230702

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 467 · function

```
SGameplayTagContainerCombo::OnPasteTag::__anon85b8fe230702(const FGameplayTagContainer& EditableTagContainer)
```

Лямбда AST · строки 467–473

```
466 Захват лямбды — [&NewValues, PastedTag]
468 Объявляет — FGameplayTagContainer TagContainerCopy = EditableTagContainer;
469 Вызывает TagContainerCopy.AddTag(PastedTag)
471 Вызывает NewValues.Add(TagContainerCopy.ToString())
472 Возвращает true
```

<a id="sym-171148"></a>

## SGameplayTagContainerCombo::CanPaste

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 522 · function

```
bool SGameplayTagContainerCombo::CanPaste() const
```

AST · строки 522–540

```
524 Объявляет — FString PastedText;
525 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
527 Объявляет — const FGameplayTag PastedTag = UE::GameplayTags::EditorUtilities::GameplayTagTryImportText(PastedText);
528 Если (PastedTag.IsValid())
530   Возвращает true
533 Объявляет — const FGameplayTagContainer PastedTagContainer = UE::GameplayTags::EditorUtilities::GameplayTagContainerTryImportText(PastedText);
534 Если (PastedTagContainer.IsValid())
536   Возвращает true
539 Возвращает false
```

<a id="sym-171149"></a>

## SGameplayTagContainerCombo::OnClearTagClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 542 · function

```
FReply SGameplayTagContainerCombo::OnClearTagClicked(const FGameplayTag TagToClear)
```

AST · строки 542–576

```
544 Если (PropertyHandle.IsValid())
547   Объявляет — TArray<FString> NewValues;
548   Вызывает SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), [&NewValues, TagToClear](const FGameplayTagContainer& EditableTagContainer) { FGameplayTagContainer TagContainerCopy = EditableTagContainer; TagContainerCopy.RemoveTag(TagToClear); NewValues.Add(TagContainerCopy.ToString()); return true; })
557   Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagContainerCombo_Remove", "Remove Gameplay Tag"));
558   Вызывает PropertyHandle->SetPerObjectValues(NewValues)
562 Перебор — for (FGameplayTagContainer& TagContainer : CachedTagContainers)
564   Вызывает TagContainer.RemoveTag(TagToClear)
567 Если (!CachedTagContainers.IsEmpty())
569   Вызывает OnTagContainerChanged.ExecuteIfBound(CachedTagContainers[0])
572 Вызывает RefreshTagContainers()
573 Вызывает OnTagCleared.ExecuteIfBound()
575 Возвращает FReply::Handled()
```

<a id="sym-171150"></a>

## SGameplayTagContainerCombo::OnClearTagClicked::__anon85b8fe230802

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 549 · function

```
SGameplayTagContainerCombo::OnClearTagClicked::__anon85b8fe230802(const FGameplayTagContainer& EditableTagContainer)
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [&NewValues, TagToClear]
550 Объявляет — FGameplayTagContainer TagContainerCopy = EditableTagContainer;
551 Вызывает TagContainerCopy.RemoveTag(TagToClear)
553 Вызывает NewValues.Add(TagContainerCopy.ToString())
554 Возвращает true
```

<a id="sym-171151"></a>

## SGameplayTagContainerCombo::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 578 · function

```
void SGameplayTagContainerCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 578–612

```
580 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
583   Завершает вызов без значения
587 Объявляет — bool bShouldUpdate = false;
589 Объявляет — TArray<const void*> RawStructData;
590 Вызывает PropertyHandle->AccessRawData(RawStructData)
592 Если (RawStructData.Num() == CachedTagContainers.Num())
594   Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
596     Если (RawStructData[Idx])
598       Объявляет — const FGameplayTagContainer& TagContainer = *(FGameplayTagContainer*)RawStructData[Idx];
599       Если (TagContainer != CachedTagContainers[Idx])
601         Записывает в bShouldUpdate значение true
602         Выходит из ближайшего цикла или switch — break;
608 Если (bShouldUpdate)
610   Вызывает RefreshTagContainers()
```

<a id="sym-171152"></a>

## SGameplayTagContainerCombo::RefreshTagContainers

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 614 · function

```
void SGameplayTagContainerCombo::RefreshTagContainers()
```

AST · строки 614–684

```
616 Вызывает CachedTagContainers.Reset()
617 Вызывает TagsToEdit.Reset()
619 Если (PropertyHandle.IsValid())
621   Если (PropertyHandle->IsValidHandle())
624     Вызывает SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), [this](const FGameplayTagContainer& InTagContainer) { CachedTagContainers.Add(InTagContainer); for (auto It = InTagContainer.CreateConstIterator(); It; ++It) { const FGameplayTag Tag = *It; const int32 ExistingItemIndex = TagsToEdit.IndexOfByPredicate([Tag](const TSharedPtr<FEditableItem>& Item) { return Item.IsValid() && Item->Tag == Tag; }); if (ExistingItemIndex != INDEX_NONE) { TagsToEdit[ExistingItemIndex]->Count++; } else { TagsToEdit.Add(MakeShared<FEditableItem>(Tag)); } } return true; })
649 Иначе
652   Объявляет — const FGameplayTagContainer& InTagContainer = TagContainerAttribute.Get();
654   Вызывает CachedTagContainers.Add(InTagContainer)
656   Цикл — for (auto It = InTagContainer.CreateConstIterator(); It; ++It)
658     Вызывает TagsToEdit.Add(MakeShared<FEditableItem>(*It))
662 Объявляет — const int32 PropertyCount = CachedTagContainers.Num();
663 Перебор — for (TSharedPtr<FEditableItem>& Item : TagsToEdit)
665   Вызывает check(Item.IsValid())
666   Если (Item->Count != PropertyCount)
668     Записывает в Item->bMultipleValues значение true
672 Вызывает TagsToEdit.StableSort([](const TSharedPtr<FEditableItem>& LHS, const TSharedPtr<FEditableItem>& RHS) { check(LHS.IsValid() && RHS.IsValid()); return LHS->Tag < RHS->Tag; })
679 Если (TagListView.IsValid())
681   Вызывает TagListView->SetItemsSource(&TagsToEdit)
682   Вызывает TagListView->RequestListRefresh()
```

<a id="sym-171153"></a>

## SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230902

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 625 · function

```
SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230902(const FGameplayTagContainer& InTagContainer)
```

Лямбда AST · строки 625–646

```
624 Захват лямбды — [this]
626 Вызывает CachedTagContainers.Add(InTagContainer)
628 Цикл — for (auto It = InTagContainer.CreateConstIterator(); It; ++It)
630   Объявляет — const FGameplayTag Tag = *It;
631   Объявляет — const int32 ExistingItemIndex = TagsToEdit.IndexOfByPredicate([Tag](const TSharedPtr<FEditableItem>& Item) { return Item.IsValid() && Item->Tag == Tag; });
635   Если (ExistingItemIndex != INDEX_NONE)
637     Операция — TagsToEdit[ExistingItemIndex]->Count++
639   Иначе
641     Вызывает TagsToEdit.Add(MakeShared<FEditableItem>(Tag))
645 Возвращает true
```

<a id="sym-171154"></a>

## SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230902::__anon85b8fe230a02

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 632 · function

```
SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230902::__anon85b8fe230a02(const TSharedPtr<FEditableItem>& Item)
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [Tag]
633 Возвращает Item.IsValid() && Item->Tag == Tag
```

<a id="sym-171155"></a>

## SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230b02

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerCombo.cpp, строка 673 · function

```
SGameplayTagContainerCombo::RefreshTagContainers::__anon85b8fe230b02(const TSharedPtr<FEditableItem>& LHS, const TSharedPtr<FEditableItem>& RHS)
```

Лямбда AST · строки 673–676

```
672 Захват лямбды — []
674 Вызывает check(LHS.IsValid() && RHS.IsValid())
675 Возвращает LHS->Tag < RHS->Tag
```

<a id="sym-171156"></a>

## SGameplayTagContainerGraphPin::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.cpp, строка 12 · function

```
void SGameplayTagContainerGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 12–15

```
14 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-171157"></a>

## SGameplayTagContainerGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.cpp, строка 17 · function

```
void SGameplayTagContainerGraphPin::ParseDefaultValueData()
```

AST · строки 17–21

```
20 Вызывает GameplayTagContainer.FromExportString(GraphPinObj->GetDefaultAsString(), PPF_SerializedAsImportText)
```

<a id="sym-171158"></a>

## SGameplayTagContainerGraphPin::OnTagContainerChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.cpp, строка 23 · function

```
void SGameplayTagContainerGraphPin::OnTagContainerChanged(const FGameplayTagContainer & NewTagContainer)
```

AST · строки 23–41

```
25 Записывает в GameplayTagContainer значение NewTagContainer
27 Объявляет — const FString TagContainerString = UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText(GameplayTagContainer);
29 Объявляет — FString CurrentDefaultValue = GraphPinObj->GetDefaultAsString();
30 Если (CurrentDefaultValue.IsEmpty())
32   Записывает в CurrentDefaultValue значение UE::GameplayTags::EditorUtilities::GameplayTagContainerExportText(FGameplayTagContainer())
35 Если (!CurrentDefaultValue.Equals(TagContainerString))
37   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeDefaultValue", "Change Pin Default Value"));
38   Вызывает GraphPinObj->Modify()
39   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, TagContainerString)
```

<a id="sym-171159"></a>

## SGameplayTagContainerGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.cpp, строка 43 · function

```
TSharedRef<SWidget> SGameplayTagContainerGraphPin::GetDefaultValueWidget()
```

AST · строки 43–58

```
45 Если (GraphPinObj == nullptr)
47   Возвращает SNullWidget::NullWidget
50 Вызывает ParseDefaultValueData()
51 Объявляет — const FString FilterString = UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin(GraphPinObj);
53 Возвращает SNew(SGameplayTagContainerCombo) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .Filter(FilterString) .TagContainer(this, &SGameplayTagContainerGraphPin::GetTagContainer) .OnTagContainerChanged(this, &SGameplayTagContainerGraphPin::OnTagContainerChanged)
```

<a id="sym-171160"></a>

## SGameplayTagContainerGraphPin::GetTagContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.cpp, строка 60 · function

```
FGameplayTagContainer SGameplayTagContainerGraphPin::GetTagContainer() const
```

AST · строки 60–63

```
62 Возвращает GameplayTagContainer
```

<a id="sym-171161"></a>

## SGameplayTagContainerGraphPin::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 12 · function

```
SGameplayTagContainerGraphPin::SLATE_BEGIN_ARGS(SGameplayTagContainerGraphPin)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-171162"></a>

## SGameplayTagContainerGraphPin::SLATE_END_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 13 · prototype

```
SGameplayTagContainerGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171163"></a>

## SGameplayTagContainerGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 19 · prototype

```
void SGameplayTagContainerGraphPin::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171157)

Комментарий исходника

```
~ Begin SGameplayTagGraphPin Interface
```

<a id="sym-171164"></a>

## SGameplayTagContainerGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 20 · prototype

```
TSharedRef<SWidget> SGameplayTagContainerGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0172.md#sym-171159)

<a id="sym-171165"></a>

## SGameplayTagContainerGraphPin::GetTagContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 23 · prototype

```
FGameplayTagContainer SGameplayTagContainerGraphPin::GetTagContainer() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171160)

<a id="sym-171166"></a>

## SGameplayTagContainerGraphPin::OnTagContainerChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagContainerGraphPin.h, строка 24 · prototype

```
void SGameplayTagContainerGraphPin::OnTagContainerChanged(const FGameplayTagContainer & NewTagContainer)
```

[Разбор связанной реализации](symbols-0172.md#sym-171158)

<a id="sym-171167"></a>

## SGameplayTagGraphPin::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.cpp, строка 12 · function

```
void SGameplayTagGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 12–15

```
14 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
```

<a id="sym-171168"></a>

## SGameplayTagGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.cpp, строка 17 · function

```
void SGameplayTagGraphPin::ParseDefaultValueData()
```

AST · строки 17–21

```
20 Вызывает GameplayTag.FromExportString(GraphPinObj->GetDefaultAsString(), PPF_SerializedAsImportText)
```

<a id="sym-171169"></a>

## SGameplayTagGraphPin::OnTagChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.cpp, строка 23 · function

```
void SGameplayTagGraphPin::OnTagChanged(const FGameplayTag NewTag)
```

AST · строки 23–41

```
25 Записывает в GameplayTag значение NewTag
27 Объявляет — const FString TagString = UE::GameplayTags::EditorUtilities::GameplayTagExportText(GameplayTag);
29 Объявляет — FString CurrentDefaultValue = GraphPinObj->GetDefaultAsString();
30 Если (CurrentDefaultValue.IsEmpty())
32   Записывает в CurrentDefaultValue значение UE::GameplayTags::EditorUtilities::GameplayTagExportText(FGameplayTag())
35 Если (!CurrentDefaultValue.Equals(TagString))
37   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeDefaultValue", "Change Pin Default Value"));
38   Вызывает GraphPinObj->Modify()
39   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, TagString)
```

<a id="sym-171170"></a>

## SGameplayTagGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.cpp, строка 43 · function

```
TSharedRef<SWidget> SGameplayTagGraphPin::GetDefaultValueWidget()
```

AST · строки 43–58

```
45 Если (GraphPinObj == nullptr)
47   Возвращает SNullWidget::NullWidget
50 Вызывает ParseDefaultValueData()
51 Объявляет — const FString FilterString = UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin(GraphPinObj);
53 Возвращает SNew(SGameplayTagCombo) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .Filter(FilterString) .Tag(this, &SGameplayTagGraphPin::GetGameplayTag) .OnTagChanged(this, &SGameplayTagGraphPin::OnTagChanged)
```

<a id="sym-171171"></a>

## SGameplayTagGraphPin::GetGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.cpp, строка 60 · function

```
FGameplayTag SGameplayTagGraphPin::GetGameplayTag() const
```

AST · строки 60–63

```
62 Возвращает GameplayTag
```

<a id="sym-171172"></a>

## SGameplayTagGraphPin::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 14 · function

```
SGameplayTagGraphPin::SLATE_BEGIN_ARGS(SGameplayTagGraphPin)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-171173"></a>

## SGameplayTagGraphPin::SLATE_END_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 15 · prototype

```
SGameplayTagGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171174"></a>

## SGameplayTagGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 21 · prototype

```
void SGameplayTagGraphPin::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171168)

Комментарий исходника

```
~ Begin SGraphPinStructInstance Interface
```

<a id="sym-171175"></a>

## SGameplayTagGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 22 · prototype

```
TSharedRef<SWidget> SGameplayTagGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0172.md#sym-171170)

<a id="sym-171176"></a>

## SGameplayTagGraphPin::GetGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 25 · prototype

```
FGameplayTag SGameplayTagGraphPin::GetGameplayTag() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171171)

<a id="sym-171177"></a>

## SGameplayTagGraphPin::OnTagChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagGraphPin.h, строка 26 · prototype

```
void SGameplayTagGraphPin::OnTagChanged(const FGameplayTag NewTag)
```

[Разбор связанной реализации](symbols-0172.md#sym-171169)

<a id="sym-171178"></a>

## SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 35 · function

```
bool SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TFunctionRef<bool (const FGameplayTagContainer &)> Callback)
```

AST · строки 35–66

```
37 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(PropHandle->GetProperty());
38 Если (StructProperty && StructProperty->Struct->IsChildOf(FGameplayTagContainer::StaticStruct()))
40   Вызывает PropHandle->EnumerateRawData([&Callback](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { // Report empty container even if the instance data is null to match all the instances indices of the property handle. if (RawData) { return Callback(*static_cast<FGameplayTagContainer*>(RawData)); } return Callback(FGameplayTagContainer()); })
49   Возвращает true
51 Если (StructProperty && StructProperty->Struct->IsChildOf(FGameplayTag::StaticStruct()))
53   Вызывает PropHandle->EnumerateRawData([&Callback](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { // Report empty container even if the instance data is null to match all the instances indices of the property handle. FGameplayTagContainer Container; if (RawData) { Container.AddTag(*static_cast<FGameplayTag*>(RawData)); } return Callback(Container); })
63   Возвращает true
65 Возвращает false
```

<a id="sym-171179"></a>

## SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle::__anon33ccf0ce0102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 41 · function

```
SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle::__anon33ccf0ce0102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — [&Callback]
43 Если (RawData)
45   Возвращает Callback(*static_cast<FGameplayTagContainer*>(RawData))
47 Возвращает Callback(FGameplayTagContainer())
```

<a id="sym-171180"></a>

## SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle::__anon33ccf0ce0202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 54 · function

```
SGameplayTagPicker::EnumerateEditableTagContainersFromPropertyHandle::__anon33ccf0ce0202(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 54–62

```
53 Захват лямбды — [&Callback]
56 Объявляет — FGameplayTagContainer Container;
57 Если (RawData)
59   Вызывает Container.AddTag(*static_cast<FGameplayTag*>(RawData))
61 Возвращает Callback(Container)
```

<a id="sym-171181"></a>

## SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 68 · function

```
bool SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TArray<FGameplayTagContainer> & OutEditableTagContainers)
```

AST · строки 68–76

```
70 Вызывает OutEditableTagContainers.Reset()
71 Возвращает EnumerateEditableTagContainersFromPropertyHandle(PropHandle, [&OutEditableTagContainers](const FGameplayTagContainer& EditableTagContainer) { OutEditableTagContainers.Add(EditableTagContainer); return true; })
```

<a id="sym-171182"></a>

## SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle::__anon33ccf0ce0302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 72 · function

```
SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle::__anon33ccf0ce0302(const FGameplayTagContainer& EditableTagContainer)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [&OutEditableTagContainers]
73 Вызывает OutEditableTagContainers.Add(EditableTagContainer)
74 Возвращает true
```

<a id="sym-171183"></a>

## SGameplayTagPicker::~SGameplayTagPicker

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 78 · function

```
SGameplayTagPicker::~SGameplayTagPicker()
```

AST · строки 78–85

```
80 Если (PostUndoRedoDelegateHandle.IsValid())
82   Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoDelegateHandle)
83   Вызывает PostUndoRedoDelegateHandle.Reset()
```

<a id="sym-171184"></a>

## SGameplayTagPicker::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 87 · function

```
void SGameplayTagPicker::Construct(const FArguments & InArgs)
```

AST · строки 87–348

```
89 Записывает в TagContainers значение InArgs._TagContainers
90 Если (InArgs._PropertyHandle.IsValid())
93   Вызывает GetEditableTagContainersFromPropertyHandle(InArgs._PropertyHandle.ToSharedRef(), TagContainers)
97 Вызывает ensure(TagContainers.Num() > 0 || InArgs._GameplayTagPickerMode == EGameplayTagPickerMode::ManagementMode)
99 Записывает в OnTagChanged значение InArgs._OnTagChanged
100 Записывает в OnRefreshTagContainers значение InArgs._OnRefreshTagContainers
101 Записывает в bReadOnly значение InArgs._ReadOnly
102 Записывает в SettingsName значение InArgs._SettingsName
103 Записывает в bMultiSelect значение InArgs._MultiSelect
104 Записывает в PropertyHandle значение InArgs._PropertyHandle
105 Записывает в RootFilterString значение InArgs._Filter
106 Записывает в GameplayTagPickerMode значение InArgs._GameplayTagPickerMode
108 Записывает в bDelayRefresh значение false
109 Записывает в MaxHeight значение InArgs._MaxHeight
111 Записывает в bRestrictedTags значение InArgs._RestrictedTags
113 Записывает в PostUndoRedoDelegateHandle значение FEditorDelegates::PostUndoRedo.AddSP(this, &SGameplayTagPicker::OnPostUndoRedo)
115 Вызывает IGameplayTagsModule::OnGameplayTagTreeChanged.AddSP(this, &SGameplayTagPicker::RefreshOnNextTick)
116 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
118 Вызывает GetFilteredGameplayRootTags(RootFilterString, TagItems)
120 Если (bRestrictedTags)
123   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
125     Если (!TagItems[Idx]->IsRestrictedGameplayTag())
127       Вызывает TagItems.RemoveAtSwap(Idx)
132 Если (Manager.OnFilterGameplayTag.IsBound())
134   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
136     Объявляет — bool DelegateShouldHide = false;
137     Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(TagItems[Idx]->GetFirstSourceName());
138     Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, TagItems[Idx], Source, PropertyHandle), DelegateShouldHide)
139     Если (DelegateShouldHide)
141       Вызывает TagItems.RemoveAtSwap(Idx)
146 Объявляет — TSharedPtr<SComboButton> SettingsCombo = SNew(SComboButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
157 Вызывает SettingsCombo->SetOnGetMenuContent(FOnGetContent::CreateSP(this, &SGameplayTagPicker::MakeSettingsMenu, SettingsCombo))
160 Объявляет — TWeakPtr<SGameplayTagPicker> WeakSelf = SharedThis(this);
162 Объявляет — TSharedRef<SWidget> Picker = SNew(SBorder) .Padding(InArgs._Padding) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SVerticalBox) // Gameplay Tag Tree controls +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) // Smaller add button for selection and hybrid modes. +SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,0,4,0)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText_Lambda([WeakSelf]() -> FText { const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin(); if (Self.IsValid() && Self->bNewTagWidgetVisible) { return LOCTEXT("CloseSection", "Close Section"); } return LOCTEXT("AddNewGameplayTag", "Add New Gameplay Tag"); }) .OnClicked_Lambda([WeakSelf]() { if (const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin()) { if (!Self->bNewTagWidgetVisible) { // If we have a selected item, by default add child, else new root tag. TArray<TSharedPtr<FGameplayTagNode>> Selection = Self->TagTreeWidget->GetSelectedItems(); if (Selection.Num() > 0 && Selection[0].IsValid()) { Self->ShowInlineAddTagWidget(EGameplayTagAdd::Child, Selection[0]); } else { Self->ShowInlineAddTagWidget(EGameplayTagAdd::Root); } } else { Self->bNewTagWidgetVisible = false; } } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FStyleColors::AccentGreen) ] ] ] // Search +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(0,1,5,1) [ SAssignNew(SearchTagBox, SSearchBox) .HintText(LOCTEXT("GameplayTagPicker_SearchBoxHint", "Search tags matching ALL keywords")) .OnTextChanged(this, &SGameplayTagPicker::OnFilterTextChanged) ] // View settings +SHorizontalBox::Slot() .AutoWidth() [ SettingsCombo.ToSharedRef() ] ] // Inline add new tag window for selection and hybrid modes. +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(FMargin(4,2)) [ SAssignNew(AddNewTagWidget, SAddNewGameplayTagWidget ) .Padding(FMargin(0, 2)) .AddButtonPadding(FMargin(0, 4, 0, 0)) .RestrictedTags(bRestrictedTags) .Visibility_Lambda([WeakSelf]() { const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin(); return (Self.IsValid() && Self->bNewTagWidgetVisible) ? EVisibility::Visible : EVisibility::Collapsed; }) .OnGameplayTagAdded_Lambda([WeakSelf](const FString& TagName, const FString& TagComment, const FName& TagSource) { if (const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin()) { Self->OnGameplayTagAdded(TagName, TagComment, TagSource); } }) ] // Gameplay Tags tree +SVerticalBox::Slot() .MaxHeight(MaxHeight) .FillHeight(1) [ SAssignNew(TagTreeContainerWidget, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) [ SAssignNew(TagTreeWidget, STreeView<TSharedPtr<FGameplayTagNode>>) .TreeItemsSource(&TagItems) .OnGenerateRow(this, &SGameplayTagPicker::OnGenerateRow) .OnGetChildren(this, &SGameplayTagPicker::OnGetChildren) .OnExpansionChanged(this, &SGameplayTagPicker::OnExpansionChanged) .SelectionMode(ESelectionMode::Single) .OnContextMenuOpening(this, &SGameplayTagPicker::OnTreeContextMenuOpening) .OnSelectionChanged(this, &SGameplayTagPicker::OnTreeSelectionChanged) .OnKeyDownHandler(this, &SGameplayTagPicker::OnTreeKeyDown) ] ] ];
293 Если (InArgs._ShowMenuItems)
295   Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/false, nullptr);
297   Если (InArgs._MultiSelect)
299     Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("SectionGameplayTagContainer", "GameplayTag Container"))
301   Иначе
303     Вызывает MenuBuilder.BeginSection(FName(), LOCTEXT("SectionGameplayTag", "GameplayTag"))
306   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagPicker_ClearSelection", "Clear Selection"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"), FUIAction(FExecuteAction::CreateRaw(this, &SGameplayTagPicker::OnClearAllClicked, TSharedPtr<SComboButton>())) )
311   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagPicker_ManageTags", "Manage Gameplay Tags..."), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings"), FUIAction(FExecuteAction::CreateRaw(this, &SGameplayTagPicker::OnManageTagsClicked, TSharedPtr<FGameplayTagNode>(), TSharedPtr<SComboButton>())) )
316   Вызывает MenuBuilder.AddSeparator()
318   Объявляет — TSharedRef<SWidget> MenuContent = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(MaxHeight) [ Picker ];
325   Вызывает MenuBuilder.AddWidget(MenuContent, FText::GetEmpty(), true)
327   Вызывает MenuBuilder.EndSection()
329   Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
334 Иначе
336   Операция — ChildSlot [ Picker ]
343 Вызывает SetTagTreeItemExpansion(/*bExpand*/false, /*bPersistExpansion*/false)
345 Вызывает LoadSettings()
347 Вызывает VerifyAssetTagValidity()
```

<a id="sym-171185"></a>

## SGameplayTagPicker::Construct::__anon33ccf0ce0402

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 189 · function

```
FText SGameplayTagPicker::Construct::__anon33ccf0ce0402()
```

Лямбда AST · строки 189–196

```
188 Захват лямбды — [WeakSelf]
190 Объявляет — const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin();
191 Если (Self.IsValid() && Self->bNewTagWidgetVisible)
193   Возвращает LOCTEXT("CloseSection", "Close Section")
195 Возвращает LOCTEXT("AddNewGameplayTag", "Add New Gameplay Tag")
```

<a id="sym-171186"></a>

## SGameplayTagPicker::Construct::__anon33ccf0ce0502

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 198 · function

```
SGameplayTagPicker::Construct::__anon33ccf0ce0502()
```

Лямбда AST · строки 198–220

```
197 Захват лямбды — [WeakSelf]
199 Если (const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin())
201   Если (!Self->bNewTagWidgetVisible)
204     Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Selection = Self->TagTreeWidget->GetSelectedItems();
205     Если (Selection.Num() > 0 && Selection[0].IsValid())
207       Вызывает Self->ShowInlineAddTagWidget(EGameplayTagAdd::Child, Selection[0])
209     Иначе
211       Вызывает Self->ShowInlineAddTagWidget(EGameplayTagAdd::Root)
214   Иначе
216     Записывает в Self->bNewTagWidgetVisible значение false
219 Возвращает FReply::Handled()
```

<a id="sym-171187"></a>

## SGameplayTagPicker::Construct::__anon33ccf0ce0602

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 259 · function

```
SGameplayTagPicker::Construct::__anon33ccf0ce0602()
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [WeakSelf]
260 Объявляет — const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin();
261 Возвращает (Self.IsValid() && Self->bNewTagWidgetVisible) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-171188"></a>

## SGameplayTagPicker::Construct::__anon33ccf0ce0702

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 264 · function

```
SGameplayTagPicker::Construct::__anon33ccf0ce0702(const FString& TagName, const FString& TagComment, const FName& TagSource)
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [WeakSelf]
265 Если (const TSharedPtr<SGameplayTagPicker> Self = WeakSelf.Pin())
267   Вызывает Self->OnGameplayTagAdded(TagName, TagComment, TagSource)
```

<a id="sym-171189"></a>

## SGameplayTagPicker::OnTreeContextMenuOpening

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 350 · function

```
TSharedPtr<SWidget> SGameplayTagPicker::OnTreeContextMenuOpening()
```

AST · строки 350–355

```
352 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Selection = TagTreeWidget->GetSelectedItems();
353 Объявляет — const TSharedPtr<FGameplayTagNode> SelectedTagNode = Selection.IsEmpty() ? nullptr : Selection[0];
354 Возвращает MakeTagActionsMenu(SelectedTagNode, TSharedPtr<SComboButton>(), /*bInShouldCloseWindowAfterMenuSelection*/true)
```

<a id="sym-171190"></a>

## SGameplayTagPicker::OnTreeSelectionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 357 · function

```
void SGameplayTagPicker::OnTreeSelectionChanged(TSharedPtr<FGameplayTagNode> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 357–381

```
359 Если (GameplayTagPickerMode == EGameplayTagPickerMode::SelectionMode && SelectInfo == ESelectInfo::OnMouseClick)
364   Если (!bInSelectionChanged)
366     Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bInSelectionChanged, true);
367     Вызывает TagTreeWidget->ClearSelection()
370     Объявляет — const ECheckBoxState State = IsTagChecked(SelectedItem);
371     Если (State == ECheckBoxState::Unchecked)
373       Вызывает OnTagChecked(SelectedItem)
375     Иначе
375       Если (State == ECheckBoxState::Checked)
377         Вызывает OnTagUnchecked(SelectedItem)
```

<a id="sym-171191"></a>

## SGameplayTagPicker::OnTreeKeyDown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 383 · function

```
FReply SGameplayTagPicker::OnTreeKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 383–414

```
385 Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
387   Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Selection = TagTreeWidget->GetSelectedItems();
388   Объявляет — TSharedPtr<FGameplayTagNode> SelectedItem;
389   Если (!Selection.IsEmpty())
391     Записывает в SelectedItem значение Selection[0]
394   Если (SelectedItem.IsValid())
396     Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bInSelectionChanged, true);
399     Объявляет — const ECheckBoxState State = IsTagChecked(SelectedItem);
400     Если (State == ECheckBoxState::Unchecked)
402       Вызывает OnTagChecked(SelectedItem)
404     Иначе
404       Если (State == ECheckBoxState::Checked)
406         Вызывает OnTagUnchecked(SelectedItem)
409     Возвращает FReply::Handled()
413 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-171192"></a>

## SGameplayTagPicker::MakeSettingsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 416 · function

```
TSharedRef<SWidget> SGameplayTagPicker::MakeSettingsMenu(TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 416–431

```
418 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/false, nullptr);
420 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagPicker_ExpandAll", "Expand All"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SGameplayTagPicker::OnExpandAllClicked, OwnerCombo)) )
425 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GameplayTagPicker_CollapseAll", "Collapse All"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SGameplayTagPicker::OnCollapseAllClicked, OwnerCombo)) )
430 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-171193"></a>

## SGameplayTagPicker::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 433 · function

```
void SGameplayTagPicker::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 433–473

```
435 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
437 Если (PropertyHandle.IsValid())
441   Вызывает GetEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), TagContainers)
444 Если (bDelayRefresh)
446   Вызывает RefreshTags()
447   Записывает в bDelayRefresh значение false
450 Если (RequestedScrollToTag.IsValid())
453   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
454   Объявляет — TSharedPtr<FGameplayTagNode> Node = Manager.FindTagNode(RequestedScrollToTag);
456   Если (Node.IsValid())
459     Объявляет — TSharedPtr<FGameplayTagNode> ParentNode = Node.IsValid() ? Node->ParentNode : nullptr;
460     Цикл с условием — while (ParentNode.IsValid())
462       Вызывает TagTreeWidget->SetItemExpansion(ParentNode, /*bExpand*/true)
463       Записывает в ParentNode значение ParentNode->ParentNode
466     Вызывает TagTreeWidget->ClearSelection()
467     Вызывает TagTreeWidget->SetItemSelection(Node, true)
468     Вызывает TagTreeWidget->RequestScrollIntoView(Node)
471   Записывает в RequestedScrollToTag значение FGameplayTag()
```

<a id="sym-171194"></a>

## SGameplayTagPicker::OnFilterTextChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 475 · function

```
void SGameplayTagPicker::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 475–479

```
477 Вызывает InFilterText.ToString().ParseIntoArrayWS(FilterStringTokens)
478 Вызывает FilterTagTree()
```

<a id="sym-171195"></a>

## SGameplayTagPicker::FilterTagTree

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 481 · function

```
void SGameplayTagPicker::FilterTagTree()
```

AST · строки 481–513

```
483 Если (FilterStringTokens.IsEmpty())
485   Вызывает TagTreeWidget->SetTreeItemsSource(&TagItems)
487   Цикл — for (int32 iItem = 0; iItem < TagItems.Num(); ++iItem)
489     Вызывает SetDefaultTagNodeItemExpansion(TagItems[iItem])
492 Иначе
494   Вызывает FilteredTagItems.Empty()
496   Цикл — for (int32 iItem = 0; iItem < TagItems.Num(); ++iItem)
498     Если (FilterChildrenCheck(TagItems[iItem]))
500       Вызывает FilteredTagItems.Add(TagItems[iItem])
501       Вызывает SetTagNodeItemExpansion(TagItems[iItem], true)
503     Иначе
505       Вызывает SetTagNodeItemExpansion(TagItems[iItem], false)
509   Вызывает TagTreeWidget->SetTreeItemsSource(&FilteredTagItems)
512 Вызывает TagTreeWidget->RequestTreeRefresh()
```

<a id="sym-171196"></a>

## SGameplayTagPicker::FilterChildrenCheckRecursive

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 515 · function

```
bool SGameplayTagPicker::FilterChildrenCheckRecursive(TSharedPtr<FGameplayTagNode> & InItem) const
```

AST · строки 515–525

```
517 Перебор — for (TSharedPtr<FGameplayTagNode>& Child : InItem->GetChildTagNodes())
519   Если (FilterChildrenCheck(Child))
521     Возвращает true
524 Возвращает false
```

<a id="sym-171197"></a>

## SGameplayTagPicker::FilterChildrenCheck

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 527 · function

```
bool SGameplayTagPicker::FilterChildrenCheck(TSharedPtr<FGameplayTagNode> & InItem) const
```

AST · строки 527–567

```
529 Если (!InItem.IsValid())
531   Возвращает false
534 Если (bRestrictedTags && !InItem->IsRestrictedGameplayTag())
536   Возвращает false
539 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
540 Объявляет — bool bDelegateShouldHide = false;
541 Вызывает Manager.OnFilterGameplayTagChildren.Broadcast(RootFilterString, InItem, bDelegateShouldHide)
542 Если (!bDelegateShouldHide && Manager.OnFilterGameplayTag.IsBound())
544   Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(InItem->GetFirstSourceName());
545   Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, InItem, Source, PropertyHandle), bDelegateShouldHide)
547 Если (bDelegateShouldHide)
550   Возвращает FilterChildrenCheckRecursive(InItem)
553 Если (!FilterStringTokens.IsEmpty())
555   Объявляет — const FString CompleteTagString = InItem->GetCompleteTagString();
556   Перебор — for (const FString& Token : FilterStringTokens)
558     Если (!CompleteTagString.Contains(Token))
560       Возвращает FilterChildrenCheckRecursive(InItem)
566 Возвращает true
```

<a id="sym-171198"></a>

## SGameplayTagPicker::GetHighlightText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 569 · function

```
FText SGameplayTagPicker::GetHighlightText() const
```

AST · строки 569–572

```
571 Возвращает FilterStringTokens.IsEmpty() ? FText::GetEmpty() : FText::FromString(FilterStringTokens.Last())
```

<a id="sym-171199"></a>

## SGameplayTagPicker::OnGenerateRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 574 · function

```
TSharedRef<ITableRow> SGameplayTagPicker::OnGenerateRow(TSharedPtr<FGameplayTagNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 574–764

```
576 Объявляет — FText TooltipText;
577 Объявляет — FString TagSource;
578 Объявляет — bool bIsExplicitTag = true;
579 Если (InItem.IsValid())
581   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
583   Объявляет — FName TagName = InItem.Get()->GetCompleteTagName();
584   Объявляет — TSharedPtr<FGameplayTagNode> Node = Manager.FindTagNode(TagName);
586   Объявляет — FString TooltipString = TagName.ToString();
588   Если (Node.IsValid())
590     Объявляет — constexpr int32 MaxSourcesToDisplay = 3;
592     Объявляет — FString AllSources;
593     Перебор — for (TConstEnumerateRef<FName> Source : EnumerateRange(Node->GetAllSourceNames()))
595       Если (AllSources.Len() > 0)
597         Обновляет AllSources операцией += с TEXT(", ")
599       Обновляет AllSources операцией += с Source->ToString()
601       Если (Source.GetIndex() < MaxSourcesToDisplay)
603         Если (TagSource.Len() > 0)
605           Обновляет TagSource операцией += с TEXT(", ")
607         Обновляет TagSource операцией += с Source->ToString()
611     Если (Node->GetAllSourceNames().Num() > MaxSourcesToDisplay)
613       Обновляет TagSource операцией += с FString::Printf(TEXT(", ... (%d)"), Node->GetAllSourceNames().Num() - MaxSourcesToDisplay)
616     Записывает в bIsExplicitTag значение Node->bIsExplicitTag
618     Вызывает TooltipString.Appendf(TEXT("\n(%s%s)"), bIsExplicitTag ? TEXT("") : TEXT("Implicit "), *AllSources)
621     Если (!Node->DevComment.IsEmpty())
623       Вызывает TooltipString.Appendf(TEXT("\n\n%s"), *Node->DevComment)
627     Если (Node->bDescendantHasConflict)
629       Вызывает TooltipString.Append(TEXT("\n\nA tag that descends from this tag has a source conflict."))
632     Если (Node->bAncestorHasConflict)
634       Вызывает TooltipString.Append(TEXT("\n\nThis tag is descended from a tag that has a conflict. No operations can be performed on this tag until the conflict is resolved."))
637     Если (Node->bNodeHasConflict)
639       Вызывает TooltipString.Append(TEXT("\n\nThis tag comes from multiple sources. Tags may only have one source."))
643   Записывает в TooltipText значение FText::FromString(MoveTemp(TooltipString))
646 Объявляет — TSharedPtr<SComboButton> ActionsCombo = SNew(SComboButton) .ToolTipText(LOCTEXT("MoreActions", "More Actions...")) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .CollapseMenuOnParentFocus(true);
655 Вызывает ActionsCombo->SetOnGetMenuContent(FOnGetContent::CreateSP(this, &SGameplayTagPicker::MakeTagActionsMenu, InItem, ActionsCombo, /*bInShouldCloseWindowAfterMenuSelection*/false))
657 Если (GameplayTagPickerMode == EGameplayTagPickerMode::SelectionMode || GameplayTagPickerMode == EGameplayTagPickerMode::HybridMode)
660   Возвращает SNew(STableRow<TSharedPtr<FGameplayTagNode>>, OwnerTable) .Style(FAppStyle::Get(), "GameplayTagTreeView") .ToolTipText(TooltipText) [ SNew(SHorizontalBox) // Tag Selection (selection mode only) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGameplayTagPicker::OnTagCheckStatusChanged, InItem) .IsChecked(this, &SGameplayTagPicker::IsTagChecked, InItem) .IsEnabled(this, &SGameplayTagPicker::CanSelectTags) .CheckBoxContentUsesAutoWidth(false) [ SNew(STextBlock) .HighlightText(this, &SGameplayTagPicker::GetHighlightText) .Text(FText::FromName(InItem->GetSimpleTagName())) ] ] // Allows non-restricted children checkbox +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("AllowsChildren", "Does this restricted tag allow non-restricted children")) .OnCheckStateChanged(this, &SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged, InItem) .IsChecked(this, &SGameplayTagPicker::IsAllowChildrenTagChecked, InItem) .Visibility(this, &SGameplayTagPicker::DetermineAllowChildrenVisible, InItem) ] // More Actions Menu +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ ActionsCombo.ToSharedRef() ] ]
707 Иначе
709   Возвращает SNew(STableRow<TSharedPtr<FGameplayTagNode>>, OwnerTable) .Style(FAppStyle::Get(), "GameplayTagTreeView") [ SNew(SHorizontalBox) // Normal Tag Display (management mode only) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .ToolTip(FSlateApplication::Get().MakeToolTip(TooltipText)) .Text(FText::FromName(InItem->GetSimpleTagName())) .ColorAndOpacity(this, &SGameplayTagPicker::GetTagTextColour, InItem) .HighlightText(this, &SGameplayTagPicker::GetHighlightText) ] // Source +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(16,0, 4, 0)) [ SNew(STextBlock) .Clipping(EWidgetClipping::OnDemand) .ToolTip(FSlateApplication::Get().MakeToolTip(TooltipText)) .Text(FText::FromString(TagSource) ) .ColorAndOpacity(bIsExplicitTag ? FLinearColor(1,1,1,0.5f) : FLinearColor(1,1,1,0.25f)) ] // Allows non-restricted children checkbox +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("AllowsChildren", "Does this restricted tag allow non-restricted children")) .OnCheckStateChanged(this, &SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged, InItem) .IsChecked(this, &SGameplayTagPicker::IsAllowChildrenTagChecked, InItem) .Visibility(this, &SGameplayTagPicker::DetermineAllowChildrenVisible, InItem) ] // More Actions Menu +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ ActionsCombo.ToSharedRef() ] ]
```

<a id="sym-171200"></a>

## SGameplayTagPicker::OnGetChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 766 · function

```
void SGameplayTagPicker::OnGetChildren(TSharedPtr<FGameplayTagNode> InItem,TArray<TSharedPtr<FGameplayTagNode>> & OutChildren)
```

AST · строки 766–779

```
768 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> FilteredChildren;
769 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Children = InItem->GetChildTagNodes();
771 Цикл — for (int32 iChild = 0; iChild < Children.Num(); ++iChild)
773   Если (FilterChildrenCheck(Children[iChild]))
775     Вызывает FilteredChildren.Add(Children[iChild])
778 Обновляет OutChildren операцией += с FilteredChildren
```

<a id="sym-171201"></a>

## SGameplayTagPicker::OnTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 781 · function

```
void SGameplayTagPicker::OnTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

AST · строки 781–791

```
783 Если (NewCheckState == ECheckBoxState::Checked)
785   Вызывает OnTagChecked(NodeChanged)
787 Иначе
787   Если (NewCheckState == ECheckBoxState::Unchecked)
789     Вызывает OnTagUnchecked(NodeChanged)
```

<a id="sym-171202"></a>

## SGameplayTagPicker::OnTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 793 · function

```
void SGameplayTagPicker::OnTagChecked(TSharedPtr<FGameplayTagNode> NodeChecked)
```

AST · строки 793–828

```
795 Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagPicker_SelectTags", "Select Gameplay Tags"));
797 Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
799 Перебор — for (FGameplayTagContainer& Container : TagContainers)
801   Объявляет — TSharedPtr<FGameplayTagNode> CurNode(NodeChecked);
803   Объявляет — bool bRemoveParents = false;
805   Цикл с условием — while (CurNode.IsValid())
807     Объявляет — FGameplayTag GameplayTag = CurNode->GetCompleteTag();
809     Если (bRemoveParents == false)
811       Записывает в bRemoveParents значение true
812       Если (bMultiSelect == false)
814         Вызывает Container.Reset()
816       Вызывает Container.AddTag(GameplayTag)
818     Иначе
820       Вызывает Container.RemoveTag(GameplayTag)
823     Записывает в CurNode значение CurNode->GetParentTagNode()
827 Вызывает OnContainersChanged()
```

<a id="sym-171203"></a>

## SGameplayTagPicker::OnTagUnchecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 830 · function

```
void SGameplayTagPicker::OnTagUnchecked(TSharedPtr<FGameplayTagNode> NodeUnchecked)
```

AST · строки 830–874

```
832 Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagPicker_RemoveTags", "Remove Gameplay Tags"));
833 Если (NodeUnchecked.IsValid())
835   Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
837   Перебор — for (FGameplayTagContainer& Container : TagContainers)
839     Объявляет — FGameplayTag GameplayTag = NodeUnchecked->GetCompleteTag();
841     Вызывает Container.RemoveTag(GameplayTag)
843     Объявляет — TSharedPtr<FGameplayTagNode> ParentNode = NodeUnchecked->GetParentTagNode();
844     Если (ParentNode.IsValid())
847       Объявляет — bool bOtherSiblings = false;
848       Цикл — for (auto It = ParentNode->GetChildTagNodes().CreateConstIterator(); It; ++It)
850         Записывает в GameplayTag значение It->Get()->GetCompleteTag()
851         Если (Container.HasTagExact(GameplayTag))
853           Записывает в bOtherSiblings значение true
854           Выходит из ближайшего цикла или switch — break;
858       Если (!bOtherSiblings)
860         Записывает в GameplayTag значение ParentNode->GetCompleteTag()
861         Вызывает Container.AddTag(GameplayTag)
866     Перебор — for (const auto& ChildNode : NodeUnchecked->GetChildTagNodes())
868       Вызывает UncheckChildren(ChildNode, Container)
872   Вызывает OnContainersChanged()
```

<a id="sym-171204"></a>

## SGameplayTagPicker::UncheckChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 876 · function

```
void SGameplayTagPicker::UncheckChildren(TSharedPtr<FGameplayTagNode> NodeUnchecked,FGameplayTagContainer & EditableContainer)
```

AST · строки 876–888

```
878 Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
880 Объявляет — FGameplayTag GameplayTag = NodeUnchecked->GetCompleteTag();
881 Вызывает EditableContainer.RemoveTag(GameplayTag)
884 Перебор — for (const auto& ChildNode : NodeUnchecked->GetChildTagNodes())
886   Вызывает UncheckChildren(ChildNode, EditableContainer)
```

<a id="sym-171205"></a>

## SGameplayTagPicker::IsTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 890 · function

```
ECheckBoxState SGameplayTagPicker::IsTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 890–925

```
892 Объявляет — int32 NumValidAssets = 0;
893 Объявляет — int32 NumAssetsTagIsAppliedTo = 0;
895 Если (Node.IsValid())
897   Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
899   Перебор — for (const FGameplayTagContainer& Container : TagContainers)
901     Операция — NumValidAssets++
902     Объявляет — const FGameplayTag GameplayTag = Node->GetCompleteTag();
903     Если (GameplayTag.IsValid())
905       Если (Container.HasTag(GameplayTag))
907         Операция — ++NumAssetsTagIsAppliedTo
913 Если (NumAssetsTagIsAppliedTo == 0)
915   Возвращает ECheckBoxState::Unchecked
917 Иначе
917   Если (NumAssetsTagIsAppliedTo == NumValidAssets)
919     Возвращает ECheckBoxState::Checked
921   Иначе
923     Возвращает ECheckBoxState::Undetermined
```

<a id="sym-171206"></a>

## SGameplayTagPicker::IsExactTagInCollection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 927 · function

```
bool SGameplayTagPicker::IsExactTagInCollection(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 927–945

```
929 Если (Node.IsValid())
931   Перебор — for (const FGameplayTagContainer& Container : TagContainers)
933     Объявляет — FGameplayTag GameplayTag = Node->GetCompleteTag();
934     Если (GameplayTag.IsValid())
936       Если (Container.HasTagExact(GameplayTag))
938         Возвращает true
944 Возвращает false
```

<a id="sym-171207"></a>

## SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 947 · function

```
void SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

AST · строки 947–962

```
949 Объявляет — IGameplayTagsEditorModule& TagsEditor = IGameplayTagsEditorModule::Get();
951 Если (TagsEditor.UpdateTagInINI(NodeChanged->GetCompleteTagString(), NodeChanged->DevComment, NodeChanged->bIsRestrictedTag, NewCheckState == ECheckBoxState::Checked))
953   Если (NewCheckState == ECheckBoxState::Checked)
955     Записывает в NodeChanged->bAllowNonRestrictedChildren значение true
957   Иначе
957     Если (NewCheckState == ECheckBoxState::Unchecked)
959       Записывает в NodeChanged->bAllowNonRestrictedChildren значение false
```

<a id="sym-171208"></a>

## SGameplayTagPicker::IsAllowChildrenTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 964 · function

```
ECheckBoxState SGameplayTagPicker::IsAllowChildrenTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 964–972

```
966 Если (Node->GetAllowNonRestrictedChildren())
968   Возвращает ECheckBoxState::Checked
971 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-171209"></a>

## SGameplayTagPicker::DetermineAllowChildrenVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 974 · function

```
EVisibility SGameplayTagPicker::DetermineAllowChildrenVisible(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 974–988

```
977 Если (Node->bNodeHasConflict || Node->bAncestorHasConflict)
979   Возвращает EVisibility::Hidden
982 Если (bRestrictedTags)
984   Возвращает EVisibility::Visible
987 Возвращает EVisibility::Collapsed
```

<a id="sym-171210"></a>

## SGameplayTagPicker::OnManageTagsClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 990 · function

```
void SGameplayTagPicker::OnManageTagsClicked(TSharedPtr<FGameplayTagNode> Node,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 990–1006

```
992 Объявляет — FGameplayTagManagerWindowArgs Args;
993 Записывает в Args.bRestrictedTags значение bRestrictedTags
994 Записывает в Args.Filter значение RootFilterString
995 Если (Node.IsValid())
997   Записывает в Args.HighlightedTag значение Node->GetCompleteTag()
1000 Вызывает UE::GameplayTags::Editor::OpenGameplayTagManager(Args)
1002 Если (OwnerCombo.IsValid())
1004   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171211"></a>

## SGameplayTagPicker::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1008 · function

```
void SGameplayTagPicker::OnClearAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1008–1023

```
1010 Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagPicker_RemoveAllTags", "Remove All Gameplay Tags") );
1012 Перебор — for (FGameplayTagContainer& Container : TagContainers)
1014   Вызывает Container.Reset()
1017 Вызывает OnContainersChanged()
1019 Если (OwnerCombo.IsValid())
1021   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171212"></a>

## SGameplayTagPicker::GetTagTextColour

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1025 · function

```
FSlateColor SGameplayTagPicker::GetTagTextColour(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 1025–1048

```
1027 Объявляет — static const FLinearColor DefaultTextColour = FLinearColor::White;
1028 Объявляет — static const FLinearColor DescendantConflictTextColour = FLinearColor(1.f, 0.65f, 0.f);
1029 Объявляет — static const FLinearColor NodeConflictTextColour = FLinearColor::Red;
1030 Объявляет — static const FLinearColor AncestorConflictTextColour = FLinearColor(1.f, 1.f, 1.f, 0.5f);
1032 Если (Node->bNodeHasConflict)
1034   Возвращает NodeConflictTextColour
1037 Если (Node->bDescendantHasConflict)
1039   Возвращает DescendantConflictTextColour
1042 Если (Node->bAncestorHasConflict)
1044   Возвращает AncestorConflictTextColour
1047 Возвращает DefaultTextColour
```

<a id="sym-171213"></a>

## SGameplayTagPicker::OnExpandAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1050 · function

```
void SGameplayTagPicker::OnExpandAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1050–1057

```
1052 Вызывает SetTagTreeItemExpansion(/*bExpand*/true, /*bPersistExpansion*/true)
1053 Если (OwnerCombo.IsValid())
1055   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171214"></a>

## SGameplayTagPicker::OnCollapseAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1059 · function

```
void SGameplayTagPicker::OnCollapseAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1059–1066

```
1061 Вызывает SetTagTreeItemExpansion(/*bExpand*/false, /*bPersistExpansion*/true)
1062 Если (OwnerCombo.IsValid())
1064   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171215"></a>

## SGameplayTagPicker::ShowInlineAddTagWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1068 · function

```
void SGameplayTagPicker::ShowInlineAddTagWidget(const EGameplayTagAdd Mode,TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 1068–1100

```
1070 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1072 Объявляет — FString TagName;
1073 Объявляет — FName TagFName;
1074 Объявляет — FString TagComment;
1075 Объявляет — FName TagSource;
1076 Объявляет — bool bTagIsExplicit;
1077 Объявляет — bool bTagIsRestricted;
1078 Объявляет — bool bTagAllowsNonRestrictedChildren;
1080 Если (InTagNode.IsValid())
1082   Записывает в TagName значение InTagNode->GetCompleteTagString()
1083   Записывает в TagFName значение InTagNode->GetCompleteTagName()
1086 Вызывает Manager.GetTagEditorData(TagFName, TagComment, TagSource, bTagIsExplicit, bTagIsRestricted, bTagAllowsNonRestrictedChildren)
1088 Если (AddNewTagWidget.IsValid())
1090   Если (Mode == EGameplayTagAdd::Child || Mode == EGameplayTagAdd::Root)
1092     Вызывает AddNewTagWidget->AddSubtagFromParent(TagName, TagSource)
1094   Иначе
1094     Если (Mode == EGameplayTagAdd::Duplicate)
1096       Вызывает AddNewTagWidget->AddDuplicate(TagName, TagSource)
1098   Записывает в bNewTagWidgetVisible значение true
```

<a id="sym-171216"></a>

## SGameplayTagPicker::IsNodeSingleRoot

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1102 · function

```
bool SGameplayTagPicker::IsNodeSingleRoot(const TSharedPtr<FGameplayTagNode> & InNode) const
```

AST · строки 1102–1105

```
1104 Возвращает TagItems.Num() == 1 && TagItems[0] == InNode
```

<a id="sym-171217"></a>

## SGameplayTagPicker::MakeTagActionsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1107 · function

```
TSharedRef<SWidget> SGameplayTagPicker::MakeTagActionsMenu(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> ActionsCombo,bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 1107–1219

```
1109 Если (!InTagNode.IsValid())
1111   Возвращает SNullWidget::NullWidget
1114 Объявляет — bool bShowManagement = ((GameplayTagPickerMode == EGameplayTagPickerMode::ManagementMode || GameplayTagPickerMode == EGameplayTagPickerMode::HybridMode) && !bReadOnly);
1115 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1117 Если (!Manager.ShouldImportTagsFromINI())
1119   Записывает в bShowManagement значение false
1123 Если (!bRestrictedTags && InTagNode->IsRestrictedGameplayTag())
1125   Записывает в bShowManagement значение false
1130 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
1133 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_AddSubTag", "Add Sub Tag"), LOCTEXT("GameplayTagPicker_AddSubTagTagTooltip", "Add sub tag under selected tag."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnAddSubTag, InTagNode, ActionsCombo), FCanExecuteAction::CreateSP(this, &SGameplayTagPicker::CanAddNewSubTag, InTagNode)))
1139 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_DuplicateTag", "Duplicate Tag"), LOCTEXT("GameplayTagPicker_DuplicateTagTooltip", "Duplicate selected tag to create a new tag."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnDuplicateTag, InTagNode, ActionsCombo), FCanExecuteAction::CreateSP(this, &SGameplayTagPicker::CanAddNewSubTag, InTagNode)))
1144 Вызывает MenuBuilder.AddSeparator()
1146 Если (bShowManagement)
1149   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_RenameTag", "Rename Tag"), LOCTEXT("GameplayTagPicker_RenameTagTooltip", "Rename this tag"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnRenameTag, InTagNode, ActionsCombo), FCanExecuteAction::CreateSP(this, &SGameplayTagPicker::CanModifyTag, InTagNode)))
1155   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_DeleteTag", "Delete Tag"), LOCTEXT("GameplayTagPicker_DeleteTagTooltip", "Delete this tag"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnDeleteTag, InTagNode, ActionsCombo), FCanExecuteAction::CreateSP(this, &SGameplayTagPicker::CanModifyTag, InTagNode)))
1160   Вызывает MenuBuilder.AddSeparator()
1164 Если (bMultiSelect)
1167   Если (IsExactTagInCollection(InTagNode))
1169     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_UnselectTag", "Unselect Exact Tag"), LOCTEXT("GameplayTagPicker_RemoveTagTooltip", "Unselect this exact tag, Parent and Child Tags will not be effected."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnUnselectExactTag, InTagNode, ActionsCombo)))
1174   Иначе
1176     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_SelectTag", "Select Exact Tag"), LOCTEXT("GameplayTagPicker_AddTagTooltip", "Select this exact tag, Parent and Child Child Tags will not be effected."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnSelectExactTag, InTagNode, ActionsCombo)))
1182   Вызывает MenuBuilder.AddSeparator()
1185 Если (!bShowManagement)
1188   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_OpenTagInManager", "Open Tag in Manager..."), LOCTEXT("GameplayTagPicker_OpenTagInManagerTooltip", "Opens the Gameplay Tag manage and hilights the selected tag."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings"), FUIAction(FExecuteAction::CreateRaw(this, &SGameplayTagPicker::OnManageTagsClicked, InTagNode, TSharedPtr<SComboButton>())))
1195 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound())
1197   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_SearchForReferences", "Search For References"), FText::Format(LOCTEXT("GameplayTagPicker_SearchForReferencesTooltip", "Find references to the tag {0}"), FText::AsCultureInvariant(InTagNode->GetCompleteTagString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnSearchForReferences, InTagNode, ActionsCombo)))
1204 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound())
1206   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_SearchForReferencesAsChildren", "Search For References (all children)"), FText::Format(LOCTEXT("GameplayTagPicker_SearchForReferencesAsChildrenTooltip", "Find references to the tag {0} and all its children"), FText::AsCultureInvariant(InTagNode->GetCompleteTagString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnSearchForReferencesAsChildren, InTagNode, ActionsCombo)))
1213 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagPicker_CopyNameToClipboard", "Copy Name to Clipboard"), FText::Format(LOCTEXT("GameplayTagPicker_CopyNameToClipboardTooltip", "Copy tag {0} to clipboard"), FText::AsCultureInvariant(InTagNode->GetCompleteTagString())), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateSP(this, &SGameplayTagPicker::OnCopyTagNameToClipboard, InTagNode, ActionsCombo)))
1218 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-171218"></a>

## SGameplayTagPicker::CanModifyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1221 · function

```
bool SGameplayTagPicker::CanModifyTag(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 1221–1232

```
1223 Если (Node.IsValid())
1226   Если (Node->GetFirstSourceName().ToString().EndsWith(TEXT(".ini")))
1228     Возвращает true
1231 Возвращает false
```

<a id="sym-171219"></a>

## SGameplayTagPicker::OnAddSubTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1234 · function

```
void SGameplayTagPicker::OnAddSubTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1234–1245

```
1236 Если (InTagNode.IsValid())
1238   Вызывает ShowInlineAddTagWidget(EGameplayTagAdd::Child, InTagNode)
1241 Если (OwnerCombo.IsValid())
1243   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171220"></a>

## SGameplayTagPicker::OnDuplicateTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1247 · function

```
void SGameplayTagPicker::OnDuplicateTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1247–1258

```
1249 Если (InTagNode.IsValid())
1251   Вызывает ShowInlineAddTagWidget(EGameplayTagAdd::Duplicate, InTagNode)
1254 Если (OwnerCombo.IsValid())
1256   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171221"></a>

## SGameplayTagPicker::OnRenameTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1260 · function

```
void SGameplayTagPicker::OnRenameTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1260–1271

```
1262 Если (InTagNode.IsValid())
1264   Вызывает OpenRenameGameplayTagDialog(InTagNode)
1267 Если (OwnerCombo.IsValid())
1269   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171222"></a>

## SGameplayTagPicker::OnDeleteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1273 · function

```
void SGameplayTagPicker::OnDeleteTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1273–1300

```
1275 Если (InTagNode.IsValid())
1277   Объявляет — IGameplayTagsEditorModule& TagsEditor = IGameplayTagsEditorModule::Get();
1279   Объявляет — bool bTagRemoved = false;
1280   Если (GameplayTagPickerMode == EGameplayTagPickerMode::HybridMode)
1282     Перебор — for (FGameplayTagContainer& Container : TagContainers)
1284       Обновляет bTagRemoved операцией |= с Container.RemoveTag(InTagNode->GetCompleteTag())
1288   Объявляет — const bool bDeleted = TagsEditor.DeleteTagFromINI(InTagNode);
1290   Если (bDeleted || bTagRemoved)
1292     Вызывает OnTagChanged.ExecuteIfBound(TagContainers)
1296 Если (OwnerCombo.IsValid())
1298   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171223"></a>

## SGameplayTagPicker::OnSelectExactTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1302 · function

```
void SGameplayTagPicker::OnSelectExactTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1302–1320

```
1304 Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagPicker_SelectTags", "Select Gameplay Tags"));
1306 Если (InTagNode.IsValid())
1308   Перебор — for (FGameplayTagContainer& Container : TagContainers)
1310     Вызывает Container.AddTag(InTagNode->GetCompleteTag())
1314 Вызывает OnContainersChanged()
1316 Если (OwnerCombo.IsValid())
1318   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171224"></a>

## SGameplayTagPicker::OnUnselectExactTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1322 · function

```
void SGameplayTagPicker::OnUnselectExactTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1322–1340

```
1324 Объявляет — FScopedTransaction Transaction(LOCTEXT("GameplayTagPicker_SelectTags", "Select Gameplay Tags"));
1326 Если (InTagNode.IsValid())
1328   Перебор — for (FGameplayTagContainer& Container : TagContainers)
1330     Вызывает Container.RemoveTag(InTagNode->GetCompleteTag())
1334 Вызывает OnContainersChanged()
1336 Если (OwnerCombo.IsValid())
1338   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171225"></a>

## SGameplayTagPicker::OnSearchForReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1342 · function

```
void SGameplayTagPicker::OnSearchForReferences(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1342–1355

```
1344 Если (InTagNode.IsValid())
1346   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
1347   Вызывает AssetIdentifiers.Add(FAssetIdentifier(FGameplayTag::StaticStruct(), InTagNode->GetCompleteTagName()))
1348   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
1351 Если (OwnerCombo.IsValid())
1353   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171226"></a>

## SGameplayTagPicker::OnSearchForReferencesAsChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1357 · function

```
void SGameplayTagPicker::OnSearchForReferencesAsChildren(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1357–1381

```
1359 Если (InTagNode.IsValid())
1361   Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
1362   Объявляет — UScriptStruct* GameplayTagStruct = FGameplayTag::StaticStruct();
1364   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
1365   Вызывает AssetIdentifiers.Add(FAssetIdentifier(GameplayTagStruct, InTagNode->GetCompleteTagName()))
1367   Объявляет — FGameplayTagContainer TagContainer = TagManager.RequestGameplayTagChildrenInDictionary(InTagNode->GetCompleteTag());
1368   Перебор — for (FGameplayTag ChildTag : TagContainer.GetGameplayTagArray())
1370     Объявляет — FAssetIdentifier ChildAssetIdentifier(GameplayTagStruct, ChildTag.GetTagName());
1371     Вызывает AssetIdentifiers.Add(ChildAssetIdentifier)
1374   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
1377 Если (OwnerCombo.IsValid())
1379   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171227"></a>

## SGameplayTagPicker::OnCopyTagNameToClipboard

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1383 · function

```
void SGameplayTagPicker::OnCopyTagNameToClipboard(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

AST · строки 1383–1395

```
1385 Если (InTagNode.IsValid())
1387   Объявляет — const FString TagName = InTagNode->GetCompleteTagString();
1388   Вызывает FPlatformApplicationMisc::ClipboardCopy(*TagName)
1391 Если (OwnerCombo.IsValid())
1393   Вызывает OwnerCombo->SetIsOpen(false)
```

<a id="sym-171228"></a>

## SGameplayTagPicker::SetTagTreeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1397 · function

```
void SGameplayTagPicker::SetTagTreeItemExpansion(bool bExpand,bool bPersistExpansion)
```

AST · строки 1397–1405

```
1399 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> TagArray;
1400 Вызывает UGameplayTagsManager::Get().GetFilteredGameplayRootTags(TEXT(""), TagArray)
1401 Цикл — for (int32 TagIdx = 0; TagIdx < TagArray.Num(); ++TagIdx)
1403   Вызывает SetTagNodeItemExpansion(TagArray[TagIdx], bExpand, bPersistExpansion)
```

<a id="sym-171229"></a>

## SGameplayTagPicker::SetTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1407 · function

```
void SGameplayTagPicker::SetTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node,bool bExpand,bool bPersistExpansion)
```

AST · строки 1407–1420

```
1409 Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bPersistExpansionChange, bPersistExpansion);
1410 Если (Node.IsValid() && TagTreeWidget.IsValid())
1412   Вызывает TagTreeWidget->SetItemExpansion(Node, bExpand)
1414   Объявляет — const TArray<TSharedPtr<FGameplayTagNode>>& ChildTags = Node->GetChildTagNodes();
1415   Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
1417     Вызывает SetTagNodeItemExpansion(ChildTags[ChildIdx], bExpand, bPersistExpansion)
```

<a id="sym-171230"></a>

## SGameplayTagPicker::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1422 · function

```
void SGameplayTagPicker::LoadSettings()
```

AST · строки 1422–1433

```
1424 Вызывает MigrateSettings()
1426 Вызывает CachedExpandedItems.Reset()
1427 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> TagArray;
1428 Вызывает UGameplayTagsManager::Get().GetFilteredGameplayRootTags(TEXT(""), TagArray)
1429 Цикл — for (int32 TagIdx = 0; TagIdx < TagArray.Num(); ++TagIdx)
1431   Вызывает LoadTagNodeItemExpansion(TagArray[TagIdx])
```

<a id="sym-171231"></a>

## SGameplayTagPicker::GetGameplayTagsEditorStateIni

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1435 · function

```
const FString & SGameplayTagPicker::GetGameplayTagsEditorStateIni()
```

Границы Ctags · строки 1435–1445

```
1437 Объявляет — static FString Filename;
1439 Если (Filename.Len() == 0)
1441   Записывает в Filename значение FConfigCacheIni::NormalizeConfigIniPath(FString::Printf(TEXT("%s%hs/GameplayTagsEditorState.ini"), *FPaths::GeneratedConfigDir(), FPlatformProperties::PlatformName()))
1444 Возвращает Filename
```

<a id="sym-171232"></a>

## SGameplayTagPicker::MigrateSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1447 · function

```
void SGameplayTagPicker::MigrateSettings()
```

AST · строки 1447–1465

```
1449 Если (const FConfigSection* EditorPerProjectIniSection = GConfig->GetSection(*SettingsIniSection, /*Force=*/false, GEditorPerProjectIni))
1451   Если (EditorPerProjectIniSection->Num() > 0)
1453     Объявляет — const FString& DestFilename = GetGameplayTagsEditorStateIni();
1454     Перебор — for (const auto& It : *EditorPerProjectIniSection)
1456       Вызывает GConfig->AddUniqueToSection(*SettingsIniSection, It.Key, It.Value.GetSavedValue(), DestFilename)
1459     Вызывает GConfig->Flush(false, DestFilename)
1462   Вызывает GConfig->EmptySection(*SettingsIniSection, GEditorPerProjectIni)
1463   Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-171233"></a>

## SGameplayTagPicker::SetDefaultTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1467 · function

```
void SGameplayTagPicker::SetDefaultTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

AST · строки 1467–1482

```
1469 Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bPersistExpansionChange, false);
1470 Если (Node.IsValid() && TagTreeWidget.IsValid())
1472   Объявляет — const bool bIsExpanded = CachedExpandedItems.Contains(Node) || IsTagChecked(Node) == ECheckBoxState::Checked || IsNodeSingleRoot(Node);
1474   Вызывает TagTreeWidget->SetItemExpansion(Node, bIsExpanded)
1476   Объявляет — const TArray<TSharedPtr<FGameplayTagNode>>& ChildTags = Node->GetChildTagNodes();
1477   Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
1479     Вызывает SetDefaultTagNodeItemExpansion(ChildTags[ChildIdx])
```

<a id="sym-171234"></a>

## SGameplayTagPicker::LoadTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1484 · function

```
void SGameplayTagPicker::LoadTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

AST · строки 1484–1514

```
1486 Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bPersistExpansionChange, false);
1487 Если (Node.IsValid() && TagTreeWidget.IsValid())
1489   Объявляет — bool bIsExpanded = false;
1491   Если (IsNodeSingleRoot(Node))
1493     Вызывает TagTreeWidget->SetItemExpansion(Node, true)
1495   Иначе
1495     Если (GConfig->GetBool(*SettingsIniSection, *(SettingsName + Node->GetCompleteTagString() + TEXT(".Expanded")), bIsExpanded, GetGameplayTagsEditorStateIni()))
1497       Вызывает TagTreeWidget->SetItemExpansion(Node, bIsExpanded)
1498       Если (bIsExpanded)
1500         Вызывает CachedExpandedItems.Add(Node)
1503     Иначе
1503       Если (IsTagChecked(Node) == ECheckBoxState::Checked)
1505         Вызывает TagTreeWidget->SetItemExpansion(Node, true)
1508   Объявляет — const TArray<TSharedPtr<FGameplayTagNode>>& ChildTags = Node->GetChildTagNodes();
1509   Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
1511     Вызывает LoadTagNodeItemExpansion(ChildTags[ChildIdx])
```

<a id="sym-171235"></a>

## SGameplayTagPicker::OnExpansionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1516 · function

```
void SGameplayTagPicker::OnExpansionChanged(TSharedPtr<FGameplayTagNode> InItem,bool bIsExpanded)
```

AST · строки 1516–1532

```
1518 Если (bPersistExpansionChange)
1521   Вызывает GConfig->SetBool(*SettingsIniSection, *(SettingsName + InItem->GetCompleteTagString() + TEXT(".Expanded")), bIsExpanded, GetGameplayTagsEditorStateIni())
1523   Если (bIsExpanded)
1525     Вызывает CachedExpandedItems.Add(InItem)
1527   Иначе
1529     Вызывает CachedExpandedItems.Remove(InItem)
```

<a id="sym-171236"></a>

## SGameplayTagPicker::OnContainersChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1534 · function

```
void SGameplayTagPicker::OnContainersChanged()
```

AST · строки 1534–1556

```
1536 Если (PropertyHandle.IsValid() && bMultiSelect)
1539   Объявляет — TArray<FString> PerObjectValues;
1540   Перебор — for (const FGameplayTagContainer& Container : TagContainers)
1542     Вызывает PerObjectValues.Push(Container.ToString())
1544   Вызывает PropertyHandle->SetPerObjectValues(PerObjectValues)
1546 Иначе
1546   Если (PropertyHandle.IsValid() && !bMultiSelect)
1549     Объявляет — FString FormattedString = TEXT("(TagName=\"");
1550     Обновляет FormattedString операцией += с TagContainers[0].First().GetTagName().ToString()
1551     Обновляет FormattedString операцией += с TEXT("\")")
1552     Вызывает PropertyHandle->SetValueFromFormattedString(FormattedString)
1555 Вызывает OnTagChanged.ExecuteIfBound(TagContainers)
```

<a id="sym-171237"></a>

## SGameplayTagPicker::OnGameplayTagAdded

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1558 · function

```
void SGameplayTagPicker::OnGameplayTagAdded(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

AST · строки 1558–1589

```
1560 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1563 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = Manager.FindTagNode(FName(*TagName));
1564 Объявляет — TSharedPtr<FGameplayTagNode> ParentTagNode = TagNode;
1565 Цикл с условием — while (ParentTagNode.IsValid())
1567   Объявляет — const FString Key = SettingsName + ParentTagNode->GetCompleteTagString() + TEXT(".Expanded");
1568   Вызывает GConfig->SetBool(*SettingsIniSection, *Key, true, GetGameplayTagsEditorStateIni())
1569   Вызывает CachedExpandedItems.Add(ParentTagNode)
1571   Записывает в ParentTagNode значение ParentTagNode->GetParentTagNode()
1574 Вызывает RefreshTags()
1575 Вызывает TagTreeWidget->RequestTreeRefresh()
1577 Если (TagNode.IsValid())
1579   Объявляет — TGuardValue<bool> PersistExpansionChangeGuard(bInSelectionChanged, true);
1581   Вызывает TagTreeWidget->ClearSelection()
1582   Вызывает TagTreeWidget->SetItemSelection(TagNode, true)
1584   Если (TagNode->CompleteTagWithParents.Num() > 0)
1586     Вызывает RequestScrollToView(TagNode->CompleteTagWithParents.GetByIndex(0))
```

<a id="sym-171238"></a>

## SGameplayTagPicker::RefreshTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1591 · function

```
void SGameplayTagPicker::RefreshTags()
```

AST · строки 1591–1632

```
1593 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1594 Вызывает Manager.GetFilteredGameplayRootTags(RootFilterString, TagItems)
1596 Если (bRestrictedTags)
1599   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
1601     Если (!TagItems[Idx]->IsRestrictedGameplayTag())
1603       Вызывает TagItems.RemoveAtSwap(Idx)
1608 Если (Manager.OnFilterGameplayTag.IsBound())
1610   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
1612     Объявляет — bool DelegateShouldHide = false;
1613     Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(TagItems[Idx]->GetFirstSourceName());
1614     Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, TagItems[Idx], Source, PropertyHandle), DelegateShouldHide)
1615     Если (DelegateShouldHide)
1617       Вызывает TagItems.RemoveAtSwap(Idx)
1623 Вызывает CachedExpandedItems.Reset()
1624 Цикл — for (int32 TagIdx = 0; TagIdx < TagItems.Num(); ++TagIdx)
1626   Вызывает LoadTagNodeItemExpansion(TagItems[TagIdx])
1629 Вызывает FilterTagTree()
1631 Вызывает OnRefreshTagContainers.ExecuteIfBound(*this)
```

<a id="sym-171239"></a>

## SGameplayTagPicker::DetermineExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1634 · function

```
EVisibility SGameplayTagPicker::DetermineExpandableUIVisibility() const
```

AST · строки 1634–1645

```
1636 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1638 Если (!Manager.ShouldImportTagsFromINI() || GameplayTagPickerMode == EGameplayTagPickerMode::SelectionMode)
1641   Возвращает EVisibility::Collapsed
1644 Возвращает EVisibility::Visible
```

<a id="sym-171240"></a>

## SGameplayTagPicker::CanAddNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1648 · function

```
bool SGameplayTagPicker::CanAddNewTag() const
```

AST · строки 1648–1652

```
1650 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1651 Возвращает !bReadOnly && Manager.ShouldImportTagsFromINI()
```

<a id="sym-171241"></a>

## SGameplayTagPicker::CanAddNewSubTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1654 · function

```
bool SGameplayTagPicker::CanAddNewSubTag(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 1654–1679

```
1656 Если (!Node.IsValid())
1658   Возвращает false
1661 Если (!CanAddNewTag())
1663   Возвращает false
1667 Если (Node->bNodeHasConflict || Node->bAncestorHasConflict)
1669   Возвращает false
1673 Если (Node->GetAllowNonRestrictedChildren() || bRestrictedTags)
1675   Возвращает true
1678 Возвращает false
```

<a id="sym-171242"></a>

## SGameplayTagPicker::CanSelectTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1681 · function

```
bool SGameplayTagPicker::CanSelectTags() const
```

AST · строки 1681–1686

```
1683 Возвращает !bReadOnly && (GameplayTagPickerMode == EGameplayTagPickerMode::SelectionMode || GameplayTagPickerMode == EGameplayTagPickerMode::HybridMode)
```

<a id="sym-171243"></a>

## SGameplayTagPicker::RefreshOnNextTick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1688 · function

```
void SGameplayTagPicker::RefreshOnNextTick()
```

Выполняет присваивание bDelayRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1688–1691

```
1690 Записывает в bDelayRefresh значение true
```

<a id="sym-171244"></a>

## SGameplayTagPicker::RequestScrollToView

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1693 · function

```
void SGameplayTagPicker::RequestScrollToView(const FGameplayTag RequestedTag)
```

Выполняет присваивание RequestedScrollToTag из RequestedTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1693–1696

```
1695 Записывает в RequestedScrollToTag значение RequestedTag
```

<a id="sym-171245"></a>

## SGameplayTagPicker::OnGameplayTagRenamed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1698 · function

```
void SGameplayTagPicker::OnGameplayTagRenamed(FString OldTagName,FString NewTagName)
```

Передаёт управление OnTagChanged.ExecuteIfBound с аргументами TagContainers. Сам вызов записан как отдельная инструкция.

AST · строки 1698–1702

```
1701 Вызывает OnTagChanged.ExecuteIfBound(TagContainers)
```

<a id="sym-171246"></a>

## SGameplayTagPicker::OpenRenameGameplayTagDialog

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1704 · function

```
void SGameplayTagPicker::OpenRenameGameplayTagDialog(TSharedPtr<FGameplayTagNode> GameplayTagNode) const
```

AST · строки 1704–1727

```
1706 Объявляет — TSharedRef<SWindow> RenameTagWindow = SNew(SWindow) .Title(LOCTEXT("RenameTagWindowTitle", "Rename Gameplay Tag")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
1713 Объявляет — TSharedRef<SRenameGameplayTagDialog> RenameTagDialog = SNew(SRenameGameplayTagDialog) .GameplayTagNode(GameplayTagNode) .OnGameplayTagRenamed(const_cast<SGameplayTagPicker*>(this), &SGameplayTagPicker::OnGameplayTagRenamed);
1718 Вызывает RenameTagWindow->SetContent(SNew(SBox) .MinDesiredWidth(320.0f) [ RenameTagDialog ])
1724 Объявляет — TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared() );
1726 Вызывает FSlateApplication::Get().AddModalWindow(RenameTagWindow, CurrentWindow)
```

<a id="sym-171247"></a>

## SGameplayTagPicker::GetWidgetToFocusOnOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1729 · function

```
TSharedPtr<SWidget> SGameplayTagPicker::GetWidgetToFocusOnOpen()
```

AST · строки 1729–1732

```
1731 Возвращает SearchTagBox
```

<a id="sym-171248"></a>

## SGameplayTagPicker::SetTagContainers

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1734 · function

```
void SGameplayTagPicker::SetTagContainers(TConstArrayView<FGameplayTagContainer> InTagContainers)
```

Выполняет присваивание TagContainers из InTagContainers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1734–1737

```
1736 Записывает в TagContainers значение InTagContainers
```

<a id="sym-171249"></a>

## SGameplayTagPicker::OnPostUndoRedo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1739 · function

```
void SGameplayTagPicker::OnPostUndoRedo()
```

Передаёт управление OnRefreshTagContainers.ExecuteIfBound с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1739–1742

```
1741 Вызывает OnRefreshTagContainers.ExecuteIfBound(*this)
```

<a id="sym-171250"></a>

## SGameplayTagPicker::VerifyAssetTagValidity

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1744 · function

```
void SGameplayTagPicker::VerifyAssetTagValidity()
```

AST · строки 1744–1788

```
1746 Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
1749 Объявляет — bool bChanged = false;
1750 Перебор — for (FGameplayTagContainer& Container : TagContainers)
1753   Объявляет — TSet<FGameplayTag> InvalidTags;
1755   Цикл — for (auto It = Container.CreateConstIterator(); It; ++It)
1757     Объявляет — const FGameplayTag TagToCheck = *It;
1759     Если (!UGameplayTagsManager::Get().RequestGameplayTag(TagToCheck.GetTagName(), false).IsValid())
1761       Вызывает InvalidTags.Add(*It)
1765   Если (InvalidTags.Num() > 0)
1767     Объявляет — FString InvalidTagNames;
1769     Цикл — for (auto InvalidIter = InvalidTags.CreateConstIterator(); InvalidIter; ++InvalidIter)
1771       Вызывает Container.RemoveTag(*InvalidIter)
1772       Обновляет InvalidTagNames операцией += с InvalidIter->ToString() + TEXT("\n")
1775     Записывает в bChanged значение true
1777     Объявляет — FFormatNamedArguments Arguments;
1778     Вызывает Arguments.Add(TEXT("Objects"), FText::FromString(InvalidTagNames))
1779     Объявляет — FText DialogText = FText::Format(LOCTEXT("GameplayTagPicker_InvalidTags", "Invalid Tags that have been removed: \n\n{Objects}"), Arguments);
1780     Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogText, LOCTEXT("GameplayTagPicker_Warning", "Warning"))
1784 Если (bChanged)
1786   Вызывает OnContainersChanged()
```

<a id="sym-171251"></a>

## SGameplayTagPicker::GetFilteredGameplayRootTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1790 · function

```
void SGameplayTagPicker::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutNodes) const
```

AST · строки 1790–1811

```
1792 Вызывает OutNodes.Empty()
1793 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1795 Если (TagFilter.IsBound())
1797   Объявляет — TArray<TSharedPtr<FGameplayTagNode>> UnfilteredItems;
1798   Вызывает Manager.GetFilteredGameplayRootTags(InFilterString, UnfilteredItems)
1799   Перебор — for (const TSharedPtr<FGameplayTagNode>& Node : UnfilteredItems)
1801     Если (TagFilter.Execute(Node) == ETagFilterResult::IncludeTag)
1803       Вызывает OutNodes.Add(Node)
1807 Иначе
1809   Вызывает Manager.GetFilteredGameplayRootTags(InFilterString, OutNodes)
```

<a id="sym-171252"></a>

## UE::GameplayTags::Editor::CloseGameplayTagWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1819 · function

```
void UE::GameplayTags::Editor::CloseGameplayTagWindow(TWeakPtr<SGameplayTagPicker> TagWidget)
```

AST · строки 1819–1831

```
1821 Если (GlobalTagWidget.IsValid() && GlobalTagWidgetWindow.IsValid())
1823   Если (!TagWidget.IsValid() || TagWidget == GlobalTagWidget)
1825     Вызывает GlobalTagWidgetWindow.Pin()->RequestDestroyWindow()
1829 Записывает в GlobalTagWidgetWindow значение nullptr
1830 Записывает в GlobalTagWidget значение nullptr
```

<a id="sym-171253"></a>

## UE::GameplayTags::Editor::Create

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1833 · function

```
TSharedRef<SGameplayTagPicker> UE::GameplayTags::Editor::Create(const FGameplayTagManagerWindowArgs & Args)
```

AST · строки 1833–1844

```
1835 Возвращает SNew(SGameplayTagPicker) .Filter(Args.Filter) .ReadOnly(false) .MaxHeight(0.0f) // unbounded .MultiSelect(false) .SettingsName(TEXT("Manager")) .GameplayTagPickerMode(EGameplayTagPickerMode::ManagementMode) .RestrictedTags(Args.bRestrictedTags)
```

<a id="sym-171254"></a>

## UE::GameplayTags::Editor::OpenGameplayTagManager

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagPicker.cpp, строка 1847 · function

```
TWeakPtr<SGameplayTagPicker> UE::GameplayTags::Editor::OpenGameplayTagManager(const FGameplayTagManagerWindowArgs & Args)
```

AST · строки 1847–1922

```
1849 Объявляет — TSharedPtr<SWindow> GameplayTagPickerWindow = GlobalTagWidgetWindow.Pin();
1850 Объявляет — TSharedPtr<SGameplayTagPicker> TagWidget = GlobalTagWidget.Pin();
1852 Если (!GlobalTagWidgetWindow.IsValid() || !GlobalTagWidget.IsValid())
1856   Вызывает CloseGameplayTagWindow(nullptr)
1859   Записывает в TagWidget значение Create(Args)
1861   Объявляет — FText Title = Args.Title;
1862   Если (Title.IsEmpty())
1864     Если (Args.bRestrictedTags)
1866       Записывает в Title значение LOCTEXT("GameplayTagPicker_RestrictedTitle", "Restricted Gameplay Tags")
1868     Иначе
1870       Записывает в Title значение LOCTEXT("GameplayTagPicker_ManagerTitle", "Gameplay Tag Manager")
1874   Объявляет — const FVector2D WindowSize(800, 800);
1875   Записывает в GameplayTagPickerWindow значение SNew(SWindow) .Title(Title) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(WindowSize) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ TagWidget.ToSharedRef() ] ] ]
1897   Если (FGlobalTabmanager::Get()->GetRootWindow().IsValid())
1899     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(GameplayTagPickerWindow.ToSharedRef(), FGlobalTabmanager::Get()->GetRootWindow().ToSharedRef())
1901   Иначе
1903     Вызывает FSlateApplication::Get().AddWindow(GameplayTagPickerWindow.ToSharedRef())
1906   Записывает в GlobalTagWidget значение TagWidget
1907   Записывает в GlobalTagWidgetWindow значение GameplayTagPickerWindow
1910 Вызывает check (TagWidget.IsValid())
1913 Вызывает FSlateApplication::Get().SetKeyboardFocus(TagWidget->GetWidgetToFocusOnOpen())
1914 Вызывает FSlateApplication::Get().SetUserFocus(0, TagWidget->GetWidgetToFocusOnOpen())
1916 Если (Args.HighlightedTag.IsValid())
1918   Вызывает TagWidget->RequestScrollToView(Args.HighlightedTag)
1921 Возвращает TagWidget
```

<a id="sym-171255"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 20 · function

```
SLATE_IMPLEMENT_WIDGET(SGameplayTagQueryEntryBox)
```

Границы Ctags · строки 20–28

```
23 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "TagQuery", TagQueryAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { static_cast<SGameplayTagQueryEntryBox&>(Widget).CacheQueryList(); }))
```

<a id="sym-171256"></a>

## SLATE_IMPLEMENT_WIDGET::__anona556ab610102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 25 · function

```
SLATE_IMPLEMENT_WIDGET::__anona556ab610102(SWidget& Widget)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Вызывает static_cast<SGameplayTagQueryEntryBox&>(Widget).CacheQueryList()
```

<a id="sym-171257"></a>

## SGameplayTagQueryEntryBox::SGameplayTagQueryEntryBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 30 · function

```
SGameplayTagQueryEntryBox::SGameplayTagQueryEntryBox()
```

AST · строки 30–33

```
31 Инициализирует — : TagQueryAttribute(*this)
32 Пустое тело функции.
```

<a id="sym-171258"></a>

## SGameplayTagQueryEntryBox::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 35 · function

```
void SGameplayTagQueryEntryBox::Construct(const FArguments & InArgs)
```

AST · строки 35–126

```
37 Записывает в Filter значение InArgs._Filter
38 Записывает в bIsReadOnly значение InArgs._ReadOnly
39 Записывает в OnTagQueryChanged значение InArgs._OnTagQueryChanged
40 Записывает в PropertyHandle значение InArgs._PropertyHandle
42 Вызывает CacheQueryList()
44 Если (PropertyHandle.IsValid())
46   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &SGameplayTagQueryEntryBox::CacheQueryList))
47   Записывает в bIsReadOnly значение PropertyHandle->IsEditConst()
49   Если (Filter.IsEmpty())
51     Записывает в Filter значение UGameplayTagsManager::Get().GetCategoriesMetaFromPropertyHandle(PropertyHandle)
55   Записывает в QueryWidget значение UE::GameplayTags::Editor::TrySyncGameplayTagQueryWidget(BuildWindowArgs())
57 Иначе
59   Вызывает TagQueryAttribute.Assign(*this, InArgs._TagQuery)
62 Операция — ChildSlot [ SAssignNew(WidgetContainer, SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1) .MaxWidth(InArgs._DescriptionMaxWidth) [ SNew(SButton) .IsEnabled(this, &SGameplayTagQueryEntryBox::IsValueEnabled) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SGameplayTagQueryEntryBox::OnEditButtonClicked) [ SNew(STextBlock) .Text(this, &SGameplayTagQueryEntryBox::GetQueryDescText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .ToolTipText(this, &SGameplayTagQueryEntryBox::GetQueryDescTooltip) .Clipping(EWidgetClipping::OnDemand) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .AutoWrapText(false) ] ] // Edit query +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SButton) .IsEnabled(this, &SGameplayTagQueryEntryBox::IsValueEnabled) .ToolTipText(LOCTEXT("GameplayTagQueryEntryBox_Edit", "Edit Gameplay Tag Query.")) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SGameplayTagQueryEntryBox::OnEditButtonClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Clear query +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SButton) .IsEnabled(this, &SGameplayTagQueryEntryBox::IsValueEnabled) .ToolTipText(LOCTEXT("GameplayTagQueryEntryBox_Clear", "Clear Query")) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SGameplayTagQueryEntryBox::OnClearAllButtonClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-171259"></a>

## SGameplayTagQueryEntryBox::GetQueryDescText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 128 · function

```
FText SGameplayTagQueryEntryBox::GetQueryDescText() const
```

AST · строки 128–131

```
130 Возвращает QueryDescription
```

<a id="sym-171260"></a>

## SGameplayTagQueryEntryBox::GetQueryDescTooltip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 133 · function

```
FText SGameplayTagQueryEntryBox::GetQueryDescTooltip() const
```

AST · строки 133–136

```
135 Возвращает QueryDescriptionTooltip
```

<a id="sym-171261"></a>

## SGameplayTagQueryEntryBox::OnClearAllButtonClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 138 · function

```
FReply SGameplayTagQueryEntryBox::OnClearAllButtonClicked()
```

AST · строки 138–162

```
140 Если (PropertyHandle.IsValid())
142   Объявляет — const FScopedTransaction Transaction( FText::Format(LOCTEXT("GameplayTagQueryEntryBox_ClearQuery", "Clear Query"), PropertyHandle->GetPropertyDisplayName()));
143   Объявляет — FString EmptyQueryAsString;
144   Вызывает FGameplayTagQuery::StaticStruct()->ExportText(EmptyQueryAsString, &FGameplayTagQuery::EmptyQuery, &FGameplayTagQuery::EmptyQuery, /*OwnerObject*/nullptr, PPF_None, /*ExportRootScope*/nullptr)
145   Вызывает PropertyHandle->SetValueFromFormattedString(EmptyQueryAsString)
149 Перебор — for (FGameplayTagQuery& Query : CachedQueries)
151   Записывает в Query значение FGameplayTagQuery::EmptyQuery
154 Если (!CachedQueries.IsEmpty())
156   Вызывает OnTagQueryChanged.ExecuteIfBound(CachedQueries[0])
159 Вызывает CacheQueryList()
161 Возвращает FReply::Handled()
```

<a id="sym-171262"></a>

## SGameplayTagQueryEntryBox::HasAnyValidQueries

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 164 · function

```
bool SGameplayTagQueryEntryBox::HasAnyValidQueries() const
```

AST · строки 164–174

```
166 Перебор — for (const FGameplayTagQuery& TagQuery : CachedQueries)
168   Если (!TagQuery.IsEmpty())
170     Возвращает true
173 Возвращает false
```

<a id="sym-171263"></a>

## SGameplayTagQueryEntryBox::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 176 · function

```
bool SGameplayTagQueryEntryBox::IsValueEnabled() const
```

AST · строки 176–184

```
178 Если (PropertyHandle.IsValid())
180   Возвращает !PropertyHandle->IsEditConst()
183 Возвращает !bIsReadOnly
```

<a id="sym-171264"></a>

## SGameplayTagQueryEntryBox::GetQueryDescVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 186 · function

```
EVisibility SGameplayTagQueryEntryBox::GetQueryDescVisibility() const
```

AST · строки 186–189

```
188 Возвращает HasAnyValidQueries() == true ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-171265"></a>

## SGameplayTagQueryEntryBox::BuildWindowArgs

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 191 · function

```
FGameplayTagQueryWindowArgs SGameplayTagQueryEntryBox::BuildWindowArgs()
```

AST · строки 191–236

```
193 Объявляет — FGameplayTagQueryWindowArgs Args;
194 Записывает в Args.OnQueriesCommitted значение SGameplayTagQueryWidget::FOnQueriesCommitted::CreateSP(this, &SGameplayTagQueryEntryBox::OnQueriesCommitted)
195 Записывает в Args.EditableQueries значение CachedQueries
196 Записывает в Args.AnchorWidget значение WidgetContainer
197 Записывает в Args.bReadOnly значение !IsValueEnabled()
198 Записывает в Args.Filter значение Filter
200 Если (PropertyHandle.IsValid())
202   Записывает в Args.Property значение PropertyHandle->GetProperty()
204   Объявляет — TArray<UObject*> OuterObjects;
205   Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
207   Если (OuterObjects.IsEmpty())
209     Объявляет — TArray<UPackage*> OuterPackages;
210     Вызывает PropertyHandle->GetOuterPackages(OuterPackages)
211     Перебор — for (UPackage* Package : OuterPackages)
213       Вызывает OuterObjects.Add(Package)
217   Если (OuterObjects.Num() > 1)
219     Объявляет — FText const AssetName = FText::Format(LOCTEXT("GameplayTagDetailsBase_MultipleAssets", "{0} Assets"), FText::AsNumber(OuterObjects.Num()));
220     Объявляет — FText const PropertyName = PropertyHandle->GetPropertyDisplayName();
221     Записывает в Args.Title значение FText::Format(LOCTEXT("GameplayTagQueryEntryBox_BaseWidgetTitle", "Tag Query Editor: {0} {1}"), PropertyName, AssetName)
223   Иначе
223     Если (OuterObjects.Num() > 0 && OuterObjects[0])
225       Объявляет — FText const AssetName = FText::FromString(OuterObjects[0]->GetName());
226       Объявляет — FText const PropertyName = PropertyHandle->GetPropertyDisplayName();
227       Записывает в Args.Title значение FText::Format(LOCTEXT("GameplayTagQueryEntryBox_BaseWidgetTitle", "Tag Query Editor: {0} {1}"), PropertyName, AssetName)
230 Иначе
232   Записывает в Args.Title значение LOCTEXT("GameplayTagQueryEntryBox_WidgetTitle", "Tag Editor")
235 Возвращает Args
```

<a id="sym-171266"></a>

## SGameplayTagQueryEntryBox::OnEditButtonClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 238 · function

```
FReply SGameplayTagQueryEntryBox::OnEditButtonClicked()
```

AST · строки 238–243

```
240 Записывает в QueryWidget значение UE::GameplayTags::Editor::OpenGameplayTagQueryWindow(BuildWindowArgs())
242 Возвращает FReply::Handled()
```

<a id="sym-171267"></a>

## SGameplayTagQueryEntryBox::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 245 · function

```
void SGameplayTagQueryEntryBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 245–279

```
247 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
250   Завершает вызов без значения
254 Объявляет — bool bShouldUpdate = false;
256 Объявляет — TArray<const void*> RawStructData;
257 Вызывает PropertyHandle->AccessRawData(RawStructData)
259 Если (RawStructData.Num() == CachedQueries.Num())
261   Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
263     Если (RawStructData[Idx])
265       Объявляет — const FGameplayTagQuery& Query = *(FGameplayTagQuery*)RawStructData[Idx];
266       Если (Query != CachedQueries[Idx])
268         Записывает в bShouldUpdate значение true
269         Выходит из ближайшего цикла или switch — break;
275 Если (bShouldUpdate)
277   Вызывает CacheQueryList()
```

<a id="sym-171268"></a>

## SGameplayTagQueryEntryBox::CacheQueryList

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 281 · function

```
void SGameplayTagQueryEntryBox::CacheQueryList()
```

AST · строки 281–349

```
283 Вызывает CachedQueries.Empty()
285 Если (PropertyHandle.IsValid())
287   Если (PropertyHandle->IsValidHandle())
290     Объявляет — TArray<void*> RawStructData;
291     Вызывает PropertyHandle->AccessRawData(RawStructData)
293     Цикл — for (int32 Idx = 0; Idx < RawStructData.Num(); ++Idx)
295       Объявляет — FGameplayTagQuery& Query = CachedQueries.AddDefaulted_GetRef();
296       Если (RawStructData[Idx])
298         Записывает в Query значение *(FGameplayTagQuery*)RawStructData[Idx]
303 Иначе
305   Вызывает CachedQueries.Add(TagQueryAttribute.Get())
309 Записывает в QueryDescription значение LOCTEXT("GameplayTagQueryEntryBox_EmptyQuery", "Empty")
310 Записывает в QueryDescriptionTooltip значение LOCTEXT("GameplayTagQueryEntryBox_EmptyQueryTooltip", "Empty Gameplay Tag Query")
312 Объявляет — bool bAllSame = true;
313 Цикл — for (int32 Index = 1; Index < CachedQueries.Num(); Index++)
315   Если (CachedQueries[Index] != CachedQueries[0])
317     Записывает в bAllSame значение false
318     Выходит из ближайшего цикла или switch — break;
322 Если (!bAllSame)
324   Записывает в QueryDescription значение LOCTEXT("GameplayTagQueryEntryBox_MultipleSelected", "Multiple Selected")
325   Записывает в QueryDescriptionTooltip значение QueryDescription
327 Иначе
327   Если (CachedQueries.Num() == 1)
329     Объявляет — const FGameplayTagQuery& TheQuery = CachedQueries[0];
330     Объявляет — FString Desc = TheQuery.GetDescription();
334     Если (Desc.IsEmpty() && !TheQuery.IsEmpty())
336       Объявляет — UEditableGameplayTagQuery* EditableQuery = TheQuery.CreateEditableQuery();
338       Объявляет — FGameplayTagQuery TempQueryForDescription;
339       Вызывает TempQueryForDescription.BuildFromEditableQuery(*EditableQuery)
340       Записывает в Desc значение TempQueryForDescription.GetDescription()
343     Если (Desc.Len() > 0)
345       Записывает в QueryDescription значение FText::FromString(Desc)
346       Записывает в QueryDescriptionTooltip значение FText::FromString(UE::GameplayTags::EditorUtilities::FormatGameplayTagQueryDescriptionToLines(Desc))
```

<a id="sym-171269"></a>

## SGameplayTagQueryEntryBox::OnQueriesCommitted

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryEntryBox.cpp, строка 351 · function

```
void SGameplayTagQueryEntryBox::OnQueriesCommitted(const TArray<FGameplayTagQuery> & TagQueries)
```

AST · строки 351–381

```
354 Если (PropertyHandle.IsValid())
356   Объявляет — const FScopedTransaction Transaction( FText::Format(LOCTEXT("GameplayTagQueryEntryBox_EditValue", "Edit {0}"), PropertyHandle->GetPropertyDisplayName()));
358   Вызывает PropertyHandle->NotifyPreChange()
360   Объявляет — TArray<FString> PerObjectValues;
361   Перебор — for (const FGameplayTagQuery& TagQuery : TagQueries)
363     Объявляет — FString& ExportString = PerObjectValues.AddDefaulted_GetRef();
364     Вызывает FGameplayTagQuery::StaticStruct()->ExportText(ExportString, &TagQuery, &TagQuery, nullptr, 0, nullptr)
366   Вызывает PropertyHandle->SetPerObjectValues(PerObjectValues)
368   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
369   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
373 Записывает в CachedQueries значение TagQueries
375 Если (!CachedQueries.IsEmpty())
377   Вызывает OnTagQueryChanged.ExecuteIfBound(CachedQueries[0])
380 Вызывает CacheQueryList()
```

<a id="sym-171270"></a>

## SGameplayTagQueryGraphPin::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.cpp, строка 13 · function

```
void SGameplayTagQueryGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 13–16

```
15 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
```

<a id="sym-171271"></a>

## SGameplayTagQueryGraphPin::OnTagQueryChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.cpp, строка 18 · function

```
void SGameplayTagQueryGraphPin::OnTagQueryChanged(const FGameplayTagQuery & NewTagQuery)
```

AST · строки 18–31

```
20 Записывает в TagQuery значение NewTagQuery
22 Объявляет — const FString TagQueryExportText = UE::GameplayTags::EditorUtilities::GameplayTagQueryExportText(TagQuery);
24 Если (TagQueryExportText != GraphPinObj->GetDefaultAsString())
27   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
28   Вызывает GraphPinObj->Modify()
29   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, TagQueryExportText)
```

<a id="sym-171272"></a>

## SGameplayTagQueryGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.cpp, строка 33 · function

```
TSharedRef<SWidget> SGameplayTagQueryGraphPin::GetDefaultValueWidget()
```

AST · строки 33–43

```
35 Вызывает ParseDefaultValueData()
37 Возвращает SNew(SGameplayTagQueryEntryBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .Filter(UE::GameplayTags::EditorUtilities::ExtractTagFilterStringFromGraphPin(GraphPinObj)) .DescriptionMaxWidth(250.0f) .TagQuery(this, &SGameplayTagQueryGraphPin::GetTagQuery) .OnTagQueryChanged(this, &SGameplayTagQueryGraphPin::OnTagQueryChanged)
```

<a id="sym-171273"></a>

## SGameplayTagQueryGraphPin::GetTagQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.cpp, строка 45 · function

```
FGameplayTagQuery SGameplayTagQueryGraphPin::GetTagQuery() const
```

AST · строки 45–48

```
47 Возвращает TagQuery
```

<a id="sym-171274"></a>

## SGameplayTagQueryGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.cpp, строка 50 · function

```
void SGameplayTagQueryGraphPin::ParseDefaultValueData()
```

AST · строки 50–54

```
52 Объявляет — FString const TagQueryString = GraphPinObj->GetDefaultAsString();
53 Записывает в TagQuery значение UE::GameplayTags::EditorUtilities::GameplayTagQueryTryImportText(TagQueryString)
```

<a id="sym-171275"></a>

## SGameplayTagQueryGraphPin::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 13 · function

```
SGameplayTagQueryGraphPin::SLATE_BEGIN_ARGS(SGameplayTagQueryGraphPin)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-171276"></a>

## SGameplayTagQueryGraphPin::SLATE_END_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 14 · prototype

```
SGameplayTagQueryGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171277"></a>

## SGameplayTagQueryGraphPin::GetDefaultValueWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 19 · prototype

```
TSharedRef<SWidget> SGameplayTagQueryGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0172.md#sym-171272)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-171278"></a>

## SGameplayTagQueryGraphPin::ParseDefaultValueData

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 24 · prototype

```
void SGameplayTagQueryGraphPin::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-0172.md#sym-171274)

Комментарий исходника

```
Parses the Data from the pin to fill in the names of the array.
```

<a id="sym-171279"></a>

## SGameplayTagQueryGraphPin::GetTagQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 26 · prototype

```
FGameplayTagQuery SGameplayTagQueryGraphPin::GetTagQuery() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171273)

<a id="sym-171280"></a>

## SGameplayTagQueryGraphPin::OnTagQueryChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryGraphPin.h, строка 27 · prototype

```
void SGameplayTagQueryGraphPin::OnTagQueryChanged(const FGameplayTagQuery & NewTagQuery)
```

[Разбор связанной реализации](symbols-0172.md#sym-171271)

<a id="sym-171281"></a>

## SGameplayTagQueryWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 18 · function

```
void SGameplayTagQueryWidget::Construct(const FArguments & InArgs,const TArray<FGameplayTagQuery> & InTagQueries)
```

AST · строки 18–98

```
20 Вызывает ensure(InTagQueries.Num() > 0)
21 Записывает в TagQueries значение InTagQueries
23 Записывает в bReadOnly значение InArgs._ReadOnly
24 Записывает в OnQueriesCommitted значение InArgs._OnQueriesCommitted
25 Записывает в Filter значение InArgs._Filter
27 Вызывает UGameplayTagsManager::Get().OnGetCategoriesMetaFromPropertyHandle.AddSP(this, &SGameplayTagQueryWidget::OnGetCategoriesMetaFromPropertyHandle)
30 Объявляет — UEditableGameplayTagQuery* const EditableGameplayTagQuery = CreateEditableQuery(TagQueries[0]);
31 Записывает в EditableQuery значение EditableGameplayTagQuery
33 Записывает в OriginalTagQueries значение TagQueries
36 Объявляет — FDetailsViewArgs ViewArgs;
37 Записывает в ViewArgs.bAllowSearch значение false
38 Записывает в ViewArgs.NotifyHook значение this
39 Записывает в ViewArgs.bHideSelectionTip значение true
40 Записывает в ViewArgs.bShowObjectLabel значение false
42 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Записывает в Details значение PropertyModule.CreateDetailView(ViewArgs)
44 Вызывает Details->SetObject(EditableGameplayTagQuery)
45 Вызывает Details->SetEnabled(TAttribute<bool>::Create( TAttribute<bool>::FGetter::CreateSP(this, &SGameplayTagQueryWidget::IsBoundToWindow) ))
49 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // to delete! + SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ Details.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .MinDesiredSlotHeight(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) .MinDesiredSlotWidth(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .SlotPadding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ // ok button SNew(SButton) .IsEnabled(!bReadOnly) .HAlign(HAlign_Center) .OnClicked(this, &SGameplayTagQueryWidget::OnOkClicked) .Text(LOCTEXT("GameplayTagQueryWidget_OK", "OK")) ] + SUniformGridPanel::Slot(1, 0) [ // cancel button SNew(SButton) .IsEnabled(this, &SGameplayTagQueryWidget::IsBoundToWindow) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding") ) .HAlign(HAlign_Center) .OnClicked(this, &SGameplayTagQueryWidget::OnCancelClicked) .Text(LOCTEXT("GameplayTagQueryWidget_Cancel", "Cancel")) ] ] ] ]
```

<a id="sym-171282"></a>

## SGameplayTagQueryWidget::OnGetCategoriesMetaFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 100 · function

```
void SGameplayTagQueryWidget::OnGetCategoriesMetaFromPropertyHandle(TSharedPtr<IPropertyHandle> PropertyHandle,FString & MetaString) const
```

AST · строки 100–118

```
102 Объявляет — TArray<UObject*> OuterObjects;
103 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
104 Перебор — for (const UObject* Object : OuterObjects)
106   Объявляет — UObject* Outer = Object->GetOuter();
107   Цикл с условием — while (Outer)
109     Если (Outer == EditableQuery)
112       Записывает в MetaString значение Filter
113       Завершает вызов без значения
115     Записывает в Outer значение Outer->GetOuter()
```

<a id="sym-171283"></a>

## SGameplayTagQueryWidget::CreateEditableQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 120 · function

```
UEditableGameplayTagQuery * SGameplayTagQueryWidget::CreateEditableQuery(FGameplayTagQuery & Q)
```

AST · строки 120–130

```
122 Объявляет — UEditableGameplayTagQuery* const AnEditableQuery = Q.CreateEditableQuery();
123 Если (AnEditableQuery)
126   Вызывает AnEditableQuery->AddToRoot()
129 Возвращает AnEditableQuery
```

<a id="sym-171284"></a>

## SGameplayTagQueryWidget::IsBoundToWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 132 · function

```
bool SGameplayTagQueryWidget::IsBoundToWindow() const
```

Возвращает результат OnQueriesCommitted.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает OnQueriesCommitted.IsBound()
```

<a id="sym-171285"></a>

## SGameplayTagQueryWidget::~SGameplayTagQueryWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 137 · function

```
SGameplayTagQueryWidget::~SGameplayTagQueryWidget()
```

AST · строки 137–147

```
140 Объявляет — UEditableGameplayTagQuery* const TagQuery = EditableQuery.Get();
141 Если (TagQuery)
143   Вызывает TagQuery->RemoveFromRoot()
146 Вызывает UGameplayTagsManager::Get().OnGetCategoriesMetaFromPropertyHandle.RemoveAll(this)
```

<a id="sym-171286"></a>

## SGameplayTagQueryWidget::NotifyPostChange

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 149 · function

```
void SGameplayTagQueryWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 149–157

```
151 Если (!bReadOnly)
153   Объявляет — FScopedTransaction Transaction( LOCTEXT("GameplayTagQueryWidget_Edit", "Edit Gameplay Tag Query") );
154   Вызывает SaveToTagQuery()
155   Вызывает OnQueriesCommitted.ExecuteIfBound(TagQueries)
```

<a id="sym-171287"></a>

## SGameplayTagQueryWidget::SaveToTagQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 159 · function

```
void SGameplayTagQueryWidget::SaveToTagQuery()
```

AST · строки 159–181

```
161 Если (!EditableQuery.IsValid() || bReadOnly)
163   Завершает вызов без значения
166 Объявляет — FGameplayTagQuery NewQuery;
168 Если (UEditableGameplayTagQuery* CurrentEditableQuery = EditableQuery.Get())
171   Если (CurrentEditableQuery->RootExpression != nullptr)
173     Вызывает NewQuery.BuildFromEditableQuery(*CurrentEditableQuery)
177 Перебор — for (FGameplayTagQuery& TagQuery : TagQueries)
179   Записывает в TagQuery значение NewQuery
```

<a id="sym-171288"></a>

## SGameplayTagQueryWidget::OnOkClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 183 · function

```
FReply SGameplayTagQueryWidget::OnOkClicked()
```

AST · строки 183–200

```
185 Если (!bReadOnly)
187   Объявляет — FScopedTransaction Transaction( LOCTEXT("GameplayTagQueryWidget_Edit", "Edit Gameplay Tag Query") );
189   Вызывает SaveToTagQuery()
191   Вызывает OnQueriesCommitted.ExecuteIfBound(TagQueries)
192   Вызывает OnOk.ExecuteIfBound()
194 Иначе
196   Вызывает OnCancel.ExecuteIfBound()
199 Возвращает FReply::Handled()
```

<a id="sym-171289"></a>

## SGameplayTagQueryWidget::OnCancelClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 202 · function

```
FReply SGameplayTagQueryWidget::OnCancelClicked()
```

AST · строки 202–212

```
204 Если (TagQueries != OriginalTagQueries)
206   Записывает в TagQueries значение OriginalTagQueries
207   Вызывает OnQueriesCommitted.ExecuteIfBound(TagQueries)
209 Вызывает OnCancel.ExecuteIfBound()
211 Возвращает FReply::Handled()
```

<a id="sym-171290"></a>

## UE::GameplayTags::Editor::OpenGameplayTagQueryWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 221 · function

```
TWeakPtr<SGameplayTagQueryWidget> UE::GameplayTags::Editor::OpenGameplayTagQueryWindow(const FGameplayTagQueryWindowArgs & Args)
```

AST · строки 221–292

```
223 Вызывает CloseGameplayTagQueryWindow(nullptr)
225 Объявляет — const FVector2D WindowSize(600, 400);
227 Объявляет — FText Title = Args.Title;
228 Если (Title.IsEmpty())
230   Записывает в Title значение LOCTEXT("GameplayTagQueryWidget_Title", "Tag Query Editor")
234 Объявляет — FSlateRect AnchorRect;
235 Если (Args.AnchorWidget.IsValid())
237   Записывает в AnchorRect значение Args.AnchorWidget->GetCachedGeometry().GetLayoutBoundingRect()
239 Иначе
241   Записывает в AnchorRect значение FSlateRect::FromPointAndExtent(FSlateApplication::Get().GetCursorPos(), FVector2d())
243 Записывает в AnchorRect значение AnchorRect.ExtendBy(FMargin(20))
245 Объявляет — const FVector2D ProposedPlacement = AnchorRect.GetTopLeft() + FVector2D(-WindowSize.X, -WindowSize.Y * 0.2);
246 Объявляет — const FVector2D AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(AnchorRect, WindowSize, true, ProposedPlacement, Orient_Vertical);
248 Объявляет — TSharedRef<SGameplayTagQueryWidget> QueryWidget = SNew(SGameplayTagQueryWidget, Args.EditableQueries) .OnQueriesCommitted(Args.OnQueriesCommitted) .Filter(Args.Filter) .ReadOnly(Args.bReadOnly);
253 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(Args.Title) .SupportsMinimize(false) .SupportsMaximize(false) .AutoCenter(EAutoCenter::None) .IsTopmostWindow(true) .ScreenPosition(AdjustedSummonLocation) .ClientSize(WindowSize) [ QueryWidget ];
266 Если (FSlateApplication::Get().GetActiveModalWindow().IsValid())
268   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, FSlateApplication::Get().GetActiveModalWindow().ToSharedRef())
270 Иначе
270   Если (FGlobalTabmanager::Get()->GetRootWindow().IsValid())
272     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, FGlobalTabmanager::Get()->GetRootWindow().ToSharedRef())
274   Иначе
276     Вызывает FSlateApplication::Get().AddWindow(Window)
279 Записывает в GlobalTagQueryWidget значение QueryWidget
280 Записывает в GlobalTagQueryWidgetWindow значение Window
281 Записывает в GlobalTagQueryWidgetProperty значение Args.Property
283 Объявляет — auto CloseWindow = [WeakQueryWidget = GlobalTagQueryWidget]() { CloseGameplayTagQueryWindow(WeakQueryWidget); };
288 Вызывает QueryWidget->SetOnOk(FSimpleDelegate::CreateLambda(CloseWindow))
289 Вызывает QueryWidget->SetOnCancel(FSimpleDelegate::CreateLambda(CloseWindow))
291 Возвращает QueryWidget
```

<a id="sym-171291"></a>

## UE::GameplayTags::Editor::OpenGameplayTagQueryWindow::__anon8683446a0102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 284 · function

```
UE::GameplayTags::Editor::OpenGameplayTagQueryWindow::__anon8683446a0102()
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [WeakQueryWidget = GlobalTagQueryWidget]
285 Вызывает CloseGameplayTagQueryWindow(WeakQueryWidget)
```

<a id="sym-171292"></a>

## UE::GameplayTags::Editor::CloseGameplayTagQueryWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 294 · function

```
void UE::GameplayTags::Editor::CloseGameplayTagQueryWindow(TWeakPtr<SGameplayTagQueryWidget> QueryWidget)
```

AST · строки 294–307

```
296 Если (GlobalTagQueryWidget.IsValid() && GlobalTagQueryWidgetWindow.IsValid())
298   Если (!QueryWidget.IsValid() || QueryWidget == GlobalTagQueryWidget)
300     Вызывает GlobalTagQueryWidgetWindow.Pin()->RequestDestroyWindow()
304 Записывает в GlobalTagQueryWidget значение nullptr
305 Записывает в GlobalTagQueryWidgetWindow значение nullptr
306 Вызывает GlobalTagQueryWidgetProperty.Reset()
```

<a id="sym-171293"></a>

## UE::GameplayTags::Editor::TrySyncGameplayTagQueryWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.cpp, строка 309 · function

```
TWeakPtr<SGameplayTagQueryWidget> UE::GameplayTags::Editor::TrySyncGameplayTagQueryWidget(const FGameplayTagQueryWindowArgs & Args)
```

AST · строки 309–342

```
312 Если (!Args.Property.IsValid() || !Args.Property.HasSameIndexAndSerialNumber(GlobalTagQueryWidgetProperty))
314   Возвращает nullptr
317 Если (const TSharedPtr<SWindow> WidgetWindow = GlobalTagQueryWidgetWindow.Pin())
320   Если (!WidgetWindow->GetTitle().EqualTo(Args.Title))
322     Возвращает nullptr
326 Если (const TSharedPtr<SGameplayTagQueryWidget> QueryWidget = GlobalTagQueryWidget.Pin())
328   Объявляет — const bool bDetailsMatch = QueryWidget->IsReadOnly() == Args.bReadOnly && QueryWidget->GetFilter() == Args.Filter && QueryWidget->GetTagQueries() == Args.EditableQueries;
333   Если (bDetailsMatch)
335     Записывает в GlobalTagQueryWidgetProperty значение Args.Property
336     Вызывает QueryWidget->SetOnQueriesCommitted(Args.OnQueriesCommitted)
337     Возвращает GlobalTagQueryWidget
341 Возвращает nullptr
```

<a id="sym-171294"></a>

## SGameplayTagQueryWidget::DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 20 · function

```
SGameplayTagQueryWidget::DECLARE_DELEGATE_OneParam(FOnQueriesCommitted,const TArray<FGameplayTagQuery> &)
```

Границы Ctags · строки 20–24

```
24 Пустое тело функции.
```

<a id="sym-171295"></a>

## SGameplayTagQueryWidget::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 26 · prototype

```
SGameplayTagQueryWidget::SLATE_ARGUMENT(bool,ReadOnly)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Flag to set if the list is read only
```

<a id="sym-171296"></a>

## SGameplayTagQueryWidget::SetOnOk

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 40 · function

```
void SGameplayTagQueryWidget::SetOnOk(FSimpleDelegate InOnOk)
```

Выполняет присваивание OnOk из InOnOk. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в OnOk значение InOnOk
```

<a id="sym-171297"></a>

## SGameplayTagQueryWidget::SetOnCancel

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 41 · function

```
void SGameplayTagQueryWidget::SetOnCancel(FSimpleDelegate InOnCancel)
```

Выполняет присваивание OnCancel из InOnCancel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в OnCancel значение InOnCancel
```

<a id="sym-171298"></a>

## SGameplayTagQueryWidget::SetOnQueriesCommitted

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 42 · function

```
void SGameplayTagQueryWidget::SetOnQueriesCommitted(FOnQueriesCommitted InOnQueriesCommitted)
```

Выполняет присваивание OnQueriesCommitted из InOnQueriesCommitted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в OnQueriesCommitted значение InOnQueriesCommitted
```

<a id="sym-171299"></a>

## SGameplayTagQueryWidget::IsReadOnly

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 44 · function

```
bool SGameplayTagQueryWidget::IsReadOnly() const
```

AST · строки 44–44

```
44 Возвращает bReadOnly
```

<a id="sym-171300"></a>

## SGameplayTagQueryWidget::GetTagQueries

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 45 · function

```
const TArray<FGameplayTagQuery> & SGameplayTagQueryWidget::GetTagQueries()
```

Границы Ctags · строки 45–45

```
45 Возвращает TagQueries
```

<a id="sym-171301"></a>

## SGameplayTagQueryWidget::GetFilter

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 46 · function

```
const FString & SGameplayTagQueryWidget::GetFilter()
```

Границы Ctags · строки 46–46

```
46 Возвращает Filter
```

<a id="sym-171302"></a>

## SGameplayTagQueryWidget::IsBoundToWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 49 · prototype

```
bool SGameplayTagQueryWidget::IsBoundToWindow() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171284)

Комментарий исходника

```
Returns true if this widget is currently bound to an SWindow (i.e. it's possible to commit the changes)
```

<a id="sym-171303"></a>

## SGameplayTagQueryWidget::NotifyPostChange

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 53 · prototype

```
void SGameplayTagQueryWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0172.md#sym-171286)

<a id="sym-171304"></a>

## SGameplayTagQueryWidget::OnGetCategoriesMetaFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 57 · prototype

```
void SGameplayTagQueryWidget::OnGetCategoriesMetaFromPropertyHandle(TSharedPtr<IPropertyHandle> PropertyHandle,FString & MetaString) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171282)

<a id="sym-171305"></a>

## SGameplayTagQueryWidget::OnOkClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 60 · prototype

```
FReply SGameplayTagQueryWidget::OnOkClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171288)

Комментарий исходника

```
Called when the user clicks the "Save and Close" button
```

<a id="sym-171306"></a>

## SGameplayTagQueryWidget::OnCancelClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 63 · prototype

```
FReply SGameplayTagQueryWidget::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171289)

Комментарий исходника

```
Called when the user clicks the "Close Without Saving" button
```

<a id="sym-171307"></a>

## SGameplayTagQueryWidget::GetSaveAndCloseButtonVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 66 · prototype

```
EVisibility SGameplayTagQueryWidget::GetSaveAndCloseButtonVisibility() const
```

Комментарий исходника

```
Controls visibility of the "Save and Close" button
```

<a id="sym-171308"></a>

## SGameplayTagQueryWidget::GetCancelButtonVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 68 · prototype

```
EVisibility SGameplayTagQueryWidget::GetCancelButtonVisibility() const
```

Комментарий исходника

```
Controls visibility of the "Close Without Saving" button
```

<a id="sym-171309"></a>

## SGameplayTagQueryWidget::SaveToTagQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 71 · prototype

```
void SGameplayTagQueryWidget::SaveToTagQuery()
```

[Разбор связанной реализации](symbols-0172.md#sym-171287)

Комментарий исходника

```
Converts editable representation to FGameplayTagQuery and calls OnQueriesCommitted.
```

<a id="sym-171310"></a>

## SGameplayTagQueryWidget::CreateEditableQuery

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 94 · prototype

```
UEditableGameplayTagQuery * SGameplayTagQueryWidget::CreateEditableQuery(FGameplayTagQuery & Q)
```

[Разбор связанной реализации](symbols-0172.md#sym-171283)

<a id="sym-171311"></a>

## UE::GameplayTags::Editor::OpenGameplayTagQueryWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 127 · prototype

```
TWeakPtr<SGameplayTagQueryWidget> UE::GameplayTags::Editor::OpenGameplayTagQueryWindow(const FGameplayTagQueryWindowArgs & Args)
```

[Разбор связанной реализации](symbols-0172.md#sym-171290)

<a id="sym-171312"></a>

## UE::GameplayTags::Editor::CloseGameplayTagQueryWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 128 · prototype

```
void UE::GameplayTags::Editor::CloseGameplayTagQueryWindow(TWeakPtr<SGameplayTagQueryWidget> QueryWidget)
```

[Разбор связанной реализации](symbols-0172.md#sym-171292)

<a id="sym-171313"></a>

## UE::GameplayTags::Editor::TrySyncGameplayTagQueryWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagQueryWidget.h, строка 129 · prototype

```
TWeakPtr<SGameplayTagQueryWidget> UE::GameplayTags::Editor::TrySyncGameplayTagQueryWidget(const FGameplayTagQueryWindowArgs & Args)
```

[Разбор связанной реализации](symbols-0172.md#sym-171293)

<a id="sym-171314"></a>

## SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 32 · function

```
bool SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TFunctionRef<bool (const FEditableGameplayTagContainerDatum &)> Callback)
```

AST · строки 32–44

```
34 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(PropHandle->GetProperty());
35 Если (StructProperty && StructProperty->Struct->IsChildOf(FGameplayTagContainer::StaticStruct()))
37   Вызывает PropHandle->EnumerateRawData([&Callback](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { return Callback(FEditableGameplayTagContainerDatum(nullptr, static_cast<FGameplayTagContainer*>(RawData))); })
41   Возвращает true
43 Возвращает false
```

<a id="sym-171315"></a>

## SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle::__anon0893fb940102

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 38 · function

```
SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle::__anon0893fb940102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&Callback]
39 Возвращает Callback(FEditableGameplayTagContainerDatum(nullptr, static_cast<FGameplayTagContainer*>(RawData)))
```

<a id="sym-171316"></a>

## SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 46 · function

```
bool SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TArray<FEditableGameplayTagContainerDatum> & OutEditableTagContainers)
```

AST · строки 46–59

```
48 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(PropHandle->GetProperty());
49 Если (StructProperty && StructProperty->Struct->IsChildOf(FGameplayTagContainer::StaticStruct()))
51   Вызывает OutEditableTagContainers.Reset()
52   Возвращает EnumerateEditableTagContainersFromPropertyHandle(PropHandle, [&OutEditableTagContainers](const FEditableGameplayTagContainerDatum& EditableTagContainer) { OutEditableTagContainers.Add(EditableTagContainer); return true; })
58 Возвращает false
```

<a id="sym-171317"></a>

## SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle::__anon0893fb940202

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 53 · function

```
SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle::__anon0893fb940202(const FEditableGameplayTagContainerDatum& EditableTagContainer)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&OutEditableTagContainers]
54 Вызывает OutEditableTagContainers.Add(EditableTagContainer)
55 Возвращает true
```

<a id="sym-171318"></a>

## SGameplayTagWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 61 · function

```
void SGameplayTagWidget::Construct(const FArguments & InArgs,const TArray<FEditableGameplayTagContainerDatum> & EditableTagContainers)
```

AST · строки 61–310

```
63 Записывает в TagContainers значение EditableTagContainers
64 Если (InArgs._PropertyHandle.IsValid())
67   Вызывает GetEditableTagContainersFromPropertyHandle(InArgs._PropertyHandle.ToSharedRef(), TagContainers)
71 Вызывает ensure(TagContainers.Num() > 0 || InArgs._GameplayTagUIMode == EGameplayTagUIMode::ManagementMode)
73 Записывает в OnTagChanged значение InArgs._OnTagChanged
74 Записывает в bReadOnly значение InArgs._ReadOnly
75 Записывает в TagContainerName значение InArgs._TagContainerName
76 Записывает в bMultiSelect значение InArgs._MultiSelect
77 Записывает в PropertyHandle значение InArgs._PropertyHandle
78 Записывает в RootFilterString значение InArgs._Filter
79 Записывает в TagFilter значение InArgs._OnFilterTag
80 Записывает в GameplayTagUIMode значение InArgs._GameplayTagUIMode
81 Записывает в bForceHideAddNewTag значение InArgs._ForceHideAddNewTag
82 Записывает в bForceHideAddNewTagSource значение InArgs._ForceHideAddNewTagSource
83 Записывает в bForceHideTagTreeControls значение InArgs._ForceHideTagTreeControls
85 Записывает в bAddTagSectionExpanded значение InArgs._NewTagControlsInitiallyExpanded
86 Записывает в bDelayRefresh значение false
87 Записывает в MaxHeight значение InArgs._MaxHeight
89 Записывает в bRestrictedTags значение InArgs._RestrictedTags
91 Вызывает IGameplayTagsModule::OnGameplayTagTreeChanged.AddSP(this, &SGameplayTagWidget::RefreshOnNextTick)
92 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
94 Вызывает GetFilteredGameplayRootTags(RootFilterString, TagItems)
96 Если (bRestrictedTags)
99   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
101     Если (!TagItems[Idx]->IsRestrictedGameplayTag())
103       Вызывает TagItems.RemoveAtSwap(Idx)
108 Если (Manager.OnFilterGameplayTag.IsBound())
110   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
112     Объявляет — bool DelegateShouldHide = false;
113     Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(TagItems[Idx]->GetFirstSourceName());
114     Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, TagItems[Idx], Source, PropertyHandle), DelegateShouldHide)
115     Если (DelegateShouldHide)
117       Вызывает TagItems.RemoveAtSwap(Idx)
123 Объявляет — TArray<UObject*> ObjectsToMarkTransactional;
124 Если (PropertyHandle.IsValid())
127   Вызывает PropertyHandle->GetOuterObjects(ObjectsToMarkTransactional)
129 Иначе
132   Цикл — for (int32 AssetIdx = 0; AssetIdx < TagContainers.Num(); ++AssetIdx)
134     Вызывает ObjectsToMarkTransactional.Add(TagContainers[AssetIdx].TagContainerOwner.Get())
139 Перебор — for (UObject* ObjectToMark : ObjectsToMarkTransactional)
141   Если (ObjectToMark)
143     Вызывает ObjectToMark->SetFlags(RF_Transactional)
147 Объявляет — const FText NewTagText = bRestrictedTags ? LOCTEXT("AddNewRestrictedTag", "Add New Restricted Gameplay Tag") : LOCTEXT("AddNewTag", "Add New Gameplay Tag");
149 Операция — ChildSlot [ SNew(SBorder) .Padding(InArgs._Padding) .BorderImage(InArgs._BackgroundBrush) [ SNew(SVerticalBox) // Expandable UI controls +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SCheckBox ) .IsChecked(this, &SGameplayTagWidget::GetAddTagSectionExpansionState) .OnCheckStateChanged(this, &SGameplayTagWidget::OnAddTagSectionExpansionStateChanged) .CheckedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .CheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")) .CheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .UncheckedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .UncheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")) .UncheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .Visibility( this, &SGameplayTagWidget::DetermineExpandableUIVisibility ) [ SNew( STextBlock ) .Text( NewTagText ) ] ] ] // Expandable UI for adding tags +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(16.0f, 0.0f) [ SAssignNew( AddNewTagWidget, SAddNewGameplayTagWidget ) .Visibility(this, &SGameplayTagWidget::DetermineAddNewTagWidgetVisibility) .OnGameplayTagAdded(this, &SGameplayTagWidget::OnGameplayTagAdded) .NewTagName(InArgs._NewTagName) .RestrictedTags(bRestrictedTags) ] // Expandable UI controls + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGameplayTagWidget::GetAddSourceSectionExpansionState) .OnCheckStateChanged(this, &SGameplayTagWidget::OnAddSourceSectionExpansionStateChanged) .CheckedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .CheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Expanded_Hovered")) .CheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Expanded")) .UncheckedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .UncheckedHoveredImage(FAppStyle::GetBrush("TreeArrow_Collapsed_Hovered")) .UncheckedPressedImage(FAppStyle::GetBrush("TreeArrow_Collapsed")) .Visibility(this, &SGameplayTagWidget::DetermineAddNewSourceExpandableUIVisibility) [ SNew(STextBlock) .Text(LOCTEXT("AddNewSource", "Add New Tag Source")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(16.0f, 0.0f) [ SAssignNew(AddNewTagSourceWidget, SAddNewGameplayTagSourceWidget) .Visibility(this, &SGameplayTagWidget::DetermineAddNewSourceWidgetVisibility) ] // Gameplay Tag Tree controls +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) .Visibility(this, &SGameplayTagWidget::DetermineTagTreeControlsVisibility) // Expand All nodes +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &SGameplayTagWidget::OnExpandAllClicked) .Text(LOCTEXT("GameplayTagWidget_ExpandAll", "Expand All")) ] // Collapse All nodes +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &SGameplayTagWidget::OnCollapseAllClicked) .Text(LOCTEXT("GameplayTagWidget_CollapseAll", "Collapse All")) ] // Clear selections +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &SGameplayTagWidget::CanSelectTags) .OnClicked(this, &SGameplayTagWidget::OnClearAllClicked) .Text(LOCTEXT("GameplayTagWidget_ClearAll", "Clear All")) .Visibility(this, &SGameplayTagWidget::DetermineClearSelectionVisibility) ] // Search +SHorizontalBox::Slot() .VAlign( VAlign_Center ) .FillWidth(1.f) .Padding(5,1,5,1) [ SAssignNew(SearchTagBox, SSearchBox) .HintText(LOCTEXT("GameplayTagWidget_SearchBoxHint", "Search Gameplay Tags")) .OnTextChanged( this, &SGameplayTagWidget::OnFilterTextChanged ) ] ] // Gameplay Tags tree +SVerticalBox::Slot() .MaxHeight(MaxHeight) [ SAssignNew(TagTreeContainerWidget, SBox) [ SAssignNew(TagTreeWidget, STreeView< TSharedPtr<FGameplayTagNode> >) .TreeItemsSource(&TagItems) .OnGenerateRow(this, &SGameplayTagWidget::OnGenerateRow) .OnGetChildren(this, &SGameplayTagWidget::OnGetChildren) .OnExpansionChanged( this, &SGameplayTagWidget::OnExpansionChanged) .SelectionMode(ESelectionMode::Multi) ] ] ] ]
299 Если (InArgs._TagTreeViewBackgroundBrush)
301   Вызывает TagTreeWidget->SetBackgroundBrush(InArgs._TagTreeViewBackgroundBrush)
305 Вызывает SetTagTreeItemExpansion(false)
307 Вызывает LoadSettings()
309 Вызывает VerifyAssetTagValidity()
```

<a id="sym-171319"></a>

## SGameplayTagWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 312 · function

```
void SGameplayTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 312–328

```
314 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
316 Если (PropertyHandle.IsValid())
320   Вызывает GetEditableTagContainersFromPropertyHandle(PropertyHandle.ToSharedRef(), TagContainers)
323 Если (bDelayRefresh)
325   Вызывает RefreshTags()
326   Записывает в bDelayRefresh значение false
```

<a id="sym-171320"></a>

## SGameplayTagWidget::ComputeDesiredSize

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 330 · function

```
FVector2D SGameplayTagWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 330–342

```
332 Объявляет — FVector2D WidgetSize = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier);
334 Объявляет — FVector2D TagTreeContainerSize = TagTreeContainerWidget->GetDesiredSize();
336 Если (TagTreeContainerSize.Y < MaxHeight)
338   Обновляет WidgetSize.Y операцией += с MaxHeight - TagTreeContainerSize.Y
341 Возвращает WidgetSize
```

<a id="sym-171321"></a>

## SGameplayTagWidget::OnFilterTextChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 344 · function

```
void SGameplayTagWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 344–349

```
346 Записывает в FilterString значение InFilterText.ToString()
348 Вызывает FilterTagTree()
```

<a id="sym-171322"></a>

## SGameplayTagWidget::FilterTagTree

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 351 · function

```
void SGameplayTagWidget::FilterTagTree()
```

AST · строки 351–383

```
353 Если (FilterString.IsEmpty())
355   Вызывает TagTreeWidget->SetTreeItemsSource(&TagItems)
357   Цикл — for (int32 iItem = 0; iItem < TagItems.Num(); ++iItem)
359     Вызывает SetDefaultTagNodeItemExpansion(TagItems[iItem])
362 Иначе
364   Вызывает FilteredTagItems.Empty()
366   Цикл — for (int32 iItem = 0; iItem < TagItems.Num(); ++iItem)
368     Если (FilterChildrenCheck(TagItems[iItem]))
370       Вызывает FilteredTagItems.Add(TagItems[iItem])
371       Вызывает SetTagNodeItemExpansion(TagItems[iItem], true)
373     Иначе
375       Вызывает SetTagNodeItemExpansion(TagItems[iItem], false)
379   Вызывает TagTreeWidget->SetTreeItemsSource(&FilteredTagItems)
382 Вызывает TagTreeWidget->RequestTreeRefresh()
```

<a id="sym-171323"></a>

## SGameplayTagWidget::FilterChildrenCheck

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 385 · function

```
bool SGameplayTagWidget::FilterChildrenCheck(TSharedPtr<FGameplayTagNode> InItem)
```

AST · строки 385–430

```
387 Если ( !InItem.IsValid() )
389   Возвращает false
392 Если (bRestrictedTags && !InItem->IsRestrictedGameplayTag())
394   Возвращает false
397 Объявляет — auto FilterChildrenCheck_r = ([this, InItem]() { TArray< TSharedPtr<FGameplayTagNode> > Children = InItem->GetChildTagNodes(); for( int32 iChild = 0; iChild < Children.Num(); ++iChild ) { if( FilterChildrenCheck( Children[iChild] ) ) { return true; } } return false; });
410 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
411 Объявляет — bool DelegateShouldHide = false;
412 Вызывает Manager.OnFilterGameplayTagChildren.Broadcast(RootFilterString, InItem, DelegateShouldHide)
413 Если (!DelegateShouldHide && Manager.OnFilterGameplayTag.IsBound())
415   Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(InItem->GetFirstSourceName());
416   Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, InItem, Source, PropertyHandle), DelegateShouldHide)
418 Если (DelegateShouldHide)
421   Возвращает FilterChildrenCheck_r()
424 Если ( InItem->GetCompleteTagString().Contains( FilterString ) || FilterString.IsEmpty() )
426   Возвращает true
429 Возвращает FilterChildrenCheck_r()
```

<a id="sym-171324"></a>

## SGameplayTagWidget::FilterChildrenCheck::__anon0893fb940302

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 398 · function

```
SGameplayTagWidget::FilterChildrenCheck::__anon0893fb940302()
```

Лямбда AST · строки 398–408

```
397 Захват лямбды — [this, InItem]
399 Объявляет — TArray< TSharedPtr<FGameplayTagNode> > Children = InItem->GetChildTagNodes();
400 Цикл — for( int32 iChild = 0; iChild < Children.Num(); ++iChild )
402   Если ( FilterChildrenCheck( Children[iChild] ) )
404     Возвращает true
407 Возвращает false
```

<a id="sym-171325"></a>

## SGameplayTagWidget::OnGenerateRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 432 · function

```
TSharedRef<ITableRow> SGameplayTagWidget::OnGenerateRow(TSharedPtr<FGameplayTagNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 432–566

```
434 Объявляет — FText TooltipText;
435 Если (InItem.IsValid())
437   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
439   Объявляет — FName TagName = InItem.Get()->GetCompleteTagName();
440   Объявляет — TSharedPtr<FGameplayTagNode> Node = Manager.FindTagNode(TagName);
442   Объявляет — FString TooltipString = TagName.ToString();
444   Если (Node.IsValid())
446     Объявляет — FName TagSource;
447     Если (Node->bIsExplicitTag)
449       Записывает в TagSource значение Node->GetFirstSourceName()
451     Иначе
453       Записывает в TagSource значение FName(TEXT("Implicit"))
455     Вызывает TooltipString.Appendf(TEXT(" (%s)"), *TagSource.ToString())
458     Если (!Node->DevComment.IsEmpty())
460       Вызывает TooltipString.Appendf(TEXT("\n\n%s"), *Node->DevComment)
464     Если (Node->bDescendantHasConflict)
466       Вызывает TooltipString.Append(TEXT("\n\nA tag that descends from this tag has a source conflict."))
469     Если (Node->bAncestorHasConflict)
471       Вызывает TooltipString.Append(TEXT("\n\nThis tag is descended from a tag that has a conflict. No operations can be performed on this tag until the conflict is resolved."))
474     Если (Node->bNodeHasConflict)
476       Вызывает TooltipString.Append(TEXT("\n\nThis tag comes from multiple sources. Tags may only have one source."))
480   Записывает в TooltipText значение FText::FromString(MoveTemp(TooltipString))
483 Возвращает SNew(STableRow< TSharedPtr<FGameplayTagNode> >, OwnerTable) .Style(FAppStyle::Get(), "GameplayTagTreeView") [ SNew( SHorizontalBox ) // Tag Selection (selection mode only) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SGameplayTagWidget::OnTagCheckStatusChanged, InItem) .IsChecked(this, &SGameplayTagWidget::IsTagChecked, InItem) .ToolTipText(TooltipText) .IsEnabled(this, &SGameplayTagWidget::CanSelectTags) .Visibility( GameplayTagUIMode == EGameplayTagUIMode::SelectionMode || GameplayTagUIMode == EGameplayTagUIMode::HybridMode ? EVisibility::Visible : EVisibility::Collapsed ) [ SNew(STextBlock) .Text(FText::FromName(InItem->GetSimpleTagName())) ] ] // Normal Tag Display (management mode only) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) [ SNew( STextBlock ) .ToolTip( FSlateApplication::Get().MakeToolTip(TooltipText) ) .Text(FText::FromName( InItem->GetSimpleTagName()) ) .ColorAndOpacity(this, &SGameplayTagWidget::GetTagTextColour, InItem) .Visibility( GameplayTagUIMode == EGameplayTagUIMode::ManagementMode ? EVisibility::Visible : EVisibility::Collapsed ) ] // Allows non-restricted children checkbox +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("AllowsChildren", "Does this restricted tag allow non-restricted children")) .OnCheckStateChanged(this, &SGameplayTagWidget::OnAllowChildrenTagCheckStatusChanged, InItem) .IsChecked(this, &SGameplayTagWidget::IsAllowChildrenTagChecked, InItem) .Visibility(this, &SGameplayTagWidget::DetermineAllowChildrenVisible, InItem) ] // Add Subtag +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew( SButton ) .ToolTipText( LOCTEXT("AddSubtag", "Add Subtag") ) .Visibility(this, &SGameplayTagWidget::DetermineAddNewSubTagWidgetVisibility, InItem) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked( this, &SGameplayTagWidget::OnAddSubtagClicked, InItem ) .DesiredSizeScale(FVector2D(0.75f, 0.75f)) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled( !bReadOnly ) .IsFocusable( false ) [ SNew( SImage ) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // More Actions Menu +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew( SComboButton ) .ToolTipText( LOCTEXT("MoreActions", "More Actions...") ) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .OnGetMenuContent(this, &SGameplayTagWidget::MakeTagActionsMenu, InItem) .CollapseMenuOnParentFocus(true) ] ]
```

<a id="sym-171326"></a>

## SGameplayTagWidget::OnGetChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 568 · function

```
void SGameplayTagWidget::OnGetChildren(TSharedPtr<FGameplayTagNode> InItem,TArray<TSharedPtr<FGameplayTagNode>> & OutChildren)
```

AST · строки 568–581

```
570 Объявляет — TArray< TSharedPtr<FGameplayTagNode> > FilteredChildren;
571 Объявляет — TArray< TSharedPtr<FGameplayTagNode> > Children = InItem->GetChildTagNodes();
573 Цикл — for( int32 iChild = 0; iChild < Children.Num(); ++iChild )
575   Если ( FilterChildrenCheck( Children[iChild] ) )
577     Вызывает FilteredChildren.Add( Children[iChild] )
580 Обновляет OutChildren операцией += с FilteredChildren
```

<a id="sym-171327"></a>

## SGameplayTagWidget::OnTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 583 · function

```
void SGameplayTagWidget::OnTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

AST · строки 583–593

```
585 Если (NewCheckState == ECheckBoxState::Checked)
587   Вызывает OnTagChecked(NodeChanged)
589 Иначе
589   Если (NewCheckState == ECheckBoxState::Unchecked)
591     Вызывает OnTagUnchecked(NodeChanged)
```

<a id="sym-171328"></a>

## SGameplayTagWidget::OnTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 595 · function

```
void SGameplayTagWidget::OnTagChecked(TSharedPtr<FGameplayTagNode> NodeChecked)
```

AST · строки 595–634

```
597 Объявляет — FScopedTransaction Transaction( LOCTEXT("GameplayTagWidget_AddTags", "Add Gameplay Tags") );
599 Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
601   Объявляет — TSharedPtr<FGameplayTagNode> CurNode(NodeChecked);
602   Объявляет — UObject* OwnerObj = TagContainers[ContainerIdx].TagContainerOwner.Get();
603   Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
605   Если (Container)
607     Объявляет — FGameplayTagContainer EditableContainer = *Container;
609     Объявляет — bool bRemoveParents = false;
611     Цикл с условием — while (CurNode.IsValid())
613       Объявляет — FGameplayTag GameplayTag = CurNode->GetCompleteTag();
615       Если (bRemoveParents == false)
617         Записывает в bRemoveParents значение true
618         Если (bMultiSelect == false)
620           Вызывает EditableContainer.Reset()
622         Вызывает EditableContainer.AddTag(GameplayTag)
624       Иначе
626         Вызывает EditableContainer.RemoveTag(GameplayTag)
629       Записывает в CurNode значение CurNode->GetParentTagNode()
631     Вызывает SetContainer(Container, &EditableContainer, OwnerObj)
```

<a id="sym-171329"></a>

## SGameplayTagWidget::OnTagUnchecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 636 · function

```
void SGameplayTagWidget::OnTagUnchecked(TSharedPtr<FGameplayTagNode> NodeUnchecked)
```

AST · строки 636–687

```
638 Объявляет — FScopedTransaction Transaction( LOCTEXT("GameplayTagWidget_RemoveTags", "Remove Gameplay Tags"));
639 Если (NodeUnchecked.IsValid())
641   Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
643   Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
645     Объявляет — UObject* OwnerObj = TagContainers[ContainerIdx].TagContainerOwner.Get();
646     Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
647     Объявляет — FGameplayTag GameplayTag = NodeUnchecked->GetCompleteTag();
649     Если (Container)
651       Объявляет — FGameplayTagContainer EditableContainer = *Container;
652       Вызывает EditableContainer.RemoveTag(GameplayTag)
654       Объявляет — TSharedPtr<FGameplayTagNode> ParentNode = NodeUnchecked->GetParentTagNode();
655       Если (ParentNode.IsValid())
658         Объявляет — bool bOtherSiblings = false;
659         Цикл — for (auto It = ParentNode->GetChildTagNodes().CreateConstIterator(); It; ++It)
661           Записывает в GameplayTag значение It->Get()->GetCompleteTag()
662           Если (EditableContainer.HasTagExact(GameplayTag))
664             Записывает в bOtherSiblings значение true
665             Выходит из ближайшего цикла или switch — break;
669         Если (!bOtherSiblings)
671           Записывает в GameplayTag значение ParentNode->GetCompleteTag()
672           Вызывает EditableContainer.AddTag(GameplayTag)
677       Перебор — for (const auto& ChildNode : NodeUnchecked->GetChildTagNodes())
679         Вызывает UncheckChildren(ChildNode, EditableContainer)
682       Вызывает SetContainer(Container, &EditableContainer, OwnerObj)
```

<a id="sym-171330"></a>

## SGameplayTagWidget::UncheckChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 689 · function

```
void SGameplayTagWidget::UncheckChildren(TSharedPtr<FGameplayTagNode> NodeUnchecked,FGameplayTagContainer & EditableContainer)
```

AST · строки 689–701

```
691 Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
693 Объявляет — FGameplayTag GameplayTag = NodeUnchecked->GetCompleteTag();
694 Вызывает EditableContainer.RemoveTag(GameplayTag)
697 Перебор — for (const auto& ChildNode : NodeUnchecked->GetChildTagNodes())
699   Вызывает UncheckChildren(ChildNode, EditableContainer)
```

<a id="sym-171331"></a>

## SGameplayTagWidget::IsTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 703 · function

```
ECheckBoxState SGameplayTagWidget::IsTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 703–742

```
705 Объявляет — int32 NumValidAssets = 0;
706 Объявляет — int32 NumAssetsTagIsAppliedTo = 0;
708 Если (Node.IsValid())
710   Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
712   Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
714     Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
715     Если (Container)
717       Операция — NumValidAssets++
718       Объявляет — FGameplayTag GameplayTag = Node->GetCompleteTag();
719       Если (GameplayTag.IsValid())
721         Если (Container->HasTag(GameplayTag))
723           Операция — ++NumAssetsTagIsAppliedTo
730 Если (NumAssetsTagIsAppliedTo == 0)
732   Возвращает ECheckBoxState::Unchecked
734 Иначе
734   Если (NumAssetsTagIsAppliedTo == NumValidAssets)
736     Возвращает ECheckBoxState::Checked
738   Иначе
740     Возвращает ECheckBoxState::Undetermined
```

<a id="sym-171332"></a>

## SGameplayTagWidget::IsExactTagInCollection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 744 · function

```
bool SGameplayTagWidget::IsExactTagInCollection(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 744–768

```
746 Если (Node.IsValid())
748   Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
750   Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
752     Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
753     Если (Container)
755       Объявляет — FGameplayTag GameplayTag = Node->GetCompleteTag();
756       Если (GameplayTag.IsValid())
758         Если (Container->HasTagExact(GameplayTag))
760           Возвращает true
767 Возвращает false
```

<a id="sym-171333"></a>

## SGameplayTagWidget::OnAllowChildrenTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 770 · function

```
void SGameplayTagWidget::OnAllowChildrenTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

AST · строки 770–785

```
772 Объявляет — IGameplayTagsEditorModule& TagsEditor = IGameplayTagsEditorModule::Get();
774 Если (TagsEditor.UpdateTagInINI(NodeChanged->GetCompleteTagString(), NodeChanged->DevComment, NodeChanged->bIsRestrictedTag, NewCheckState == ECheckBoxState::Checked))
776   Если (NewCheckState == ECheckBoxState::Checked)
778     Записывает в NodeChanged->bAllowNonRestrictedChildren значение true
780   Иначе
780     Если (NewCheckState == ECheckBoxState::Unchecked)
782       Записывает в NodeChanged->bAllowNonRestrictedChildren значение false
```

<a id="sym-171334"></a>

## SGameplayTagWidget::IsAllowChildrenTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 787 · function

```
ECheckBoxState SGameplayTagWidget::IsAllowChildrenTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 787–795

```
789 Если (Node->GetAllowNonRestrictedChildren())
791   Возвращает ECheckBoxState::Checked
794 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-171335"></a>

## SGameplayTagWidget::DetermineAllowChildrenVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 797 · function

```
EVisibility SGameplayTagWidget::DetermineAllowChildrenVisible(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 797–811

```
800 Если (Node->bNodeHasConflict || Node->bAncestorHasConflict)
802   Возвращает EVisibility::Hidden
805 Если (bRestrictedTags)
807   Возвращает EVisibility::Visible
810 Возвращает EVisibility::Collapsed
```

<a id="sym-171336"></a>

## SGameplayTagWidget::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 813 · function

```
FReply SGameplayTagWidget::OnClearAllClicked()
```

AST · строки 813–829

```
815 Объявляет — FScopedTransaction Transaction( LOCTEXT("GameplayTagWidget_RemoveAllTags", "Remove All Gameplay Tags") );
817 Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
819   Объявляет — UObject* OwnerObj = TagContainers[ContainerIdx].TagContainerOwner.Get();
820   Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
822   Если (Container)
824     Объявляет — FGameplayTagContainer EmptyContainer;
825     Вызывает SetContainer(Container, &EmptyContainer, OwnerObj)
828 Возвращает FReply::Handled()
```

<a id="sym-171337"></a>

## SGameplayTagWidget::GetTagTextColour

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 831 · function

```
FSlateColor SGameplayTagWidget::GetTagTextColour(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 831–854

```
833 Объявляет — static const FLinearColor DefaultTextColour = FLinearColor::White;
834 Объявляет — static const FLinearColor DescendantConflictTextColour = FLinearColor(1.f, 0.65f, 0.f);
835 Объявляет — static const FLinearColor NodeConflictTextColour = FLinearColor::Red;
836 Объявляет — static const FLinearColor AncestorConflictTextColour = FLinearColor(1.f, 1.f, 1.f, 0.5f);
838 Если (Node->bNodeHasConflict)
840   Возвращает NodeConflictTextColour
843 Если (Node->bDescendantHasConflict)
845   Возвращает DescendantConflictTextColour
848 Если (Node->bAncestorHasConflict)
850   Возвращает AncestorConflictTextColour
853 Возвращает DefaultTextColour
```

<a id="sym-171338"></a>

## SGameplayTagWidget::OnExpandAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 856 · function

```
FReply SGameplayTagWidget::OnExpandAllClicked()
```

AST · строки 856–860

```
858 Вызывает SetTagTreeItemExpansion(true)
859 Возвращает FReply::Handled()
```

<a id="sym-171339"></a>

## SGameplayTagWidget::OnCollapseAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 862 · function

```
FReply SGameplayTagWidget::OnCollapseAllClicked()
```

AST · строки 862–866

```
864 Вызывает SetTagTreeItemExpansion(false)
865 Возвращает FReply::Handled()
```

<a id="sym-171340"></a>

## SGameplayTagWidget::OnAddSubtagClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 868 · function

```
FReply SGameplayTagWidget::OnAddSubtagClicked(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 868–890

```
870 Если (!bReadOnly && InTagNode.IsValid())
872   Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
874   Объявляет — FString TagName = InTagNode->GetCompleteTagString();
875   Объявляет — FString TagComment;
876   Объявляет — FName TagSource;
877   Объявляет — bool bTagIsExplicit;
878   Объявляет — bool bTagIsRestricted;
879   Объявляет — bool bTagAllowsNonRestrictedChildren;
881   Вызывает Manager.GetTagEditorData(InTagNode->GetCompleteTagName(), TagComment, TagSource, bTagIsExplicit, bTagIsRestricted, bTagAllowsNonRestrictedChildren)
883   Если (AddNewTagWidget.IsValid())
885     Записывает в bAddTagSectionExpanded значение true
886     Вызывает AddNewTagWidget->AddSubtagFromParent(TagName, TagSource)
889 Возвращает FReply::Handled()
```

<a id="sym-171341"></a>

## SGameplayTagWidget::MakeTagActionsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 892 · function

```
TSharedRef<SWidget> SGameplayTagWidget::MakeTagActionsMenu(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 892–958

```
894 Объявляет — bool bShowManagement = ((GameplayTagUIMode == EGameplayTagUIMode::ManagementMode || GameplayTagUIMode == EGameplayTagUIMode::HybridMode) && !bReadOnly);
895 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
897 Если (!Manager.ShouldImportTagsFromINI())
899   Записывает в bShowManagement значение false
903 Если (!bRestrictedTags && InTagNode->IsRestrictedGameplayTag())
905   Записывает в bShowManagement значение false
909 Если (!InTagNode->GetFirstSourceName().ToString().EndsWith(TEXT(".ini")))
911   Записывает в bShowManagement значение false
916 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ false, nullptr);
919 Если (bShowManagement)
921   Объявляет — FExecuteAction RenameAction = FExecuteAction::CreateSP(this, &SGameplayTagWidget::OnRenameTag, InTagNode);
923   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagWidget_RenameTag", "Rename"), LOCTEXT("GameplayTagWidget_RenameTagTooltip", "Rename this tag"), FSlateIcon(), FUIAction(RenameAction))
927 Если (bShowManagement)
929   Объявляет — FExecuteAction DeleteAction = FExecuteAction::CreateSP(this, &SGameplayTagWidget::OnDeleteTag, InTagNode);
931   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagWidget_DeleteTag", "Delete"), LOCTEXT("GameplayTagWidget_DeleteTagTooltip", "Delete this tag"), FSlateIcon(), FUIAction(DeleteAction))
935 Если (TagContainers.Num() > 0 && !bForceHideAddNewTag)
938   Если (IsExactTagInCollection(InTagNode))
940     Объявляет — FExecuteAction RemoveAction = FExecuteAction::CreateSP(this, &SGameplayTagWidget::OnRemoveTag, InTagNode);
941     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagWidget_RemoveTag", "Remove Exact Tag"), LOCTEXT("GameplayTagWidget_RemoveTagTooltip", "Remove this exact tag, Parent and Child Tags will not be effected."), FSlateIcon(), FUIAction(RemoveAction))
943   Иначе
945     Объявляет — FExecuteAction AddAction = FExecuteAction::CreateSP(this, &SGameplayTagWidget::OnAddTag, InTagNode);
946     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagWidget_AddTag", "Add Exact Tag"), LOCTEXT("GameplayTagWidget_AddTagTooltip", "Add this exact tag, Parent and Child Child Tags will not be effected."), FSlateIcon(), FUIAction(AddAction))
951 Если (FEditorDelegates::OnOpenReferenceViewer.IsBound())
953   Объявляет — FExecuteAction SearchForReferencesAction = FExecuteAction::CreateSP(this, &SGameplayTagWidget::OnSearchForReferences, InTagNode);
954   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameplayTagWidget_SearchForReferences", "Search For References"), LOCTEXT("GameplayTagWidget_SearchForReferencesTooltip", "Find references for this tag"), FSlateIcon(), FUIAction(SearchForReferencesAction))
957 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-171342"></a>

## SGameplayTagWidget::OnRenameTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 960 · function

```
void SGameplayTagWidget::OnRenameTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 960–966

```
962 Если (InTagNode.IsValid())
964   Вызывает OpenRenameGameplayTagDialog( InTagNode )
```

<a id="sym-171343"></a>

## SGameplayTagWidget::OnDeleteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 968 · function

```
void SGameplayTagWidget::OnDeleteTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 968–992

```
970 Если (InTagNode.IsValid())
972   Объявляет — IGameplayTagsEditorModule& TagsEditor = IGameplayTagsEditorModule::Get();
974   Объявляет — bool TagRemoved = false;
976   Если (GameplayTagUIMode == EGameplayTagUIMode::HybridMode)
978     Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
980       Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
981       Обновляет TagRemoved операцией |= с Container->RemoveTag(InTagNode->GetCompleteTag())
985   Объявляет — const bool bDeleted = TagsEditor.DeleteTagFromINI(InTagNode);
987   Если (bDeleted || TagRemoved)
989     Вызывает OnTagChanged.ExecuteIfBound()
```

<a id="sym-171344"></a>

## SGameplayTagWidget::OnAddTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 994 · function

```
void SGameplayTagWidget::OnAddTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 994–1006

```
996 Если (InTagNode.IsValid())
998   Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
1000     Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
1001     Вызывает Container->AddTag(InTagNode->GetCompleteTag())
1004   Вызывает OnTagChanged.ExecuteIfBound()
```

<a id="sym-171345"></a>

## SGameplayTagWidget::OnRemoveTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1008 · function

```
void SGameplayTagWidget::OnRemoveTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 1008–1020

```
1010 Если (InTagNode.IsValid())
1012   Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
1014     Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
1015     Вызывает Container->RemoveTag(InTagNode->GetCompleteTag())
1018   Вызывает OnTagChanged.ExecuteIfBound()
```

<a id="sym-171346"></a>

## SGameplayTagWidget::OnSearchForReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1022 · function

```
void SGameplayTagWidget::OnSearchForReferences(TSharedPtr<FGameplayTagNode> InTagNode)
```

AST · строки 1022–1030

```
1024 Если (InTagNode.IsValid())
1026   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
1027   Вызывает AssetIdentifiers.Add(FAssetIdentifier(FGameplayTag::StaticStruct(), InTagNode->GetCompleteTagName()))
1028   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-171347"></a>

## SGameplayTagWidget::SetTagTreeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1032 · function

```
void SGameplayTagWidget::SetTagTreeItemExpansion(bool bExpand)
```

AST · строки 1032–1041

```
1034 Объявляет — TArray< TSharedPtr<FGameplayTagNode> > TagArray;
1035 Вызывает GetFilteredGameplayRootTags(TEXT(""), TagArray)
1036 Цикл — for (int32 TagIdx = 0; TagIdx < TagArray.Num(); ++TagIdx)
1038   Вызывает SetTagNodeItemExpansion(TagArray[TagIdx], bExpand)
```

<a id="sym-171348"></a>

## SGameplayTagWidget::SetTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1043 · function

```
void SGameplayTagWidget::SetTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node,bool bExpand)
```

AST · строки 1043–1055

```
1045 Если (Node.IsValid() && TagTreeWidget.IsValid())
1047   Вызывает TagTreeWidget->SetItemExpansion(Node, bExpand)
1049   Объявляет — const TArray< TSharedPtr<FGameplayTagNode> >& ChildTags = Node->GetChildTagNodes();
1050   Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
1052     Вызывает SetTagNodeItemExpansion(ChildTags[ChildIdx], bExpand)
```

<a id="sym-171349"></a>

## SGameplayTagWidget::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1057 · function

```
void SGameplayTagWidget::LoadSettings()
```

AST · строки 1057–1067

```
1059 Вызывает MigrateSettings()
1061 Объявляет — TArray< TSharedPtr<FGameplayTagNode> > TagArray;
1062 Вызывает GetFilteredGameplayRootTags(TEXT(""), TagArray)
1063 Цикл — for (int32 TagIdx = 0; TagIdx < TagArray.Num(); ++TagIdx)
1065   Вызывает LoadTagNodeItemExpansion(TagArray[TagIdx] )
```

<a id="sym-171350"></a>

## SGameplayTagWidget::GetGameplayTagsEditorStateIni

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1069 · function

```
const FString & SGameplayTagWidget::GetGameplayTagsEditorStateIni()
```

Границы Ctags · строки 1069–1079

```
1071 Объявляет — static FString Filename;
1073 Если (Filename.Len() == 0)
1075   Записывает в Filename значение FConfigCacheIni::NormalizeConfigIniPath(FString::Printf(TEXT("%s%s/GameplayTagsEditorState.ini"), *FPaths::GeneratedConfigDir(), ANSI_TO_TCHAR(FPlatformProperties::PlatformName())))
1078 Возвращает Filename
```

<a id="sym-171351"></a>

## SGameplayTagWidget::MigrateSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1081 · function

```
void SGameplayTagWidget::MigrateSettings()
```

AST · строки 1081–1099

```
1083 Если (const FConfigSection* EditorPerProjectIniSection = GConfig->GetSection(*SettingsIniSection, /*Force=*/false, GEditorPerProjectIni))
1085   Если (EditorPerProjectIniSection->Num() > 0)
1087     Объявляет — const FString& DestFilename = GetGameplayTagsEditorStateIni();
1088     Перебор — for (const auto& It : *EditorPerProjectIniSection)
1090       Вызывает GConfig->AddUniqueToSection(*SettingsIniSection, It.Key, It.Value.GetSavedValue(), DestFilename)
1093     Вызывает GConfig->Flush(false, DestFilename)
1096   Вызывает GConfig->EmptySection(*SettingsIniSection, GEditorPerProjectIni)
1097   Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-171352"></a>

## SGameplayTagWidget::SetDefaultTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1101 · function

```
void SGameplayTagWidget::SetDefaultTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

AST · строки 1101–1119

```
1103 Если ( Node.IsValid() && TagTreeWidget.IsValid() )
1105   Объявляет — bool bExpanded = false;
1107   Если ( IsTagChecked(Node) == ECheckBoxState::Checked )
1109     Записывает в bExpanded значение true
1111   Вызывает TagTreeWidget->SetItemExpansion(Node, bExpanded)
1113   Объявляет — const TArray< TSharedPtr<FGameplayTagNode> >& ChildTags = Node->GetChildTagNodes();
1114   Цикл — for ( int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx )
1116     Вызывает SetDefaultTagNodeItemExpansion(ChildTags[ChildIdx])
```

<a id="sym-171353"></a>

## SGameplayTagWidget::LoadTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1121 · function

```
void SGameplayTagWidget::LoadTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

AST · строки 1121–1142

```
1123 Если (Node.IsValid() && TagTreeWidget.IsValid())
1125   Объявляет — bool bExpanded = false;
1127   Если ( GConfig->GetBool(*SettingsIniSection, *(TagContainerName + Node->GetCompleteTagString() + TEXT(".Expanded")), bExpanded, GetGameplayTagsEditorStateIni()) )
1129     Вызывает TagTreeWidget->SetItemExpansion( Node, bExpanded )
1131   Иначе
1131     Если ( IsTagChecked( Node ) == ECheckBoxState::Checked )
1133       Вызывает TagTreeWidget->SetItemExpansion( Node, true )
1136   Объявляет — const TArray< TSharedPtr<FGameplayTagNode> >& ChildTags = Node->GetChildTagNodes();
1137   Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
1139     Вызывает LoadTagNodeItemExpansion(ChildTags[ChildIdx])
```

<a id="sym-171354"></a>

## SGameplayTagWidget::OnExpansionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1144 · function

```
void SGameplayTagWidget::OnExpansionChanged(TSharedPtr<FGameplayTagNode> InItem,bool bIsExpanded)
```

AST · строки 1144–1148

```
1147 Вызывает GConfig->SetBool(*SettingsIniSection, *(TagContainerName + InItem->GetCompleteTagString() + TEXT(".Expanded")), bIsExpanded, GetGameplayTagsEditorStateIni())
```

<a id="sym-171355"></a>

## SGameplayTagWidget::SetContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1150 · function

```
void SGameplayTagWidget::SetContainer(FGameplayTagContainer * OriginalContainer,FGameplayTagContainer * EditedContainer,UObject * OwnerObj)
```

AST · строки 1150–1185

```
1152 Если (PropertyHandle.IsValid() && bMultiSelect)
1155   Вызывает PropertyHandle->SetValueFromFormattedString(EditedContainer->ToString())
1157 Иначе
1157   Если (PropertyHandle.IsValid() && !bMultiSelect)
1160     Объявляет — FString FormattedString = TEXT("(TagName=\"");
1161     Обновляет FormattedString операцией += с EditedContainer->First().GetTagName().ToString()
1162     Обновляет FormattedString операцией += с TEXT("\")")
1163     Вызывает PropertyHandle->SetValueFromFormattedString(FormattedString)
1165   Иначе
1168     Если (OwnerObj)
1170       Вызывает OwnerObj->PreEditChange(PropertyHandle.IsValid() ? PropertyHandle->GetProperty() : nullptr)
1173     Записывает в *OriginalContainer значение *EditedContainer
1175     Если (OwnerObj)
1177       Вызывает OwnerObj->PostEditChange()
1181 Если (!PropertyHandle.IsValid())
1183   Вызывает OnTagChanged.ExecuteIfBound()
```

<a id="sym-171356"></a>

## SGameplayTagWidget::OnGameplayTagAdded

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1187 · function

```
void SGameplayTagWidget::OnGameplayTagAdded(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

AST · строки 1187–1208

```
1189 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1191 Вызывает RefreshTags()
1192 Вызывает TagTreeWidget->RequestTreeRefresh()
1194 Если (GameplayTagUIMode == EGameplayTagUIMode::SelectionMode)
1196   Объявляет — TSharedPtr<FGameplayTagNode> TagNode = Manager.FindTagNode(FName(*TagName));
1197   Если (TagNode.IsValid())
1199     Вызывает OnTagChecked(TagNode)
1203   Вызывает SearchTagBox->SetText(FText::FromString(TagName))
1206   Записывает в bAddTagSectionExpanded значение false
```

<a id="sym-171357"></a>

## SGameplayTagWidget::RefreshTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1210 · function

```
void SGameplayTagWidget::RefreshTags()
```

AST · строки 1210–1242

```
1212 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1213 Вызывает GetFilteredGameplayRootTags(RootFilterString, TagItems)
1215 Если (bRestrictedTags)
1218   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
1220     Если (!TagItems[Idx]->IsRestrictedGameplayTag())
1222       Вызывает TagItems.RemoveAtSwap(Idx)
1227 Если (Manager.OnFilterGameplayTag.IsBound())
1229   Цикл — for (int32 Idx = TagItems.Num() - 1; Idx >= 0; --Idx)
1231     Объявляет — bool DelegateShouldHide = false;
1232     Объявляет — FGameplayTagSource* Source = Manager.FindTagSource(TagItems[Idx]->GetFirstSourceName());
1233     Вызывает Manager.OnFilterGameplayTag.Broadcast(UGameplayTagsManager::FFilterGameplayTagContext(RootFilterString, TagItems[Idx], Source, PropertyHandle), DelegateShouldHide)
1234     Если (DelegateShouldHide)
1236       Вызывает TagItems.RemoveAtSwap(Idx)
1241 Вызывает FilterTagTree()
```

<a id="sym-171358"></a>

## SGameplayTagWidget::DetermineExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1244 · function

```
EVisibility SGameplayTagWidget::DetermineExpandableUIVisibility() const
```

AST · строки 1244–1255

```
1246 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1248 Если ( !Manager.ShouldImportTagsFromINI() || (bForceHideAddNewTag && bForceHideAddNewTagSource))
1251   Возвращает EVisibility::Collapsed
1254 Возвращает EVisibility::Visible
```

<a id="sym-171359"></a>

## SGameplayTagWidget::DetermineAddNewSourceExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1257 · function

```
EVisibility SGameplayTagWidget::DetermineAddNewSourceExpandableUIVisibility() const
```

AST · строки 1257–1265

```
1259 Если (bRestrictedTags || bForceHideAddNewTagSource)
1261   Возвращает EVisibility::Collapsed
1264 Возвращает DetermineExpandableUIVisibility()
```

<a id="sym-171360"></a>

## SGameplayTagWidget::DetermineAddNewTagWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1267 · function

```
EVisibility SGameplayTagWidget::DetermineAddNewTagWidgetVisibility() const
```

AST · строки 1267–1278

```
1269 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1271 Если ( !Manager.ShouldImportTagsFromINI() || !bAddTagSectionExpanded || bRestrictedTags || bForceHideAddNewTag )
1274   Возвращает EVisibility::Collapsed
1277 Возвращает EVisibility::Visible
```

<a id="sym-171361"></a>

## SGameplayTagWidget::DetermineAddNewSourceWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1280 · function

```
EVisibility SGameplayTagWidget::DetermineAddNewSourceWidgetVisibility() const
```

AST · строки 1280–1291

```
1282 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1284 Если (!Manager.ShouldImportTagsFromINI() || !bAddSourceSectionExpanded || bRestrictedTags || bForceHideAddNewTagSource )
1287   Возвращает EVisibility::Collapsed
1290 Возвращает EVisibility::Visible
```

<a id="sym-171362"></a>

## SGameplayTagWidget::DetermineTagTreeControlsVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1293 · function

```
EVisibility SGameplayTagWidget::DetermineTagTreeControlsVisibility() const
```

AST · строки 1293–1301

```
1295 Если (bForceHideTagTreeControls)
1297   Возвращает EVisibility::Collapsed
1300 Возвращает EVisibility::Visible
```

<a id="sym-171363"></a>

## SGameplayTagWidget::DetermineAddNewSubTagWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1303 · function

```
EVisibility SGameplayTagWidget::DetermineAddNewSubTagWidgetVisibility(TSharedPtr<FGameplayTagNode> Node) const
```

AST · строки 1303–1324

```
1305 Объявляет — EVisibility LocalVisibility = DetermineExpandableUIVisibility();
1306 Если (LocalVisibility != EVisibility::Visible)
1308   Возвращает LocalVisibility
1312 Если (Node->bNodeHasConflict || Node->bAncestorHasConflict)
1314   Возвращает EVisibility::Hidden
1318 Если (Node->GetAllowNonRestrictedChildren() || bRestrictedTags)
1320   Возвращает EVisibility::Visible
1323 Возвращает EVisibility::Hidden
```

<a id="sym-171364"></a>

## SGameplayTagWidget::DetermineClearSelectionVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1326 · function

```
EVisibility SGameplayTagWidget::DetermineClearSelectionVisibility() const
```

AST · строки 1326–1329

```
1328 Возвращает CanSelectTags() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-171365"></a>

## SGameplayTagWidget::CanSelectTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1331 · function

```
bool SGameplayTagWidget::CanSelectTags() const
```

AST · строки 1331–1334

```
1333 Возвращает !bReadOnly && (GameplayTagUIMode == EGameplayTagUIMode::SelectionMode || GameplayTagUIMode == EGameplayTagUIMode::HybridMode)
```

<a id="sym-171366"></a>

## SGameplayTagWidget::IsAddingNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1336 · function

```
bool SGameplayTagWidget::IsAddingNewTag() const
```

AST · строки 1336–1339

```
1338 Возвращает AddNewTagWidget.IsValid() && AddNewTagWidget->IsAddingNewTag()
```

<a id="sym-171367"></a>

## SGameplayTagWidget::GetAddTagSectionExpansionState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1341 · function

```
ECheckBoxState SGameplayTagWidget::GetAddTagSectionExpansionState() const
```

Выбирает возвращаемое выражение по условию bAddTagSectionExpanded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1341–1344

```
1343 Возвращает bAddTagSectionExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-171368"></a>

## SGameplayTagWidget::OnAddTagSectionExpansionStateChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1346 · function

```
void SGameplayTagWidget::OnAddTagSectionExpansionStateChanged(ECheckBoxState NewState)
```

AST · строки 1346–1349

```
1348 Записывает в bAddTagSectionExpanded значение NewState == ECheckBoxState::Checked
```

<a id="sym-171369"></a>

## SGameplayTagWidget::GetAddSourceSectionExpansionState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1351 · function

```
ECheckBoxState SGameplayTagWidget::GetAddSourceSectionExpansionState() const
```

Выбирает возвращаемое выражение по условию bAddSourceSectionExpanded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1351–1354

```
1353 Возвращает bAddSourceSectionExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-171370"></a>

## SGameplayTagWidget::OnAddSourceSectionExpansionStateChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1356 · function

```
void SGameplayTagWidget::OnAddSourceSectionExpansionStateChanged(ECheckBoxState NewState)
```

AST · строки 1356–1359

```
1358 Записывает в bAddSourceSectionExpanded значение NewState == ECheckBoxState::Checked
```

<a id="sym-171371"></a>

## SGameplayTagWidget::RefreshOnNextTick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1361 · function

```
void SGameplayTagWidget::RefreshOnNextTick()
```

Выполняет присваивание bDelayRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1361–1364

```
1363 Записывает в bDelayRefresh значение true
```

<a id="sym-171372"></a>

## SGameplayTagWidget::OnGameplayTagRenamed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1366 · function

```
void SGameplayTagWidget::OnGameplayTagRenamed(FString OldTagName,FString NewTagName)
```

Передаёт управление OnTagChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1366–1369

```
1368 Вызывает OnTagChanged.ExecuteIfBound()
```

<a id="sym-171373"></a>

## SGameplayTagWidget::OpenRenameGameplayTagDialog

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1371 · function

```
void SGameplayTagWidget::OpenRenameGameplayTagDialog(TSharedPtr<FGameplayTagNode> GameplayTagNode) const
```

AST · строки 1371–1400

```
1373 Объявляет — TSharedRef<SWindow> RenameTagWindow = SNew(SWindow) .Title(LOCTEXT("RenameTagWindowTitle", "Rename Gameplay Tag")) .ClientSize(FVector2D(320.0f, 110.0f)) .SizingRule(ESizingRule::FixedSize) .SupportsMaximize(false) .SupportsMinimize(false);
1381 Объявляет — TSharedRef<SRenameGameplayTagDialog> RenameTagDialog = SNew(SRenameGameplayTagDialog) .GameplayTagNode(GameplayTagNode) .OnGameplayTagRenamed(const_cast<SGameplayTagWidget*>(this), &SGameplayTagWidget::OnGameplayTagRenamed);
1386 Вызывает RenameTagWindow->SetContent(RenameTagDialog)
1388 Объявляет — const TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1390 Если (CurrentWindow->IsRegularWindow())
1392   Вызывает FSlateApplication::Get().AddModalWindow(RenameTagWindow, CurrentWindow)
1394 Иначе
1397   Объявляет — const IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
1398   Вызывает FSlateApplication::Get().AddModalWindow(RenameTagWindow, MainFrame.GetParentWindow())
```

<a id="sym-171374"></a>

## SGameplayTagWidget::GetWidgetToFocusOnOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1402 · function

```
TSharedPtr<SWidget> SGameplayTagWidget::GetWidgetToFocusOnOpen()
```

AST · строки 1402–1405

```
1404 Возвращает SearchTagBox
```

<a id="sym-171375"></a>

## SGameplayTagWidget::VerifyAssetTagValidity

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1407 · function

```
void SGameplayTagWidget::VerifyAssetTagValidity()
```

AST · строки 1407–1453

```
1409 Объявляет — UGameplayTagsManager& TagsManager = UGameplayTagsManager::Get();
1412 Цикл — for (int32 ContainerIdx = 0; ContainerIdx < TagContainers.Num(); ++ContainerIdx)
1414   Объявляет — UObject* OwnerObj = TagContainers[ContainerIdx].TagContainerOwner.Get();
1415   Объявляет — FGameplayTagContainer* Container = TagContainers[ContainerIdx].TagContainer;
1417   Если (Container)
1419     Объявляет — FGameplayTagContainer EditableContainer = *Container;
1422     Объявляет — TSet<FGameplayTag> InvalidTags;
1424     Цикл — for (auto It = Container->CreateConstIterator(); It; ++It)
1426       Объявляет — FGameplayTag TagToCheck = *It;
1428       Если (!UGameplayTagsManager::Get().RequestGameplayTag(TagToCheck.GetTagName(), false).IsValid())
1430         Вызывает InvalidTags.Add(*It)
1434     Если (InvalidTags.Num() > 0)
1436       Объявляет — FString InvalidTagNames;
1438       Цикл — for (auto InvalidIter = InvalidTags.CreateConstIterator(); InvalidIter; ++InvalidIter)
1440         Вызывает EditableContainer.RemoveTag(*InvalidIter)
1441         Обновляет InvalidTagNames операцией += с InvalidIter->ToString() + TEXT("\n")
1443       Вызывает SetContainer(Container, &EditableContainer, OwnerObj)
1445       Объявляет — FFormatNamedArguments Arguments;
1446       Вызывает Arguments.Add(TEXT("Objects"), FText::FromString(InvalidTagNames))
1447       Объявляет — FText DialogText = FText::Format(LOCTEXT("GameplayTagWidget_InvalidTags", "Invalid Tags that have been removed: \n\n{Objects}"), Arguments);
1448       Объявляет — FText DialogTitle = LOCTEXT("GameplayTagWidget_Warning", "Warning");
1449       Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogText, DialogTitle)
```

<a id="sym-171376"></a>

## SGameplayTagWidget::GetFilteredGameplayRootTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGameplayTagWidget.cpp, строка 1455 · function

```
void SGameplayTagWidget::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutNodes) const
```

AST · строки 1455–1476

```
1457 Вызывает OutNodes.Empty()
1458 Объявляет — const UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
1460 Если (TagFilter.IsBound())
1462   Объявляет — TArray<TSharedPtr<FGameplayTagNode>> UnfilteredItems;
1463   Вызывает Manager.GetFilteredGameplayRootTags(InFilterString, UnfilteredItems)
1464   Перебор — for (const TSharedPtr<FGameplayTagNode>& Node : UnfilteredItems)
1466     Если (TagFilter.Execute(Node) == ETagFilterResult::IncludeTag)
1468       Вызывает OutNodes.Add(Node)
1472 Иначе
1474   Вызывает Manager.GetFilteredGameplayRootTags(InFilterString, OutNodes)
```

<a id="sym-171377"></a>

## SGraphNode_MultiCompareGameplayTag::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 15 · function

```
void SGraphNode_MultiCompareGameplayTag::Construct(const FArguments & InArgs,UGameplayTagsK2Node_MultiCompareBase * InNode)
```

AST · строки 15–23

```
17 Записывает в GraphNode значение InNode
19 Вызывает SetCursor(EMouseCursor::CardinalCross)
21 Вызывает UpdateGraphNode()
22 Вызывает CreateOutputSideRemoveButton(RightNodeBox)
```

<a id="sym-171378"></a>

## SGraphNode_MultiCompareGameplayTag::CreateOutputSideRemoveButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 25 · function

```
void SGraphNode_MultiCompareGameplayTag::CreateOutputSideRemoveButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 25–72

```
27 Объявляет — TSharedPtr<SWidget> ButtonContent;
28 Операция — SAssignNew(ButtonContent, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(NSLOCTEXT("CompareNode", "CompareNodeRemovePinButton", "Remove Case")) .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(7, 0, 0, 0) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Minus"))) ]
46 Объявляет — TSharedPtr<SToolTip> Tooltip;
47 Записывает в Tooltip значение IDocumentation::Get()->CreateToolTip(NSLOCTEXT("CompareNode", "CompareNodeRemoveCaseButton_Tooltip", "Remove last case pins"), NULL, GraphNode->GetDocumentationLink(), FString())
49 Объявляет — TSharedRef<SButton> RemovePinButton = SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SGraphNode_MultiCompareGameplayTag::OnRemovePin) .ToolTipText(NSLOCTEXT("CompareNode", "CompareNodeRemovePinButton_Tooltip", "Remove last pin")) .ToolTip(Tooltip) .Visibility(this, &SGraphNode_MultiCompareGameplayTag::IsRemovePinButtonVisible) [ ButtonContent.ToSharedRef() ];
60 Вызывает RemovePinButton->SetCursor(EMouseCursor::Hand)
62 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
63 Обновляет AddPinPadding.Top операцией += с 6.0f
65 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ RemovePinButton ]
```

<a id="sym-171379"></a>

## SGraphNode_MultiCompareGameplayTag::CreateOutputSideAddButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 74 · function

```
void SGraphNode_MultiCompareGameplayTag::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 74–90

```
76 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("CompareNode", "CompareNodeAddPinButton", "Add Case"), NSLOCTEXT("CompareNode", "CompareNodeAddPinButton_Tooltip", "Add new case pins"));
80 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
81 Обновляет AddPinPadding.Top операцией += с 6.0f
83 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-171380"></a>

## SGraphNode_MultiCompareGameplayTag::IsRemovePinButtonVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 92 · function

```
EVisibility SGraphNode_MultiCompareGameplayTag::IsRemovePinButtonVisible() const
```

AST · строки 92–100

```
94 Объявляет — UGameplayTagsK2Node_MultiCompareBase* CompareNode = CastChecked<UGameplayTagsK2Node_MultiCompareBase>(GraphNode);
95 Если (CompareNode && CompareNode->NumberOfPins > 1)
97   Возвращает EVisibility::Visible
99 Возвращает EVisibility::Collapsed
```

<a id="sym-171381"></a>

## SGraphNode_MultiCompareGameplayTag::IsAddPinButtonVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 102 · function

```
EVisibility SGraphNode_MultiCompareGameplayTag::IsAddPinButtonVisible() const
```

AST · строки 102–109

```
104 Если (GraphNode->IsA<UGameplayTagsK2Node_MultiCompareBase>())
106   Возвращает SGraphNode::IsAddPinButtonVisible()
108 Возвращает EVisibility::Collapsed
```

<a id="sym-171382"></a>

## SGraphNode_MultiCompareGameplayTag::OnRemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 111 · function

```
FReply SGraphNode_MultiCompareGameplayTag::OnRemovePin()
```

AST · строки 111–126

```
113 Объявляет — UGameplayTagsK2Node_MultiCompareBase* CompareNode = CastChecked<UGameplayTagsK2Node_MultiCompareBase>(GraphNode);
115 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("CompareNode", "AddExecutionPin", "Add Execution Pin"));
116 Вызывает CompareNode->Modify()
118 Вызывает CompareNode->RemovePin()
119 Вызывает CompareNode->ReconstructNode()
120 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(CompareNode->GetBlueprint())
122 Вызывает UpdateGraphNode()
123 Вызывает GraphNode->GetGraph()->NotifyNodeChanged(GraphNode)
125 Возвращает FReply::Handled()
```

<a id="sym-171383"></a>

## SGraphNode_MultiCompareGameplayTag::OnAddPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.cpp, строка 128 · function

```
FReply SGraphNode_MultiCompareGameplayTag::OnAddPin()
```

AST · строки 128–143

```
130 Объявляет — UGameplayTagsK2Node_MultiCompareBase* CompareNode = CastChecked<UGameplayTagsK2Node_MultiCompareBase>(GraphNode);
132 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("CompareNode", "AddExecutionPin", "Add Execution Pin"));
133 Вызывает CompareNode->Modify()
135 Вызывает CompareNode->AddPin()
136 Вызывает CompareNode->ReconstructNode()
137 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(CompareNode->GetBlueprint())
139 Вызывает UpdateGraphNode()
140 Вызывает GraphNode->GetGraph()->NotifyNodeChanged(GraphNode)
142 Возвращает FReply::Handled()
```

<a id="sym-171384"></a>

## SGraphNode_MultiCompareGameplayTag::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 12 · function

```
SGraphNode_MultiCompareGameplayTag::SLATE_BEGIN_ARGS(SGraphNode_MultiCompareGameplayTag)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-171385"></a>

## SGraphNode_MultiCompareGameplayTag::SLATE_END_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 13 · prototype

```
SGraphNode_MultiCompareGameplayTag::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171386"></a>

## SGraphNode_MultiCompareGameplayTag::CreateOutputSideAddButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 20 · prototype

```
void SGraphNode_MultiCompareGameplayTag::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0172.md#sym-171379)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-171387"></a>

## SGraphNode_MultiCompareGameplayTag::CreateOutputSideRemoveButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 21 · prototype

```
void SGraphNode_MultiCompareGameplayTag::CreateOutputSideRemoveButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0172.md#sym-171378)

<a id="sym-171388"></a>

## SGraphNode_MultiCompareGameplayTag::IsAddPinButtonVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 22 · prototype

```
EVisibility SGraphNode_MultiCompareGameplayTag::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171381)

<a id="sym-171389"></a>

## SGraphNode_MultiCompareGameplayTag::OnAddPin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 23 · prototype

```
FReply SGraphNode_MultiCompareGameplayTag::OnAddPin()
```

[Разбор связанной реализации](symbols-0172.md#sym-171383)

<a id="sym-171390"></a>

## SGraphNode_MultiCompareGameplayTag::IsRemovePinButtonVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 26 · prototype

```
EVisibility SGraphNode_MultiCompareGameplayTag::IsRemovePinButtonVisible() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171380)

<a id="sym-171391"></a>

## SGraphNode_MultiCompareGameplayTag::OnRemovePin

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SGraphNode_MultiCompareGameplayTag.h, строка 27 · prototype

```
FReply SGraphNode_MultiCompareGameplayTag::OnRemovePin()
```

[Разбор связанной реализации](symbols-0172.md#sym-171382)

<a id="sym-171392"></a>

## SRenameGameplayTagDialog::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 16 · function

```
void SRenameGameplayTagDialog::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 16–112

```
18 Вызывает check(InArgs._GameplayTagNode.IsValid())
20 Записывает в GameplayTagNode значение InArgs._GameplayTagNode
21 Записывает в OnGameplayTagRenamed значение InArgs._OnGameplayTagRenamed
23 Операция — ChildSlot [ SNew(SBox) .Padding(InArgs._Padding) [ SNew(SGridPanel) .FillColumn(1, 1.0) // Current name display + SGridPanel::Slot(0, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("CurrentTag", "Current Tag:")) ] + SGridPanel::Slot(1, 0) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromName(GameplayTagNode->GetCompleteTag().GetTagName())) ] // New name controls + SGridPanel::Slot(0, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock ) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("NewTag", "New Tag:")) ] + SGridPanel::Slot(1, 1) .Padding(2) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(NewTagNameTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromName(GameplayTagNode->GetSimpleTagName())) .OnTextCommitted(this, &SRenameGameplayTagDialog::OnRenameTextCommitted) ] // Dialog controls + SGridPanel::Slot(0, 2) .ColumnSpan(2) .HAlign(HAlign_Right) .Padding(FMargin(0, 16)) [ SNew(SHorizontalBox) // Rename +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 8.0f, 0) [ SNew(SButton) .IsFocusable(false) .IsEnabled(this, &SRenameGameplayTagDialog::IsRenameEnabled) .OnClicked(this, &SRenameGameplayTagDialog::OnRenameClicked) [ SNew(STextBlock) .Text(LOCTEXT("RenameTagButtonText", "Rename")) ] ] // Cancel +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsFocusable(false) .OnClicked(this, & SRenameGameplayTagDialog::OnCancelClicked) [ SNew(STextBlock) .Text(LOCTEXT("CancelRenameButtonText", "Cancel")) ] ] ] ] ]
```

<a id="sym-171393"></a>

## SRenameGameplayTagDialog::IsRenameEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 114 · function

```
bool SRenameGameplayTagDialog::IsRenameEnabled() const
```

AST · строки 114–124

```
116 Объявляет — FString CurrentTagText;
118 Если (NewTagNameTextBox.IsValid())
120   Записывает в CurrentTagText значение NewTagNameTextBox->GetText().ToString()
123 Возвращает !CurrentTagText.IsEmpty() && CurrentTagText != GameplayTagNode->GetCompleteTag().GetTagName().ToString()
```

<a id="sym-171394"></a>

## SRenameGameplayTagDialog::RenameAndClose

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 126 · function

```
void SRenameGameplayTagDialog::RenameAndClose()
```

AST · строки 126–139

```
128 Объявляет — IGameplayTagsEditorModule& Module = IGameplayTagsEditorModule::Get();
130 Объявляет — const FString TagToRename = GameplayTagNode->GetCompleteTag().GetTagName().ToString();
131 Объявляет — const FString NewTagName = GameplayTagNode->GetParentTagNode().IsValid() ? GameplayTagNode->GetParentTagNode()->GetCompleteTag().GetTagName().ToString() + '.' + NewTagNameTextBox->GetText().ToString() : NewTagNameTextBox->GetText().ToString();
133 Если (Module.RenameTagInINI(TagToRename, NewTagName, true))
135   Вызывает OnGameplayTagRenamed.ExecuteIfBound(TagToRename, NewTagName)
138 Вызывает CloseContainingWindow()
```

<a id="sym-171395"></a>

## SRenameGameplayTagDialog::OnRenameTextCommitted

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 141 · function

```
void SRenameGameplayTagDialog::OnRenameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 141–147

```
143 Если (InCommitType == ETextCommit::OnEnter && IsRenameEnabled())
145   Вызывает RenameAndClose()
```

<a id="sym-171396"></a>

## SRenameGameplayTagDialog::OnRenameClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 149 · function

```
FReply SRenameGameplayTagDialog::OnRenameClicked()
```

AST · строки 149–154

```
151 Вызывает RenameAndClose()
153 Возвращает FReply::Handled()
```

<a id="sym-171397"></a>

## SRenameGameplayTagDialog::OnCancelClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 156 · function

```
FReply SRenameGameplayTagDialog::OnCancelClicked()
```

AST · строки 156–161

```
158 Вызывает CloseContainingWindow()
160 Возвращает FReply::Handled()
```

<a id="sym-171398"></a>

## SRenameGameplayTagDialog::CloseContainingWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.cpp, строка 163 · function

```
void SRenameGameplayTagDialog::CloseContainingWindow()
```

AST · строки 163–171

```
165 Объявляет — TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow( AsShared() );
167 Если (CurrentWindow.IsValid())
169   Вызывает CurrentWindow->RequestDestroyWindow()
```

<a id="sym-171399"></a>

## SRenameGameplayTagDialog::DECLARE_DELEGATE_TwoParams

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 15 · prototype

```
SRenameGameplayTagDialog::DECLARE_DELEGATE_TwoParams(FOnGameplayTagRenamed,FString,FString)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayTagRenamed,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-171400"></a>

## SRenameGameplayTagDialog::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 17 · function

```
SRenameGameplayTagDialog::SLATE_BEGIN_ARGS(SRenameGameplayTagDialog)
```

AST · строки 17–20

```
18 Инициализирует — : _GameplayTagNode() , _Padding(FMargin(15))
20 Пустое тело функции.
```

<a id="sym-171401"></a>

## SRenameGameplayTagDialog::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 21 · prototype

```
SRenameGameplayTagDialog::SLATE_ARGUMENT(TSharedPtr<FGameplayTagNode>,GameplayTagNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-171402"></a>

## SRenameGameplayTagDialog::IsRenameEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 31 · prototype

```
bool SRenameGameplayTagDialog::IsRenameEnabled() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171393)

Комментарий исходника

```
Checks if we're in a valid state to rename the tag
```

<a id="sym-171403"></a>

## SRenameGameplayTagDialog::OnRenameClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 34 · prototype

```
FReply SRenameGameplayTagDialog::OnRenameClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171396)

Комментарий исходника

```
Renames the tag based on dialog parameters
```

<a id="sym-171404"></a>

## SRenameGameplayTagDialog::OnCancelClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 37 · prototype

```
FReply SRenameGameplayTagDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171397)

Комментарий исходника

```
Callback for when Cancel is clicked
```

<a id="sym-171405"></a>

## SRenameGameplayTagDialog::RenameAndClose

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 40 · prototype

```
void SRenameGameplayTagDialog::RenameAndClose()
```

[Разбор связанной реализации](symbols-0172.md#sym-171394)

Комментарий исходника

```
Renames the tag and attempts to close the active window
```

<a id="sym-171406"></a>

## SRenameGameplayTagDialog::OnRenameTextCommitted

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 43 · prototype

```
void SRenameGameplayTagDialog::OnRenameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0172.md#sym-171395)

Комментарий исходника

```
Attempts to rename the tag if enter is pressed while editing the tag name
```

<a id="sym-171407"></a>

## SRenameGameplayTagDialog::CloseContainingWindow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Private/SRenameGameplayTagDialog.h, строка 46 · prototype

```
void SRenameGameplayTagDialog::CloseContainingWindow()
```

[Разбор связанной реализации](symbols-0172.md#sym-171398)

Комментарий исходника

```
Closes the window that contains this widget
```

<a id="sym-171408"></a>

## UAssetDefinition_GameplayTagAssetBase::UAssetDefinition_GameplayTagAssetBase

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/AssetDefinition_GameplayTagAssetBase.h, строка 21 · function

```
UAssetDefinition_GameplayTagAssetBase::UAssetDefinition_GameplayTagAssetBase()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-171409"></a>

## UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/AssetDefinition_GameplayTagAssetBase.h, строка 25 · prototype

```
UE_API void UAssetDefinition_GameplayTagAssetBase::AddGameplayTagsEditMenuExtension(FToolMenuSection & InSection,TArray<UObject * > InObjects,const FName & OwnedGameplayTagPropertyName)
```

[Разбор связанной реализации](symbols-0171.md#sym-170787)

Комментарий исходника

```
Traditionally these are implemented in a MenuExtension namespace. However, UAssetDefinition_GameplayTagAssetBase is an abstract class,
and the derived classes need to invoke this in their static MenuExtension functions*
```

<a id="sym-171410"></a>

## UAssetDefinition_GameplayTagAssetBase::GetAssetCategories

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/AssetDefinition_GameplayTagAssetBase.h, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GameplayTagAssetBase::GetAssetCategories() const
```

AST · строки 29–33

```
31 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
32 Возвращает Categories
```

<a id="sym-171411"></a>

## UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/AssetDefinition_GameplayTagAssetBase.h, строка 42 · prototype

```
UE_API void UAssetDefinition_GameplayTagAssetBase::OpenGameplayTagEditor(TArray<UObject * > Objects,TArray<FGameplayTagContainer> Containers,const FName & OwnedGameplayTagPropertyName)
```

[Разбор связанной реализации](symbols-0171.md#sym-170789)

Комментарий исходника

```
Open the gameplay tag editor

@param TagAssets	Assets to open the editor with
```

<a id="sym-171412"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetGameplayTag,const FGameplayTag &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetGameplayTag,const FGameplayTag &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-171413"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetGameplayTagContainer,const FGameplayTagContainer &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetGameplayTagContainer,const FGameplayTagContainer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-171414"></a>

## IGameplayTagsEditorModule::Get

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 32 · function

```
IGameplayTagsEditorModule & IGameplayTagsEditorModule::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::LoadModuleChecked< IGameplayTagsEditorModule >( "GameplayTagsEditor" )
```

<a id="sym-171415"></a>

## IGameplayTagsEditorModule::IsAvailable

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 42 · function

```
bool IGameplayTagsEditorModule::IsAvailable()
```

AST · строки 42–45

```
44 Возвращает FModuleManager::Get().IsModuleLoaded( "GameplayTagsEditor" )
```

<a id="sym-171416"></a>

## IGameplayTagsEditorModule::AddNewGameplayTagToINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 48 · prototype

```
bool IGameplayTagsEditorModule::AddNewGameplayTagToINI(const FString & NewTag,const FString & Comment=TEXT (""),FName TagSourceName=NAME_None,bool bIsRestrictedTag=false,bool bAllowNonRestrictedChildren=true)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171417"></a>

## IGameplayTagsEditorModule::DeleteTagFromINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 51 · prototype

```
bool IGameplayTagsEditorModule::DeleteTagFromINI(TSharedPtr<struct FGameplayTagNode> TagNodeToDelete)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171418"></a>

## IGameplayTagsEditorModule::DeleteTagsFromINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 52 · prototype

```
void IGameplayTagsEditorModule::DeleteTagsFromINI(const TArray<TSharedPtr<struct FGameplayTagNode>> & TagNodesToDelete)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171419"></a>

## IGameplayTagsEditorModule::RenameTagInINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 55 · prototype

```
bool IGameplayTagsEditorModule::RenameTagInINI(const FString & TagToRename,const FString & TagToRenameTo,bool bRenameChildren=true)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171420"></a>

## IGameplayTagsEditorModule::UpdateTagInINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 58 · prototype

```
bool IGameplayTagsEditorModule::UpdateTagInINI(const FString & TagToUpdate,const FString & Comment,bool bIsRestrictedTag,bool bAllowNonRestrictedChildren)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171421"></a>

## IGameplayTagsEditorModule::MoveTagsBetweenINI

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 61 · prototype

```
bool IGameplayTagsEditorModule::MoveTagsBetweenINI(const TArray<FString> & TagsToMove,const FName & TargetTagSource,TArray<FString> & OutTagsMoved,TArray<FString> & OutFailedToMoveTags)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171422"></a>

## IGameplayTagsEditorModule::AddTransientEditorGameplayTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 64 · prototype

```
bool IGameplayTagsEditorModule::AddTransientEditorGameplayTag(const FString & NewTransientTag)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171423"></a>

## IGameplayTagsEditorModule::AddNewGameplayTagSource

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 67 · prototype

```
bool IGameplayTagsEditorModule::AddNewGameplayTagSource(const FString & NewTagSource,const FString & RootDirToUse=FString ())
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171424"></a>

## IGameplayTagsEditorModule::MakeGameplayTagContainerWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 75 · prototype

```
TSharedRef<SWidget> IGameplayTagsEditorModule::MakeGameplayTagContainerWidget(FOnSetGameplayTagContainer OnSetTag,TSharedPtr<FGameplayTagContainer> GameplayTagContainer,const FString & FilterString=FString ())
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171425"></a>

## IGameplayTagsEditorModule::MakeGameplayTagWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 83 · prototype

```
TSharedRef<SWidget> IGameplayTagsEditorModule::MakeGameplayTagWidget(FOnSetGameplayTag OnSetTag,TSharedPtr<FGameplayTag> GameplayTag,const FString & FilterString=FString ())
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171426"></a>

## IGameplayTagsEditorModule::GetUnusedGameplayTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 86 · prototype

```
void IGameplayTagsEditorModule::GetUnusedGameplayTags(TArray<TSharedPtr<struct FGameplayTagNode>> & OutUnusedTags)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171427"></a>

## FGameplayTagCustomizationPublic::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 92 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FGameplayTagCustomizationPublic::MakeInstance()
```

[Разбор связанной реализации](symbols-0171.md#sym-170810)

<a id="sym-171428"></a>

## FGameplayTagContainerCustomizationPublic::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 98 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FGameplayTagContainerCustomizationPublic::MakeInstance()
```

[Разбор связанной реализации](symbols-0171.md#sym-170792)

<a id="sym-171429"></a>

## FRestrictedGameplayTagCustomizationPublic::MakeInstance

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/GameplayTagsEditorModule.h, строка 103 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FRestrictedGameplayTagCustomizationPublic::MakeInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-171430"></a>

## SGameplayTagChip::DECLARE_DELEGATE_RetVal

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 23 · prototype

```
SGameplayTagChip::DECLARE_DELEGATE_RetVal(FReply,FOnClearPressed)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnClearPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-171431"></a>

## SGameplayTagChip::DECLARE_DELEGATE_RetVal

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 24 · prototype

```
SGameplayTagChip::DECLARE_DELEGATE_RetVal(FReply,FOnEditPressed)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnEditPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-171432"></a>

## SGameplayTagChip::DECLARE_DELEGATE_RetVal

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 25 · prototype

```
SGameplayTagChip::DECLARE_DELEGATE_RetVal(FReply,FOnNavigate)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnNavigate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-171433"></a>

## SGameplayTagChip::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 26 · prototype

```
SGameplayTagChip::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnMenu,const FPointerEvent &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnMenu,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-171434"></a>

## SGameplayTagChip::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 28 · function

```
SGameplayTagChip::SLATE_BEGIN_ARGS(SGameplayTagChip)
```

AST · строки 28–33

```
29 Инициализирует — : _EnableNavigation(false) , _ReadOnly(false) , _IsSelected(true) , _ShowClearButton(true)
33 Пустое тело функции.
```

<a id="sym-171435"></a>

## SGameplayTagChip::SLATE_EVENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 35 · prototype

```
SGameplayTagChip::SLATE_EVENT(FOnEditPressed,OnEditPressed)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Callback for when button body is pressed
```

<a id="sym-171436"></a>

## SGameplayTagChip::SGameplayTagChip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 68 · prototype

```
SGameplayTagChip::SGameplayTagChip()
```

[Разбор связанной реализации](symbols-0172.md#sym-171087)

<a id="sym-171437"></a>

## SGameplayTagChip::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 70 · prototype

```
void SGameplayTagChip::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171088)

<a id="sym-171438"></a>

## SGameplayTagChip::UpdatePillStyle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagChip.h, строка 74 · prototype

```
void SGameplayTagChip::UpdatePillStyle()
```

[Разбор связанной реализации](symbols-0172.md#sym-171097)

<a id="sym-171439"></a>

## SGameplayTagCombo::DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 27 · function

```
SGameplayTagCombo::DECLARE_DELEGATE_OneParam(FOnTagChanged,const FGameplayTag)
```

Границы Ctags · строки 27–35

```
35 Пустое тело функции.
```

<a id="sym-171440"></a>

## SGameplayTagCombo::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 37 · prototype

```
SGameplayTagCombo::SLATE_ARGUMENT(FString,Filter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Comma delimited string of tag root names to filter by
```

<a id="sym-171441"></a>

## SGameplayTagCombo::SGameplayTagCombo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 67 · prototype

```
SGameplayTagCombo::SGameplayTagCombo()
```

[Разбор связанной реализации](symbols-0172.md#sym-171099)

<a id="sym-171442"></a>

## SGameplayTagCombo::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 69 · prototype

```
void SGameplayTagCombo::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171100)

<a id="sym-171443"></a>

## SGameplayTagCombo::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 71 · prototype

```
void SGameplayTagCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171119)

<a id="sym-171444"></a>

## SGameplayTagCombo::ShowClearButton

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 75 · prototype

```
bool SGameplayTagCombo::ShowClearButton() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171103)

<a id="sym-171445"></a>

## SGameplayTagCombo::GetText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 76 · prototype

```
FText SGameplayTagCombo::GetText() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171104)

<a id="sym-171446"></a>

## SGameplayTagCombo::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 77 · prototype

```
bool SGameplayTagCombo::IsValueEnabled() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171101)

<a id="sym-171447"></a>

## SGameplayTagCombo::GetToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 78 · prototype

```
FText SGameplayTagCombo::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171105)

<a id="sym-171448"></a>

## SGameplayTagCombo::IsSelected

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 79 · prototype

```
bool SGameplayTagCombo::IsSelected() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171106)

<a id="sym-171449"></a>

## SGameplayTagCombo::OnClearPressed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 80 · prototype

```
FReply SGameplayTagCombo::OnClearPressed()
```

[Разбор связанной реализации](symbols-0172.md#sym-171107)

<a id="sym-171450"></a>

## SGameplayTagCombo::OnMenuOpenChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 81 · prototype

```
void SGameplayTagCombo::OnMenuOpenChanged(const bool bOpen) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171108)

<a id="sym-171451"></a>

## SGameplayTagCombo::OnGetMenuContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 82 · prototype

```
TSharedRef<SWidget> SGameplayTagCombo::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0172.md#sym-171109)

<a id="sym-171452"></a>

## SGameplayTagCombo::GetCommonTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 83 · prototype

```
FGameplayTag SGameplayTagCombo::GetCommonTag() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171111)

<a id="sym-171453"></a>

## SGameplayTagCombo::OnTagMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 84 · prototype

```
FReply SGameplayTagCombo::OnTagMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0172.md#sym-171112)

<a id="sym-171454"></a>

## SGameplayTagCombo::OnEditTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 85 · prototype

```
FReply SGameplayTagCombo::OnEditTag() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171102)

<a id="sym-171455"></a>

## SGameplayTagCombo::RefreshTagsFromProperty

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 86 · prototype

```
void SGameplayTagCombo::RefreshTagsFromProperty()
```

[Разбор связанной реализации](symbols-0172.md#sym-171120)

<a id="sym-171456"></a>

## SGameplayTagCombo::OnTagSelected

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 87 · prototype

```
void SGameplayTagCombo::OnTagSelected(const TArray<FGameplayTagContainer> & TagContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171110)

<a id="sym-171457"></a>

## SGameplayTagCombo::OnClearTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 88 · prototype

```
void SGameplayTagCombo::OnClearTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171115)

<a id="sym-171458"></a>

## SGameplayTagCombo::OnCopyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 89 · prototype

```
void SGameplayTagCombo::OnCopyTag(const FGameplayTag TagToCopy) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171116)

<a id="sym-171459"></a>

## SGameplayTagCombo::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 90 · prototype

```
void SGameplayTagCombo::OnPasteTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171117)

<a id="sym-171460"></a>

## SGameplayTagCombo::CanPaste

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagCombo.h, строка 91 · prototype

```
bool SGameplayTagCombo::CanPaste() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171118)

<a id="sym-171461"></a>

## SGameplayTagContainerCombo::DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 30 · prototype

```
FOnTagCleared SGameplayTagContainerCombo::DECLARE_DELEGATE_OneParam(FOnTagContainerComboClosed,const FGameplayTagContainer &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTagContainerComboClosed,const FGameplayTagContainer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-171462"></a>

## SGameplayTagContainerCombo::SLATE_BEGIN_ARGS

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 35 · function

```
SGameplayTagContainerCombo::SLATE_BEGIN_ARGS(SGameplayTagContainerCombo)
```

AST · строки 35–41

```
36 Инициализирует — : _Filter() , _ReadOnly(false) , _DisplayShortTagNames(false) , _EnableNavigation(false) , _PropertyHandle(nullptr)
41 Пустое тело функции.
```

<a id="sym-171463"></a>

## SGameplayTagContainerCombo::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 43 · prototype

```
SGameplayTagContainerCombo::SLATE_ARGUMENT(FString,Filter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Comma delimited string of tag root names to filter by
```

<a id="sym-171464"></a>

## SGameplayTagContainerCombo::SGameplayTagContainerCombo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 82 · prototype

```
SGameplayTagContainerCombo::SGameplayTagContainerCombo()
```

[Разбор связанной реализации](symbols-0172.md#sym-171124)

<a id="sym-171465"></a>

## SGameplayTagContainerCombo::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 84 · prototype

```
void SGameplayTagContainerCombo::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171125)

<a id="sym-171466"></a>

## SGameplayTagContainerCombo::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 86 · prototype

```
void SGameplayTagContainerCombo::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171151)

<a id="sym-171467"></a>

## SGameplayTagContainerCombo::IsOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 89 · prototype

```
bool SGameplayTagContainerCombo::IsOpen() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171139)

Комментарий исходника

```
Returns true if the expanded edit UI is open
```

<a id="sym-171468"></a>

## SGameplayTagContainerCombo::Open

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 92 · prototype

```
void SGameplayTagContainerCombo::Open(FGameplayTag TagToFocus={ })
```

[Разбор связанной реализации](symbols-0172.md#sym-171140)

Комментарий исходника

```
Opens the expanded edit UI, optionally focusing on a specific tag
```

<a id="sym-171469"></a>

## SGameplayTagContainerCombo::RefreshTagContainers

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 94 · prototype

```
void SGameplayTagContainerCombo::RefreshTagContainers()
```

[Разбор связанной реализации](symbols-0172.md#sym-171152)

<a id="sym-171470"></a>

## SGameplayTagContainerCombo::FEditableItem::FEditableItem

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 100 · prototype

```
SGameplayTagContainerCombo::FEditableItem::FEditableItem()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-171471"></a>

## SGameplayTagContainerCombo::FEditableItem::FEditableItem

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 101 · function

```
SGameplayTagContainerCombo::FEditableItem::FEditableItem(const FGameplayTag InTag,const int InCount=1)
```

AST · строки 101–105

```
102 Инициализирует — : Tag(InTag) , Count(InCount)
104 Пустое тело функции.
```

<a id="sym-171472"></a>

## SGameplayTagContainerCombo::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 112 · prototype

```
bool SGameplayTagContainerCombo::IsValueEnabled() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171129)

<a id="sym-171473"></a>

## SGameplayTagContainerCombo::MakeTagListViewRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 113 · prototype

```
TSharedRef<ITableRow> SGameplayTagContainerCombo::MakeTagListViewRow(TSharedPtr<FEditableItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0172.md#sym-171130)

<a id="sym-171474"></a>

## SGameplayTagContainerCombo::OnMenuOpenChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 114 · prototype

```
void SGameplayTagContainerCombo::OnMenuOpenChanged(const bool bOpen)
```

[Разбор связанной реализации](symbols-0172.md#sym-171131)

<a id="sym-171475"></a>

## SGameplayTagContainerCombo::OnGetMenuContent

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 115 · prototype

```
TSharedRef<SWidget> SGameplayTagContainerCombo::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0172.md#sym-171132)

<a id="sym-171476"></a>

## SGameplayTagContainerCombo::GetTagToolTipText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 116 · prototype

```
FText SGameplayTagContainerCombo::GetTagToolTipText(const FGameplayTag TagToDisplay) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171133)

<a id="sym-171477"></a>

## SGameplayTagContainerCombo::OnTagMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 118 · prototype

```
FReply SGameplayTagContainerCombo::OnTagMenu(const FPointerEvent & MouseEvent,const FGameplayTag GameplayTag)
```

[Разбор связанной реализации](symbols-0172.md#sym-171134)

<a id="sym-171478"></a>

## SGameplayTagContainerCombo::OnEmptyMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 119 · prototype

```
FReply SGameplayTagContainerCombo::OnEmptyMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0172.md#sym-171137)

<a id="sym-171479"></a>

## SGameplayTagContainerCombo::OnEditClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 120 · prototype

```
FReply SGameplayTagContainerCombo::OnEditClicked(const FGameplayTag TagToHilight)
```

[Разбор связанной реализации](symbols-0172.md#sym-171141)

<a id="sym-171480"></a>

## SGameplayTagContainerCombo::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 121 · prototype

```
FReply SGameplayTagContainerCombo::OnClearAllClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171142)

<a id="sym-171481"></a>

## SGameplayTagContainerCombo::OnClearTagClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 122 · prototype

```
FReply SGameplayTagContainerCombo::OnClearTagClicked(const FGameplayTag TagToClear)
```

[Разбор связанной реализации](symbols-0172.md#sym-171149)

<a id="sym-171482"></a>

## SGameplayTagContainerCombo::OnTagChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 123 · prototype

```
void SGameplayTagContainerCombo::OnTagChanged(const TArray<FGameplayTagContainer> & TagContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171143)

<a id="sym-171483"></a>

## SGameplayTagContainerCombo::OnClearAll

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 124 · prototype

```
void SGameplayTagContainerCombo::OnClearAll()
```

[Разбор связанной реализации](symbols-0172.md#sym-171144)

<a id="sym-171484"></a>

## SGameplayTagContainerCombo::OnCopyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 125 · prototype

```
void SGameplayTagContainerCombo::OnCopyTag(const FGameplayTag TagToCopy) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171145)

<a id="sym-171485"></a>

## SGameplayTagContainerCombo::OnPasteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 126 · prototype

```
void SGameplayTagContainerCombo::OnPasteTag()
```

[Разбор связанной реализации](symbols-0172.md#sym-171146)

<a id="sym-171486"></a>

## SGameplayTagContainerCombo::CanPaste

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 127 · prototype

```
bool SGameplayTagContainerCombo::CanPaste() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171148)

<a id="sym-171487"></a>

## SGameplayTagContainerCombo::OnSearchForAnyReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagContainerCombo.h, строка 128 · prototype

```
void SGameplayTagContainerCombo::OnSearchForAnyReferences() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171138)

<a id="sym-171488"></a>

## SGameplayTagPicker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 48 · function

```
SGameplayTagPicker::DECLARE_DELEGATE_RetVal_OneParam(ETagFilterResult,FOnFilterTag,const TSharedPtr<FGameplayTagNode> &)
```

Границы Ctags · строки 48–61

```
61 Пустое тело функции.
```

<a id="sym-171489"></a>

## SGameplayTagPicker::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 63 · prototype

```
SGameplayTagPicker::SLATE_ARGUMENT(FString,Filter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Comma delimited string of tag root names to filter by
```

<a id="sym-171490"></a>

## SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 116 · prototype

```
UE_API bool SGameplayTagPicker::GetEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TArray<FGameplayTagContainer> & OutEditableContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171181)

Комментарий исходника

```
Given a property handle, try and extract the editable tag containers from within it (when dealing with a struct property of type FGameplayTagContainer).
@return True if it was possible to extract containers (even if no containers were extracted), or false otherwise.
```

<a id="sym-171491"></a>

## SGameplayTagPicker::~SGameplayTagPicker

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 118 · prototype

```
UE_API SGameplayTagPicker::~SGameplayTagPicker()
```

[Разбор связанной реализации](symbols-0172.md#sym-171183)

<a id="sym-171492"></a>

## SGameplayTagPicker::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 121 · prototype

```
UE_API void SGameplayTagPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171184)

Комментарий исходника

```
Construct the actual widget
```

<a id="sym-171493"></a>

## SGameplayTagPicker::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 123 · prototype

```
UE_API void SGameplayTagPicker::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171193)

<a id="sym-171494"></a>

## SGameplayTagPicker::OnFilterTextChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 126 · prototype

```
UE_API void SGameplayTagPicker::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0172.md#sym-171194)

Комментарий исходника

```
Updates the tag list when the filter text changes
```

<a id="sym-171495"></a>

## SGameplayTagPicker::FilterChildrenCheck

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 129 · prototype

```
UE_API bool SGameplayTagPicker::FilterChildrenCheck(TSharedPtr<FGameplayTagNode> & InItem) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171197)

Комментарий исходника

```
Returns true if this TagNode has any children that match the current filter
```

<a id="sym-171496"></a>

## SGameplayTagPicker::FilterChildrenCheckRecursive

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 132 · prototype

```
UE_API bool SGameplayTagPicker::FilterChildrenCheckRecursive(TSharedPtr<FGameplayTagNode> & InItem) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171196)

Комментарий исходника

```
Child recursion helper for FilterChildrenCheck()
```

<a id="sym-171497"></a>

## SGameplayTagPicker::RefreshTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 135 · prototype

```
UE_API void SGameplayTagPicker::RefreshTags()
```

[Разбор связанной реализации](symbols-0172.md#sym-171238)

Комментарий исходника

```
Refreshes the tags that should be displayed by the widget
```

<a id="sym-171498"></a>

## SGameplayTagPicker::RefreshOnNextTick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 138 · prototype

```
UE_API void SGameplayTagPicker::RefreshOnNextTick()
```

[Разбор связанной реализации](symbols-0172.md#sym-171243)

Комментарий исходника

```
Forces the widget to refresh its tags on the next tick
```

<a id="sym-171499"></a>

## SGameplayTagPicker::RequestScrollToView

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 141 · prototype

```
UE_API void SGameplayTagPicker::RequestScrollToView(const FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0172.md#sym-171244)

Комментарий исходника

```
Scrolls the view to specified tag.
```

<a id="sym-171500"></a>

## SGameplayTagPicker::GetWidgetToFocusOnOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 144 · prototype

```
UE_API TSharedPtr<SWidget> SGameplayTagPicker::GetWidgetToFocusOnOpen()
```

[Разбор связанной реализации](symbols-0172.md#sym-171247)

Комментарий исходника

```
Gets the widget to focus once the menu opens.
```

<a id="sym-171501"></a>

## SGameplayTagPicker::SetTagContainers

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 147 · prototype

```
UE_API void SGameplayTagPicker::SetTagContainers(TConstArrayView<FGameplayTagContainer> TagContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171248)

Комментарий исходника

```
Sets tag containers to edit.
```

<a id="sym-171502"></a>

## SGameplayTagPicker::OnPostUndoRedo

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 158 · prototype

```
UE_API void SGameplayTagPicker::OnPostUndoRedo()
```

[Разбор связанной реализации](symbols-0172.md#sym-171249)

<a id="sym-171503"></a>

## SGameplayTagPicker::VerifyAssetTagValidity

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 161 · prototype

```
UE_API void SGameplayTagPicker::VerifyAssetTagValidity()
```

[Разбор связанной реализации](symbols-0172.md#sym-171250)

Комментарий исходника

```
Verify the tags are all valid and if not prompt the user.
```

<a id="sym-171504"></a>

## SGameplayTagPicker::FilterTagTree

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 164 · prototype

```
UE_API void SGameplayTagPicker::FilterTagTree()
```

[Разбор связанной реализации](symbols-0172.md#sym-171195)

Комментарий исходника

```
Filters the tree view based on the current filter text.
```

<a id="sym-171505"></a>

## SGameplayTagPicker::GetGameplayTagsEditorStateIni

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 170 · prototype

```
UE_API const FString & SGameplayTagPicker::GetGameplayTagsEditorStateIni()
```

[Разбор связанной реализации](symbols-0172.md#sym-171231)

Комментарий исходника

```
Filename of ini file to store state of the UI
```

<a id="sym-171506"></a>

## SGameplayTagPicker::OnGenerateRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 180 · prototype

```
UE_API TSharedRef<ITableRow> SGameplayTagPicker::OnGenerateRow(TSharedPtr<FGameplayTagNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0172.md#sym-171199)

Комментарий исходника

```
Generate a row widget for the specified item node and table

@param InItem		Tag node to generate a row widget for
@param OwnerTable	Table that owns the row

@return Generated row widget for the item node
```

<a id="sym-171507"></a>

## SGameplayTagPicker::OnGetChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 188 · prototype

```
UE_API void SGameplayTagPicker::OnGetChildren(TSharedPtr<FGameplayTagNode> InItem,TArray<TSharedPtr<FGameplayTagNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0172.md#sym-171200)

Комментарий исходника

```
Get children nodes of the specified node

@param InItem		Node to get children of
@param OutChildren	[OUT] Array of children nodes, if any
```

<a id="sym-171508"></a>

## SGameplayTagPicker::OnTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 196 · prototype

```
UE_API void SGameplayTagPicker::OnTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

[Разбор связанной реализации](symbols-0172.md#sym-171201)

Комментарий исходника

```
Called via delegate when the status of a check box in a row changes

@param NewCheckState	New check box state
@param NodeChanged	Node that was checked/unchecked
```

<a id="sym-171509"></a>

## SGameplayTagPicker::IsTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 205 · prototype

```
UE_API ECheckBoxState SGameplayTagPicker::IsTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171205)

Комментарий исходника

```
Called via delegate to determine the checkbox state of the specified node

@param Node	Node to find the checkbox state of

@return Checkbox state of the specified node
```

<a id="sym-171510"></a>

## SGameplayTagPicker::IsExactTagInCollection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 210 · prototype

```
UE_API bool SGameplayTagPicker::IsExactTagInCollection(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171206)

Комментарий исходника

```
@return true if the exact Tag provided is included in any of the tag containers the widget is editing.
```

<a id="sym-171511"></a>

## SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 218 · prototype

```
UE_API void SGameplayTagPicker::OnAllowChildrenTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

[Разбор связанной реализации](symbols-0172.md#sym-171207)

Комментарий исходника

```
Called via delegate when the status of the allow non-restricted children check box in a row changes

@param NewCheckState	New check box state
@param NodeChanged	Node that was checked/unchecked
```

<a id="sym-171512"></a>

## SGameplayTagPicker::IsAllowChildrenTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 227 · prototype

```
UE_API ECheckBoxState SGameplayTagPicker::IsAllowChildrenTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171208)

Комментарий исходника

```
Called via delegate to determine the non-restricted children checkbox state of the specified node

@param Node	Node to find the non-restricted children checkbox state of

@return Non-restricted children heckbox state of the specified node
```

<a id="sym-171513"></a>

## SGameplayTagPicker::DetermineAllowChildrenVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 230 · prototype

```
UE_API EVisibility SGameplayTagPicker::DetermineAllowChildrenVisible(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171209)

Комментарий исходника

```
Helper function to determine the visibility of the checkbox for allowing non-restricted children of restricted gameplay tags
```

<a id="sym-171514"></a>

## SGameplayTagPicker::OnTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 237 · prototype

```
UE_API void SGameplayTagPicker::OnTagChecked(TSharedPtr<FGameplayTagNode> NodeChecked)
```

[Разбор связанной реализации](symbols-0172.md#sym-171202)

Комментарий исходника

```
Helper function called when the specified node is checked

@param NodeChecked	Node that was checked by the user
```

<a id="sym-171515"></a>

## SGameplayTagPicker::OnTagUnchecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 244 · prototype

```
UE_API void SGameplayTagPicker::OnTagUnchecked(TSharedPtr<FGameplayTagNode> NodeUnchecked)
```

[Разбор связанной реализации](symbols-0172.md#sym-171203)

Комментарий исходника

```
Helper function called when the specified node is unchecked

@param NodeUnchecked	Node that was unchecked by the user
```

<a id="sym-171516"></a>

## SGameplayTagPicker::UncheckChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 252 · prototype

```
UE_API void SGameplayTagPicker::UncheckChildren(TSharedPtr<FGameplayTagNode> NodeUnchecked,FGameplayTagContainer & EditableContainer)
```

[Разбор связанной реализации](symbols-0172.md#sym-171204)

Комментарий исходника

```
Recursive function to uncheck all child tags

@param NodeUnchecked	Node that was unchecked by the user
@param EditableContainer The container we are removing the tags from
```

<a id="sym-171517"></a>

## SGameplayTagPicker::GetTagTextColour

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 261 · prototype

```
UE_API FSlateColor SGameplayTagPicker::GetTagTextColour(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171212)

Комментарий исходника

```
Called via delegate to determine the text colour of the specified node

@param Node	Node to find the colour of

@return Text colour of the specified node
```

<a id="sym-171518"></a>

## SGameplayTagPicker::OnManageTagsClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 264 · prototype

```
UE_API void SGameplayTagPicker::OnManageTagsClicked(TSharedPtr<FGameplayTagNode> Node,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171210)

Комментарий исходника

```
Called when the user clicks the "Create and Manage Gameplay Tags" button; Opens Gameplay Tag manager window.
```

<a id="sym-171519"></a>

## SGameplayTagPicker::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 267 · prototype

```
UE_API void SGameplayTagPicker::OnClearAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171211)

Комментарий исходника

```
Called when the user clicks the "Clear All" button; Clears all tags
```

<a id="sym-171520"></a>

## SGameplayTagPicker::OnExpandAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 270 · prototype

```
UE_API void SGameplayTagPicker::OnExpandAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171213)

Комментарий исходника

```
Called when the user clicks the "Expand All" button; Expands the entire tag tree
```

<a id="sym-171521"></a>

## SGameplayTagPicker::OnCollapseAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 273 · prototype

```
UE_API void SGameplayTagPicker::OnCollapseAllClicked(TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171214)

Комментарий исходника

```
Called when the user clicks the "Collapse All" button; Collapses the entire tag tree
```

<a id="sym-171522"></a>

## SGameplayTagPicker::SetTagTreeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 281 · prototype

```
UE_API void SGameplayTagPicker::SetTagTreeItemExpansion(bool bExpand,bool bPersistExpansion=false)
```

[Разбор связанной реализации](symbols-0172.md#sym-171228)

Комментарий исходника

```
Helper function to set the expansion state of the tree widget

@param bExpand If true, expand the entire tree; Otherwise, collapse the entire tree
@param bPersistExpansion If true, persist the expansion state.
```

<a id="sym-171523"></a>

## SGameplayTagPicker::SetTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 290 · prototype

```
UE_API void SGameplayTagPicker::SetTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node,bool bExpand,bool bPersistExpansion=false)
```

[Разбор связанной реализации](symbols-0172.md#sym-171229)

Комментарий исходника

```
Helper function to set the expansion state of a specific node

@param Node		Node to set the expansion state of
@param bExpand	If true, expand the node; Otherwise, collapse the node
@param bPersistExpansion If true, persist the expansion state.
```

<a id="sym-171524"></a>

## SGameplayTagPicker::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 293 · prototype

```
UE_API void SGameplayTagPicker::LoadSettings()
```

[Разбор связанной реализации](symbols-0172.md#sym-171230)

Комментарий исходника

```
Load settings for the tags
```

<a id="sym-171525"></a>

## SGameplayTagPicker::MigrateSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 296 · prototype

```
UE_API void SGameplayTagPicker::MigrateSettings()
```

[Разбор связанной реализации](symbols-0172.md#sym-171232)

Комментарий исходника

```
Migrate settings
```

<a id="sym-171526"></a>

## SGameplayTagPicker::DetermineExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 299 · prototype

```
UE_API EVisibility SGameplayTagPicker::DetermineExpandableUIVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171239)

Комментарий исходника

```
Helper function to determine the visibility of the expandable UI controls
```

<a id="sym-171527"></a>

## SGameplayTagPicker::CanAddNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 302 · prototype

```
UE_API bool SGameplayTagPicker::CanAddNewTag() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171240)

Комментарий исходника

```
Helper function to determine the visibility of the Add New Tag widget
```

<a id="sym-171528"></a>

## SGameplayTagPicker::CanAddNewSubTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 305 · prototype

```
UE_API bool SGameplayTagPicker::CanAddNewSubTag(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171241)

Комментарий исходника

```
Helper function to determine the visibility of the Add New Subtag widget
```

<a id="sym-171529"></a>

## SGameplayTagPicker::CanModifyTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 308 · prototype

```
UE_API bool SGameplayTagPicker::CanModifyTag(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171218)

Комментарий исходника

```
Helper function to determine if tag can be modified
```

<a id="sym-171530"></a>

## SGameplayTagPicker::LoadTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 311 · prototype

```
UE_API void SGameplayTagPicker::LoadTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

[Разбор связанной реализации](symbols-0172.md#sym-171234)

Комментарий исходника

```
Recursive load function to go through all tags in the tree and set the expansion
```

<a id="sym-171531"></a>

## SGameplayTagPicker::SetDefaultTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 314 · prototype

```
UE_API void SGameplayTagPicker::SetDefaultTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

[Разбор связанной реализации](symbols-0172.md#sym-171233)

Комментарий исходника

```
Recursive function to go through all tags in the tree and set the expansion to default
```

<a id="sym-171532"></a>

## SGameplayTagPicker::OnExpansionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 317 · prototype

```
UE_API void SGameplayTagPicker::OnExpansionChanged(TSharedPtr<FGameplayTagNode> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0172.md#sym-171235)

Комментарий исходника

```
Expansion changed callback
```

<a id="sym-171533"></a>

## SGameplayTagPicker::OnGameplayTagAdded

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 320 · prototype

```
UE_API void SGameplayTagPicker::OnGameplayTagAdded(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

[Разбор связанной реализации](symbols-0172.md#sym-171237)

Комментарий исходника

```
Callback for when a new tag is added
```

<a id="sym-171534"></a>

## SGameplayTagPicker::ShowInlineAddTagWidget

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 323 · prototype

```
UE_API void SGameplayTagPicker::ShowInlineAddTagWidget(const EGameplayTagAdd Mode,TSharedPtr<FGameplayTagNode> InTagNode=TSharedPtr<FGameplayTagNode> ())
```

[Разбор связанной реализации](symbols-0172.md#sym-171215)

Комментарий исходника

```
Initializes the inline add tag widget and makes in visible.
```

<a id="sym-171535"></a>

## SGameplayTagPicker::IsNodeSingleRoot

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 326 · prototype

```
UE_API bool SGameplayTagPicker::IsNodeSingleRoot(const TSharedPtr<FGameplayTagNode> & InNode) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171216)

Комментарий исходника

```
Returns true if the passed in node is the root node, and there is only one node on the root level
```

<a id="sym-171536"></a>

## SGameplayTagPicker::GetHighlightText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 328 · prototype

```
UE_API FText SGameplayTagPicker::GetHighlightText() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171198)

<a id="sym-171537"></a>

## SGameplayTagPicker::MakeTagActionsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 331 · prototype

```
UE_API TSharedRef<SWidget> SGameplayTagPicker::MakeTagActionsMenu(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo,const bool bInShouldCloseWindowAfterMenuSelection)
```

[Разбор связанной реализации](symbols-0172.md#sym-171217)

Комментарий исходника

```
Creates a dropdown menu to provide additional functionality for tags (renaming, deletion, search for references, etc.)
```

<a id="sym-171538"></a>

## SGameplayTagPicker::MakeSettingsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 334 · prototype

```
UE_API TSharedRef<SWidget> SGameplayTagPicker::MakeSettingsMenu(TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171192)

Комментарий исходника

```
Creates settings menu content.
```

<a id="sym-171539"></a>

## SGameplayTagPicker::OnAddSubTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 336 · prototype

```
UE_API void SGameplayTagPicker::OnAddSubTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171219)

<a id="sym-171540"></a>

## SGameplayTagPicker::OnDuplicateTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 338 · prototype

```
UE_API void SGameplayTagPicker::OnDuplicateTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171220)

<a id="sym-171541"></a>

## SGameplayTagPicker::OnRenameTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 341 · prototype

```
UE_API void SGameplayTagPicker::OnRenameTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171221)

Комментарий исходника

```
Attempts to rename the tag through a dialog box
```

<a id="sym-171542"></a>

## SGameplayTagPicker::OnDeleteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 344 · prototype

```
UE_API void SGameplayTagPicker::OnDeleteTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171222)

Комментарий исходника

```
Attempts to delete the specified tag
```

<a id="sym-171543"></a>

## SGameplayTagPicker::OnSelectExactTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 347 · prototype

```
UE_API void SGameplayTagPicker::OnSelectExactTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171223)

Комментарий исходника

```
Attempts to select the exact specified tag
```

<a id="sym-171544"></a>

## SGameplayTagPicker::OnUnselectExactTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 350 · prototype

```
UE_API void SGameplayTagPicker::OnUnselectExactTag(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171224)

Комментарий исходника

```
Attempts to unselect the specified tag, but not the children
```

<a id="sym-171545"></a>

## SGameplayTagPicker::OnSearchForReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 353 · prototype

```
UE_API void SGameplayTagPicker::OnSearchForReferences(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171225)

Комментарий исходника

```
Searches for all references for the selected tag
```

<a id="sym-171546"></a>

## SGameplayTagPicker::OnSearchForReferencesAsChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 356 · prototype

```
UE_API void SGameplayTagPicker::OnSearchForReferencesAsChildren(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171226)

Комментарий исходника

```
Searches for all references for the selected tag and its children
```

<a id="sym-171547"></a>

## SGameplayTagPicker::OnCopyTagNameToClipboard

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 359 · prototype

```
UE_API void SGameplayTagPicker::OnCopyTagNameToClipboard(TSharedPtr<FGameplayTagNode> InTagNode,TSharedPtr<SComboButton> OwnerCombo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171227)

Комментарий исходника

```
Copies individual tag's name to clipboard.
```

<a id="sym-171548"></a>

## SGameplayTagPicker::CanSelectTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 362 · prototype

```
UE_API bool SGameplayTagPicker::CanSelectTags() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171242)

Комментарий исходника

```
Returns true if the user can select tags from the widget
```

<a id="sym-171549"></a>

## SGameplayTagPicker::OnContainersChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 365 · prototype

```
UE_API void SGameplayTagPicker::OnContainersChanged()
```

[Разбор связанной реализации](symbols-0172.md#sym-171236)

Комментарий исходника

```
Called when tags are selected.
```

<a id="sym-171550"></a>

## SGameplayTagPicker::OpenRenameGameplayTagDialog

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 368 · prototype

```
UE_API void SGameplayTagPicker::OpenRenameGameplayTagDialog(TSharedPtr<FGameplayTagNode> GameplayTagNode) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171246)

Комментарий исходника

```
Opens a dialog window to rename the selected tag
```

<a id="sym-171551"></a>

## SGameplayTagPicker::OnGameplayTagRenamed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 371 · prototype

```
UE_API void SGameplayTagPicker::OnGameplayTagRenamed(FString OldTagName,FString NewTagName)
```

[Разбор связанной реализации](symbols-0172.md#sym-171245)

Комментарий исходника

```
Delegate that is fired when a tag is successfully renamed
```

<a id="sym-171552"></a>

## SGameplayTagPicker::GetFilteredGameplayRootTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 374 · prototype

```
UE_API void SGameplayTagPicker::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutNodes) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171251)

Комментарий исходника

```
Populate tag items from the gameplay tags manager.
```

<a id="sym-171553"></a>

## SGameplayTagPicker::OnTreeContextMenuOpening

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 377 · prototype

```
UE_API TSharedPtr<SWidget> SGameplayTagPicker::OnTreeContextMenuOpening()
```

[Разбор связанной реализации](symbols-0172.md#sym-171189)

Комментарий исходника

```
Called to create context menu for the tag tree items.
```

<a id="sym-171554"></a>

## SGameplayTagPicker::OnTreeSelectionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 380 · prototype

```
UE_API void SGameplayTagPicker::OnTreeSelectionChanged(TSharedPtr<FGameplayTagNode> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0172.md#sym-171190)

Комментарий исходника

```
Called when the tag tree selection changes.
```

<a id="sym-171555"></a>

## SGameplayTagPicker::OnTreeKeyDown

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 383 · prototype

```
UE_API FReply SGameplayTagPicker::OnTreeKeyDown(const FGeometry & Geometry,const FKeyEvent & Key)
```

[Разбор связанной реализации](symbols-0172.md#sym-171191)

Комментарий исходника

```
Called to handle key presses in the tag tree.
```

<a id="sym-171556"></a>

## UE::GameplayTags::Editor::OpenGameplayTagManager

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 471 · prototype

```
TWeakPtr<SGameplayTagPicker> UE::GameplayTags::Editor::OpenGameplayTagManager(const FGameplayTagManagerWindowArgs & Args)
```

[Разбор связанной реализации](symbols-0172.md#sym-171254)

<a id="sym-171557"></a>

## UE::GameplayTags::Editor::Create

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagPicker.h, строка 472 · prototype

```
TSharedRef<SGameplayTagPicker> UE::GameplayTags::Editor::Create(const FGameplayTagManagerWindowArgs & Args)
```

[Разбор связанной реализации](symbols-0172.md#sym-171253)

<a id="sym-171558"></a>

## SGameplayTagQueryEntryBox::DECLARE_DELEGATE_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 23 · function

```
SGameplayTagQueryEntryBox::DECLARE_DELEGATE_OneParam(FOnTagQueryChanged,const FGameplayTagQuery &)
```

Границы Ctags · строки 23–30

```
30 Пустое тело функции.
```

<a id="sym-171559"></a>

## SGameplayTagQueryEntryBox::SLATE_ARGUMENT

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 32 · prototype

```
SGameplayTagQueryEntryBox::SLATE_ARGUMENT(FString,Filter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Comma delimited string of tag root names to filter by
```

<a id="sym-171560"></a>

## SGameplayTagQueryEntryBox::SGameplayTagQueryEntryBox

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 49 · prototype

```
SGameplayTagQueryEntryBox::SGameplayTagQueryEntryBox()
```

[Разбор связанной реализации](symbols-0172.md#sym-171257)

<a id="sym-171561"></a>

## SGameplayTagQueryEntryBox::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 51 · prototype

```
void SGameplayTagQueryEntryBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0172.md#sym-171258)

<a id="sym-171562"></a>

## SGameplayTagQueryEntryBox::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 53 · prototype

```
void SGameplayTagQueryEntryBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171267)

<a id="sym-171563"></a>

## SGameplayTagQueryEntryBox::CacheQueryList

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 57 · prototype

```
void SGameplayTagQueryEntryBox::CacheQueryList()
```

[Разбор связанной реализации](symbols-0172.md#sym-171268)

<a id="sym-171564"></a>

## SGameplayTagQueryEntryBox::BuildWindowArgs

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 58 · prototype

```
struct:FGameplayTagQueryWindowArgs SGameplayTagQueryEntryBox::BuildWindowArgs()
```

[Разбор связанной реализации](symbols-0172.md#sym-171265)

<a id="sym-171565"></a>

## SGameplayTagQueryEntryBox::OnEditButtonClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 59 · prototype

```
FReply SGameplayTagQueryEntryBox::OnEditButtonClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171266)

<a id="sym-171566"></a>

## SGameplayTagQueryEntryBox::OnClearAllButtonClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 60 · prototype

```
FReply SGameplayTagQueryEntryBox::OnClearAllButtonClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171261)

<a id="sym-171567"></a>

## SGameplayTagQueryEntryBox::GetQueryDescVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 61 · prototype

```
EVisibility SGameplayTagQueryEntryBox::GetQueryDescVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171264)

<a id="sym-171568"></a>

## SGameplayTagQueryEntryBox::HasAnyValidQueries

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 62 · prototype

```
bool SGameplayTagQueryEntryBox::HasAnyValidQueries() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171262)

<a id="sym-171569"></a>

## SGameplayTagQueryEntryBox::IsValueEnabled

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 63 · prototype

```
bool SGameplayTagQueryEntryBox::IsValueEnabled() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171263)

<a id="sym-171570"></a>

## SGameplayTagQueryEntryBox::GetQueryDescText

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 64 · prototype

```
FText SGameplayTagQueryEntryBox::GetQueryDescText() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171259)

<a id="sym-171571"></a>

## SGameplayTagQueryEntryBox::GetQueryDescTooltip

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 65 · prototype

```
FText SGameplayTagQueryEntryBox::GetQueryDescTooltip() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171260)

<a id="sym-171572"></a>

## SGameplayTagQueryEntryBox::OnQueriesCommitted

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagQueryEntryBox.h, строка 66 · prototype

```
void SGameplayTagQueryEntryBox::OnQueriesCommitted(const TArray<FGameplayTagQuery> & TagQueries)
```

[Разбор связанной реализации](symbols-0172.md#sym-171269)

<a id="sym-171573"></a>

## SGameplayTagWidget::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 43 · function

```
SGameplayTagWidget::DECLARE_DELEGATE_RetVal_OneParam(ETagFilterResult,FOnFilterTag,const TSharedPtr<FGameplayTagNode> &)
```

Границы Ctags · строки 43–63

```
63 Пустое тело функции.
```

<a id="sym-171574"></a>

## SGameplayTagWidget::FEditableGameplayTagContainerDatum::FEditableGameplayTagContainerDatum

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 88 · function

```
SGameplayTagWidget::FEditableGameplayTagContainerDatum::FEditableGameplayTagContainerDatum(class UObject * InOwnerObj,struct FGameplayTagContainer * InTagContainer)
```

AST · строки 88–91

```
89 Инициализирует — : TagContainerOwner(InOwnerObj) , TagContainer(InTagContainer)
91 Пустое тело функции.
```

<a id="sym-171575"></a>

## SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 104 · prototype

```
UE_API bool SGameplayTagWidget::EnumerateEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TFunctionRef<bool (const FEditableGameplayTagContainerDatum &)> Callback)
```

[Разбор связанной реализации](symbols-0172.md#sym-171314)

Комментарий исходника

```
Given a property handle, try and enumerate the editable tag containers from within it (when dealing with a struct property of type FGameplayTagContainer).
@return True if it was possible to enumerate containers (even if no containers were enumerated), or false otherwise.
```

<a id="sym-171576"></a>

## SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 110 · prototype

```
UE_API bool SGameplayTagWidget::GetEditableTagContainersFromPropertyHandle(const TSharedRef<IPropertyHandle> & PropHandle,TArray<FEditableGameplayTagContainerDatum> & OutEditableContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171316)

Комментарий исходника

```
Given a property handle, try and extract the editable tag containers from within it (when dealing with a struct property of type FGameplayTagContainer).
@return True if it was possible to extract containers (even if no containers were extracted), or false otherwise.
```

<a id="sym-171577"></a>

## SGameplayTagWidget::Construct

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 113 · prototype

```
UE_API void SGameplayTagWidget::Construct(const FArguments & InArgs,const TArray<FEditableGameplayTagContainerDatum> & EditableTagContainers)
```

[Разбор связанной реализации](symbols-0172.md#sym-171318)

Комментарий исходника

```
Construct the actual widget
```

<a id="sym-171578"></a>

## SGameplayTagWidget::Tick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 115 · prototype

```
UE_API void SGameplayTagWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0172.md#sym-171319)

<a id="sym-171579"></a>

## SGameplayTagWidget::ComputeDesiredSize

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 118 · prototype

```
UE_API FVector2D SGameplayTagWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171320)

Комментарий исходника

```
Ensures that this widget will always account for the MaxHeight if it's specified
```

<a id="sym-171580"></a>

## SGameplayTagWidget::OnFilterTextChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 121 · prototype

```
UE_API void SGameplayTagWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0172.md#sym-171321)

Комментарий исходника

```
Updates the tag list when the filter text changes
```

<a id="sym-171581"></a>

## SGameplayTagWidget::FilterChildrenCheck

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 124 · prototype

```
UE_API bool SGameplayTagWidget::FilterChildrenCheck(TSharedPtr<FGameplayTagNode>)
```

[Разбор связанной реализации](symbols-0172.md#sym-171323)

Комментарий исходника

```
Returns true if this TagNode has any children that match the current filter
```

<a id="sym-171582"></a>

## SGameplayTagWidget::IsAddingNewTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 127 · prototype

```
UE_API bool SGameplayTagWidget::IsAddingNewTag() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171366)

Комментарий исходника

```
Returns true if we're currently adding a new tag to an INI file
```

<a id="sym-171583"></a>

## SGameplayTagWidget::RefreshTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 130 · prototype

```
UE_API void SGameplayTagWidget::RefreshTags()
```

[Разбор связанной реализации](symbols-0172.md#sym-171357)

Комментарий исходника

```
Refreshes the tags that should be displayed by the widget
```

<a id="sym-171584"></a>

## SGameplayTagWidget::RefreshOnNextTick

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 133 · prototype

```
UE_API void SGameplayTagWidget::RefreshOnNextTick()
```

[Разбор связанной реализации](symbols-0172.md#sym-171371)

Комментарий исходника

```
Forces the widget to refresh its tags on the next tick
```

<a id="sym-171585"></a>

## SGameplayTagWidget::GetWidgetToFocusOnOpen

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 136 · prototype

```
UE_API TSharedPtr<SWidget> SGameplayTagWidget::GetWidgetToFocusOnOpen()
```

[Разбор связанной реализации](symbols-0172.md#sym-171374)

Комментарий исходника

```
Gets the widget to focus once the menu opens.
```

<a id="sym-171586"></a>

## SGameplayTagWidget::VerifyAssetTagValidity

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 141 · prototype

```
UE_API void SGameplayTagWidget::VerifyAssetTagValidity()
```

[Разбор связанной реализации](symbols-0172.md#sym-171375)

Комментарий исходника

```
Verify the tags are all valid and if not prompt the user.
```

<a id="sym-171587"></a>

## SGameplayTagWidget::FilterTagTree

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 144 · prototype

```
UE_API void SGameplayTagWidget::FilterTagTree()
```

[Разбор связанной реализации](symbols-0172.md#sym-171322)

Комментарий исходника

```
Filters the tree view based on the current filter text.
```

<a id="sym-171588"></a>

## SGameplayTagWidget::GetGameplayTagsEditorStateIni

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 150 · prototype

```
UE_API const FString & SGameplayTagWidget::GetGameplayTagsEditorStateIni()
```

[Разбор связанной реализации](symbols-0172.md#sym-171350)

Комментарий исходника

```
Filename of ini file to store state of the UI
```

<a id="sym-171589"></a>

## SGameplayTagWidget::OnGenerateRow

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 234 · prototype

```
UE_API TSharedRef<ITableRow> SGameplayTagWidget::OnGenerateRow(TSharedPtr<FGameplayTagNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0172.md#sym-171325)

Комментарий исходника

```
Generate a row widget for the specified item node and table

@param InItem		Tag node to generate a row widget for
@param OwnerTable	Table that owns the row

@return Generated row widget for the item node
```

<a id="sym-171590"></a>

## SGameplayTagWidget::OnGetChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 242 · prototype

```
UE_API void SGameplayTagWidget::OnGetChildren(TSharedPtr<FGameplayTagNode> InItem,TArray<TSharedPtr<FGameplayTagNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0172.md#sym-171326)

Комментарий исходника

```
Get children nodes of the specified node

@param InItem		Node to get children of
@param OutChildren	[OUT] Array of children nodes, if any
```

<a id="sym-171591"></a>

## SGameplayTagWidget::OnTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 250 · prototype

```
UE_API void SGameplayTagWidget::OnTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

[Разбор связанной реализации](symbols-0172.md#sym-171327)

Комментарий исходника

```
Called via delegate when the status of a check box in a row changes

@param NewCheckState	New check box state
@param NodeChanged	Node that was checked/unchecked
```

<a id="sym-171592"></a>

## SGameplayTagWidget::IsTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 259 · prototype

```
UE_API ECheckBoxState SGameplayTagWidget::IsTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171331)

Комментарий исходника

```
Called via delegate to determine the checkbox state of the specified node

@param Node	Node to find the checkbox state of

@return Checkbox state of the specified node
```

<a id="sym-171593"></a>

## SGameplayTagWidget::IsExactTagInCollection

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 264 · prototype

```
UE_API bool SGameplayTagWidget::IsExactTagInCollection(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171332)

Комментарий исходника

```
@return true if the exact Tag provided is included in any of the tag containers the widget is editing.
```

<a id="sym-171594"></a>

## SGameplayTagWidget::OnAllowChildrenTagCheckStatusChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 272 · prototype

```
UE_API void SGameplayTagWidget::OnAllowChildrenTagCheckStatusChanged(ECheckBoxState NewCheckState,TSharedPtr<FGameplayTagNode> NodeChanged)
```

[Разбор связанной реализации](symbols-0172.md#sym-171333)

Комментарий исходника

```
Called via delegate when the status of the allow non-restricted children check box in a row changes

@param NewCheckState	New check box state
@param NodeChanged	Node that was checked/unchecked
```

<a id="sym-171595"></a>

## SGameplayTagWidget::IsAllowChildrenTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 281 · prototype

```
UE_API ECheckBoxState SGameplayTagWidget::IsAllowChildrenTagChecked(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171334)

Комментарий исходника

```
Called via delegate to determine the non-restricted children checkbox state of the specified node

@param Node	Node to find the non-restricted children checkbox state of

@return Non-restricted children heckbox state of the specified node
```

<a id="sym-171596"></a>

## SGameplayTagWidget::DetermineAllowChildrenVisible

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 284 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineAllowChildrenVisible(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171335)

Комментарий исходника

```
Helper function to determine the visibility of the checkbox for allowing non-restricted children of restricted gameplay tags
```

<a id="sym-171597"></a>

## SGameplayTagWidget::OnTagChecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 291 · prototype

```
UE_API void SGameplayTagWidget::OnTagChecked(TSharedPtr<FGameplayTagNode> NodeChecked)
```

[Разбор связанной реализации](symbols-0172.md#sym-171328)

Комментарий исходника

```
Helper function called when the specified node is checked

@param NodeChecked	Node that was checked by the user
```

<a id="sym-171598"></a>

## SGameplayTagWidget::OnTagUnchecked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 298 · prototype

```
UE_API void SGameplayTagWidget::OnTagUnchecked(TSharedPtr<FGameplayTagNode> NodeUnchecked)
```

[Разбор связанной реализации](symbols-0172.md#sym-171329)

Комментарий исходника

```
Helper function called when the specified node is unchecked

@param NodeUnchecked	Node that was unchecked by the user
```

<a id="sym-171599"></a>

## SGameplayTagWidget::UncheckChildren

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 306 · prototype

```
UE_API void SGameplayTagWidget::UncheckChildren(TSharedPtr<FGameplayTagNode> NodeUnchecked,FGameplayTagContainer & EditableContainer)
```

[Разбор связанной реализации](symbols-0172.md#sym-171330)

Комментарий исходника

```
Recursive function to uncheck all child tags

@param NodeUnchecked	Node that was unchecked by the user
@param EditableContainer The container we are removing the tags from
```

<a id="sym-171600"></a>

## SGameplayTagWidget::GetTagTextColour

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 315 · prototype

```
UE_API FSlateColor SGameplayTagWidget::GetTagTextColour(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171337)

Комментарий исходника

```
Called via delegate to determine the text colour of the specified node

@param Node	Node to find the colour of

@return Text colour of the specified node
```

<a id="sym-171601"></a>

## SGameplayTagWidget::OnClearAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 318 · prototype

```
UE_API FReply SGameplayTagWidget::OnClearAllClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171336)

Комментарий исходника

```
Called when the user clicks the "Clear All" button; Clears all tags
```

<a id="sym-171602"></a>

## SGameplayTagWidget::OnExpandAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 321 · prototype

```
UE_API FReply SGameplayTagWidget::OnExpandAllClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171338)

Комментарий исходника

```
Called when the user clicks the "Expand All" button; Expands the entire tag tree
```

<a id="sym-171603"></a>

## SGameplayTagWidget::OnCollapseAllClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 324 · prototype

```
UE_API FReply SGameplayTagWidget::OnCollapseAllClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171339)

Комментарий исходника

```
Called when the user clicks the "Collapse All" button; Collapses the entire tag tree
```

<a id="sym-171604"></a>

## SGameplayTagWidget::SetTagTreeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 331 · prototype

```
UE_API void SGameplayTagWidget::SetTagTreeItemExpansion(bool bExpand)
```

[Разбор связанной реализации](symbols-0172.md#sym-171347)

Комментарий исходника

```
Helper function to set the expansion state of the tree widget

@param bExpand If true, expand the entire tree; Otherwise, collapse the entire tree
```

<a id="sym-171605"></a>

## SGameplayTagWidget::SetTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 339 · prototype

```
UE_API void SGameplayTagWidget::SetTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node,bool bExpand)
```

[Разбор связанной реализации](symbols-0172.md#sym-171348)

Комментарий исходника

```
Helper function to set the expansion state of a specific node

@param Node		Node to set the expansion state of
@param bExapnd	If true, expand the node; Otherwise, collapse the node
```

<a id="sym-171606"></a>

## SGameplayTagWidget::LoadSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 342 · prototype

```
UE_API void SGameplayTagWidget::LoadSettings()
```

[Разбор связанной реализации](symbols-0172.md#sym-171349)

Комментарий исходника

```
Load settings for the tags
```

<a id="sym-171607"></a>

## SGameplayTagWidget::MigrateSettings

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 345 · prototype

```
UE_API void SGameplayTagWidget::MigrateSettings()
```

[Разбор связанной реализации](symbols-0172.md#sym-171351)

Комментарий исходника

```
Migrate settings
```

<a id="sym-171608"></a>

## SGameplayTagWidget::DetermineExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 348 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineExpandableUIVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171358)

Комментарий исходника

```
Helper function to determine the visibility of the expandable UI controls
```

<a id="sym-171609"></a>

## SGameplayTagWidget::DetermineAddNewSourceExpandableUIVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 351 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineAddNewSourceExpandableUIVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171359)

Комментарий исходника

```
Helper function to determine the visibility of the add new source expandable UI controls
```

<a id="sym-171610"></a>

## SGameplayTagWidget::DetermineAddNewTagWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 354 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineAddNewTagWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171360)

Комментарий исходника

```
Helper function to determine the visibility of the Add New Tag widget
```

<a id="sym-171611"></a>

## SGameplayTagWidget::DetermineAddNewSourceWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 357 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineAddNewSourceWidgetVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171361)

Комментарий исходника

```
Helper function to determine the visibility of the Add New Tag Source widget
```

<a id="sym-171612"></a>

## SGameplayTagWidget::DetermineTagTreeControlsVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 360 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineTagTreeControlsVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171362)

Комментарий исходника

```
Helper function to determine the visibility of the tag tree controls.
```

<a id="sym-171613"></a>

## SGameplayTagWidget::DetermineAddNewSubTagWidgetVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 363 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineAddNewSubTagWidgetVisibility(TSharedPtr<FGameplayTagNode> Node) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171363)

Комментарий исходника

```
Helper function to determine the visibility of the Add New Subtag widget
```

<a id="sym-171614"></a>

## SGameplayTagWidget::DetermineClearSelectionVisibility

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 366 · prototype

```
UE_API EVisibility SGameplayTagWidget::DetermineClearSelectionVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171364)

Комментарий исходника

```
Helper function to determine the visibility of the Clear Selection button
```

<a id="sym-171615"></a>

## SGameplayTagWidget::LoadTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 369 · prototype

```
UE_API void SGameplayTagWidget::LoadTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

[Разбор связанной реализации](symbols-0172.md#sym-171353)

Комментарий исходника

```
Recursive load function to go through all tags in the tree and set the expansion
```

<a id="sym-171616"></a>

## SGameplayTagWidget::SetDefaultTagNodeItemExpansion

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 372 · prototype

```
UE_API void SGameplayTagWidget::SetDefaultTagNodeItemExpansion(TSharedPtr<FGameplayTagNode> Node)
```

[Разбор связанной реализации](symbols-0172.md#sym-171352)

Комментарий исходника

```
Recursive function to go through all tags in the tree and set the expansion to default
```

<a id="sym-171617"></a>

## SGameplayTagWidget::OnExpansionChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 375 · prototype

```
UE_API void SGameplayTagWidget::OnExpansionChanged(TSharedPtr<FGameplayTagNode> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0172.md#sym-171354)

Комментарий исходника

```
Expansion changed callback
```

<a id="sym-171618"></a>

## SGameplayTagWidget::OnGameplayTagAdded

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 378 · prototype

```
UE_API void SGameplayTagWidget::OnGameplayTagAdded(const FString & TagName,const FString & TagComment,const FName & TagSource)
```

[Разбор связанной реализации](symbols-0172.md#sym-171356)

Комментарий исходника

```
Callback for when a new tag is added
```

<a id="sym-171619"></a>

## SGameplayTagWidget::OnAddSubtagClicked

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 381 · prototype

```
UE_API FReply SGameplayTagWidget::OnAddSubtagClicked(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171340)

Комментарий исходника

```
Callback when the user wants to add a subtag to an existing tag
```

<a id="sym-171620"></a>

## SGameplayTagWidget::MakeTagActionsMenu

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 384 · prototype

```
UE_API TSharedRef<SWidget> SGameplayTagWidget::MakeTagActionsMenu(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171341)

Комментарий исходника

```
Creates a dropdown menu to provide additional functionality for tags (renaming, deletion, search for references, etc.)
```

<a id="sym-171621"></a>

## SGameplayTagWidget::OnRenameTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 387 · prototype

```
UE_API void SGameplayTagWidget::OnRenameTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171342)

Комментарий исходника

```
Attempts to rename the tag through a dialog box
```

<a id="sym-171622"></a>

## SGameplayTagWidget::OnDeleteTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 390 · prototype

```
UE_API void SGameplayTagWidget::OnDeleteTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171343)

Комментарий исходника

```
Attempts to delete the specified tag
```

<a id="sym-171623"></a>

## SGameplayTagWidget::OnAddTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 393 · prototype

```
UE_API void SGameplayTagWidget::OnAddTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171344)

Комментарий исходника

```
Attempts to add the exact specified tag
```

<a id="sym-171624"></a>

## SGameplayTagWidget::OnRemoveTag

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 396 · prototype

```
UE_API void SGameplayTagWidget::OnRemoveTag(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171345)

Комментарий исходника

```
Attempts to remove the specified tag, but not the children
```

<a id="sym-171625"></a>

## SGameplayTagWidget::OnSearchForReferences

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 399 · prototype

```
UE_API void SGameplayTagWidget::OnSearchForReferences(TSharedPtr<FGameplayTagNode> InTagNode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171346)

Комментарий исходника

```
Searches for all references for the selected tag
```

<a id="sym-171626"></a>

## SGameplayTagWidget::CanSelectTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 402 · prototype

```
UE_API bool SGameplayTagWidget::CanSelectTags() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171365)

Комментарий исходника

```
Returns true if the user can select tags from the widget
```

<a id="sym-171627"></a>

## SGameplayTagWidget::GetAddTagSectionExpansionState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 405 · prototype

```
UE_API ECheckBoxState SGameplayTagWidget::GetAddTagSectionExpansionState() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171367)

Комментарий исходника

```
Determines if the expandable UI that contains the Add New Tag widget should be expanded or collapsed
```

<a id="sym-171628"></a>

## SGameplayTagWidget::OnAddTagSectionExpansionStateChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 408 · prototype

```
UE_API void SGameplayTagWidget::OnAddTagSectionExpansionStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0172.md#sym-171368)

Комментарий исходника

```
Callback for when the state of the expandable UI section changes
```

<a id="sym-171629"></a>

## SGameplayTagWidget::GetAddSourceSectionExpansionState

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 411 · prototype

```
UE_API ECheckBoxState SGameplayTagWidget::GetAddSourceSectionExpansionState() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171369)

Комментарий исходника

```
Determines if the expandable UI that contains the Add New Tag Source widget should be expanded or collapsed
```

<a id="sym-171630"></a>

## SGameplayTagWidget::OnAddSourceSectionExpansionStateChanged

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 414 · prototype

```
UE_API void SGameplayTagWidget::OnAddSourceSectionExpansionStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0172.md#sym-171370)

Комментарий исходника

```
Callback for when the state of the expandable tag source UI section changes
```

<a id="sym-171631"></a>

## SGameplayTagWidget::SetContainer

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 416 · prototype

```
UE_API void SGameplayTagWidget::SetContainer(FGameplayTagContainer * OriginalContainer,FGameplayTagContainer * EditedContainer,UObject * OwnerObj)
```

[Разбор связанной реализации](symbols-0172.md#sym-171355)

<a id="sym-171632"></a>

## SGameplayTagWidget::OpenRenameGameplayTagDialog

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 419 · prototype

```
UE_API void SGameplayTagWidget::OpenRenameGameplayTagDialog(TSharedPtr<FGameplayTagNode> GameplayTagNode) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171373)

Комментарий исходника

```
Opens a dialog window to rename the selected tag
```

<a id="sym-171633"></a>

## SGameplayTagWidget::OnGameplayTagRenamed

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 422 · prototype

```
UE_API void SGameplayTagWidget::OnGameplayTagRenamed(FString OldTagName,FString NewTagName)
```

[Разбор связанной реализации](symbols-0172.md#sym-171372)

Комментарий исходника

```
Delegate that is fired when a tag is successfully renamed
```

<a id="sym-171634"></a>

## SGameplayTagWidget::GetFilteredGameplayRootTags

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/Public/SGameplayTagWidget.h, строка 425 · prototype

```
UE_API void SGameplayTagWidget::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutNodes) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171376)

Комментарий исходника

```
Populate tag items from the gameplay tags manager.
```

<a id="sym-171635"></a>

## FBspDragHandler::FBspDragHandler

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspDragHandler.cpp, строка 8 · function

```
FBspDragHandler::FBspDragHandler()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-171636"></a>

## FBspDragHandler::Initialize

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspDragHandler.cpp, строка 12 · function

```
void FBspDragHandler::Initialize(TSharedRef<FBspBuilderType> BspBuilder)
```

AST · строки 12–24

```
14 Записывает в ToolTip значение FEditorClassUtils::GetTooltip(ABrush::StaticClass(), BspBuilder->ToolTipText )
15 Записывает в IconBrush значение BspBuilder->Icon
17 Вызывает GetContentToDrag.BindLambda( [ BspBuilder ] () { const bool bIsAdditive = true; const TWeakObjectPtr<UBrushBuilder> ActiveBrushBuilder = GEditor->FindBrushBuilder(BspBuilder->BuilderClass.Get()); return FBrushBuilderDragDropOp::New( ActiveBrushBuilder, BspBuilder->Icon, bIsAdditive ); })
```

<a id="sym-171637"></a>

## FBspDragHandler::Initialize::__anon72a71ec10102

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspDragHandler.cpp, строка 18 · function

```
FBspDragHandler::Initialize::__anon72a71ec10102()
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — [ BspBuilder ]
19 Объявляет — const bool bIsAdditive = true;
21 Объявляет — const TWeakObjectPtr<UBrushBuilder> ActiveBrushBuilder = GEditor->FindBrushBuilder(BspBuilder->BuilderClass.Get());
22 Возвращает FBrushBuilderDragDropOp::New( ActiveBrushBuilder, BspBuilder->Icon, bIsAdditive )
```

<a id="sym-171638"></a>

## FBspDragHandler::FBspDragHandler

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspDragHandler.h, строка 13 · prototype

```
FBspDragHandler::FBspDragHandler()
```

[Разбор связанной реализации](symbols-0172.md#sym-171635)

<a id="sym-171639"></a>

## FBspDragHandler::Initialize

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspDragHandler.h, строка 14 · prototype

```
void FBspDragHandler::Initialize(TSharedRef<FBspBuilderType> InBspBuilder)
```

[Разбор связанной реализации](symbols-0172.md#sym-171636)

<a id="sym-171640"></a>

## FBspMode::UsesToolkits

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspMode.h, строка 13 · function

```
bool FBspMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–13

```
13 Возвращает false
```

<a id="sym-171641"></a>

## FBspMode::UsesPropertyWidgets

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspMode.h, строка 15 · function

```
bool FBspMode::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-171642"></a>

## FBspBuilderType::FBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 20 · function

```
FBspBuilderType::FBspBuilderType(UClass * InBuilderClass,const FText & InText,const FText & InToolTipText,const FSlateBrush * InIcon)
```

AST · строки 20–31

```
25 Инициализирует — : BuilderClass(InBuilderClass) , BuilderClassName(InBuilderClass ? InBuilderClass->GetFName() : NAME_None) , Text(InText) , ToolTipText(InToolTipText) , Icon(InIcon)
30 Пустое тело функции.
```

<a id="sym-171643"></a>

## FBspModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 33 · function

```
void FBspModeModule::StartupModule()
```

AST · строки 33–57

```
35 Вызывает FBspModeStyle::Initialize()
36 Записывает в CategoryName значение "Geometry"
47 Объявляет — FPlacementCategoryInfo CategoryInfo (LOCTEXT("PlacementMode_Geometry", "Geometry"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.BSP"), CategoryName, TEXT("PMGeometry"), 35);
48 Вызывает IPlacementModeModule::Get().RegisterPlacementCategory( CategoryInfo )
50 Вызывает RegisterBspBuilderType(UCubeBuilder::StaticClass(), LOCTEXT("CubeBuilderName", "Box"), LOCTEXT("CubeBuilderToolTip", "Make a box brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.BoxBrush")))
51 Вызывает RegisterBspBuilderType(UConeBuilder::StaticClass(), LOCTEXT("ConeBuilderName", "Cone"), LOCTEXT("ConeBuilderToolTip", "Make a cone brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.ConeBrush")))
52 Вызывает RegisterBspBuilderType(UCylinderBuilder::StaticClass(), LOCTEXT("CylinderBuilderName", "Cylinder"), LOCTEXT("CylinderBuilderToolTip", "Make a cylinder brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.CylinderBrush")))
53 Вызывает RegisterBspBuilderType(UCurvedStairBuilder::StaticClass(), LOCTEXT("CurvedStairBuilderName", "Curved Stair"), LOCTEXT("CurvedStairBuilderToolTip", "Make a curved stair brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.CurvedStairBrush")))
54 Вызывает RegisterBspBuilderType(ULinearStairBuilder::StaticClass(), LOCTEXT("LinearStairBuilderName", "Linear Stair"), LOCTEXT("LinearStairBuilderToolTip", "Make a linear stair brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.LinearStairBrush")))
55 Вызывает RegisterBspBuilderType(USpiralStairBuilder::StaticClass(), LOCTEXT("SpiralStairBuilderName", "Spiral Stair"), LOCTEXT("SpiralStairBuilderToolTip", "Make a spiral stair brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.SpiralStairBrush")))
56 Вызывает RegisterBspBuilderType(UTetrahedronBuilder::StaticClass(), LOCTEXT("SphereBuilderName", "Sphere"), LOCTEXT("SphereBuilderToolTip", "Make a sphere brush"), FBspModeStyle::Get().GetBrush(TEXT("BspMode.SphereBrush")))
```

<a id="sym-171644"></a>

## FBspModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 59 · function

```
void FBspModeModule::ShutdownModule()
```

AST · строки 59–68

```
61 Вызывает IPlacementModeModule::Get().UnregisterPlacementCategory( CategoryName )
62 Перебор — for (const FName BuilderClassName : BspBuilderTypesToUnregisterOnShutdown)
64   Вызывает UnregisterBspBuilderType(BuilderClassName)
66 Вызывает BspBuilderTypes.Empty()
67 Вызывает BspBuilderTypesToUnregisterOnShutdown.Empty()
```

<a id="sym-171645"></a>

## FBspModeModule::RegisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 71 · function

```
void FBspModeModule::RegisterBspBuilderType(class UClass * InBuilderClass,const FText & InBuilderName,const FText & InBuilderTooltip,const FSlateBrush * InBuilderIcon)
```

AST · строки 71–86

```
73 Вызывает check(InBuilderClass->IsChildOf(UBrushBuilder::StaticClass()))
74 Объявляет — const TSharedPtr<FBspBuilderType> BuilderType = MakeShareable(new FBspBuilderType(InBuilderClass, InBuilderName, InBuilderTooltip, InBuilderIcon));
75 Вызывает BspBuilderTypes.Add( BuilderType )
76 Объявляет — const TSharedPtr<FBspDragHandler> Handler = MakeShared<FBspDragHandler>();
77 Вызывает Handler->Initialize( BuilderType.ToSharedRef() )
78 Объявляет — const FString Name = "BSP_" + BuilderType->Text.ToString();
80 Объявляет — static int32 SortOrder = 0;
82 Записывает в BuilderType->PlaceableItem значение MakeShared<FPlaceableItem>( Handler, SortOrder++, BuilderType->Text, Name )
83 Записывает в BuilderType->PlacementModeID значение IPlacementModeModule::Get().RegisterPlaceableItem( CategoryName, BuilderType->PlaceableItem.ToSharedRef() )
85 Вызывает BspBuilderTypesToUnregisterOnShutdown.Add( BuilderType->BuilderClassName )
```

<a id="sym-171646"></a>

## FBspModeModule::UnregisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 89 · function

```
void FBspModeModule::UnregisterBspBuilderType(const FName InBuilderClassName)
```

AST · строки 89–112

```
91 Перебор — for ( TSharedPtr<FBspBuilderType> BuilderType : BspBuilderTypes )
93   Если ( BuilderType.IsValid() && BuilderType->PlaceableItem.IsValid() && BuilderType->BuilderClassName == InBuilderClassName )
95     Если ( BuilderType->PlacementModeID.IsSet() )
97       Вызывает IPlacementModeModule::Get().UnregisterPlaceableItem( BuilderType->PlacementModeID.GetValue() )
103 Если (UObjectInitialized())
105   Вызывает BspBuilderTypes.RemoveAll( [InBuilderClassName](const TSharedPtr<FBspBuilderType>& RemovalCandidate) -> bool { return RemovalCandidate.IsValid() && RemovalCandidate->BuilderClassName == InBuilderClassName; } )
```

<a id="sym-171647"></a>

## FBspModeModule::UnregisterBspBuilderType::__anonb25405100102

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 107 · function

```
bool FBspModeModule::UnregisterBspBuilderType::__anonb25405100102(const TSharedPtr<FBspBuilderType>& RemovalCandidate)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [InBuilderClassName]
108 Возвращает RemovalCandidate.IsValid() && RemovalCandidate->BuilderClassName == InBuilderClassName
```

<a id="sym-171648"></a>

## FBspModeModule::GetBspBuilderTypes

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 115 · function

```
const TArray<TSharedPtr<FBspBuilderType>> & FBspModeModule::GetBspBuilderTypes()
```

Границы Ctags · строки 115–118

```
117 Возвращает BspBuilderTypes
```

<a id="sym-171649"></a>

## FBspModeModule::FindBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 121 · function

```
TSharedPtr<FBspBuilderType> FBspModeModule::FindBspBuilderType(UClass * InBuilderClass) const
```

AST · строки 121–131

```
123 Объявляет — const TSharedPtr<FBspBuilderType>* FoundBuilder = BspBuilderTypes.FindByPredicate( [InBuilderClass] ( const TSharedPtr<FBspBuilderType>& FindCandidate ) -> bool { return (FindCandidate->BuilderClass == InBuilderClass); } );
130 Возвращает FoundBuilder != nullptr ? *FoundBuilder : TSharedPtr<FBspBuilderType>()
```

<a id="sym-171650"></a>

## FBspModeModule::FindBspBuilderType::__anonb25405100202

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 125 · function

```
bool FBspModeModule::FindBspBuilderType::__anonb25405100202( const TSharedPtr<FBspBuilderType>& FindCandidate )
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [InBuilderClass]
126 Возвращает (FindCandidate->BuilderClass == InBuilderClass)
```

<a id="sym-171651"></a>

## IMPLEMENT_MODULE

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.cpp, строка 133 · prototype

```
IMPLEMENT_MODULE(FBspModeModule,BspMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-171652"></a>

## FBspBuilderType::FBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 19 · prototype

```
FBspBuilderType::FBspBuilderType(class UClass * InBuilderClass,const FText & InText,const FText & InToolTipText,const FSlateBrush * InIcon)
```

[Разбор связанной реализации](symbols-0172.md#sym-171642)

<a id="sym-171653"></a>

## FBspModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 48 · prototype

```
void FBspModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0172.md#sym-171643)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-171654"></a>

## FBspModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 49 · prototype

```
void FBspModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0172.md#sym-171644)

<a id="sym-171655"></a>

## FBspModeModule::RegisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 52 · prototype

```
void FBspModeModule::RegisterBspBuilderType(class UClass * InBuilderClass,const FText & InBuilderName,const FText & InBuilderTooltip,const FSlateBrush * InBuilderIcon)
```

[Разбор связанной реализации](symbols-0172.md#sym-171645)

Комментарий исходника

```
IBspModeModule interface
```

<a id="sym-171656"></a>

## FBspModeModule::UnregisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 53 · prototype

```
void FBspModeModule::UnregisterBspBuilderType(class FName InBuilderClassName)
```

[Разбор связанной реализации](symbols-0172.md#sym-171646)

<a id="sym-171657"></a>

## FBspModeModule::GetBspBuilderTypes

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 55 · prototype

```
const TArray<TSharedPtr<FBspBuilderType>> & FBspModeModule::GetBspBuilderTypes()
```

[Разбор связанной реализации](symbols-0172.md#sym-171648)

<a id="sym-171658"></a>

## FBspModeModule::FindBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeModule.h, строка 56 · prototype

```
TSharedPtr<FBspBuilderType> FBspModeModule::FindBspBuilderType(UClass * InBuilderClass) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171649)

<a id="sym-171659"></a>

## FBspModeStyle::Initialize

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeStyle.cpp, строка 20 · function

```
void FBspModeStyle::Initialize()
```

AST · строки 20–123

```
23 Если ( StyleSet.IsValid() )
25   Завершает вызов без значения
28 Записывает в StyleSet значение MakeShareable( new FSlateStyleSet("BspModeStyle") )
29 Вызывает StyleSet->SetContentRoot( FPaths::EngineContentDir() / TEXT("Editor/Slate") )
30 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
34 Объявляет — const FVector2D Icon5x16(5.0f, 16.0f);
35 Объявляет — const FVector2D Icon8x4(8.0f, 4.0f);
36 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
37 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
38 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
39 Объявляет — const FVector2D Icon12x16(12.0f, 16.0f);
40 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
41 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
42 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
43 Объявляет — const FVector2D Icon22x22(22.0f, 22.0f);
44 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
45 Объявляет — const FVector2D Icon25x25(25.0f, 25.0f);
46 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
47 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
48 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
49 Объявляет — const FVector2D Icon36x24(36.0f, 24.0f);
50 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
53 Объявляет — const FSlateColor DefaultForeground = FAppStyle::GetSlateColor("DefaultForeground");
54 Объявляет — const FSlateColor InvertedForeground = FAppStyle::GetSlateColor("InvertedForeground");
55 Объявляет — const FSlateColor SelectorColor = FAppStyle::GetSlateColor("SelectorColor");
56 Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor("SelectionColor");
57 Объявляет — const FSlateColor SelectionColor_Inactive = FAppStyle::GetSlateColor("SelectionColor_Inactive");
60 Объявляет — FTextBlockStyle NormalText = FTextBlockStyle() .SetFont( DEFAULT_FONT("Regular", 9 ) ) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor( FLinearColor( 0.02f, 0.3f, 0.0f ) ) .SetHighlightShape( BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f/8.f) ) );
68 Вызывает StyleSet->Set( "BspMode.BoxBrush", new IMAGE_BRUSH( "Icons/icon_box_40x", Icon40x40 ) )
69 Вызывает StyleSet->Set( "BspMode.BoxBrush.Small", new IMAGE_BRUSH( "Icons/icon_box_40x", Icon20x20 ) )
70 Вызывает StyleSet->Set( "BspMode.ConeBrush", new IMAGE_BRUSH( "Icons/icon_cone_40x", Icon40x40 ) )
71 Вызывает StyleSet->Set( "BspMode.ConeBrush.Small", new IMAGE_BRUSH( "Icons/icon_cone_40x", Icon20x20 ) )
72 Вызывает StyleSet->Set( "BspMode.CylinderBrush", new IMAGE_BRUSH( "Icons/icon_cylinder_40x", Icon40x40 ) )
73 Вызывает StyleSet->Set( "BspMode.CylinderBrush.Small", new IMAGE_BRUSH( "Icons/icon_cylinder_40x", Icon20x20 ) )
74 Вызывает StyleSet->Set( "BspMode.CurvedStairBrush", new IMAGE_BRUSH( "Icons/icon_curvedstair_40x", Icon40x40 ) )
75 Вызывает StyleSet->Set( "BspMode.CurvedStairBrush.Small", new IMAGE_BRUSH( "Icons/icon_curvedstair_40x", Icon20x20 ) )
76 Вызывает StyleSet->Set( "BspMode.LinearStairBrush", new IMAGE_BRUSH( "Icons/icon_stair_40x", Icon40x40 ) )
77 Вызывает StyleSet->Set( "BspMode.LinearStairBrush.Small", new IMAGE_BRUSH( "Icons/icon_stair_40x", Icon20x20 ) )
78 Вызывает StyleSet->Set( "BspMode.SpiralStairBrush", new IMAGE_BRUSH( "Icons/icon_spiralstair_40x", Icon40x40 ) )
79 Вызывает StyleSet->Set( "BspMode.SpiralStairBrush.Small", new IMAGE_BRUSH( "Icons/icon_spiralstair_40x", Icon20x20 ) )
80 Вызывает StyleSet->Set( "BspMode.VolumetricBrush", new IMAGE_BRUSH( "Icons/icon_volumetric_40x", Icon40x40 ) )
81 Вызывает StyleSet->Set( "BspMode.VolumetricBrush.Small", new IMAGE_BRUSH( "Icons/icon_volumetric_40x", Icon20x20 ) )
82 Вызывает StyleSet->Set( "BspMode.SphereBrush", new IMAGE_BRUSH( "Icons/icon_sphere_40x", Icon40x40 ) )
83 Вызывает StyleSet->Set( "BspMode.SphereBrush.Small", new IMAGE_BRUSH( "Icons/icon_sphere_40x", Icon20x20 ) )
84 Вызывает StyleSet->Set( "BspMode.SheetBrush", new IMAGE_BRUSH( "Icons/icon_plane_40x", Icon40x40 ) )
85 Вызывает StyleSet->Set( "BspMode.SheetBrush.Small", new IMAGE_BRUSH( "Icons/icon_plane_40x", Icon20x20 ) )
87 Вызывает StyleSet->Set( "BspMode.CSGAdd", new IMAGE_BRUSH( "Icons/icon_csgadd_40x", Icon40x40) )
88 Вызывает StyleSet->Set( "BspMode.CSGAdd.Small", new IMAGE_BRUSH( "Icons/icon_csgadd_40x", Icon20x20) )
89 Вызывает StyleSet->Set( "BspMode.CSGSubtract", new IMAGE_BRUSH( "Icons/icon_csgsubtract_40x", Icon40x40 ) )
90 Вызывает StyleSet->Set( "BspMode.CSGSubtract.Small", new IMAGE_BRUSH( "Icons/icon_csgsubtract_40x", Icon20x20 ) )
91 Вызывает StyleSet->Set( "BspMode.CSGIntersect", new IMAGE_BRUSH( "Icons/icon_csgintersect_40x", Icon40x40 ) )
92 Вызывает StyleSet->Set( "BspMode.CSGIntersect.Small", new IMAGE_BRUSH( "Icons/icon_csgintersect_40x", Icon20x20 ) )
93 Вызывает StyleSet->Set( "BspMode.CSGDeintersect", new IMAGE_BRUSH( "Icons/icon_csgdeIntersect_40x", Icon40x40 ) )
94 Вызывает StyleSet->Set( "BspMode.CSGDeintersect.Small", new IMAGE_BRUSH( "Icons/icon_csgdeIntersect_40x", Icon20x20 ) )
96 Вызывает StyleSet->Set( "BspMode.BrushEditMode", new IMAGE_BRUSH( "Icons/icon_editgeometry_40x", Icon40x40 ) )
97 Вызывает StyleSet->Set( "BspMode.BrushEditMode.Small", new IMAGE_BRUSH( "Icons/icon_editgeometry_40x", Icon20x20 ) )
98 Вызывает StyleSet->Set( "BspMode.TextureAlignmentMode", new IMAGE_BRUSH( "Icons/icon_texturealign_40x", Icon40x40 ) )
99 Вызывает StyleSet->Set( "BspMode.TextureAlignmentMode.Small", new IMAGE_BRUSH( "Icons/icon_texturealign_40x", Icon20x20 ) )
101 Вызывает StyleSet->Set( "BspMode.AddVolume", new IMAGE_BRUSH( "Icons/icon_volume_40x", Icon40x40 ) )
102 Вызывает StyleSet->Set( "BspMode.AddVolume.Small", new IMAGE_BRUSH( "Icons/icon_volume_40x", Icon20x20 ) )
104 Вызывает StyleSet->Set( "BspMode.TableRow", FTableRowStyle() .SetEvenRowBackgroundBrush( FSlateNoResource() ) .SetEvenRowBackgroundHoveredBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f) ) ) .SetOddRowBackgroundBrush( FSlateNoResource() ) .SetOddRowBackgroundHoveredBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, FLinearColor(1.0f, 1.0f, 1.0f, 0.1f) ) ) .SetSelectorFocusedBrush( BORDER_BRUSH( "Common/Selector", FMargin(4.f/16.f), SelectorColor ) ) .SetActiveBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, SelectionColor ) ) .SetActiveHoveredBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, SelectionColor ) ) .SetInactiveBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, SelectionColor_Inactive ) ) .SetInactiveHoveredBrush( IMAGE_BRUSH( "Common/Selection", Icon8x8, SelectionColor_Inactive ) ) .SetTextColor( DefaultForeground ) .SetSelectedTextColor( InvertedForeground ) )
118 Вызывает StyleSet->Set( "BspMode.ThumbnailShadow", new BOX_BRUSH( "ContentBrowser/ThumbnailShadow" , FMargin( 4.0f / 64.0f ) ) )
119 Вызывает StyleSet->Set( "BspMode.ThumbnailBackground", new IMAGE_BRUSH( "Common/ClassBackground_64x", FVector2D(64.f, 64.f), FLinearColor(0.75f, 0.75f, 0.75f, 1.0f) ) )
120 Вызывает StyleSet->Set( "BspMode.ThumbnailText", NormalText )
122 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-171660"></a>

## FBspModeStyle::Shutdown

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeStyle.cpp, строка 127 · function

```
void FBspModeStyle::Shutdown()
```

AST · строки 127–135

```
129 Если ( StyleSet.IsValid() )
131   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
132   Вызывает ensure( StyleSet.IsUnique() )
133   Вызывает StyleSet.Reset()
```

<a id="sym-171661"></a>

## FBspModeStyle::Get

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeStyle.cpp, строка 137 · function

```
const ISlateStyle & FBspModeStyle::Get()
```

Границы Ctags · строки 137–140

```
139 Возвращает *( StyleSet.Get() )
```

<a id="sym-171662"></a>

## FBspModeStyle::GetStyleSetName

Plugins/Editor/GeometryMode/Source/BspMode/Private/BspModeStyle.cpp, строка 142 · function

```
const FName & FBspModeStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–145

```
144 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-171663"></a>

## SBspBuilderListView::SupportsKeyboardFocus

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 21 · function

```
bool SBspBuilderListView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-171664"></a>

## SBspBuilderListView::OnKeyDown

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 22 · function

```
FReply SBspBuilderListView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FReply::Unhandled()
```

<a id="sym-171665"></a>

## SBspButton::SLATE_BEGIN_ARGS

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 30 · function

```
SBspButton::SLATE_BEGIN_ARGS(SBspButton)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-171666"></a>

## SBspButton::SLATE_END_ARGS

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 31 · function

```
SBspButton::SLATE_END_ARGS()
```

Границы Ctags · строки 31–40

```
35 Записывает в BspBuilder значение InBspBuilder
36 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle(&FAppStyle::Get(), "PlacementBrowser.Asset") .Cursor( EMouseCursor::GrabHand ) )
```

<a id="sym-171667"></a>

## SBspButton::OnMouseButtonDown

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 42 · function

```
FReply SBspButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 42–55

```
44 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
46   Если (IsEnabled())
48     Вызывает Press()
51   Возвращает FReply::Handled().DetectDrag( SharedThis( this ), MouseEvent.GetEffectingButton() )
54 Возвращает FReply::Unhandled()
```

<a id="sym-171668"></a>

## SBspButton::OnMouseButtonUp

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 57 · function

```
FReply SBspButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 57–61

```
59 Вызывает SButton::OnMouseButtonUp(MyGeometry, MouseEvent)
60 Возвращает FReply::Unhandled()
```

<a id="sym-171669"></a>

## SBspButton::OnDragDetected

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 63 · function

```
FReply SBspButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 63–79

```
66 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
68   Если (BspBuilder.IsValid())
70     Объявляет — TWeakObjectPtr<UBrushBuilder> ActiveBrushBuilder = GEditor->FindBrushBuilder(BspBuilder->BuilderClass.Get());
71     Если (ActiveBrushBuilder.IsValid())
73       Возвращает FReply::Handled().BeginDragDrop(FBrushBuilderDragDropOp::New(ActiveBrushBuilder, BspBuilder->Icon, true /*IsAdditive*/))
78 Возвращает FReply::Unhandled()
```

<a id="sym-171670"></a>

## SBspPalette::Construct

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 85 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBspPalette::Construct(const FArguments & InArgs)
```

AST · строки 85–107

```
87 Объявляет — FBspModeModule& BspModeModule = FModuleManager::GetModuleChecked<FBspModeModule>("BspMode");
89 Записывает в ListViewWidget значение SNew(SBspBuilderListView) .ListItemsSource(&BspModeModule.GetBspBuilderTypes()) .OnGenerateRow(this, &SBspPalette::MakeListViewWidget)
94 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, ListViewWidget.ToSharedRef()) [ ListViewWidget.ToSharedRef() ] ] ]
```

<a id="sym-171671"></a>

## SBspPalette::MakeListViewWidget

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.cpp, строка 110 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SBspPalette::MakeListViewWidget(TSharedPtr<FBspBuilderType> BspBuilder,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 110–178

```
112 Вызывает check(BspBuilder.IsValid())
113 Вызывает check(BspBuilder->BuilderClass.IsValid())
115 Объявляет — TSharedRef< STableRow<TSharedPtr<FBspBuilderType>> > TableRowWidget = SNew( STableRow<TSharedPtr<FBspBuilderType>>, OwnerTable ) .Style(&FAppStyle::Get(), "PlacementBrowser.PlaceableItemRow") .Padding(FMargin(8.f, 2.f, 12.f, 2.f));
121 Объявляет — TSharedRef<SWidget> Content = SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("PlacementBrowser.Asset.Background")) .Cursor( EMouseCursor::GrabHand ) .Padding(0) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(8.0f, 4.f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride(40) .HeightOverride(40) [ SNew(SImage) .Image(BspBuilder->Icon) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PlacementBrowser.Asset.LabelBack")) .Padding(FMargin(9, 0, 0, 1)) .VAlign(VAlign_Center) [ SNew( STextBlock ) .TextStyle( FAppStyle::Get(), "PlacementBrowser.Asset.Name" ) .Text(BspBuilder->Text) ] ] ] ] +SOverlay::Slot() [ SNew(SBspButton, BspBuilder) .ToolTip(FEditorClassUtils::GetTooltip(ABrush::StaticClass(), BspBuilder->ToolTipText)) ];
175 Вызывает TableRowWidget->SetContent(Content)
177 Возвращает TableRowWidget
```

<a id="sym-171672"></a>

## SBspPalette::SLATE_BEGIN_ARGS

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.h, строка 19 · function

```
SBspPalette::SLATE_BEGIN_ARGS(SBspPalette)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-171673"></a>

## SBspPalette::SLATE_END_ARGS

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.h, строка 20 · prototype

```
SBspPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-171674"></a>

## SBspPalette::Construct

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.h, строка 22 · prototype

```
void SBspPalette::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-171675"></a>

## SBspPalette::MakeListViewWidget

Plugins/Editor/GeometryMode/Source/BspMode/Private/SBspPalette.h, строка 27 · prototype

```
TSharedRef<ITableRow> SBspPalette::MakeListViewWidget(TSharedPtr<struct FBspBuilderType> BspBuilder,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Make a widget for the list view display
```

<a id="sym-171676"></a>

## FBspModeStyle::Initialize

Plugins/Editor/GeometryMode/Source/BspMode/Public/BspModeStyle.h, строка 17 · prototype

```
UE_API void FBspModeStyle::Initialize()
```

[Разбор связанной реализации](symbols-0172.md#sym-171659)

<a id="sym-171677"></a>

## FBspModeStyle::Shutdown

Plugins/Editor/GeometryMode/Source/BspMode/Public/BspModeStyle.h, строка 18 · prototype

```
UE_API void FBspModeStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0172.md#sym-171660)

<a id="sym-171678"></a>

## FBspModeStyle::Get

Plugins/Editor/GeometryMode/Source/BspMode/Public/BspModeStyle.h, строка 20 · prototype

```
UE_API const ISlateStyle & FBspModeStyle::Get()
```

[Разбор связанной реализации](symbols-0172.md#sym-171661)

<a id="sym-171679"></a>

## FBspModeStyle::GetStyleSetName

Plugins/Editor/GeometryMode/Source/BspMode/Public/BspModeStyle.h, строка 22 · prototype

```
UE_API const FName & FBspModeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0172.md#sym-171662)

<a id="sym-171680"></a>

## IBspModeModule::RegisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Public/IBspModeModule.h, строка 14 · prototype

```
void IBspModeModule::RegisterBspBuilderType(class UClass * InBuilderClass,const FText & InBuilderName,const FText & InBuilderTooltip,const FSlateBrush * InBuilderIcon)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171681"></a>

## IBspModeModule::UnregisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Public/IBspModeModule.h, строка 16 · function

```
void IBspModeModule::UnregisterBspBuilderType(class UClass * InBuilderClass)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-171682"></a>

## IBspModeModule::UnregisterBspBuilderType

Plugins/Editor/GeometryMode/Source/BspMode/Public/IBspModeModule.h, строка 17 · prototype

```
void IBspModeModule::UnregisterBspBuilderType(FName InBuilderClassName)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-171683"></a>

## UGeomModifier::GetModifierDescription

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 65 · prototype

```
const FText & UGeomModifier::GetModifierDescription() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171956)

Комментарий исходника

```
@return		The modifier's description string.
```

<a id="sym-171684"></a>

## UGeomModifier::GetModifierTooltip

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 68 · prototype

```
const FText & UGeomModifier::GetModifierTooltip() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171957)

Комментарий исходника

```
@return		The modifier's tooltip string.
```

<a id="sym-171685"></a>

## UGeomModifier::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 71 · prototype

```
bool UGeomModifier::InputKey(class FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0172.md#sym-171959)

Комментарий исходника

```
@return		true if the key was handled by this editor mode tool.
```

<a id="sym-171686"></a>

## UGeomModifier::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 74 · prototype

```
bool UGeomModifier::InputDelta(class FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0172.md#sym-171960)

Комментарий исходника

```
@return		true if the delta was handled by this editor mode tool.
```

<a id="sym-171687"></a>

## UGeomModifier::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 79 · prototype

```
void UGeomModifier::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0172.md#sym-171966)

Комментарий исходника

```
Drawing functions to allow modifiers to have better control over the screen.
```

<a id="sym-171688"></a>

## UGeomModifier::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 80 · prototype

```
void UGeomModifier::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0172.md#sym-171967)

<a id="sym-171689"></a>

## UGeomModifier::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 87 · prototype

```
bool UGeomModifier::Apply()
```

[Разбор связанной реализации](symbols-0172.md#sym-171961)

Комментарий исходника

```
Applies the modifier.  Does nothing if the editor is not in geometry mode.

@return		true if something happened.
```

<a id="sym-171690"></a>

## UGeomModifier::Supports

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 90 · function

```
bool UGeomModifier::Supports()
```

Возвращает результат SupportsCurrentSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает SupportsCurrentSelection()
```

<a id="sym-171691"></a>

## UGeomModifier::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 95 · function

```
bool UGeomModifier::SupportsCurrentSelection()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-171692"></a>

## UGeomModifier::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 98 · prototype

```
void UGeomModifier::Initialize()
```

[Разбор связанной реализации](symbols-0172.md#sym-171958)

Комментарий исходника

```
Gives the individual modifiers a chance to do something the first time they are activated.
```

<a id="sym-171693"></a>

## UGeomModifier::StartModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 103 · prototype

```
bool UGeomModifier::StartModify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171964)

Комментарий исходника

```
Starts the modification of geometry data.
```

<a id="sym-171694"></a>

## UGeomModifier::EndModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 108 · prototype

```
bool UGeomModifier::EndModify()
```

[Разбор связанной реализации](symbols-0172.md#sym-171965)

Комментарий исходника

```
Ends the modification of geometry data.
```

<a id="sym-171695"></a>

## UGeomModifier::StartTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 113 · prototype

```
void UGeomModifier::StartTrans()
```

[Разбор связанной реализации](symbols-0172.md#sym-171975)

Комментарий исходника

```
Handles the starting of transactions against the selected ABrushes.
```

<a id="sym-171696"></a>

## UGeomModifier::EndTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 118 · prototype

```
void UGeomModifier::EndTrans()
```

[Разбор связанной реализации](symbols-0172.md#sym-171976)

Комментарий исходника

```
Handles the stopping of transactions against the selected ABrushes.
```

<a id="sym-171697"></a>

## UGeomModifier::StoreCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 123 · prototype

```
void UGeomModifier::StoreCurrentGeomSelections(TArray<struct FGeomSelection> & SelectionArray,FGeomObjectPtr go)
```

[Разбор связанной реализации](symbols-0172.md#sym-171977)

Комментарий исходника

```
Store the current geom selections (Edge, Vert and Poly)
```

<a id="sym-171698"></a>

## UGeomModifier::StoreAllCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 128 · prototype

```
void UGeomModifier::StoreAllCurrentGeomSelections()
```

[Разбор связанной реализации](symbols-0172.md#sym-171978)

Комментарий исходника

```
Store the current geom selections for all geom objects
```

<a id="sym-171699"></a>

## UGeomModifier::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 130 · function

```
void UGeomModifier::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-171700"></a>

## UGeomModifier::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 135 · function

```
void UGeomModifier::WasActivated()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-171701"></a>

## UGeomModifier::WasDeactivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 140 · function

```
void UGeomModifier::WasDeactivated()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-171702"></a>

## UGeomModifier::CacheBrushState

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 146 · prototype

```
void UGeomModifier::CacheBrushState()
```

[Разбор связанной реализации](symbols-0172.md#sym-171968)

Комментарий исходника

```
Stores the current state of the brush so that upon faulty operations, the
brush may be restored to its previous state
```

<a id="sym-171703"></a>

## UGeomModifier::RestoreBrushState

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 151 · prototype

```
void UGeomModifier::RestoreBrushState()
```

[Разбор связанной реализации](symbols-0172.md#sym-171969)

Комментарий исходника

```
Restores the brush to its cached state
```

<a id="sym-171704"></a>

## UGeomModifier::DoEdgesOverlap

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 156 · prototype

```
bool UGeomModifier::DoEdgesOverlap()
```

[Разбор связанной реализации](symbols-0172.md#sym-171970)

Комментарий исходника

```
@return		true if two edges in the shape overlap not at a vertex
```

<a id="sym-171705"></a>

## UGeomModifier::GeomError

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 164 · prototype

```
void UGeomModifier::GeomError(const FString & InErrorMsg)
```

[Разбор связанной реализации](symbols-0172.md#sym-171963)

Комментарий исходника

```
Interface for displaying error messages.

@param	InErrorMsg		The error message to display.
```

<a id="sym-171706"></a>

## UGeomModifier::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 169 · prototype

```
bool UGeomModifier::OnApply()
```

[Разбор связанной реализации](symbols-0172.md#sym-171962)

Комментарий исходника

```
Implements the modifier application.
```

<a id="sym-171707"></a>

## UGeomModifier::UpdatePivotOffset

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier.h, строка 174 · prototype

```
void UGeomModifier::UpdatePivotOffset()
```

[Разбор связанной реализации](symbols-0172.md#sym-171971)

Комментарий исходника

```
Updates the pivot offset of the selected brushes based on the current vertex positions
```

<a id="sym-171708"></a>

## UGeomModifier_Clip::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 40 · prototype

```
bool UGeomModifier_Clip::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172013)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171709"></a>

## UGeomModifier_Clip::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 41 · prototype

```
bool UGeomModifier_Clip::InputKey(class FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0173.md#sym-172016)

<a id="sym-171710"></a>

## UGeomModifier_Clip::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 42 · prototype

```
void UGeomModifier_Clip::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0173.md#sym-172017)

<a id="sym-171711"></a>

## UGeomModifier_Clip::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 43 · prototype

```
void UGeomModifier_Clip::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0173.md#sym-172018)

<a id="sym-171712"></a>

## UGeomModifier_Clip::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 44 · prototype

```
void UGeomModifier_Clip::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172019)

<a id="sym-171713"></a>

## UGeomModifier_Clip::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 45 · prototype

```
void UGeomModifier_Clip::WasActivated()
```

[Разбор связанной реализации](symbols-0173.md#sym-172012)

<a id="sym-171714"></a>

## UGeomModifier_Clip::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 47 · prototype

```
bool UGeomModifier_Clip::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172014)

<a id="sym-171715"></a>

## UGeomModifier_Clip::ApplyClip

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Clip.h, строка 52 · prototype

```
void UGeomModifier_Clip::ApplyClip(bool InSplit,bool InFlipNormal)
```

[Разбор связанной реализации](symbols-0173.md#sym-172015)

Комментарий исходника

```
@todo document
```

<a id="sym-171716"></a>

## UGeomModifier_Create::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Create.h, строка 20 · prototype

```
bool UGeomModifier_Create::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172024)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171717"></a>

## UGeomModifier_Create::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Create.h, строка 22 · prototype

```
bool UGeomModifier_Create::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172025)

<a id="sym-171718"></a>

## UGeomModifier_Delete::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Delete.h, строка 20 · prototype

```
bool UGeomModifier_Delete::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172021)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171719"></a>

## UGeomModifier_Delete::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Delete.h, строка 22 · prototype

```
bool UGeomModifier_Delete::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172022)

<a id="sym-171720"></a>

## UGeomModifier_Edit::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Edit.h, строка 25 · prototype

```
bool UGeomModifier_Edit::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0172.md#sym-171980)

<a id="sym-171721"></a>

## UGeomModifier_Edit::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Edit.h, строка 28 · prototype

```
bool UGeomModifier_Edit::InputDelta(class FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0172.md#sym-171981)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171722"></a>

## UGeomModifier_Extrude::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 31 · prototype

```
bool UGeomModifier_Extrude::InputDelta(class FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0172.md#sym-171983)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171723"></a>

## UGeomModifier_Extrude::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 32 · prototype

```
bool UGeomModifier_Extrude::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0172.md#sym-171984)

<a id="sym-171724"></a>

## UGeomModifier_Extrude::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 33 · prototype

```
void UGeomModifier_Extrude::Initialize()
```

[Разбор связанной реализации](symbols-0172.md#sym-171988)

<a id="sym-171725"></a>

## UGeomModifier_Extrude::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 34 · prototype

```
void UGeomModifier_Extrude::WasActivated()
```

[Разбор связанной реализации](symbols-0172.md#sym-171985)

<a id="sym-171726"></a>

## UGeomModifier_Extrude::WasDeactivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 35 · prototype

```
void UGeomModifier_Extrude::WasDeactivated()
```

[Разбор связанной реализации](symbols-0172.md#sym-171986)

<a id="sym-171727"></a>

## UGeomModifier_Extrude::CheckCoordinatesMode

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 38 · prototype

```
void UGeomModifier_Extrude::CheckCoordinatesMode()
```

[Разбор связанной реализации](symbols-0172.md#sym-171987)

Комментарий исходника

```
Check the coordinates mode is local and warn the user with a suppressible dialog if it is not
```

<a id="sym-171728"></a>

## UGeomModifier_Extrude::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 41 · prototype

```
bool UGeomModifier_Extrude::OnApply()
```

[Разбор связанной реализации](symbols-0172.md#sym-171989)

<a id="sym-171729"></a>

## UGeomModifier_Extrude::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Extrude.h, строка 44 · prototype

```
void UGeomModifier_Extrude::Apply(int32 InLength,int32 InSegments)
```

[Разбор связанной реализации](symbols-0172.md#sym-171991)

<a id="sym-171730"></a>

## UGeomModifier_Flip::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Flip.h, строка 20 · prototype

```
bool UGeomModifier_Flip::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172027)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171731"></a>

## UGeomModifier_Flip::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Flip.h, строка 22 · prototype

```
bool UGeomModifier_Flip::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172028)

<a id="sym-171732"></a>

## UGeomModifier_Lathe::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Lathe.h, строка 33 · prototype

```
bool UGeomModifier_Lathe::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0172.md#sym-171994)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171733"></a>

## UGeomModifier_Lathe::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Lathe.h, строка 34 · prototype

```
void UGeomModifier_Lathe::Initialize()
```

[Разбор связанной реализации](symbols-0172.md#sym-171995)

<a id="sym-171734"></a>

## UGeomModifier_Lathe::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Lathe.h, строка 36 · prototype

```
bool UGeomModifier_Lathe::OnApply()
```

[Разбор связанной реализации](symbols-0172.md#sym-171996)

<a id="sym-171735"></a>

## UGeomModifier_Lathe::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Lathe.h, строка 39 · prototype

```
void UGeomModifier_Lathe::Apply(int32 InTotalSegments,int32 InSegments,EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0172.md#sym-171997)

<a id="sym-171736"></a>

## UGeomModifier_Optimize::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Optimize.h, строка 21 · prototype

```
bool UGeomModifier_Optimize::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172036)

<a id="sym-171737"></a>

## UGeomModifier_Pen::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 52 · prototype

```
bool UGeomModifier_Pen::InputKey(class FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0173.md#sym-172005)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171738"></a>

## UGeomModifier_Pen::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 53 · prototype

```
void UGeomModifier_Pen::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0173.md#sym-172006)

<a id="sym-171739"></a>

## UGeomModifier_Pen::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 54 · prototype

```
void UGeomModifier_Pen::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0173.md#sym-172007)

<a id="sym-171740"></a>

## UGeomModifier_Pen::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 55 · prototype

```
bool UGeomModifier_Pen::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0172.md#sym-171999)

<a id="sym-171741"></a>

## UGeomModifier_Pen::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 56 · prototype

```
void UGeomModifier_Pen::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0173.md#sym-172008)

<a id="sym-171742"></a>

## UGeomModifier_Pen::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 57 · prototype

```
void UGeomModifier_Pen::WasActivated()
```

[Разбор связанной реализации](symbols-0172.md#sym-172000)

<a id="sym-171743"></a>

## UGeomModifier_Pen::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 59 · prototype

```
bool UGeomModifier_Pen::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172001)

<a id="sym-171744"></a>

## UGeomModifier_Pen::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Pen.h, строка 62 · prototype

```
void UGeomModifier_Pen::Apply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172002)

<a id="sym-171745"></a>

## UGeomModifier_Split::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Split.h, строка 20 · prototype

```
bool UGeomModifier_Split::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172030)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171746"></a>

## UGeomModifier_Split::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Split.h, строка 22 · prototype

```
bool UGeomModifier_Split::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172031)

<a id="sym-171747"></a>

## UGeomModifier_Triangulate::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Triangulate.h, строка 20 · prototype

```
bool UGeomModifier_Triangulate::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172033)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171748"></a>

## UGeomModifier_Triangulate::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Triangulate.h, строка 22 · prototype

```
bool UGeomModifier_Triangulate::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172034)

<a id="sym-171749"></a>

## UGeomModifier_Turn::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Turn.h, строка 20 · prototype

```
bool UGeomModifier_Turn::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172038)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171750"></a>

## UGeomModifier_Turn::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Turn.h, строка 22 · prototype

```
bool UGeomModifier_Turn::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172039)

<a id="sym-171751"></a>

## UGeomModifier_Weld::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Weld.h, строка 19 · prototype

```
bool UGeomModifier_Weld::SupportsCurrentSelection()
```

[Разбор связанной реализации](symbols-0173.md#sym-172041)

Комментарий исходника

```
~ Begin UGeomModifier Interface
```

<a id="sym-171752"></a>

## UGeomModifier_Weld::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Classes/GeomModifier_Weld.h, строка 21 · prototype

```
bool UGeomModifier_Weld::OnApply()
```

[Разбор связанной реализации](symbols-0173.md#sym-172042)

<a id="sym-171753"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogBrushEditing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-171754"></a>

## OrthoEqual

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 26 · function

```
bool OrthoEqual(ELevelViewportType ViewportType,const FVector & Vec0,const FVector & Vec1,float Tolerance=0.1f)
```

AST · строки 26–48

```
28 Объявляет — bool bResult = false;
29 Выбор ветви — switch (ViewportType)
31   Ветка LVT_OrthoXY
32   Ветка LVT_OrthoNegativeXY
33     Записывает в bResult значение FMath::Abs(Vec0.X - Vec1.X) < Tolerance && FMath::Abs(Vec0.Y - Vec1.Y) < Tolerance
34     Выходит из ближайшего цикла или switch — break;
35   Ветка LVT_OrthoXZ
36   Ветка LVT_OrthoNegativeXZ
37     Записывает в bResult значение FMath::Abs(Vec0.X - Vec1.X) < Tolerance && FMath::Abs(Vec0.Z - Vec1.Z) < Tolerance
38     Выходит из ближайшего цикла или switch — break;
39   Ветка LVT_OrthoYZ
40   Ветка LVT_OrthoNegativeYZ
41     Записывает в bResult значение FMath::Abs(Vec0.Y - Vec1.Y) < Tolerance && FMath::Abs(Vec0.Z - Vec1.Z) < Tolerance
42     Выходит из ближайшего цикла или switch — break;
43   Ветка default
44     Вызывает check(0)
45     Выходит из ближайшего цикла или switch — break;
47 Возвращает bResult
```

<a id="sym-171755"></a>

## UBrushEditingSubsystemImpl::UBrushEditingSubsystemImpl

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 50 · function

```
UBrushEditingSubsystemImpl::UBrushEditingSubsystemImpl()
```

AST · строки 50–53

```
51 Пустое тело функции.
```

<a id="sym-171756"></a>

## UBrushEditingSubsystemImpl::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 55 · function

```
void UBrushEditingSubsystemImpl::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-171757"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnBrushGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 60 · function

```
bool UBrushEditingSubsystemImpl::ProcessClickOnBrushGeometry(FEditorViewportClient * ViewportClient,HHitProxy * InHitProxy,const FViewportClick & Click)
```

AST · строки 60–113

```
64 Объявляет — bool bHandled = false;
65 Если (InHitProxy->IsA(HGeomPolyProxy::StaticGetType()))
67   Объявляет — HGeomPolyProxy* GeomHitProxy = (HGeomPolyProxy*)InHitProxy;
68   Если (GeomHitProxy->GetGeomObject())
70     Объявляет — FHitResult CheckResult(ForceInit);
71     Объявляет — FCollisionQueryParams BoxParams(SCENE_QUERY_STAT(ProcessClickTrace), false, GeomHitProxy->GetGeomObject()->ActualBrush);
72     Объявляет — bool bHit = ViewportClient->GetWorld()->SweepSingleByObjectType(CheckResult, Click.GetOrigin(), Click.GetOrigin() + Click.GetDirection() * HALF_WORLD_MAX, FQuat::Identity, FCollisionObjectQueryParams(ECC_WorldStatic), FCollisionShape::MakeBox(FVector(1.f)), BoxParams);
74     Если (bHit)
76       Записывает в GEditor->UnsnappedClickLocation значение CheckResult.Location
77       Записывает в GEditor->ClickLocation значение CheckResult.Location
78       Записывает в GEditor->ClickPlane значение FPlane(CheckResult.Location, CheckResult.Normal)
81     Если (!UE::Editor::ViewportSelectionUtilities::ClickActor(ViewportClient, GeomHitProxy->GetGeomObject()->ActualBrush, Click, false))
83       Вызывает ProcessClickOnGeomPoly(ViewportClient, GeomHitProxy, Click)
86     Вызывает ViewportClient->Invalidate(true, true)
89   Записывает в bHandled значение true
91 Иначе
91   Если (InHitProxy->IsA(HGeomEdgeProxy::StaticGetType()))
93     Объявляет — HGeomEdgeProxy* GeomHitProxy = (HGeomEdgeProxy*)InHitProxy;
95     Если (GeomHitProxy->GetGeomObject() != nullptr)
97       Если (!ProcessClickOnGeomEdge(ViewportClient, GeomHitProxy, Click))
99         Вызывает UE::Editor::ViewportSelectionUtilities::ClickActor(ViewportClient, GeomHitProxy->GetGeomObject()->ActualBrush, Click, true)
103     Записывает в bHandled значение true
105   Иначе
105     Если (InHitProxy->IsA(HGeomVertexProxy::StaticGetType()))
107       Вызывает ProcessClickOnGeomVertex(ViewportClient, (HGeomVertexProxy*)InHitProxy, Click)
109       Записывает в bHandled значение true
112 Возвращает bHandled
```

<a id="sym-171758"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 115 · function

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomPoly(FEditorViewportClient * ViewportClient,HGeomPolyProxy * GeomHitProxy,const FViewportClick & Click)
```

AST · строки 115–176

```
117 Если (GeomHitProxy == NULL)
119   Вызывает UE_LOGF(LogBrushEditing, Warning, "Invalid hitproxy")
120   Возвращает false
123 Если (!GeomHitProxy->GeomObjectWeakPtr.IsValid())
125   Возвращает false
129 Если (Click.GetKey() == EKeys::MiddleMouseButton && Click.IsAltDown())
131   Вызывает GEditor->SetPivot(GEditor->ClickLocation, true, false, true)
133   Возвращает true
135 Иначе
135   Если (Click.GetKey() == EKeys::LeftMouseButton && Click.IsControlDown() && Click.IsShiftDown() && !Click.IsAltDown())
137     Вызывает GEditor->SelectActor(GeomHitProxy->GetGeomObject()->GetActualBrush(), false, true)
139   Иначе
139     Если (Click.GetKey() == EKeys::LeftMouseButton)
142       Объявляет — FEdMode* Mode = GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
143       Если (Mode)
145         Если ((GeomHitProxy->GetGeomObject() != NULL) && (GeomHitProxy->GetGeomObject()->PolyPool.IsValidIndex(GeomHitProxy->PolyIndex) == true))
147           Вызывает Mode->GetCurrentTool()->StartTrans()
149           Если (!Click.IsControlDown())
151             Вызывает Mode->GetCurrentTool()->SelectNone()
154           Объявляет — FGeomPoly& gp = GeomHitProxy->GetGeomObject()->PolyPool[GeomHitProxy->PolyIndex];
155           Вызывает gp.Select(Click.IsControlDown() ? !gp.IsSelected() : true)
157           Вызывает Mode->SelectionChanged()
159           Вызывает Mode->GetCurrentTool()->EndTrans()
160           Вызывает ViewportClient->Invalidate(true, false)
162         Иначе
165           Объявляет — FString name = TEXT("UNKNOWN");
166           Если (GeomHitProxy->GetGeomObject()->GetActualBrush() != NULL)
168             Записывает в name значение GeomHitProxy->GetGeomObject()->GetActualBrush()->GetName()
170           Вызывает UE_LOGF(LogBrushEditing, Warning, "Invalid PolyIndex %d on %ls", GeomHitProxy->PolyIndex, *name)
175 Возвращает false
```

<a id="sym-171759"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 178 · function

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomEdge(FEditorViewportClient * ViewportClient,HGeomEdgeProxy * GeomHitProxy,const FViewportClick & Click)
```

AST · строки 178–239

```
181 Если (Click.GetKey() == EKeys::MiddleMouseButton && Click.IsAltDown())
183   Вызывает GEditor->SetPivot(GEditor->ClickLocation, true, false, true)
185   Возвращает true
187 Иначе
187   Если (Click.GetKey() == EKeys::LeftMouseButton && Click.IsControlDown() && Click.IsShiftDown() && !Click.IsAltDown())
189     Вызывает GEditor->SelectActor(GeomHitProxy->GetGeomObject()->GetActualBrush(), false, true)
191     Возвращает true
193   Иначе
193     Если (Click.GetKey() == EKeys::LeftMouseButton)
195       Объявляет — FEdMode* Mode = GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
197       Если (Mode)
199         Вызывает Mode->GetCurrentTool()->StartTrans()
201         Объявляет — const bool bControlDown = Click.IsControlDown();
202         Если (!bControlDown)
204           Вызывает Mode->GetCurrentTool()->SelectNone()
207         Объявляет — FGeomEdge& HitEdge = GeomHitProxy->GetGeomObject()->EdgePool[GeomHitProxy->EdgeIndex];
208         Вызывает HitEdge.Select(bControlDown ? !HitEdge.IsSelected() : true)
210         Если (ViewportClient->IsOrtho())
213           Цикл — for (int32 EdgeIndex = 0; EdgeIndex < GeomHitProxy->GetGeomObject()->EdgePool.Num(); ++EdgeIndex)
215             Если (EdgeIndex != GeomHitProxy->EdgeIndex)
217               Объявляет — FGeomEdge& GeomEdge = GeomHitProxy->GetGeomObject()->EdgePool[EdgeIndex];
218               Если (OrthoEqual(ViewportClient->ViewportType, GeomEdge.GetMid(), HitEdge.GetMid()))
220                 Вызывает GeomEdge.Select(bControlDown ? !GeomEdge.IsSelected() : true)
226         Вызывает Mode->SelectionChanged()
228         Вызывает Mode->GetCurrentTool()->EndTrans()
229         Вызывает ViewportClient->Invalidate(true, true)
230         Возвращает true
233       Возвращает false
238 Возвращает false
```

<a id="sym-171760"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 241 · function

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomVertex(FEditorViewportClient * ViewportClient,HGeomVertexProxy * GeomHitProxy,const FViewportClick & Click)
```

AST · строки 241–357

```
243 Если (GeomHitProxy->GetGeomObject() == nullptr)
245   Возвращает false
248 Если (!GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry))
250   Возвращает false
253 Объявляет — FEdModeGeometry* Mode = static_cast<FEdModeGeometry*>(GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry));
259 Если (Click.GetKey() == EKeys::RightMouseButton)
262   Если (GeomHitProxy->VertexIndex < 0 || GeomHitProxy->VertexIndex >= GeomHitProxy->GetGeomObject()->VertexPool.Num())
264     Вызывает UE_LOGF(LogBrushEditing, Warning, "Invalid InHitProxy->VertexIndex")
265     Возвращает false
268   Объявляет — FModeTool_GeometryModify* Tool = static_cast<FModeTool_GeometryModify*>(Mode->GetCurrentTool());
269   Вызывает Tool->StartTrans()
272   Объявляет — const FVector WorldLoc = GeomHitProxy->GetGeomObject()->GetActualBrush()->ActorToWorld().TransformPosition((FVector)GeomHitProxy->GetGeomObject()->VertexPool[GeomHitProxy->VertexIndex]);
274   Объявляет — FVector SnappedLoc = WorldLoc;
275   Вызывает FSnappingUtils::SnapPointToGrid(SnappedLoc, FVector(GEditor->GetGridSize()))
277   Объявляет — const FVector Delta = SnappedLoc - WorldLoc;
278   Вызывает GEditor->SetPivot(SnappedLoc, false, false)
280   Цикл — for (int32 VertexIndex = 0; VertexIndex < GeomHitProxy->GetGeomObject()->VertexPool.Num(); ++VertexIndex)
282     Объявляет — FGeomVertex& GeomVertex = GeomHitProxy->GetGeomObject()->VertexPool[VertexIndex];
283     Если (GeomVertex.IsSelected())
285       Обновляет GeomVertex операцией += с (FVector3f)Delta
289   Вызывает Tool->EndTrans()
290   Вызывает GeomHitProxy->GetGeomObject()->SendToSource()
291   Вызывает ViewportClient->Invalidate(true, true)
296   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GeoModeVertexSnap", "Vertex Snap"));
299   Вызывает GEditor->RebuildAlteredBSP()
303 Если (Click.GetKey() == EKeys::MiddleMouseButton && Click.IsAltDown())
307   Вызывает GEditor->SetPivot(GEditor->ClickLocation, true, false, true)
309   Возвращает true
311 Иначе
311   Если (Click.GetKey() == EKeys::LeftMouseButton && Click.IsControlDown() && Click.IsShiftDown() && !Click.IsAltDown())
313     Вызывает GEditor->SelectActor(GeomHitProxy->GetGeomObject()->GetActualBrush(), false, true)
315   Иначе
315     Если (Click.GetKey() == EKeys::LeftMouseButton)
317       Вызывает Mode->GetCurrentTool()->StartTrans()
320       Объявляет — const bool bControlDown = Click.IsControlDown();
321       Если (!bControlDown)
323         Вызывает Mode->GetCurrentTool()->SelectNone()
326       Объявляет — FGeomVertex& HitVertex = GeomHitProxy->GetGeomObject()->VertexPool[GeomHitProxy->VertexIndex];
327       Объявляет — bool bSelect = bControlDown ? !HitVertex.IsSelected() : true;
329       Вызывает HitVertex.Select(bSelect)
331       Если (ViewportClient->IsOrtho())
334         Цикл — for (int32 VertexIndex = 0; VertexIndex < GeomHitProxy->GetGeomObject()->VertexPool.Num(); ++VertexIndex)
336           Если (VertexIndex != GeomHitProxy->VertexIndex)
338             Объявляет — FGeomVertex& GeomVertex = GeomHitProxy->GetGeomObject()->VertexPool[VertexIndex];
339             Если (OrthoEqual(ViewportClient->ViewportType, (FVector)GeomVertex, (FVector)HitVertex))
341               Вызывает GeomVertex.Select(bSelect)
347       Вызывает Mode->SelectionChanged()
349       Вызывает Mode->GetCurrentTool()->EndTrans()
351       Вызывает ViewportClient->Invalidate(true, true)
353       Возвращает true
356 Возвращает false
```

<a id="sym-171761"></a>

## UBrushEditingSubsystemImpl::UpdateGeometryFromSelectedBrushes

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 359 · function

```
void UBrushEditingSubsystemImpl::UpdateGeometryFromSelectedBrushes()
```

AST · строки 359–368

```
361 Если (IsGeometryEditorModeActive())
364   Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
365   Вызывает Mode->GetFromSource()
```

<a id="sym-171762"></a>

## UBrushEditingSubsystemImpl::UpdateGeometryFromBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 370 · function

```
void UBrushEditingSubsystemImpl::UpdateGeometryFromBrush(ABrush * Brush)
```

AST · строки 370–391

```
373 Если (IsGeometryEditorModeActive())
378   Объявляет — FEdModeGeometry* GeomMode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
379   Объявляет — FEdModeGeometry::TGeomObjectIterator GeomModeIt = GeomMode->GeomObjectItor();
380   Цикл — for (; GeomModeIt; ++GeomModeIt)
382     Объявляет — FGeomObjectPtr Object = *GeomModeIt;
383     Если (Object->GetActualBrush() == Brush)
386       Вызывает Object->GetFromSource()
387       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-171763"></a>

## UBrushEditingSubsystemImpl::IsGeometryEditorModeActive

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 393 · function

```
bool UBrushEditingSubsystemImpl::IsGeometryEditorModeActive() const
```

AST · строки 393–396

```
395 Возвращает GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry)
```

<a id="sym-171764"></a>

## UBrushEditingSubsystemImpl::DeselectAllEditingGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 398 · function

```
void UBrushEditingSubsystemImpl::DeselectAllEditingGeometry()
```

AST · строки 398–408

```
400 Если (IsGeometryEditorModeActive())
402   Объявляет — FEdModeGeometry* Mode = GLevelEditorModeTools().GetActiveModeTyped<FEdModeGeometry>(FGeometryEditingModes::EM_Geometry);
403   Если (Mode)
405     Вызывает Mode->GeometrySelectNone(true, true)
```

<a id="sym-171765"></a>

## UBrushEditingSubsystemImpl::HandleActorDelete

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.cpp, строка 410 · function

```
bool UBrushEditingSubsystemImpl::HandleActorDelete()
```

AST · строки 410–420

```
412 Объявляет — bool bHandled = false;
414 Если (IsGeometryEditorModeActive())
416   Записывает в bHandled значение ((FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry))->ExecDelete()
419 Возвращает bHandled
```

<a id="sym-171766"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBrushEditing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-171767"></a>

## UBrushEditingSubsystemImpl::UBrushEditingSubsystemImpl

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 21 · prototype

```
UBrushEditingSubsystemImpl::UBrushEditingSubsystemImpl()
```

[Разбор связанной реализации](symbols-0172.md#sym-171755)

<a id="sym-171768"></a>

## UBrushEditingSubsystemImpl::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 23 · prototype

```
void UBrushEditingSubsystemImpl::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0172.md#sym-171756)

<a id="sym-171769"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnBrushGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 25 · prototype

```
bool UBrushEditingSubsystemImpl::ProcessClickOnBrushGeometry(FEditorViewportClient * ViewportClient,HHitProxy * InHitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0172.md#sym-171757)

<a id="sym-171770"></a>

## UBrushEditingSubsystemImpl::UpdateGeometryFromSelectedBrushes

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 27 · prototype

```
void UBrushEditingSubsystemImpl::UpdateGeometryFromSelectedBrushes()
```

[Разбор связанной реализации](symbols-0172.md#sym-171761)

<a id="sym-171771"></a>

## UBrushEditingSubsystemImpl::UpdateGeometryFromBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 28 · prototype

```
void UBrushEditingSubsystemImpl::UpdateGeometryFromBrush(ABrush * Brush)
```

[Разбор связанной реализации](symbols-0172.md#sym-171762)

<a id="sym-171772"></a>

## UBrushEditingSubsystemImpl::IsGeometryEditorModeActive

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 30 · prototype

```
bool UBrushEditingSubsystemImpl::IsGeometryEditorModeActive() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171763)

<a id="sym-171773"></a>

## UBrushEditingSubsystemImpl::DeselectAllEditingGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 32 · prototype

```
void UBrushEditingSubsystemImpl::DeselectAllEditingGeometry()
```

[Разбор связанной реализации](symbols-0172.md#sym-171764)

<a id="sym-171774"></a>

## UBrushEditingSubsystemImpl::HandleActorDelete

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 34 · prototype

```
bool UBrushEditingSubsystemImpl::HandleActorDelete()
```

[Разбор связанной реализации](symbols-0172.md#sym-171765)

<a id="sym-171775"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 37 · prototype

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomPoly(FEditorViewportClient * ViewportClient,HGeomPolyProxy * GeomHitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0172.md#sym-171758)

<a id="sym-171776"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 38 · prototype

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomEdge(FEditorViewportClient * ViewportClient,HGeomEdgeProxy * GeomHitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0172.md#sym-171759)

<a id="sym-171777"></a>

## UBrushEditingSubsystemImpl::ProcessClickOnGeomVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/BrushEditingSubsystemImpl.h, строка 39 · prototype

```
bool UBrushEditingSubsystemImpl::ProcessClickOnGeomVertex(FEditorViewportClient * ViewportClient,HGeomVertexProxy * GeomHitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0172.md#sym-171760)

<a id="sym-171778"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorGeometry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-171779"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 17 · prototype

```
IMPLEMENT_HIT_PROXY(HGeomPolyProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-171780"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 18 · prototype

```
IMPLEMENT_HIT_PROXY(HGeomEdgeProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-171781"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 19 · prototype

```
IMPLEMENT_HIT_PROXY(HGeomVertexProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-171782"></a>

## FGeomBase::FGeomBase

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 30 · function

```
FGeomBase::FGeomBase()
```

AST · строки 30–35

```
32 Записывает в SelectionIndex значение INDEX_NONE
33 Записывает в Normal значение FVector::ZeroVector
34 Записывает в ParentObjectIndex значение INDEX_NONE
```

<a id="sym-171783"></a>

## FGeomBase::Select

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 37 · function

```
void FGeomBase::Select(bool InSelect)
```

AST · строки 37–58

```
39 Объявляет — FEditorModeTools& Tools = GLevelEditorModeTools();
40 Вызывает check(Tools.IsModeActive(FGeometryEditingModes::EM_Geometry))
42 Если (InSelect)
44   Записывает в SelectionIndex значение GetParentObject()->GetNewSelectionIndex()
46 Иначе
48   Записывает в SelectionIndex значение INDEX_NONE
52 Если ( IsSelected() )
54   Вызывает Tools.SetPivotLocation( GetWidgetLocation(), false )
57 Вызывает GetParentObject()->DirtySelectionOrder()
```

<a id="sym-171784"></a>

## FGeomBase::GetParentObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 60 · function

```
FGeomObjectPtr FGeomBase::GetParentObject()
```

AST · строки 60–67

```
62 Вызывает check( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
63 Вызывает check( ParentObjectIndex > INDEX_NONE )
65 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
66 Возвращает mode->GetGeomObject( ParentObjectIndex )
```

<a id="sym-171785"></a>

## FGeomBase::GetParentObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 69 · function

```
const FGeomObjectPtr FGeomBase::GetParentObject() const
```

AST · строки 69–76

```
71 Вызывает check( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
72 Вызывает check( ParentObjectIndex > INDEX_NONE )
74 Объявляет — const FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
75 Возвращает mode->GetGeomObject( ParentObjectIndex )
```

<a id="sym-171786"></a>

## FGeomObject::SetPivotFromSelectionArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 78 · function

```
int32 FGeomObject::SetPivotFromSelectionArray(TArray<struct FGeomSelection> & SelectionArray)
```

AST · строки 78–117

```
80 Объявляет — int32 HighestSelectionIndex = INDEX_NONE;
81 Объявляет — int32 ArrayIndex = 0;
83 Цикл — for( int32 s = 0 ; s < SelectionArray.Num() ; ++s )
85   Объявляет — FGeomSelection* gs = &SelectionArray[s];
87   Если ( gs->SelectionIndex > HighestSelectionIndex )
89     Записывает в HighestSelectionIndex значение gs->SelectionIndex
90     Записывает в ArrayIndex значение s
94 Если ( HighestSelectionIndex != -1 )
96   Объявляет — FGeomSelection* gs = &SelectionArray[ ArrayIndex ];
97   Объявляет — FEditorModeTools& Tools = GLevelEditorModeTools();
98   Выбор ветви — switch( gs->Type )
100     Ветка GS_Poly
101       Вызывает PolyPool[ gs->Index ].ForceSelectionIndex( gs->SelectionIndex )
102       Вызывает Tools.SetPivotLocation( PolyPool[ gs->Index ].GetWidgetLocation(), false )
103       Выходит из ближайшего цикла или switch — break;
105     Ветка GS_Edge
106       Вызывает EdgePool[ gs->Index ].ForceSelectionIndex( gs->SelectionIndex )
107       Вызывает Tools.SetPivotLocation( EdgePool[ gs->Index ].GetWidgetLocation(), false )
108       Выходит из ближайшего цикла или switch — break;
110     Ветка GS_Vertex
111       Вызывает VertexPool[ gs->Index ].ForceSelectionIndex( gs->SelectionIndex )
112       Вызывает Tools.SetPivotLocation( VertexPool[ gs->Index ].GetWidgetLocation(), false )
113       Выходит из ближайшего цикла или switch — break;
116 Возвращает HighestSelectionIndex
```

<a id="sym-171787"></a>

## FGeomObject::UpdateFromSelectionArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 119 · function

```
void FGeomObject::UpdateFromSelectionArray(TArray<struct FGeomSelection> & SelectionArray)
```

AST · строки 119–143

```
121 Объявляет — FEditorModeTools& Tools = GLevelEditorModeTools();
123 Перебор — for (const auto& Selection : SelectionArray)
125   Выбор ветви — switch (Selection.Type)
127     Ветка GS_Poly
128       Вызывает PolyPool[Selection.Index].ForceSelectionIndex(Selection.SelectionIndex)
129       Выходит из ближайшего цикла или switch — break;
131     Ветка GS_Edge
132       Вызывает EdgePool[Selection.Index].ForceSelectionIndex(Selection.SelectionIndex)
133       Выходит из ближайшего цикла или switch — break;
135     Ветка GS_Vertex
136       Вызывает VertexPool[Selection.Index].ForceSelectionIndex(Selection.SelectionIndex)
137       Выходит из ближайшего цикла или switch — break;
141 Вызывает DirtySelectionOrder()
142 Вызывает CompileSelectionOrder()
```

<a id="sym-171788"></a>

## FGeomVertex::FGeomVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 151 · function

```
FGeomVertex::FGeomVertex()
```

AST · строки 151–155

```
153 Записывает в X значение Y = Z = 0
154 Записывает в ParentObjectIndex значение INDEX_NONE
```

<a id="sym-171789"></a>

## FGeomVertex::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 157 · function

```
FVector FGeomVertex::GetWidgetLocation()
```

AST · строки 157–160

```
159 Возвращает GetParentObject()->GetActualBrush()->ActorToWorld().TransformPosition((FVector)*this )
```

<a id="sym-171790"></a>

## FGeomVertex::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 162 · function

```
FVector FGeomVertex::GetMidPoint() const
```

AST · строки 162–165

```
164 Возвращает (FVector)*this
```

<a id="sym-171791"></a>

## FGeomVertex::GetActualVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 167 · function

```
FVector3f * FGeomVertex::GetActualVertex(FPolyVertexIndex & InPVI)
```

AST · строки 167–170

```
169 Возвращает &(GetParentObject()->GetActualBrush()->Brush->Polys->Element[ InPVI.PolyIndex ].Vertices[ InPVI.VertexIndex ])
```

<a id="sym-171792"></a>

## FGeomVertex::GetWidgetRotation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 172 · function

```
FRotator FGeomVertex::GetWidgetRotation() const
```

AST · строки 172–175

```
174 Возвращает FRotator::ZeroRotator
```

<a id="sym-171793"></a>

## FGeomEdge::FGeomEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 183 · function

```
FGeomEdge::FGeomEdge()
```

AST · строки 183–188

```
185 Записывает в ParentObjectIndex значение INDEX_NONE
186 Записывает в VertexIndices[0] значение INDEX_NONE
187 Записывает в VertexIndices[1] значение INDEX_NONE
```

<a id="sym-171794"></a>

## FGeomEdge::IsSameEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 191 · function

```
bool FGeomEdge::IsSameEdge(const FGeomEdge & InEdge) const
```

AST · строки 191–195

```
193 Возвращает (( VertexIndices[0] == InEdge.VertexIndices[0] && VertexIndices[1] == InEdge.VertexIndices[1] ) || ( VertexIndices[0] == InEdge.VertexIndices[1] && VertexIndices[1] == InEdge.VertexIndices[0] ))
```

<a id="sym-171795"></a>

## FGeomEdge::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 197 · function

```
FVector FGeomEdge::GetWidgetLocation()
```

AST · строки 197–204

```
199 Объявляет — FVector dir = ((FVector)GetParentObject()->VertexPool[ VertexIndices[1] ] - (FVector)GetParentObject()->VertexPool[ VertexIndices[0] ]);
200 Объявляет — const double dist = dir.Size() / 2;
201 Вызывает dir.Normalize()
202 Объявляет — const FVector loc = (FVector)GetParentObject()->VertexPool[ VertexIndices[0] ] + (dir * dist);
203 Возвращает GetParentObject()->GetActualBrush()->ActorToWorld().TransformPosition( loc )
```

<a id="sym-171796"></a>

## FGeomEdge::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 206 · function

```
FVector FGeomEdge::GetMidPoint() const
```

AST · строки 206–215

```
208 Объявляет — const FGeomVertex* wk0 = &(GetParentObject()->VertexPool[ VertexIndices[0] ]);
209 Объявляет — const FGeomVertex* wk1 = &(GetParentObject()->VertexPool[ VertexIndices[1] ]);
211 Объявляет — const FVector v0( wk0->X, wk0->Y, wk0->Z );
212 Объявляет — const FVector v1( wk1->X, wk1->Y, wk1->Z );
214 Возвращает (v0 + v1) / 2
```

<a id="sym-171797"></a>

## FGeomPoly::FGeomPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 223 · function

```
FGeomPoly::FGeomPoly()
```

Выполняет присваивание ParentObjectIndex из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в ParentObjectIndex значение INDEX_NONE
```

<a id="sym-171798"></a>

## FGeomPoly::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 228 · function

```
FVector FGeomPoly::GetWidgetLocation()
```

AST · строки 228–242

```
230 Объявляет — const FPoly* Poly = GetActualPoly();
231 Объявляет — FVector Wk(0.f,0.f,0.f);
232 Если ( Poly->Vertices.Num() > 0 )
234   Цикл — for( int32 VertIndex = 0 ; VertIndex < Poly->Vertices.Num() ; ++VertIndex )
236     Обновляет Wk операцией += с (FVector)Poly->Vertices[VertIndex]
238   Записывает в Wk значение Wk / Poly->Vertices.Num()
241 Возвращает GetParentObject()->GetActualBrush()->ActorToWorld().TransformPosition( Wk )
```

<a id="sym-171799"></a>

## FGeomPoly::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 244 · function

```
FVector FGeomPoly::GetMidPoint() const
```

AST · строки 244–260

```
246 Объявляет — FVector Wk(0,0,0);
247 Объявляет — int32 Count = 0;
249 Цикл — for( int32 e = 0 ; e < EdgeIndices.Num() ; ++e )
251   Объявляет — const FGeomEdge* ge = &GetParentObject()->EdgePool[ EdgeIndices[e] ];
252   Обновляет Wk операцией += с (FVector)GetParentObject()->VertexPool[ ge->VertexIndices[0] ]
253   Операция — Count++
254   Обновляет Wk операцией += с (FVector)GetParentObject()->VertexPool[ ge->VertexIndices[1] ]
255   Операция — Count++
258 Вызывает check( Count )
259 Возвращает Wk / Count
```

<a id="sym-171800"></a>

## FGeomPoly::GetActualPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 262 · function

```
FPoly * FGeomPoly::GetActualPoly()
```

AST · строки 262–270

```
264 Объявляет — FGeomObjectPtr Parent = GetParentObject();
265 Вызывает check( Parent.IsValid() )
266 Объявляет — ABrush* Brush = Parent->GetActualBrush();
267 Вызывает check( Brush )
269 Возвращает &( Brush->Brush->Polys->Element[ActualPolyIndex] )
```

<a id="sym-171801"></a>

## FGeomObject::FGeomObject

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 278 · function

```
FGeomObject::FGeomObject()
```

AST · строки 278–283

```
278 Инициализирует — : LastSelectionIndex( INDEX_NONE )
281 Вызывает DirtySelectionOrder()
282 Записывает в ActualBrush значение NULL
```

<a id="sym-171802"></a>

## FGeomObject::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 285 · function

```
FVector FGeomObject::GetWidgetLocation()
```

AST · строки 285–288

```
287 Возвращает GetActualBrush()->GetActorLocation()
```

<a id="sym-171803"></a>

## FGeomObject::AddVertexToPool

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 290 · function

```
int32 FGeomObject::AddVertexToPool(int32 InObjectIndex,int32 InParentPolyIndex,int32 InPolyIndex,int32 InVertexIndex)
```

AST · строки 290–320

```
292 Объявляет — FGeomVertex* gv = NULL;
293 Объявляет — FVector3f CmpVtx = GetActualBrush()->Brush->Polys->Element[ InPolyIndex ].Vertices[InVertexIndex];
296 Цикл — for( int32 x = 0 ; x < VertexPool.Num() ; ++x )
298   Если ( FVector3f::PointsAreNear( VertexPool[x], CmpVtx, 0.5f ) )
300     Записывает в gv значение &VertexPool[x]
301     Вызывает gv->ActualVertexIndices.AddUnique( FPolyVertexIndex( InPolyIndex, InVertexIndex ) )
302     Вызывает gv->ParentPolyIndices.AddUnique( InParentPolyIndex )
303     Возвращает x
308 Если ( gv == NULL )
310   Операция — new( VertexPool )FGeomVertex()
311   Записывает в gv значение &VertexPool[ VertexPool.Num()-1 ]
312   Записывает в *gv значение CmpVtx
315 Вызывает gv->ActualVertexIndices.AddUnique( FPolyVertexIndex( InPolyIndex, InVertexIndex ) )
316 Вызывает gv->SetParentObjectIndex( InObjectIndex )
317 Вызывает gv->ParentPolyIndices.AddUnique( InParentPolyIndex )
319 Возвращает VertexPool.Num()-1
```

<a id="sym-171804"></a>

## FGeomObject::AddEdgeToPool

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 322 · function

```
int32 FGeomObject::AddEdgeToPool(FGeomPoly * InPoly,int32 InParentPolyIndex,int32 InVectorIdxA,int32 InVectorIdxB)
```

AST · строки 322–349

```
324 Объявляет — const int32 idx0 = AddVertexToPool( InPoly->GetParentObjectIndex(), InParentPolyIndex, InPoly->ActualPolyIndex, InVectorIdxA );
325 Объявляет — const int32 idx1 = AddVertexToPool( InPoly->GetParentObjectIndex(), InParentPolyIndex, InPoly->ActualPolyIndex, InVectorIdxB );
328 Объявляет — FGeomEdge* ge = NULL;
329 Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
331   Если ( EdgePool[e].VertexIndices[0] == idx0 && EdgePool[e].VertexIndices[1] == idx1 )
333     Вызывает EdgePool[e].ParentPolyIndices.Add( InPoly->GetParentObject()->PolyPool.Find( *InPoly ) )
334     Возвращает e
339 Операция — new( EdgePool )FGeomEdge()
340 Записывает в ge значение &EdgePool[ EdgePool.Num()-1 ]
342 Записывает в ge->VertexIndices[0] значение idx0
343 Записывает в ge->VertexIndices[1] значение idx1
345 Вызывает ge->ParentPolyIndices.Add( InPoly->GetParentObject()->PolyPool.Find( *InPoly ) )
346 Вызывает ge->SetParentObjectIndex( InPoly->GetParentObjectIndex() )
348 Возвращает EdgePool.Num()-1
```

<a id="sym-171805"></a>

## FGeomObject::GetFromSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 355 · function

```
void FGeomObject::GetFromSource()
```

AST · строки 355–381

```
357 Вызывает PolyPool.Empty()
358 Вызывает EdgePool.Empty()
359 Вызывает VertexPool.Empty()
361 Цикл — for( int32 p = 0 ; p < GetActualBrush()->Brush->Polys->Element.Num() ; ++p )
363   Объявляет — FPoly* poly = &(GetActualBrush()->Brush->Polys->Element[p]);
365   Операция — new( PolyPool )FGeomPoly()
366   Объявляет — FGeomPoly* gp = &PolyPool[ PolyPool.Num()-1 ];
367   Вызывает gp->SetParentObjectIndex( GetObjectIndex() )
368   Записывает в gp->ActualPolyIndex значение p
370   Цикл — for( int32 v = 1 ; v <= poly->Vertices.Num() ; ++v )
372     Объявляет — int32 idx = (v == poly->Vertices.Num()) ? 0 : v, previdx = v-1;
375     Объявляет — int32 eidx = AddEdgeToPool( gp, PolyPool.Num()-1, previdx, idx );
376     Вызывает gp->EdgeIndices.Add( eidx )
380 Вызывает ComputeData()
```

<a id="sym-171806"></a>

## FGeomObject::GetObjectIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 383 · function

```
int32 FGeomObject::GetObjectIndex()
```

AST · строки 383–402

```
385 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
387   Возвращает INDEX_NONE
390 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
392 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
394   Если ( (*Itor).Get() == this )
396     Возвращает Itor.GetIndex()
400 Вызывает check(0)
401 Возвращает INDEX_NONE
```

<a id="sym-171807"></a>

## FGeomObject::SendToSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 408 · function

```
void FGeomObject::SendToSource()
```

AST · строки 408–427

```
410 Цикл — for (int32 v = 0; v < VertexPool.Num(); ++v)
412   Объявляет — FGeomVertex* gv = &VertexPool[v];
414   Цикл — for (int32 x = 0; x < gv->ActualVertexIndices.Num(); ++x)
416     Объявляет — const TArray<FPoly>& Element = gv->GetParentObject()->GetActualBrush()->Brush->Polys->Element;
417     Объявляет — FPolyVertexIndex& PVI = gv->ActualVertexIndices[x];
418     Если (ensure(PVI.PolyIndex < Element.Num() && PVI.VertexIndex < Element[PVI.PolyIndex].Vertices.Num()))
420       Объявляет — FVector3f* vtx = gv->GetActualVertex(PVI);
421       Записывает в vtx->X значение gv->X
422       Записывает в vtx->Y значение gv->Y
423       Записывает в vtx->Z значение gv->Z
```

<a id="sym-171808"></a>

## FGeomObject::FinalizeSourceData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 436 · function

```
bool FGeomObject::FinalizeSourceData()
```

AST · строки 436–523

```
438 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
440   Возвращает 0
443 Объявляет — ABrush* brush = GetActualBrush();
444 Объявляет — bool Ret = false;
445 Объявляет — double StartTime = FPlatformTime::Seconds();
446 Объявляет — const double TimeLimit = 10.0;
450 Цикл — for( int32 x = 0 ; x < brush->Brush->Polys->Element.Num() ; ++x )
452   Объявляет — FPoly* Poly = &brush->Brush->Polys->Element[x];
454   Если ( Poly->Vertices.Num() < 3 )
456     Вызывает brush->Brush->Polys->Element.RemoveAt( x )
457     Записывает в x значение -1
461 Цикл — for( int32 p = 0 ; p < brush->Brush->Polys->Element.Num() ; ++p )
463   Объявляет — FPoly* Poly = &(brush->Brush->Polys->Element[p]);
464   Записывает в Poly->iLink значение p
465   Объявляет — int32 SaveNumVertices = Poly->Vertices.Num();
467   Объявляет — const bool bTimeLimitExpired = TimeLimit < FPlatformTime::Seconds() - StartTime;
469   Если ( !Poly->IsCoplanar() || !Poly->IsConvex() )
473     Объявляет — FPoly WkPoly = *Poly;
474     Вызывает brush->Brush->Polys->Element.RemoveAt( p )
476     Объявляет — TArray<FPoly> Polygons;
477     Если ( !bTimeLimitExpired && WkPoly.Triangulate( brush, Polygons ) > 0 )
479       Вызывает FPoly::OptimizeIntoConvexPolys( brush, Polygons )
481       Цикл — for( int32 t = 0 ; t < Polygons.Num() ; ++t )
483         Вызывает brush->Brush->Polys->Element.Add( Polygons[t] )
487     Записывает в p значение -1
488     Записывает в Ret значение true
490   Иначе
492     Объявляет — int32 FixResult = Poly->Fix();
493     Если ( FixResult != SaveNumVertices )
498       Если ( bTimeLimitExpired || FixResult == 0 )
500         Вызывает brush->Brush->Polys->Element.RemoveAt( p )
503       Записывает в p значение -1
504       Записывает в Ret значение true
506     Иначе
510       Вызывает Poly->Finalize(brush,1)
515 Если (TimeLimit < FPlatformTime::Seconds() - StartTime)
517   Вызывает UE_LOGF(LogEditorGeometry, Error, "FGeomObject::FinalizeSourceData() failed because it took too long")
520 Вызывает brush->ReregisterAllComponents()
522 Возвращает Ret
```

<a id="sym-171809"></a>

## FGeomObject::ComputeData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 529 · function

```
void FGeomObject::ComputeData()
```

AST · строки 529–606

```
531 Объявляет — int32 Count;
532 Объявляет — FVector Wk;
536 Цикл — for( int32 p = 0 ; p < PolyPool.Num() ; ++p )
538   Объявляет — FGeomPoly* poly = &PolyPool[p];
540   Вызывает poly->SetNormal( (FVector)poly->GetActualPoly()->Normal )
541   Вызывает poly->SetMid( poly->GetMidPoint() )
547 Объявляет — FGeomVertex* gv;
548 Цикл — for( int32 v = 0 ; v < VertexPool.Num() ; ++v )
550   Записывает в gv значение &VertexPool[v]
551   Записывает в Count значение 0
552   Записывает в Wk значение FVector::ZeroVector
554   Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
556     Объявляет — FGeomEdge* ge = &EdgePool[e];
558     Объявляет — FGeomVertex *v0 = &VertexPool[ ge->VertexIndices[0] ], *v1 = &VertexPool[ ge->VertexIndices[1] ];
561     Если ( gv == v0 || gv == v1 )
563       Цикл — for( int32 p = 0 ; p < ge->ParentPolyIndices.Num() ; ++p )
565         Объявляет — FGeomPoly* poly = &PolyPool[ ge->ParentPolyIndices[p] ];
567         Обновляет Wk операцией += с poly->GetNormal()
568         Операция — Count++
573   Вызывает gv->SetNormal( Wk / Count )
574   Вызывает gv->SetMid( gv->GetMidPoint() )
579 Объявляет — FGeomEdge* ge;
580 Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
582   Записывает в ge значение &EdgePool[e]
583   Записывает в Count значение 0
584   Записывает в Wk значение FVector::ZeroVector
586   Цикл — for( int32 e2 = 0 ; e2 < EdgePool.Num() ; ++e2 )
588     Объявляет — FGeomEdge* ge2 = &EdgePool[e2];
590     Если ( ge->IsSameEdge( *ge2 ) )
592       Цикл — for( int32 p = 0 ; p < ge2->ParentPolyIndices.Num(); ++p )
594         Объявляет — FGeomPoly* gp = &PolyPool[ ge2->ParentPolyIndices[p] ];
596         Обновляет Wk операцией += с (FVector)gp->GetActualPoly()->Normal
597         Операция — Count++
603   Вызывает ge->SetNormal( Wk / Count )
604   Вызывает ge->SetMid( ge->GetMidPoint() )
```

<a id="sym-171810"></a>

## FGeomObject::ClearData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 608 · function

```
void FGeomObject::ClearData()
```

AST · строки 608–612

```
610 Вызывает EdgePool.Empty()
611 Вызывает VertexPool.Empty()
```

<a id="sym-171811"></a>

## FGeomObject::GetMidPoint

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 614 · function

```
FVector FGeomObject::GetMidPoint() const
```

AST · строки 614–617

```
616 Возвращает GetActualBrush()->GetActorLocation()
```

<a id="sym-171812"></a>

## FGeomObject::GetNewSelectionIndex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 619 · function

```
int32 FGeomObject::GetNewSelectionIndex()
```

AST · строки 619–623

```
621 Операция — LastSelectionIndex++
622 Возвращает LastSelectionIndex
```

<a id="sym-171813"></a>

## FGeomObject::SelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 625 · function

```
void FGeomObject::SelectNone()
```

AST · строки 625–643

```
627 Вызывает Select( false )
629 Цикл — for( int32 i = 0 ; i < EdgePool.Num() ; ++i )
631   Вызывает EdgePool[i].Select( false )
633 Цикл — for( int32 i = 0 ; i < PolyPool.Num() ; ++i )
635   Вызывает PolyPool[i].Select( false )
637 Цикл — for( int32 i = 0 ; i < VertexPool.Num() ; ++i )
639   Вызывает VertexPool[i].Select( false )
642 Записывает в LastSelectionIndex значение INDEX_NONE
```

<a id="sym-171814"></a>

## FCompareSelectionIndex::operator ()

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 651 · function

```
bool FCompareSelectionIndex::operator ()(const FGeomBase & A,const FGeomBase & B) const
```

AST · строки 651–654

```
653 Возвращает (A.GetSelectionIndex() - B.GetSelectionIndex()) < 0
```

<a id="sym-171815"></a>

## FGeomObject::CompileSelectionOrder

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 657 · function

```
void FGeomObject::CompileSelectionOrder()
```

AST · строки 657–699

```
661 Если ( !bSelectionOrderDirty )
663   Завершает вызов без значения
666 Вызывает SelectionOrder.Empty()
668 Цикл — for( int32 i = 0 ; i < EdgePool.Num() ; ++i )
670   Объявляет — FGeomEdge* ge = &EdgePool[i];
671   Если ( ge->GetSelectionIndex() > INDEX_NONE )
673     Вызывает SelectionOrder.Add( ge )
676 Цикл — for( int32 i = 0 ; i < PolyPool.Num() ; ++i )
678   Объявляет — FGeomPoly* gp = &PolyPool[i];
679   Если ( gp->GetSelectionIndex() > INDEX_NONE )
681     Вызывает SelectionOrder.Add( gp )
684 Цикл — for( int i = 0 ; i < VertexPool.Num() ; ++i )
686   Объявляет — FGeomVertex* gv = &VertexPool[i];
687   Если ( gv->GetSelectionIndex() > INDEX_NONE )
689     Вызывает SelectionOrder.Add( gv )
693 Если ( SelectionOrder.Num() )
695   Вызывает SelectionOrder.Sort(FCompareSelectionIndex())
698 Записывает в bSelectionOrderDirty значение 0
```

<a id="sym-171816"></a>

## FGeomObject::CompileUniqueEdgeArray

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 710 · function

```
void FGeomObject::CompileUniqueEdgeArray(TArray<FGeomEdge> * InEdges)
```

AST · строки 710–753

```
712 Вызывает InEdges->Empty()
716 Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
718   Объявляет — FGeomEdge* ge = &EdgePool[e];
720   Если ( ge->IsSelected() )
722     Вызывает InEdges->Add( *ge )
728 Цикл — for( int32 e = 0 ; e < EdgePool.Num() ; ++e )
730   Объявляет — FGeomEdge* ge = &EdgePool[e];
735   Цикл — for( int32 x = 0 ; x < InEdges->Num() ; ++x )
737     Объявляет — FGeomEdge* geWk = &((*InEdges)[x]);
739     Если ( geWk->IsSameEdge( *ge ) )
744       Цикл — for( int32 p = 0 ; p < ge->ParentPolyIndices.Num() ; ++p )
746         Вызывает geWk->ParentPolyIndices.AddUnique( ge->ParentPolyIndices[p] )
749       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-171817"></a>

## FGeomObject::AddReferencedObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 755 · function

```
void FGeomObject::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  ActualBrush . Сам вызов записан как отдельная инструкция.

AST · строки 755–758

```
757 Вызывает Collector.AddReferencedObject( ActualBrush )
```

<a id="sym-171818"></a>

## FGeomObject::GetReferencerName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/EditorGeometry.cpp, строка 760 · function

```
FString FGeomObject::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGeomObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает TEXT("FGeomObject")
```

<a id="sym-171819"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-171820"></a>

## FEdModeGeometry::FEdModeGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 40 · function

```
FEdModeGeometry::FEdModeGeometry()
```

AST · строки 40–44

```
42 Вызывает Tools.Add( new FModeTool_GeometryModify() )
43 Вызывает SetCurrentTool( MT_GeometryModify )
```

<a id="sym-171821"></a>

## FEdModeGeometry::~FEdModeGeometry

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 46 · function

```
FEdModeGeometry::~FEdModeGeometry()
```

Передаёт управление GeomObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает GeomObjects.Empty()
```

<a id="sym-171822"></a>

## FEdModeGeometry::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 51 · function

```
void FEdModeGeometry::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 51–58

```
53 Вызывает FEdMode::Render(View,Viewport,PDI)
55 Вызывает RenderVertex( View, PDI )
56 Вызывает RenderEdge( View, PDI )
57 Вызывает RenderPoly( View, Viewport, PDI )
```

<a id="sym-171823"></a>

## FEdModeGeometry::ShowModeWidgets

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 60 · function

```
bool FEdModeGeometry::ShowModeWidgets() const
```

AST · строки 60–63

```
62 Возвращает 1
```

<a id="sym-171824"></a>

## FEdModeGeometry::ShouldDrawBrushWireframe

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 65 · function

```
bool FEdModeGeometry::ShouldDrawBrushWireframe(AActor * InActor) const
```

AST · строки 65–76

```
67 Вызывает checkSlow( InActor )
70 Если ( !GEditor->GetSelectedActors()->IsSelected( InActor ) )
72   Возвращает true
75 Возвращает true
```

<a id="sym-171825"></a>

## FEdModeGeometry::GetCustomDrawingCoordinateSystem

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 78 · function

```
bool FEdModeGeometry::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 78–117

```
80 Если ( GetSelectionState() == GSS_None )
82   Возвращает 0
85 Если ( InData )
87   Объявляет — FGeomBase* GeomBase = static_cast<FGeomBase*>(InData);
88   Объявляет — FGeomObjectPtr GeomObject = GeomBase->GetParentObject();
89   Вызывает check(GeomObject.IsValid())
90   Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
91   Записывает в InMatrix значение FRotationMatrix(GeomBase->GetNormal().Rotation()) * FQuatRotationMatrix(Brush->GetActorQuat())
93 Иначе
98   Цикл — for( int32 o = 0 ; o < GeomObjects.Num() ; ++o )
100     Объявляет — FGeomObjectPtr go = GeomObjects[o];
101     Вызывает go->CompileSelectionOrder()
103     Если ( go->SelectionOrder.Num() )
105       Объявляет — FGeomBase* GeomBase = go->SelectionOrder[go->SelectionOrder.Num() - 1];
106       Вызывает check(GeomBase != nullptr)
107       Объявляет — FGeomObjectPtr GeomObject = GeomBase->GetParentObject();
108       Вызывает check(GeomObject.IsValid())
109       Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
110       Записывает в InMatrix значение FRotationMatrix( go->SelectionOrder[ go->SelectionOrder.Num()-1 ]->GetWidgetRotation() ) * FQuatRotationMatrix(Brush->GetActorQuat())
111       Возвращает 1
116 Возвращает 0
```

<a id="sym-171826"></a>

## FEdModeGeometry::GetCustomInputCoordinateSystem

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 119 · function

```
bool FEdModeGeometry::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами  InMatrix, InData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает GetCustomDrawingCoordinateSystem( InMatrix, InData )
```

<a id="sym-171827"></a>

## FEdModeGeometry::UsesToolkits

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 124 · function

```
bool FEdModeGeometry::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–127

```
126 Возвращает true
```

<a id="sym-171828"></a>

## FEdModeGeometry::Enter

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 129 · function

```
void FEdModeGeometry::Enter()
```

AST · строки 129–140

```
131 Вызывает FEdMode::Enter()
133 Если (!Toolkit.IsValid())
135   Записывает в Toolkit значение MakeShareable(new FGeometryModeToolkit)
136   Вызывает Toolkit->Init(Owner->GetToolkitHost())
139 Вызывает GetFromSource()
```

<a id="sym-171829"></a>

## FEdModeGeometry::Exit

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 142 · function

```
void FEdModeGeometry::Exit()
```

AST · строки 142–163

```
144 Если (GetWorld())
146   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
147   Цикл — for (auto GeomObjectIt = GeomObjectItor(); GeomObjectIt; GeomObjectIt++)
149     Объявляет — ANavMeshBoundsVolume* Volume = Cast<ANavMeshBoundsVolume>((*GeomObjectIt)->GetActualBrush());
150     Если (Volume)
152       Вызывает NavSys->OnNavigationBoundsUpdated(Volume)
157 Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
158 Вызывает Toolkit.Reset()
160 Вызывает FEdMode::Exit()
162 Вызывает GeomObjects.Empty()
```

<a id="sym-171830"></a>

## FEdModeGeometry::ActorSelectionChangeNotify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 165 · function

```
void FEdModeGeometry::ActorSelectionChangeNotify()
```

Передаёт управление GetFromSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает GetFromSource()
```

<a id="sym-171831"></a>

## FEdModeGeometry::MapChangeNotify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 170 · function

```
void FEdModeGeometry::MapChangeNotify()
```

Передаёт управление GetFromSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–174

```
173 Вызывает GetFromSource()
```

<a id="sym-171832"></a>

## FEdModeGeometry::AddReferencedObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 176 · function

```
void FEdModeGeometry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 176–186

```
179 Вызывает FEdMode::AddReferencedObjects( Collector )
181 Объявляет — FModeTool_GeometryModify* mtgm = (FModeTool_GeometryModify*)FindTool( MT_GeometryModify );
182 Цикл — for (auto Itor = mtgm->ModifierIterator(); Itor; ++Itor)
184   Вызывает Collector.AddReferencedObject( *Itor )
```

<a id="sym-171833"></a>

## FEdModeGeometry::CountObjectsSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 192 · function

```
int32 FEdModeGeometry::CountObjectsSelected()
```

Возвращает результат GeomObjects.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает GeomObjects.Num()
```

<a id="sym-171834"></a>

## FEdModeGeometry::CountSelectedPolygons

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 201 · function

```
int32 FEdModeGeometry::CountSelectedPolygons()
```

AST · строки 201–219

```
203 Объявляет — int32 Count = 0;
205 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
207   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
209   Цикл — for( int32 P = 0 ; P < GeomObject->PolyPool.Num() ; ++P )
211     Если ( GeomObject->PolyPool[P].IsSelected() )
213       Операция — Count++
218 Возвращает Count
```

<a id="sym-171835"></a>

## FEdModeGeometry::GetSelectedPolygons

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 227 · function

```
void FEdModeGeometry::GetSelectedPolygons(TArray<FGeomPoly * > & InPolygons) const
```

AST · строки 227–241

```
229 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
231   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
233   Цикл — for( int32 P = 0 ; P < GeomObject->PolyPool.Num() ; ++P )
235     Если ( GeomObject->PolyPool[P].IsSelected() )
237       Вызывает InPolygons.Add( &GeomObject->PolyPool[P] )
```

<a id="sym-171836"></a>

## FEdModeGeometry::HavePolygonsSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 247 · function

```
bool FEdModeGeometry::HavePolygonsSelected()
```

AST · строки 247–263

```
249 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
251   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
253   Цикл — for( int32 P = 0 ; P < GeomObject->PolyPool.Num() ; ++P )
255     Если ( GeomObject->PolyPool[P].IsSelected() )
257       Возвращает true
262 Возвращает false
```

<a id="sym-171837"></a>

## FEdModeGeometry::CountSelectedEdges

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 269 · function

```
int32 FEdModeGeometry::CountSelectedEdges()
```

AST · строки 269–287

```
271 Объявляет — int32 Count = 0;
273 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
275   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
277   Цикл — for( int32 E = 0 ; E < GeomObject->EdgePool.Num() ; ++E )
279     Если ( GeomObject->EdgePool[E].IsSelected() )
281       Операция — Count++
286 Возвращает Count
```

<a id="sym-171838"></a>

## FEdModeGeometry::HaveEdgesSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 293 · function

```
bool FEdModeGeometry::HaveEdgesSelected()
```

AST · строки 293–309

```
295 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
297   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
299   Цикл — for( int32 E = 0 ; E < GeomObject->EdgePool.Num() ; ++E )
301     Если ( GeomObject->EdgePool[E].IsSelected() )
303       Возвращает true
308 Возвращает false
```

<a id="sym-171839"></a>

## FEdModeGeometry::GetSelectedEdges

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 316 · function

```
void FEdModeGeometry::GetSelectedEdges(TArray<FGeomEdge * > & InEdges) const
```

AST · строки 316–330

```
318 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
320   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
322   Цикл — for( int32 E = 0 ; E < GeomObject->EdgePool.Num() ; ++E )
324     Если ( GeomObject->EdgePool[E].IsSelected() )
326       Вызывает InEdges.Add( &GeomObject->EdgePool[E] )
```

<a id="sym-171840"></a>

## FEdModeGeometry::CountSelectedVertices

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 336 · function

```
int32 FEdModeGeometry::CountSelectedVertices()
```

AST · строки 336–354

```
338 Объявляет — int32 Count = 0;
340 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
342   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
344   Цикл — for( int32 V = 0 ; V < GeomObject->VertexPool.Num() ; ++V )
346     Если ( GeomObject->VertexPool[V].IsSelected() )
348       Операция — Count++
353 Возвращает Count
```

<a id="sym-171841"></a>

## FEdModeGeometry::HaveVerticesSelected

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 360 · function

```
bool FEdModeGeometry::HaveVerticesSelected()
```

AST · строки 360–376

```
362 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
364   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
366   Цикл — for( int32 V = 0 ; V < GeomObject->VertexPool.Num() ; ++V )
368     Если ( GeomObject->VertexPool[V].IsSelected() )
370       Возвращает true
375 Возвращает false
```

<a id="sym-171842"></a>

## FEdModeGeometry::GetSelectedVertices

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 383 · function

```
void FEdModeGeometry::GetSelectedVertices(TArray<FGeomVertex * > & InVerts) const
```

AST · строки 383–399

```
385 Вызывает InVerts.Empty()
387 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
389   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
391   Цикл — for( int32 V = 0 ; V < GeomObject->VertexPool.Num() ; ++V )
393     Если ( GeomObject->VertexPool[V].IsSelected() )
395       Вызывает InVerts.Add( &GeomObject->VertexPool[V] )
```

<a id="sym-171843"></a>

## FEdModeGeometry::GetSelectionState

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 408 · function

```
int32 FEdModeGeometry::GetSelectionState()
```

AST · строки 408–428

```
410 Объявляет — int32 Status = 0;
412 Если ( HavePolygonsSelected() )
414   Обновляет Status операцией |= с GSS_Polygon
417 Если ( HaveEdgesSelected() )
419   Обновляет Status операцией |= с GSS_Edge
422 Если ( HaveVerticesSelected() )
424   Обновляет Status операцией |= с GSS_Vertex
427 Возвращает Status
```

<a id="sym-171844"></a>

## FEdModeGeometry::GetWidgetLocation

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 430 · function

```
FVector FEdModeGeometry::GetWidgetLocation() const
```

Возвращает результат FEdMode::GetWidgetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-171845"></a>

## FEdModeGeometry::IsCompatibleWith

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 435 · function

```
bool FEdModeGeometry::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Результат определяет оператор == для левого операнда OtherModeID и правого операнда FGeometryEditingModes::EM_Bsp.

AST · строки 435–438

```
437 Возвращает OtherModeID == FGeometryEditingModes::EM_Bsp
```

<a id="sym-171846"></a>

## FEdModeGeometry::ComputeBoundingBoxForViewportFocus

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 440 · function

```
bool FEdModeGeometry::ComputeBoundingBoxForViewportFocus(AActor * Actor,UPrimitiveComponent * PrimitiveComponent,FBox & InOutBox) const
```

AST · строки 440–479

```
442 Если (Actor->IsA<ABrush>())
444   Объявляет — TArray<FGeomVertex*> SelectedVertices;
445   Объявляет — TArray<FGeomPoly*> SelectedPolys;
446   Объявляет — TArray<FGeomEdge*> SelectedEdges;
448   Вызывает GetSelectedVertices(SelectedVertices)
449   Вызывает GetSelectedPolygons(SelectedPolys)
450   Вызывает GetSelectedEdges(SelectedEdges)
452   Если (SelectedVertices.Num() + SelectedPolys.Num() + SelectedEdges.Num() > 0)
454     Вызывает InOutBox.Init()
456     Перебор — for (FGeomVertex* Vertex : SelectedVertices)
458       Обновляет InOutBox операцией += с Vertex->GetWidgetLocation()
461     Перебор — for (FGeomPoly* Poly : SelectedPolys)
463       Обновляет InOutBox операцией += с Poly->GetWidgetLocation()
466     Перебор — for (FGeomEdge* Edge : SelectedEdges)
468       Обновляет InOutBox операцией += с Edge->GetWidgetLocation()
472     Записывает в InOutBox значение InOutBox.ExpandBy(25)
474     Возвращает true
478 Возвращает false
```

<a id="sym-171847"></a>

## FEdModeGeometry::GeometrySelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 486 · function

```
void FEdModeGeometry::GeometrySelectNone(bool bStoreSelection,bool bResetPivot)
```

AST · строки 486–519

```
488 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
490   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
491   Вызывает GeomObject->Select( 0 )
493   Цикл — for( int VertexIdx = 0 ; VertexIdx < GeomObject->EdgePool.Num() ; ++VertexIdx )
495     Вызывает GeomObject->EdgePool[VertexIdx].Select( 0 )
497   Цикл — for( int VertexIdx = 0 ; VertexIdx < GeomObject->PolyPool.Num() ; ++VertexIdx )
499     Вызывает GeomObject->PolyPool[VertexIdx].Select( 0 )
501   Цикл — for( int VertexIdx = 0 ; VertexIdx < GeomObject->VertexPool.Num() ; ++VertexIdx )
503     Вызывает GeomObject->VertexPool[VertexIdx].Select( 0 )
506   Вызывает GeomObject->SelectionOrder.Empty()
509 Если (bStoreSelection)
511   Объявляет — FModeTool_GeometryModify* GeometryModifier = (FModeTool_GeometryModify*)FindTool(MT_GeometryModify);
512   Вызывает GeometryModifier->StoreAllCurrentGeomSelections()
515 Если (bResetPivot && (GeomObjects.Num() > 0))
517   Вызывает Owner->SetPivotLocation(GeomObjects[0]->GetActualBrush()->GetActorLocation(), false)
```

<a id="sym-171848"></a>

## FEdModeGeometry::SelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 521 · function

```
void FEdModeGeometry::SelectionChanged()
```

AST · строки 521–524

```
523 Вызывает StaticCastSharedPtr<FGeometryModeToolkit>(Toolkit)->OnGeometrySelectionChanged()
```

<a id="sym-171849"></a>

## FEdModeGeometry::RenderPoly

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 528 · function

```
void FEdModeGeometry::RenderPoly(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 528–609

```
530 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
532   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
534   Объявляет — FLinearColor UnselectedColor = GeomObject->GetActualBrush()->GetWireColor();
535   Записывает в UnselectedColor.A значение .1f
537   Объявляет — FLinearColor SelectedColor = GetDefault<UEditorStyleSettings>()->SelectionColor;
538   Записывает в SelectedColor.A значение .5f
541   Объявляет — FDynamicColoredMaterialRenderProxy* SelectedColorInstance = new FDynamicColoredMaterialRenderProxy(GEngine->GeomMaterial->GetRenderProxy(),SelectedColor );
542   Вызывает PDI->RegisterDynamicResource( SelectedColorInstance )
544   Объявляет — FDynamicColoredMaterialRenderProxy* UnselectedColorInstance = new FDynamicColoredMaterialRenderProxy(GEngine->GeomMaterial->GetRenderProxy(),UnselectedColor);
545   Вызывает PDI->RegisterDynamicResource( UnselectedColorInstance )
548   Цикл — for( int32 PolyIdx = 0 ; PolyIdx < GeomObject->PolyPool.Num() ; ++PolyIdx )
550     Объявляет — const FGeomPoly* GeomPoly = &GeomObject->PolyPool[PolyIdx];
551     Вызывает PDI->SetHitProxy( new HGeomPolyProxy(GeomPoly->GetParentObject(),PolyIdx) )
553     Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
555     Объявляет — TArray<FVector> Verts;
559     Объявляет — FVector LastPos(0);
561     Цикл — for( int32 EdgeIdx = 0 ; EdgeIdx < GeomPoly->EdgeIndices.Num() ; ++EdgeIdx )
563       Объявляет — const FGeomEdge* GeomEdge = &GeomPoly->GetParentObject()->EdgePool[ GeomPoly->EdgeIndices[EdgeIdx] ];
565       Если ( EdgeIdx == 0 )
567         Вызывает Verts.Add( (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[0] ] )
568         Записывает в LastPos значение (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[0] ]
570       Иначе
570         Если ( GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[0] ].Equals((FVector3f)LastPos ) )
572           Вызывает Verts.Add( (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[1] ] )
573           Записывает в LastPos значение (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[1] ]
575         Иначе
577           Вызывает Verts.Add( (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[0] ] )
578           Записывает в LastPos значение (FVector)GeomPoly->GetParentObject()->VertexPool[ GeomEdge->VertexIndices[0] ]
583     Объявляет — const int32 VertexOffset = MeshBuilder.AddVertex((FVector3f)Verts[0], FVector2f::ZeroVector, FVector3f(1,0,0), FVector3f(0,1,0), FVector3f(0,0,1), FColor::White);
584     Вызывает MeshBuilder.AddVertex((FVector3f)Verts[1], FVector2f::ZeroVector, FVector3f(1,0,0), FVector3f(0,1,0), FVector3f(0,0,1), FColor::White)
586     Цикл — for( int32 VertIdx = 2 ; VertIdx < Verts.Num() ; ++VertIdx )
588       Вызывает MeshBuilder.AddVertex((FVector3f)Verts[VertIdx], FVector2f::ZeroVector, FVector3f(1,0,0), FVector3f(0,1,0), FVector3f(0,0,1), FColor::White)
589       Вызывает MeshBuilder.AddTriangle( VertexOffset + VertIdx - 1, VertexOffset, VertexOffset + VertIdx)
592     Если ( GeomPoly->IsSelected() )
594       Вызывает MeshBuilder.Draw(PDI, GeomObject->GetActualBrush()->ActorToWorld().ToMatrixWithScale(), SelectedColorInstance, SDPG_World, false )
596     Иначе
599       Если ( !Viewport->GetClient()->IsOrtho() )
602         Вызывает MeshBuilder.Draw(PDI, GeomObject->GetActualBrush()->ActorToWorld().ToMatrixWithScale(), UnselectedColorInstance, SDPG_World, false )
606     Вызывает PDI->SetHitProxy( NULL )
```

<a id="sym-171850"></a>

## FEdModeGeometry::RenderEdge

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 613 · function

```
void FEdModeGeometry::RenderEdge(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 613–640

```
615 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
617   Объявляет — FGeomObjectPtr GeometryObject = GeomObjects[ObjectIdx];
618   Объявляет — const FColor WireColor = GeometryObject->GetActualBrush()->GetWireColor();
621   Цикл — for( int32 EdgeIdx = 0 ; EdgeIdx < GeometryObject->EdgePool.Num() ; ++EdgeIdx )
623     Объявляет — const FGeomEdge* GeometryEdge = &GeometryObject->EdgePool[EdgeIdx];
624     Объявляет — const FColor Color = GeometryEdge->IsSelected() ? FColor(255,128,64) : WireColor;
626     Вызывает PDI->SetHitProxy( new HGeomEdgeProxy(GeometryObject,EdgeIdx) )
628     Объявляет — FVector V0 = (FVector)GeometryObject->VertexPool[ GeometryEdge->VertexIndices[0] ];
629     Объявляет — FVector V1 = (FVector)GeometryObject->VertexPool[ GeometryEdge->VertexIndices[1] ];
630     Объявляет — const FTransform ActorToWorld = GeometryObject->GetActualBrush()->ActorToWorld();
632     Записывает в V0 значение ActorToWorld.TransformPosition( V0 )
633     Записывает в V1 значение ActorToWorld.TransformPosition( V1 )
635     Вызывает PDI->DrawLine( V0, V1, Color, SDPG_Foreground )
637     Вызывает PDI->SetHitProxy( NULL )
```

<a id="sym-171851"></a>

## FEdModeGeometry::RenderVertex

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 644 · function

```
void FEdModeGeometry::RenderVertex(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 644–672

```
646 Цикл — for( int32 ObjectIdx = 0 ; ObjectIdx < GeomObjects.Num() ; ++ObjectIdx )
648   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[ObjectIdx];
649   Вызывает check(GeomObject.IsValid())
653   Объявляет — FColor Color;
654   Объявляет — float Scale;
655   Объявляет — FVector Location;
657   Цикл — for( int32 VertIdx = 0 ; VertIdx < GeomObject->VertexPool.Num() ; ++VertIdx )
659     Объявляет — const FGeomVertex* GeomVertex = &GeomObject->VertexPool[VertIdx];
660     Вызывает check(GeomVertex)
661     Вызывает check(GeomObject->GetActualBrush())
663     Записывает в Location значение (FVector)GeomObject->GetActualBrush()->ActorToWorld().TransformPosition( (FVector)*GeomVertex )
664     Записывает в Scale значение static_cast<float>( View->WorldToScreen( Location ).W * ( 4.0 / View->UnscaledViewRect.Width() / View->ViewMatrices.GetViewToClip().M[0][0] ) )
665     Записывает в Color значение GeomVertex->IsSelected() ? FColor(255,128,64) : GeomObject->GetActualBrush()->GetWireColor()
667     Вызывает PDI->SetHitProxy( new HGeomVertexProxy( GeomObject, VertIdx) )
668     Вызывает PDI->DrawSprite( Location, 4.f * Scale, 4.f * Scale, GEngine->DefaultBSPVertexTexture->GetResource(), Color, SDPG_Foreground, 0.0, 0.0, 0.0, 0.0 )
669     Вызывает PDI->SetHitProxy( NULL )
```

<a id="sym-171852"></a>

## FEdModeGeometry::CacheSelectedData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 680 · function

```
bool FEdModeGeometry::CacheSelectedData(TArray<HGeomMidPoints> & raGeomData,const FGeomObject & rGeomObject) const
```

AST · строки 680–729

```
683 Если ( !rGeomObject.ActualBrush )
685   Возвращает false
688 Объявляет — HGeomMidPoints GeomData;
691 Цикл — for ( int32 i=0; i<rGeomObject.VertexPool.Num(); i++ )
693   Объявляет — const FGeomVertex& rGeomVertex = rGeomObject.VertexPool[i];
694   Если (rGeomVertex.IsSelected())
696     Вызывает GeomData.VertexPool.Add( rGeomVertex.GetMidPoint() )
701 Цикл — for ( int32 i=0; i<rGeomObject.EdgePool.Num(); i++ )
703   Объявляет — const FGeomEdge& rGeomEdge = rGeomObject.EdgePool[i];
704   Если (rGeomEdge.IsSelected())
706     Вызывает GeomData.EdgePool.Add( rGeomEdge.GetMidPoint() )
711 Цикл — for ( int32 i=0; i<rGeomObject.PolyPool.Num(); i++ )
713   Объявляет — const FGeomPoly& rGeomPoly = rGeomObject.PolyPool[i];
714   Если (rGeomPoly.IsSelected())
716     Вызывает GeomData.PolyPool.Add( rGeomPoly.GetMidPoint() )
721 Объявляет — bool bRet = ( ( GeomData.VertexPool.Num() + GeomData.EdgePool.Num() + GeomData.PolyPool.Num() ) > 0 ? true : false );
722 Если ( bRet )
725   Записывает в GeomData.ActualBrush значение rGeomObject.ActualBrush
726   Вызывает raGeomData.Add( GeomData )
728 Возвращает bRet
```

<a id="sym-171853"></a>

## FEdModeGeometry::FindFromCache

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 736 · function

```
bool FEdModeGeometry::FindFromCache(TArray<HGeomMidPoints> & raGeomData,FGeomObject & rGeomObject,TArray<FGeomBase * > & raSelectedGeom) const
```

AST · строки 736–850

```
739 Если ( !rGeomObject.ActualBrush )
741   Возвращает true
745 Если ( raGeomData.Num() == 0 )
747   Возвращает true
752 Объявляет — bool bRet = false;
753 Объявляет — bool bFound = false;
754 Цикл — for( int32 i=0; i<raGeomData.Num(); i++ )
757   Объявляет — HGeomMidPoints& rGeomData = raGeomData[i];
758   Если ( rGeomData.ActualBrush == rGeomObject.ActualBrush )
761     Записывает в bFound значение true
762     Объявляет — bool bSucess = true;
763     Цикл — for ( int32 j=0; j<rGeomData.VertexPool.Num(); j++ )
765       Объявляет — const FVector& rGeomVector = rGeomData.VertexPool[j];
766       Цикл — for ( int32 k=0; k<rGeomObject.VertexPool.Num(); k++ )
769         Объявляет — FGeomVertex& rGeomVertex = rGeomObject.VertexPool[k];
770         Если ( rGeomVector.Equals( rGeomVertex.GetMidPoint() ) )
773           Вызывает raSelectedGeom.Add(&rGeomVertex)
774           Вызывает rGeomData.VertexPool.RemoveAt(j--)
775           Выходит из ближайшего цикла или switch — break;
780     Если ( rGeomData.VertexPool.Num() != 0 )
782       Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to find %d Vertex(s) in new BSP", rGeomData.VertexPool.Num() )
783       Записывает в bSucess значение false
787     Цикл — for ( int32 j=0; j<rGeomData.EdgePool.Num(); j++ )
789       Объявляет — const FVector& rGeomVector = rGeomData.EdgePool[j];
790       Цикл — for ( int32 k=0; k<rGeomObject.EdgePool.Num(); k++ )
793         Объявляет — FGeomEdge& rGeomEdge = rGeomObject.EdgePool[k];
794         Если ( rGeomVector.Equals( rGeomEdge.GetMidPoint() ) )
797           Вызывает raSelectedGeom.Add(&rGeomEdge)
798           Вызывает rGeomData.EdgePool.RemoveAt(j--)
799           Выходит из ближайшего цикла или switch — break;
804     Если ( rGeomData.EdgePool.Num() != 0 )
806       Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to find %d Edge(s) in new BSP", rGeomData.EdgePool.Num() )
807       Записывает в bSucess значение false
811     Цикл — for ( int32 j=0; j<rGeomData.PolyPool.Num(); j++ )
813       Объявляет — const FVector& rGeomVector = rGeomData.PolyPool[j];
814       Цикл — for ( int32 k=0; k<rGeomObject.PolyPool.Num(); k++ )
817         Объявляет — FGeomPoly& rGeomPoly = rGeomObject.PolyPool[k];
818         Если ( rGeomVector.Equals( rGeomPoly.GetMidPoint() ) )
821           Вызывает raSelectedGeom.Add(&rGeomPoly)
822           Вызывает rGeomData.PolyPool.RemoveAt(j--)
823           Выходит из ближайшего цикла или switch — break;
828     Если ( rGeomData.PolyPool.Num() != 0 )
830       Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to find %d Poly(s) in new BSP", rGeomData.PolyPool.Num() )
831       Записывает в bSucess значение false
835     Если ( !bSucess )
837       Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to resolve %ls Brush in new BSP, see above", *rGeomData.ActualBrush->GetName() )
839     Записывает в bRet значение bSucess
840     Вызывает raGeomData.RemoveAt(i--)
841     Выходит из ближайшего цикла или switch — break;
845 Если ( !bFound )
847   Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to find %ls Brush(s) in new BSP", *rGeomObject.ActualBrush->GetName() )
849 Возвращает bRet
```

<a id="sym-171854"></a>

## FEdModeGeometry::SelectCachedData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 857 · function

```
bool FEdModeGeometry::SelectCachedData(TArray<FGeomBase * > & raSelectedGeom) const
```

AST · строки 857–889

```
860 Если ( raSelectedGeom.Num() == 0 )
862   Возвращает false
865 Вызывает check(Owner->IsModeActive(FGeometryEditingModes::EM_Geometry))
868 Объявляет — FVector PivLoc = Owner->PivotLocation;
869 Объявляет — FVector SnapLoc = Owner->SnappedLocation;
872 Цикл — for( int32 i=0; i<raSelectedGeom.Num(); i++ )
875   Объявляет — FGeomBase* pGeom = raSelectedGeom[i];
876   Если ( pGeom )
878     Вызывает pGeom->Select()
883 Вызывает Owner->SetPivotLocation( PivLoc, false )
884 Записывает в Owner->SnappedLocation значение SnapLoc
886 Вызывает StaticCastSharedPtr<FGeometryModeToolkit>(Toolkit)->OnGeometrySelectionChanged()
888 Возвращает true
```

<a id="sym-171855"></a>

## FEdModeGeometry::GetFromSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 898 · function

```
void FEdModeGeometry::GetFromSource()
```

AST · строки 898–964

```
900 Вызывает GWarn->BeginSlowTask( NSLOCTEXT("EditorModes", "GeometryMode-BeginRebuildingBSPTask", "Rebuilding BSP"), false)
902 Объявляет — TArray<HGeomMidPoints> GeomData;
905 Цикл — for( int32 i=0; i<GeomObjects.Num(); i++ )
907   Объявляет — FGeomObjectPtr GeomObject = GeomObjects[i];
908   Если (GeomObject.IsValid() && GeomObject->ActualBrush)
910     Ветка препроцессора — #ifdef BSP_RESELECT
912       Вызывает CacheSelectedData( GeomData, *GeomObject )
914     Вызывает GeomObject->ActualBrush->UnregisterAllComponents()
915     Если (GeomObject->ActualBrush->GetWorld())
917       Вызывает GeomObject->ActualBrush->RegisterAllComponents()
921 Вызывает GeomObjects.Empty()
923 Объявляет — TArray<FGeomBase*> SelectedGeom;
926 Объявляет — bool bFound = true;
927 Цикл — for ( FSelectionIterator It( GEditor->GetSelectedActorIterator() ) ; It ; ++It )
929   Объявляет — AActor* Actor = static_cast<AActor*>( *It );
930   Вызывает checkSlow( Actor->IsA(AActor::StaticClass()) )
932   Объявляет — ABrush* BrushActor = Cast< ABrush >( Actor );
933   Если ( BrushActor )
935     Если ( BrushActor->Brush != NULL )
937       Объявляет — FGeomObjectPtr GeomObject = MakeShareable( new FGeomObject() );
938       Вызывает GeomObject->SetParentObjectIndex( GeomObjects.Add( GeomObject ) )
939       Записывает в GeomObject->ActualBrush значение BrushActor
940       Вызывает GeomObject->GetFromSource()
941       Ветка препроцессора — #ifdef BSP_RESELECT
943         Если ( bFound && !FindFromCache( GeomData, *GeomObject, SelectedGeom ) )
945           Ветка препроцессора — #ifdef BSP_RESELECT__ALL_OR_NOTHING
947             Вызывает UE_LOGF(LogGeometryMode, Warning, "Unable to find all previously selected geometry data, resetting selection" )
948             Вызывает SelectedGeom.Empty()
949             Вызывает GeomData.Empty()
950             Записывает в bFound значение false
958 Ветка препроцессора — #ifdef BSP_RESELECT
960   Вызывает SelectCachedData( SelectedGeom )
963 Вызывает GWarn->EndSlowTask()
```

<a id="sym-171856"></a>

## FEdModeGeometry::SendToSource

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 970 · function

```
void FEdModeGeometry::SendToSource()
```

AST · строки 970–978

```
972 Цикл — for( int32 o = 0 ; o < GeomObjects.Num() ; ++o )
974   Объявляет — FGeomObjectPtr go = GeomObjects[o];
976   Вызывает go->SendToSource()
```

<a id="sym-171857"></a>

## FEdModeGeometry::FinalizeSourceData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 980 · function

```
bool FEdModeGeometry::FinalizeSourceData()
```

AST · строки 980–995

```
982 Объявляет — bool Result = 0;
984 Цикл — for( int32 o = 0 ; o < GeomObjects.Num() ; ++o )
986   Объявляет — FGeomObjectPtr go = GeomObjects[o];
988   Если ( go->FinalizeSourceData() )
990     Записывает в Result значение 1
994 Возвращает Result
```

<a id="sym-171858"></a>

## FEdModeGeometry::PostUndo

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 997 · function

```
void FEdModeGeometry::PostUndo()
```

AST · строки 997–1026

```
1001 Вызывает GetFromSource()
1004 Цикл — for( int32 o = 0 ; o < GeomObjects.Num() ; ++o )
1006   Объявляет — int32 Idx = 0;
1007   Объявляет — FGeomObjectPtr go = GeomObjects[o];
1009   Объявляет — ABrush* Actor = go->GetActualBrush();
1012   Вызывает go->SelectNone()
1015   Вызывает go->UpdateFromSelectionArray( Actor->SavedSelections )
1016   Объявляет — int32 res = go->SetPivotFromSelectionArray( Actor->SavedSelections );
1019   Если ( res == INDEX_NONE )
1021     Вызывает Owner->SetPivotLocation( Actor->GetActorLocation() , false )
1024   Вызывает go->ForceLastSelectionIndex( res )
```

<a id="sym-171859"></a>

## FEdModeGeometry::ExecDelete

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1028 · function

```
bool FEdModeGeometry::ExecDelete()
```

AST · строки 1028–1050

```
1030 Вызывает check( Owner->IsModeActive(FGeometryEditingModes::EM_Geometry ) )
1034 Объявляет — FModeTool_GeometryModify* mtgm = (FModeTool_GeometryModify*)FindTool( MT_GeometryModify );
1036 Цикл — for( FModeTool_GeometryModify::TModifierIterator Itor( mtgm->ModifierIterator() ) ; Itor ; ++Itor )
1038   Объявляет — UGeomModifier* gm = *Itor;
1040   Если ( gm->IsA( UGeomModifier_Delete::StaticClass()) )
1042     Если ( gm->Apply() )
1044       Возвращает 1
1049 Возвращает 0
```

<a id="sym-171860"></a>

## FEdModeGeometry::UpdateInternalData

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1052 · function

```
void FEdModeGeometry::UpdateInternalData()
```

Передаёт управление GetFromSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1055

```
1054 Вызывает GetFromSource()
```

<a id="sym-171861"></a>

## FModeTool_GeometryModify::SetCurrentModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1063 · function

```
void FModeTool_GeometryModify::SetCurrentModifier(UGeomModifier * InModifier)
```

AST · строки 1063–1071

```
1065 Если ( CurrentModifier )
1067   Вызывает CurrentModifier->WasDeactivated()
1069 Записывает в CurrentModifier значение InModifier
1070 Вызывает CurrentModifier->WasActivated()
```

<a id="sym-171862"></a>

## FModeTool_GeometryModify::GetCurrentModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1073 · function

```
UGeomModifier * FModeTool_GeometryModify::GetCurrentModifier() const
```

AST · строки 1073–1073

```
1073 Возвращает CurrentModifier
```

<a id="sym-171863"></a>

## FModeTool_GeometryModify::GetNumModifiers

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1075 · function

```
int32 FModeTool_GeometryModify::GetNumModifiers() const
```

Возвращает результат Modifiers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1075

```
1075 Возвращает Modifiers.Num()
```

<a id="sym-171864"></a>

## FModeTool_GeometryModify::FModeTool_GeometryModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1077 · function

```
FModeTool_GeometryModify::FModeTool_GeometryModify()
```

AST · строки 1077–1099

```
1079 Записывает в ID значение MT_GeometryModify
1081 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Edit::StaticClass() ) )
1082 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Extrude::StaticClass() ) )
1083 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Clip::StaticClass() ) )
1084 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Pen::StaticClass() ) )
1085 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Lathe::StaticClass() ) )
1087 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Create::StaticClass() ) )
1088 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Delete::StaticClass() ) )
1089 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Flip::StaticClass() ) )
1090 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Split::StaticClass() ) )
1091 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Triangulate::StaticClass() ) )
1092 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Optimize::StaticClass() ) )
1093 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Turn::StaticClass() ) )
1094 Вызывает Modifiers.Add( NewObject<UGeomModifier>( GetTransientPackage(), UGeomModifier_Weld::StaticClass() ) )
1096 Записывает в CurrentModifier значение NULL
1098 Записывает в bGeomModified значение false
```

<a id="sym-171865"></a>

## FModeTool_GeometryModify::SelectNone

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1101 · function

```
void FModeTool_GeometryModify::SelectNone()
```

AST · строки 1101–1106

```
1103 Объявляет — FEdModeGeometry* Mode = GLevelEditorModeTools().GetActiveModeTyped<FEdModeGeometry>(FGeometryEditingModes::EM_Geometry);
1104 Вызывает check(Mode)
1105 Вызывает Mode->GeometrySelectNone(false, false)
```

<a id="sym-171866"></a>

## FModeTool_GeometryModify::BoxSelect

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1109 · function

```
bool FModeTool_GeometryModify::BoxSelect(FBox & InBox,bool InSelect)
```

AST · строки 1109–1135

```
1111 Объявляет — bool bResult = false;
1112 Если ( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry ) )
1114   Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry );
1116   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
1118     Объявляет — FGeomObjectPtr go = *Itor;
1119     Объявляет — FTransform ActorToWorld = go->GetActualBrush()->ActorToWorld();
1123     Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
1125       Объявляет — FGeomVertex& gv = go->VertexPool[v];
1126       Если ( FMath::PointBoxIntersection( ActorToWorld.TransformPosition( gv.GetMid() ), InBox ) )
1128         Вызывает gv.Select( InSelect )
1129         Записывает в bResult значение true
1134 Возвращает bResult
```

<a id="sym-171867"></a>

## FModeTool_GeometryModify::FrustumSelect

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1138 · function

```
bool FModeTool_GeometryModify::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 1138–1162

```
1140 Объявляет — bool bResult = false;
1141 Если ( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry ) )
1143   Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry );
1145   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
1147     Объявляет — FGeomObjectPtr go = *Itor;
1148     Объявляет — FTransform ActorToWorld = go->GetActualBrush()->ActorToWorld();
1150     Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
1152       Объявляет — FGeomVertex& gv = go->VertexPool[v];
1153       Если ( InFrustum.IntersectBox( ActorToWorld.TransformPosition( gv.GetMid() ), FVector::ZeroVector ) )
1155         Вызывает gv.Select( InSelect )
1156         Записывает в bResult значение true
1161 Возвращает bResult
```

<a id="sym-171868"></a>

## FModeTool_GeometryModify::Tick

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1164 · function

```
void FModeTool_GeometryModify::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 1164–1170

```
1166 Если ( CurrentModifier )
1168   Вызывает CurrentModifier->Tick( ViewportClient, DeltaTime )
```

<a id="sym-171869"></a>

## FModeTool_GeometryModify::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1175 · function

```
bool FModeTool_GeometryModify::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 1175–1187

```
1177 Объявляет — bool bResult = false;
1178 Если ( InViewportClient->GetCurrentWidgetAxis() != EAxisList::None )
1181   Если ( CurrentModifier )
1183     Записывает в bResult значение CurrentModifier->InputDelta( InViewportClient, InViewport, InDrag, InRot, InScale )
1186 Возвращает bResult
```

<a id="sym-171870"></a>

## FModeTool_GeometryModify::StartModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1189 · function

```
bool FModeTool_GeometryModify::StartModify()
```

AST · строки 1189–1205

```
1192 Если ( CurrentModifier != NULL )
1195   Вызывает CurrentModifier->CacheBrushState()
1197   Возвращает CurrentModifier->StartModify()
1201 Записывает в bGeomModified значение false
1204 Возвращает false
```

<a id="sym-171871"></a>

## FModeTool_GeometryModify::EndModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1207 · function

```
bool FModeTool_GeometryModify::EndModify()
```

AST · строки 1207–1250

```
1210 Если ( CurrentModifier != NULL )
1212   Объявляет — FEdModeGeometry* mode = ((FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry));
1215   Вызывает mode->SendToSource()
1218   Если ( mode->FinalizeSourceData() )
1221     Вызывает mode->GetFromSource()
1224   Вызывает CurrentModifier->EndModify()
1227   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
1229     Объявляет — FGeomObjectPtr go = *Itor;
1230     Вызывает go->ComputeData()
1231     Вызывает FBSPOps::bspUnlinkPolys( go->GetActualBrush()->Brush )
1234     Если (bGeomModified)
1236       Объявляет — ABrush* Brush = go->GetActualBrush();
1237       Если (Brush)
1239         Если (!Brush->IsStaticBrush())
1241           Вызывает FBSPOps::csgPrepMovingBrush(Brush)
1244       Записывает в bGeomModified значение false
1249 Возвращает 1
```

<a id="sym-171872"></a>

## FModeTool_GeometryModify::StartTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1252 · function

```
void FModeTool_GeometryModify::StartTrans()
```

AST · строки 1252–1258

```
1254 Если ( CurrentModifier != NULL )
1256   Вызывает CurrentModifier->StartTrans()
```

<a id="sym-171873"></a>

## FModeTool_GeometryModify::EndTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1260 · function

```
void FModeTool_GeometryModify::EndTrans()
```

AST · строки 1260–1266

```
1262 Если ( CurrentModifier != NULL )
1264   Вызывает CurrentModifier->EndTrans()
```

<a id="sym-171874"></a>

## FModeTool_GeometryModify::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1271 · function

```
bool FModeTool_GeometryModify::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1271–1335

```
1273 Вызывает check( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry ) )
1275 Если ( CurrentModifier && CurrentModifier->InputKey( ViewportClient, Viewport, Key, Event ) )
1277   Возвращает true
1280 Если (Key == EKeys::Escape)
1285   Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry );
1286   Объявляет — bool bHadSubObjectSelections = (mode->GetSelectionState() > 0) ? true : false;
1288   Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
1290     Объявляет — FGeomObjectPtr go = *Itor;
1292     Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
1294       Объявляет — FGeomPoly& gp = go->PolyPool[p];
1295       Если ( gp.IsSelected() )
1297         Вызывает gp.Select( false )
1298         Записывает в bHadSubObjectSelections значение true
1302     Цикл — for( int32 e = 0 ; e < go->EdgePool.Num() ; ++e )
1304       Объявляет — FGeomEdge& ge = go->EdgePool[e];
1305       Если ( ge.IsSelected() )
1307         Вызывает ge.Select( false )
1308         Записывает в bHadSubObjectSelections значение true
1312     Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
1314       Объявляет — FGeomVertex& gv = go->VertexPool[v];
1315       Если ( gv.IsSelected() )
1317         Вызывает gv.Select( false )
1318         Записывает в bHadSubObjectSelections значение true
1323   Если ( bHadSubObjectSelections )
1325     Вызывает GEditor->RedrawAllViewports()
1326     Возвращает true
1329 Иначе
1331   Возвращает FModeTool::InputKey( ViewportClient, Viewport, Key, Event )
1334 Возвращает false
```

<a id="sym-171875"></a>

## FModeTool_GeometryModify::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1337 · function

```
void FModeTool_GeometryModify::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 1337–1345

```
1341 Если ( CurrentModifier )
1343   Вызывает CurrentModifier->DrawHUD( ViewportClient, Viewport, View, Canvas )
```

<a id="sym-171876"></a>

## FModeTool_GeometryModify::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1347 · function

```
void FModeTool_GeometryModify::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 1347–1355

```
1351 Если ( CurrentModifier )
1353   Вызывает CurrentModifier->Render( View, Viewport, PDI )
```

<a id="sym-171877"></a>

## FModeTool_GeometryModify::StoreAllCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryEdMode.cpp, строка 1357 · function

```
void FModeTool_GeometryModify::StoreAllCurrentGeomSelections()
```

AST · строки 1357–1363

```
1359 Если (CurrentModifier)
1361   Вызывает CurrentModifier->StoreAllCurrentGeomSelections()
```

<a id="sym-171878"></a>

## SGeometryModeControls::SLATE_BEGIN_ARGS

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 35 · function

```
SGeometryModeControls::SLATE_BEGIN_ARGS(SGeometryModeControls)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-171879"></a>

## SGeometryModeControls::SelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 40 · prototype

```
void SGeometryModeControls::SelectionChanged()
```

[Разбор связанной реализации](symbols-0172.md#sym-171893)

<a id="sym-171880"></a>

## SGeometryModeControls::Construct

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 43 · prototype

```
void SGeometryModeControls::Construct(const FArguments & InArgs,TSharedRef<FGeometryModeToolkit> GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171894)

Комментарий исходника

```
SCompoundWidget functions
```

<a id="sym-171881"></a>

## SGeometryModeControls::SetPropertyObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 45 · prototype

```
void SGeometryModeControls::SetPropertyObjects(const TArray<UObject * > & PropertyObjects)
```

[Разбор связанной реализации](symbols-0172.md#sym-171895)

<a id="sym-171882"></a>

## SGeometryModeControls::ArePropertiesVisible

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 49 · prototype

```
bool SGeometryModeControls::ArePropertiesVisible() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171896)

Комментарий исходника

```
Returns the visibility state of the properties control
```

<a id="sym-171883"></a>

## SGeometryModeControls::GetPropertyVisibility

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 51 · prototype

```
EVisibility SGeometryModeControls::GetPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171897)

<a id="sym-171884"></a>

## SGeometryModeControls::OnApplyClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 54 · prototype

```
FReply SGeometryModeControls::OnApplyClicked()
```

Комментарий исходника

```
Called when the Apply button is clicked
```

<a id="sym-171885"></a>

## SGeometryModeControls::OnModifierClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 57 · prototype

```
FReply SGeometryModeControls::OnModifierClicked(UGeomModifier * Modifier)
```

Комментарий исходника

```
Called when a modifier button is clicked
```

<a id="sym-171886"></a>

## SGeometryModeControls::CreateLayout

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 61 · prototype

```
void SGeometryModeControls::CreateLayout(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171898)

Комментарий исходника

```
Creates the geometry mode controls
```

<a id="sym-171887"></a>

## SGeometryModeControls::CreateTopModifierButtons

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 64 · prototype

```
TSharedRef<SVerticalBox> SGeometryModeControls::CreateTopModifierButtons(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171899)

Комментарий исходника

```
Creates controls for the modifiers section
```

<a id="sym-171888"></a>

## SGeometryModeControls::CreateModifierProperties

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 67 · prototype

```
TSharedRef<class IDetailsView> SGeometryModeControls::CreateModifierProperties(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171900)

Комментарий исходника

```
Creates controls for the modifier properties section
```

<a id="sym-171889"></a>

## SGeometryModeControls::CreateSingleModifierRadioButton

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 70 · prototype

```
TSharedRef<SCheckBox> SGeometryModeControls::CreateSingleModifierRadioButton(UGeomModifier * Modifier,TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171901)

Комментарий исходника

```
Creates a modifier radio button
```

<a id="sym-171890"></a>

## SGeometryModeControls::CreateSingleModifierButton

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 73 · prototype

```
TSharedRef<SButton> SGeometryModeControls::CreateSingleModifierButton(UGeomModifier * Modifier,TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

[Разбор связанной реализации](symbols-0172.md#sym-171902)

Комментарий исходника

```
Creates an action button
```

<a id="sym-171891"></a>

## SGeometryModeControls::MakeBuilderBrush

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 75 · prototype

```
void SGeometryModeControls::MakeBuilderBrush(UClass * BrushBuilderClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-171892"></a>

## SGeometryModeControls::OnAddVolume

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 77 · prototype

```
void SGeometryModeControls::OnAddVolume(UClass * VolumeClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-171893"></a>

## SGeometryModeControls::SelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 92 · function

```
void SGeometryModeControls::SelectionChanged()
```

AST · строки 92–104

```
94 Если (const TSharedPtr<FGeometryModeToolkit> GeometryModeSharedPtr = GeometryModeWeakPtr.Pin())
96   Если (FModeTool_GeometryModify* ModeTool = GeometryModeSharedPtr->GetGeometryModeTool())
98     Если (!ModeTool->GetCurrentModifier()->SupportsCurrentSelection() && ModeTool->GetNumModifiers() > 0)
100       Вызывает ModeTool->SetCurrentModifier(ModeTool->GetModifier(0))
```

<a id="sym-171894"></a>

## SGeometryModeControls::Construct

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 106 · function

```
void SGeometryModeControls::Construct(const FArguments & InArgs,TSharedRef<FGeometryModeToolkit> GeometryMode)
```

AST · строки 106–119

```
108 Записывает в GeometryModeWeakPtr значение GeometryMode
110 Если (FModeTool_GeometryModify* ModeTool = GeometryMode->GetGeometryModeTool())
112   Если (ModeTool->GetNumModifiers() > 0)
114     Вызывает ModeTool->SetCurrentModifier(ModeTool->GetModifier(0))
117   Вызывает CreateLayout(GeometryMode)
```

<a id="sym-171895"></a>

## SGeometryModeControls::SetPropertyObjects

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 121 · function

```
void SGeometryModeControls::SetPropertyObjects(const TArray<UObject * > & PropertyObjects)
```

Передаёт управление PropertiesControl->SetObjects с аргументами PropertyObjects. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает PropertiesControl->SetObjects(PropertyObjects)
```

<a id="sym-171896"></a>

## SGeometryModeControls::ArePropertiesVisible

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 126 · function

```
bool SGeometryModeControls::ArePropertiesVisible() const
```

AST · строки 126–136

```
128 Если (const TSharedPtr<FGeometryModeToolkit> GeometryModeSharedPtr = GeometryModeWeakPtr.Pin())
130   Если (FModeTool_GeometryModify* ModeTool = GeometryModeSharedPtr->GetGeometryModeTool())
132     Возвращает (ModeTool->GetNumModifiers() > 0) && (ModeTool->GetCurrentModifier() != ModeTool->GetModifier(0))
135 Возвращает false
```

<a id="sym-171897"></a>

## SGeometryModeControls::GetPropertyVisibility

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 138 · function

```
EVisibility SGeometryModeControls::GetPropertyVisibility() const
```

AST · строки 138–148

```
140 Если (ArePropertiesVisible())
142   Возвращает EVisibility::Visible
144 Иначе
146   Возвращает EVisibility::Collapsed
```

<a id="sym-171898"></a>

## SGeometryModeControls::CreateLayout

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 150 · function

```
void SGeometryModeControls::CreateLayout(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

AST · строки 150–184

```
152 Операция — this->ChildSlot [ SNew(SScrollBox) +SScrollBox::Slot() .Padding(0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ CreateModifierProperties(GeometryMode) ] +SVerticalBox::Slot() .AutoHeight() .Padding(3.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Visibility(this, &SGeometryModeControls::GetPropertyVisibility) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SButton) .Text(LOCTEXT("SGeometryModeDialog_Apply", "Apply")) .Visibility(this, &SGeometryModeControls::GetPropertyVisibility) .OnClicked(GeometryMode, &FGeometryModeToolkit::OnApplyClicked) ] ] ]
```

<a id="sym-171899"></a>

## SGeometryModeControls::CreateTopModifierButtons

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 186 · function

```
TSharedRef<SVerticalBox> SGeometryModeControls::CreateTopModifierButtons(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

AST · строки 186–204

```
188 Объявляет — FModeTool_GeometryModify* GeometryModeTool = GeometryMode->GetGeometryModeTool();
189 Объявляет — TSharedPtr<SVerticalBox> Vbox;
190 Объявляет — const TSharedRef<SGridPanel> RadioButtonPanel = SNew(SGridPanel);
193 Объявляет — int32 CurrentModifierButtonCount = 0;
196 Операция — SAssignNew(Vbox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ RadioButtonPanel ]
203 Возвращает Vbox.ToSharedRef()
```

<a id="sym-171900"></a>

## SGeometryModeControls::CreateModifierProperties

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 206 · function

```
TSharedRef<IDetailsView> SGeometryModeControls::CreateModifierProperties(TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

AST · строки 206–217

```
208 Объявляет — FDetailsViewArgs Args;
209 Записывает в Args.bHideSelectionTip значение true
210 Записывает в Args.bAllowSearch значение false
212 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
213 Записывает в PropertiesControl значение PropertyModule.CreateDetailView(Args)
214 Вызывает PropertiesControl->SetVisibility(TAttribute<EVisibility>(this, &SGeometryModeControls::GetPropertyVisibility))
216 Возвращает PropertiesControl.ToSharedRef()
```

<a id="sym-171901"></a>

## SGeometryModeControls::CreateSingleModifierRadioButton

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 219 · function

```
TSharedRef<SCheckBox> SGeometryModeControls::CreateSingleModifierRadioButton(UGeomModifier * Modifier,TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

AST · строки 219–236

```
221 Объявляет — TSharedRef<SCheckBox> CheckBox = SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .IsChecked(GeometryMode, &FGeometryModeToolkit::IsModifierChecked, Modifier) .IsEnabled(GeometryMode, &FGeometryModeToolkit::IsModifierEnabled, Modifier) .OnCheckStateChanged(GeometryMode, &FGeometryModeToolkit::OnModifierStateChanged, Modifier) .ToolTip(SNew(SToolTip).Text(Modifier->GetModifierTooltip())) [ SNew(STextBlock).Text( Modifier->GetModifierDescription() ) ];
233 Вызывает ModifierControls.Add(CheckBox)
235 Возвращает CheckBox
```

<a id="sym-171902"></a>

## SGeometryModeControls::CreateSingleModifierButton

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 238 · function

```
TSharedRef<SButton> SGeometryModeControls::CreateSingleModifierButton(UGeomModifier * Modifier,TSharedRef<FGeometryModeToolkit> & GeometryMode)
```

AST · строки 238–255

```
240 Объявляет — TSharedRef<SButton> Widget = SNew(SButton) .Text( Modifier->GetModifierDescription() ) .ToolTip(SNew(SToolTip).Text(Modifier->GetModifierTooltip())) .HAlign(HAlign_Center) .IsEnabled(GeometryMode, &FGeometryModeToolkit::IsModifierEnabled, Modifier) .OnClicked_Lambda( [this, Modifier]()->FReply { GeometryModeWeakPtr.Pin()->OnModifierClicked(Modifier); return FReply::Handled(); } );
254 Возвращает Widget
```

<a id="sym-171903"></a>

## SGeometryModeControls::CreateSingleModifierButton::__anonadb032980102

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 248 · function

```
FReply SGeometryModeControls::CreateSingleModifierButton::__anonadb032980102()
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [this, Modifier]
249 Вызывает GeometryModeWeakPtr.Pin()->OnModifierClicked(Modifier)
250 Возвращает FReply::Handled()
```

<a id="sym-171904"></a>

## FGeometryModeToolkit::Init

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 257 · function

```
void FGeometryModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

AST · строки 257–261

```
259 Записывает в GeomWidget значение SNew(SGeometryModeControls, SharedThis(this))
260 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-171905"></a>

## FGeometryModeToolkit::GetToolkitFName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 263 · function

```
FName FGeometryModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "GeometryMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FName("GeometryMode")
```

<a id="sym-171906"></a>

## FGeometryModeToolkit::GetBaseToolkitName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 268 · function

```
FText FGeometryModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "ToolkitName", "Geometry Mode" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает LOCTEXT( "ToolkitName", "Geometry Mode" )
```

<a id="sym-171907"></a>

## FGeometryModeToolkit::GetEditorMode

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 273 · function

```
class:FEdMode * FGeometryModeToolkit::GetEditorMode() const
```

AST · строки 273–276

```
275 Возвращает (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry)
```

<a id="sym-171908"></a>

## FGeometryModeToolkit::OnGeometrySelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 278 · function

```
void FGeometryModeToolkit::OnGeometrySelectionChanged()
```

Передаёт управление GeomWidget->SelectionChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает GeomWidget->SelectionChanged()
```

<a id="sym-171909"></a>

## FGeometryModeToolkit::GetGeometryModeTool

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 283 · function

```
class:FModeTool_GeometryModify * FGeometryModeToolkit::GetGeometryModeTool() const
```

AST · строки 283–291

```
285 Если (FEdModeGeometry* Mode = static_cast<FEdModeGeometry*>(GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry)))
287   Возвращает static_cast<FModeTool_GeometryModify*>(Mode->GetCurrentTool())
290 Возвращает nullptr
```

<a id="sym-171910"></a>

## FGeometryModeToolkit::OnModifierStateChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 293 · function

```
void FGeometryModeToolkit::OnModifierStateChanged(ECheckBoxState NewCheckedState,UGeomModifier * Modifier)
```

AST · строки 293–307

```
295 Если (NewCheckedState == ECheckBoxState::Checked)
297   Если (FModeTool_GeometryModify* ModeTool = GetGeometryModeTool())
299     Вызывает ModeTool->SetCurrentModifier(Modifier)
301     Объявляет — TArray<UObject*> PropertyObjects;
302     Вызывает PropertyObjects.Add(ModeTool->GetCurrentModifier())
304     Вызывает GeomWidget->SetPropertyObjects(PropertyObjects)
```

<a id="sym-171911"></a>

## FGeometryModeToolkit::OnModifierToolBarButtonClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 309 · function

```
void FGeometryModeToolkit::OnModifierToolBarButtonClicked(UGeomModifier * Modifier)
```

AST · строки 309–317

```
311 Если (const FModeTool_GeometryModify* ModeTool = GetGeometryModeTool())
313   Объявляет — const ECheckBoxState NewState = ModeTool->GetCurrentModifier() == Modifier ? ECheckBoxState::Unchecked : ECheckBoxState::Checked;
315   Вызывает OnModifierStateChanged(NewState, Modifier)
```

<a id="sym-171912"></a>

## FGeometryModeToolkit::IsModifierChecked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 319 · function

```
ECheckBoxState FGeometryModeToolkit::IsModifierChecked(UGeomModifier * Modifier) const
```

AST · строки 319–332

```
321 Если (const FEdModeGeometry* Mode = (const FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry))
323   Если (const FModeTool_GeometryModify* Tool = (const FModeTool_GeometryModify*) Mode->GetCurrentTool())
325     Возвращает (Tool->GetCurrentModifier() == Modifier) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
331 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-171913"></a>

## FGeometryModeToolkit::OnApplyClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 334 · function

```
FReply FGeometryModeToolkit::OnApplyClicked()
```

AST · строки 334–345

```
336 Вызывает check(GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry))
338 Если (const FModeTool_GeometryModify* ModeTool = GetGeometryModeTool())
340   Вызывает ModeTool->GetCurrentModifier()->Apply()
342   Возвращает FReply::Handled()
344 Возвращает FReply::Unhandled()
```

<a id="sym-171914"></a>

## FGeometryModeToolkit::OnModifierClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 347 · function

```
void FGeometryModeToolkit::OnModifierClicked(UGeomModifier * Modifier)
```

AST · строки 347–352

```
349 Вызывает check(GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry))
351 Вызывает Modifier->Apply()
```

<a id="sym-171915"></a>

## FGeometryModeToolkit::IsModifierEnabled

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 354 · function

```
bool FGeometryModeToolkit::IsModifierEnabled(UGeomModifier * Modifier) const
```

Возвращает результат Modifier->SupportsCurrentSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает Modifier->SupportsCurrentSelection()
```

<a id="sym-171916"></a>

## FGeometryModeToolkit::GetInlineContent

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 360 · function

```
TSharedPtr<SWidget> FGeometryModeToolkit::GetInlineContent() const
```

AST · строки 360–363

```
362 Возвращает GeomWidget
```

<a id="sym-171917"></a>

## FGeometryModeToolkit::GetToolPaletteNames

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 365 · function

```
void FGeometryModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Передаёт управление PaletteNames.Add с аргументами GeometryModePaletteNames::ToolsPalette. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает PaletteNames.Add(GeometryModePaletteNames::ToolsPalette)
```

<a id="sym-171918"></a>

## FGeometryModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 370 · function

```
FText FGeometryModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

AST · строки 370–378

```
372 Если (Palette == GeometryModePaletteNames::ToolsPalette)
374   Возвращает LOCTEXT("GeometryMode_ToolsPalette", "Tools")
377 Возвращает FText::GetEmpty()
```

<a id="sym-171919"></a>

## FGeometryModeToolkit::BuildToolPalette

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 380 · function

```
void FGeometryModeToolkit::BuildToolPalette(FName Palette,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 380–429

```
382 Если (Palette == GeometryModePaletteNames::ToolsPalette)
384   Объявляет — FModeTool_GeometryModify* GeometryModeTool = GetGeometryModeTool();
385   Если (!GeometryModeTool)
387     Завершает вызов без значения
392   Цикл — for (FModeTool_GeometryModify::TModifierIterator Itor(GeometryModeTool->ModifierIterator()); Itor; ++Itor)
394     Объявляет — UGeomModifier* Modifier = *Itor;
395     Если (!Modifier->bPushButton && Modifier->bAppearsInToolbar)
397       Объявляет — FUIAction ModifierAction;
399       Записывает в ModifierAction.ExecuteAction значение FExecuteAction::CreateSP(this, &FGeometryModeToolkit::OnModifierToolBarButtonClicked, Modifier)
400       Записывает в ModifierAction.GetActionCheckState значение FGetActionCheckState::CreateSP(this, &FGeometryModeToolkit::IsModifierChecked, Modifier)
401       Записывает в ModifierAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FGeometryModeToolkit::IsModifierEnabled, Modifier)
403       Объявляет — FSlateIcon Icon(FGeometryModeStyle::GetStyleSetName(), Modifier->ToolbarIconName);
405       Вызывает ToolbarBuilder.AddToolBarButton(ModifierAction, NAME_None, Modifier->GetModifierDescription(), Modifier->GetModifierTooltip(), Icon, EUserInterfaceActionType::RadioButton)
409   Вызывает ToolbarBuilder.AddSeparator()
412   Объявляет — int32 PushButtonId = 0;
413   Цикл — for (FModeTool_GeometryModify::TModifierIterator Itor(GeometryModeTool->ModifierIterator()); Itor; ++Itor)
415     Объявляет — UGeomModifier* Modifier = *Itor;
416     Если (Modifier->bPushButton && Modifier->bAppearsInToolbar)
418       Объявляет — FUIAction ModifierAction;
420       Записывает в ModifierAction.ExecuteAction значение FExecuteAction::CreateSP(this, &FGeometryModeToolkit::OnModifierClicked, Modifier)
421       Записывает в ModifierAction.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &FGeometryModeToolkit::IsModifierEnabled, Modifier)
423       Объявляет — FSlateIcon Icon(FGeometryModeStyle::GetStyleSetName(), Modifier->ToolbarIconName);
425       Вызывает ToolbarBuilder.AddToolBarButton(ModifierAction, NAME_None, Modifier->GetModifierDescription(), Modifier->GetModifierTooltip(), Icon, EUserInterfaceActionType::Button)
```

<a id="sym-171920"></a>

## FGeometryModeToolkit::GetActiveToolDisplayName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 431 · function

```
FText FGeometryModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 431–439

```
433 Если (const FModeTool_GeometryModify* ModeTool = GetGeometryModeTool())
435   Возвращает ModeTool->GetCurrentModifier()->GetModifierDescription()
438 Возвращает FText()
```

<a id="sym-171921"></a>

## FGeometryModeToolkit::GetActiveToolMessage

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.cpp, строка 441 · function

```
FText FGeometryModeToolkit::GetActiveToolMessage() const
```

AST · строки 441–452

```
443 Если (const FModeTool_GeometryModify* ModeTool = GetGeometryModeTool())
445   Объявляет — UGeomModifier* CurrentModifier = ModeTool->GetCurrentModifier();
446   Возвращает ( CurrentModifier && CurrentModifier->SupportsCurrentSelection() ) ? CurrentModifier->GetModifierTooltip() : LOCTEXT("GeometryMode_NoBrushSelectedMessage", "Select a brush actor to begin editing its geometry")
451 Возвращает FText()
```

<a id="sym-171922"></a>

## FGeometryModeToolkit::Init

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 29 · prototype

```
void FGeometryModeToolkit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-0172.md#sym-171904)

Комментарий исходника

```
Initializes the geometry mode toolkit
```

<a id="sym-171923"></a>

## FGeometryModeToolkit::GetToolkitFName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 32 · prototype

```
FName FGeometryModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171905)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-171924"></a>

## FGeometryModeToolkit::GetBaseToolkitName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 33 · prototype

```
FText FGeometryModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171906)

<a id="sym-171925"></a>

## FGeometryModeToolkit::GetEditorMode

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 34 · prototype

```
class:FEdMode * FGeometryModeToolkit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171907)

<a id="sym-171926"></a>

## FGeometryModeToolkit::GetInlineContent

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 35 · prototype

```
TSharedPtr<class SWidget> FGeometryModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171916)

<a id="sym-171927"></a>

## FGeometryModeToolkit::GetToolPaletteNames

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 37 · prototype

```
void FGeometryModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171917)

<a id="sym-171928"></a>

## FGeometryModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 38 · prototype

```
FText FGeometryModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171918)

<a id="sym-171929"></a>

## FGeometryModeToolkit::BuildToolPalette

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 39 · prototype

```
void FGeometryModeToolkit::BuildToolPalette(FName Palette,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0172.md#sym-171919)

<a id="sym-171930"></a>

## FGeometryModeToolkit::GetActiveToolDisplayName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 42 · prototype

```
FText FGeometryModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171920)

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-171931"></a>

## FGeometryModeToolkit::GetActiveToolMessage

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 43 · prototype

```
FText FGeometryModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171921)

<a id="sym-171932"></a>

## FGeometryModeToolkit::OnGeometrySelectionChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 46 · prototype

```
void FGeometryModeToolkit::OnGeometrySelectionChanged()
```

[Разбор связанной реализации](symbols-0172.md#sym-171908)

Комментарий исходника

```
Method called when the selection
```

<a id="sym-171933"></a>

## FGeometryModeToolkit::GetGeometryModeTool

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 49 · prototype

```
class:FModeTool_GeometryModify * FGeometryModeToolkit::GetGeometryModeTool() const
```

[Разбор связанной реализации](symbols-0172.md#sym-171909)

Комментарий исходника

```
Returns a reference to the geometry mode tool
```

<a id="sym-171934"></a>

## FGeometryModeToolkit::OnModifierStateChanged

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 53 · prototype

```
void FGeometryModeToolkit::OnModifierStateChanged(ECheckBoxState NewCheckedState,UGeomModifier * Modifier)
```

[Разбор связанной реализации](symbols-0172.md#sym-171910)

Комментарий исходника

```
Called when a new modifier mode is selected
```

<a id="sym-171935"></a>

## FGeometryModeToolkit::OnModifierToolBarButtonClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 55 · prototype

```
void FGeometryModeToolkit::OnModifierToolBarButtonClicked(UGeomModifier * Modifier)
```

[Разбор связанной реализации](symbols-0172.md#sym-171911)

<a id="sym-171936"></a>

## FGeometryModeToolkit::IsModifierChecked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 58 · prototype

```
ECheckBoxState FGeometryModeToolkit::IsModifierChecked(UGeomModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171912)

Комментарий исходника

```
Returns the state of a modifier radio button
```

<a id="sym-171937"></a>

## FGeometryModeToolkit::IsModifierEnabled

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 61 · prototype

```
bool FGeometryModeToolkit::IsModifierEnabled(UGeomModifier * Modifier) const
```

[Разбор связанной реализации](symbols-0172.md#sym-171915)

Комментарий исходника

```
Returns the enabled state of a modifier button
```

<a id="sym-171938"></a>

## FGeometryModeToolkit::OnApplyClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 63 · prototype

```
FReply FGeometryModeToolkit::OnApplyClicked()
```

[Разбор связанной реализации](symbols-0172.md#sym-171913)

<a id="sym-171939"></a>

## FGeometryModeToolkit::OnModifierClicked

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryMode.h, строка 65 · prototype

```
void FGeometryModeToolkit::OnModifierClicked(UGeomModifier * Modifier)
```

[Разбор связанной реализации](symbols-0172.md#sym-171914)

<a id="sym-171940"></a>

## FGeometryModeModule::StartupModule

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeModule.cpp, строка 15 · function

```
void FGeometryModeModule::StartupModule()
```

AST · строки 15–26

```
17 Вызывает FGeometryModeStyle::Initialize()
19 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeGeometry>( FGeometryEditingModes::EM_Geometry, NSLOCTEXT("EditorModes", "GeometryMode", "Brush Editing"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.BrushEdit"), true, 7000 )
```

<a id="sym-171941"></a>

## FGeometryModeModule::ShutdownModule

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeModule.cpp, строка 29 · function

```
void FGeometryModeModule::ShutdownModule()
```

AST · строки 29–34

```
31 Вызывает FEditorModeRegistry::Get().UnregisterMode(FGeometryEditingModes::EM_Geometry)
33 Вызывает FGeometryModeStyle::Shutdown()
```

<a id="sym-171942"></a>

## IMPLEMENT_MODULE

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FGeometryModeModule,GeometryMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-171943"></a>

## FGeometryModeStyle::InContent

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.cpp, строка 16 · function

```
FString FGeometryModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 16–20

```
18 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("GeometryMode"))->GetContentDir();
19 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-171944"></a>

## FGeometryModeStyle::Get

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.cpp, строка 23 · function

```
TSharedPtr<class ISlateStyle> FGeometryModeStyle::Get()
```

AST · строки 23–23

```
23 Возвращает StyleSet
```

<a id="sym-171945"></a>

## FGeometryModeStyle::GetStyleSetName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.cpp, строка 25 · function

```
FName FGeometryModeStyle::GetStyleSetName()
```

AST · строки 25–29

```
27 Объявляет — static FName GeometryModeStyleName(TEXT("GeometryModeStyle"));
28 Возвращает GeometryModeStyleName
```

<a id="sym-171946"></a>

## FGeometryModeStyle::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.cpp, строка 31 · function

```
void FGeometryModeStyle::Initialize()
```

AST · строки 31–71

```
34 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
37 Если (StyleSet.IsValid())
39   Завершает вызов без значения
42 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
43 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
44 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
46 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
48 Вызывает StyleSet->Set("GeometryMode.EditTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Edit_20x", Icon20x20))
49 Вызывает StyleSet->Set("GeometryMode.EditTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Edit_20x", Icon20x20))
50 Вызывает StyleSet->Set("GeometryMode.ExtrudeTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Extrude_20x", Icon20x20))
51 Вызывает StyleSet->Set("GeometryMode.ExtrudeTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Extrude_20x", Icon20x20))
52 Вызывает StyleSet->Set("GeometryMode.LatheTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Lathe_20x", Icon20x20))
53 Вызывает StyleSet->Set("GeometryMode.LatheTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Lathe_20x", Icon20x20))
54 Вызывает StyleSet->Set("GeometryMode.PenTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Pen_20x", Icon20x20))
55 Вызывает StyleSet->Set("GeometryMode.PenTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Pen_20x", Icon20x20))
56 Вызывает StyleSet->Set("GeometryMode.ClipTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Clip_20x", Icon20x20))
57 Вызывает StyleSet->Set("GeometryMode.ClipTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Clip_20x", Icon20x20))
58 Вызывает StyleSet->Set("GeometryMode.FlipTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Flip_20x", Icon20x20))
59 Вызывает StyleSet->Set("GeometryMode.FlipTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Flip_20x", Icon20x20))
60 Вызывает StyleSet->Set("GeometryMode.SplitTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Split_20x", Icon20x20))
61 Вызывает StyleSet->Set("GeometryMode.SplitTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Split_20x", Icon20x20))
62 Вызывает StyleSet->Set("GeometryMode.TriangulateTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Triangulate_20x", Icon20x20))
63 Вызывает StyleSet->Set("GeometryMode.TriangulateTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Triangulate_20x", Icon20x20))
64 Вызывает StyleSet->Set("GeometryMode.OptimizeTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Optimize_20x", Icon20x20))
65 Вызывает StyleSet->Set("GeometryMode.OptimizeTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Optimize_20x", Icon20x20))
66 Вызывает StyleSet->Set("GeometryMode.TurnTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Turn_20x", Icon20x20))
67 Вызывает StyleSet->Set("GeometryMode.TurnTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Turn_20x", Icon20x20))
68 Вызывает StyleSet->Set("GeometryMode.weldTool", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Weld_20x", Icon20x20))
69 Вызывает StyleSet->Set("GeometryMode.weldTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/BSP_Weld_20x", Icon20x20))
70 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-171947"></a>

## FGeometryModeStyle::Shutdown

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.cpp, строка 76 · function

```
void FGeometryModeStyle::Shutdown()
```

AST · строки 76–84

```
78 Если (StyleSet.IsValid())
80   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
81   Вызывает ensure(StyleSet.IsUnique())
82   Вызывает StyleSet.Reset()
```

<a id="sym-171948"></a>

## FGeometryModeStyle::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.h, строка 10 · prototype

```
void FGeometryModeStyle::Initialize()
```

[Разбор связанной реализации](symbols-0172.md#sym-171946)

<a id="sym-171949"></a>

## FGeometryModeStyle::Shutdown

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.h, строка 12 · prototype

```
void FGeometryModeStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0172.md#sym-171947)

<a id="sym-171950"></a>

## FGeometryModeStyle::Get

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FGeometryModeStyle::Get()
```

[Разбор связанной реализации](symbols-0172.md#sym-171944)

<a id="sym-171951"></a>

## FGeometryModeStyle::GetStyleSetName

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.h, строка 16 · prototype

```
FName FGeometryModeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0172.md#sym-171945)

<a id="sym-171952"></a>

## FGeometryModeStyle::InContent

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModeStyle.h, строка 18 · prototype

```
FString FGeometryModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0172.md#sym-171943)

<a id="sym-171953"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeomModifier,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-171954"></a>

## ComputeWorldSpaceMousePos

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 42 · function

```
FVector ComputeWorldSpaceMousePos(FEditorViewportClient * ViewportClient)
```

AST · строки 42–56

```
44 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate( ViewportClient->IsRealtime() ));
49 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
52 Объявляет — const float X = static_cast<float>(ViewportClient->Viewport->GetMouseX());
53 Объявляет — const float Y = static_cast<float>(ViewportClient->Viewport->GetMouseY());
54 Объявляет — constexpr float Z = 0.5f;
55 Возвращает View->PixelToWorld(X, Y, Z)
```

<a id="sym-171955"></a>

## UGeomModifier::UGeomModifier

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 58 · function

```
UGeomModifier::UGeomModifier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–66

```
59 Инициализирует — : Super(ObjectInitializer)
61 Записывает в bPushButton значение false
62 Записывает в bInitialized значение false
63 Записывает в bPendingPivotOffsetUpdate значение false
64 Записывает в CachedPolys значение NULL
65 Записывает в bAppearsInToolbar значение true
```

<a id="sym-171956"></a>

## UGeomModifier::GetModifierDescription

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 69 · function

```
const FText & UGeomModifier::GetModifierDescription() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Description
```

<a id="sym-171957"></a>

## UGeomModifier::GetModifierTooltip

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 74 · function

```
const FText & UGeomModifier::GetModifierTooltip() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Tooltip
```

<a id="sym-171958"></a>

## UGeomModifier::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 79 · function

```
void UGeomModifier::Initialize()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-171959"></a>

## UGeomModifier::InputKey

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 83 · function

```
bool UGeomModifier::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-171960"></a>

## UGeomModifier::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 88 · function

```
bool UGeomModifier::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 88–100

```
90 Если ( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
92   Если ( !bInitialized )
94     Вызывает Initialize()
95     Записывает в bInitialized значение true
99 Возвращает false
```

<a id="sym-171961"></a>

## UGeomModifier::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 103 · function

```
bool UGeomModifier::Apply()
```

AST · строки 103–114

```
105 Объявляет — bool bResult = false;
106 Если ( GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
108   Вызывает StartTrans()
109   Записывает в bResult значение OnApply()
110   Вызывает EndTrans()
111   Вызывает EndModify()
113 Возвращает bResult
```

<a id="sym-171962"></a>

## UGeomModifier::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 117 · function

```
bool UGeomModifier::OnApply()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-171963"></a>

## UGeomModifier::GeomError

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 123 · function

```
void UGeomModifier::GeomError(const FString & InErrorMsg)
```

AST · строки 123–126

```
125 Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( NSLOCTEXT("UnrealEd", "Error_Modifier", "Modifier ({0}) : {1}"), GetModifierDescription(), FText::FromString(InErrorMsg) ) )
```

<a id="sym-171964"></a>

## UGeomModifier::StartModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 129 · function

```
bool UGeomModifier::StartModify()
```

AST · строки 129–134

```
131 Записывает в bInitialized значение false
132 Записывает в bPendingPivotOffsetUpdate значение false
133 Возвращает false
```

<a id="sym-171965"></a>

## UGeomModifier::EndModify

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 137 · function

```
bool UGeomModifier::EndModify()
```

AST · строки 137–146

```
139 Если (bPendingPivotOffsetUpdate)
141   Вызывает UpdatePivotOffset()
143 Вызывает StoreAllCurrentGeomSelections()
144 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
145 Возвращает true
```

<a id="sym-171966"></a>

## UGeomModifier::Render

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 148 · function

```
void UGeomModifier::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-171967"></a>

## UGeomModifier::DrawHUD

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 152 · function

```
void UGeomModifier::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-171968"></a>

## UGeomModifier::CacheBrushState

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 157 · function

```
void UGeomModifier::CacheBrushState()
```

AST · строки 157–184

```
159 Объявляет — FEdModeGeometry* GeomMode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
160 Объявляет — ABrush* BuilderBrush = GeomMode->GetWorld()->GetDefaultBrush();
161 Если ( !CachedPolys )
164   Записывает в CachedPolys значение NewObject<UPolys>(this)
166 Вызывает CachedPolys->Element.Empty()
169 Цикл — for( int32 polyIndex = 0 ; polyIndex < BuilderBrush->Brush->Polys->Element.Num() ; ++polyIndex )
171   Объявляет — FPoly currentPoly = BuilderBrush->Brush->Polys->Element[polyIndex];
172   Объявляет — FPoly newPoly;
173   Вызывает newPoly.Init()
174   Записывает в newPoly.Base значение currentPoly.Base
177   Цикл — for( int32 vertIndex = 0; vertIndex < currentPoly.Vertices.Num(); ++vertIndex )
179     Объявляет — FVector3f newVertex = currentPoly.Vertices[vertIndex];
180     Вызывает newPoly.Vertices.Add( newVertex )
182   Вызывает CachedPolys->Element.Add(newPoly)
```

<a id="sym-171969"></a>

## UGeomModifier::RestoreBrushState

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 187 · function

```
void UGeomModifier::RestoreBrushState()
```

AST · строки 187–214

```
189 Объявляет — FEdModeGeometry* GeomMode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
190 Объявляет — ABrush* BuilderBrush = GeomMode->GetWorld()->GetDefaultBrush();
193 Вызывает BuilderBrush->Brush->Polys->Element.Empty()
196 Цикл — for( int32 polyIndex = 0 ; polyIndex < CachedPolys->Element.Num() ; polyIndex++ )
198   Вызывает BuilderBrush->Brush->Polys->Element.Push(CachedPolys->Element[polyIndex])
201 Вызывает BuilderBrush->Brush->BuildBound()
203 Вызывает BuilderBrush->ReregisterAllComponents()
205 Вызывает GeomMode->FinalizeSourceData()
206 Вызывает GeomMode->GetFromSource()
208 Вызывает GEditor->SelectNone( true, true )
210 Вызывает GEditor->RedrawLevelEditingViewports(true)
213 Вызывает FMessageDialog::Debugf(LOCTEXT("InvalidBrushState", "Invalid brush state could fail to triangulate.  Reverting to previous state."))
```

<a id="sym-171970"></a>

## UGeomModifier::DoEdgesOverlap

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 217 · function

```
bool UGeomModifier::DoEdgesOverlap()
```

AST · строки 217–272

```
219 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
222 Цикл — for( FEdModeGeometry::TGeomObjectIterator itor( mode->GeomObjectItor() ) ; itor ; ++itor )
224   Объявляет — FGeomObjectPtr geomObject = *itor;
227   Цикл — for( int32 edgeIndex1 = 0 ; edgeIndex1 < geomObject->EdgePool.Num() ; ++edgeIndex1 )
229     Объявляет — FGeomEdge* edge1 = &geomObject->EdgePool[edgeIndex1];
231     Цикл — for( int32 edgeIndex2 = 0 ; edgeIndex2 < geomObject->EdgePool.Num() ; ++edgeIndex2 )
233       Объявляет — FGeomEdge* edge2 = &geomObject->EdgePool[edgeIndex2];
235       Если ( !(edge1->IsSameEdge(*edge2)) )
237         Объявляет — FVector closestPoint1, closestPoint2;
238         Объявляет — FVector edge1Vert1 = (FVector)geomObject->VertexPool[ edge1->VertexIndices[0] ];
239         Объявляет — FVector edge2Vert1 = (FVector)geomObject->VertexPool[ edge2->VertexIndices[0] ];
240         Объявляет — FVector edge1Vert2 = (FVector)geomObject->VertexPool[ edge1->VertexIndices[1] ];
241         Объявляет — FVector edge2Vert2 = (FVector)geomObject->VertexPool[ edge2->VertexIndices[1] ];
244         Вызывает FMath::SegmentDistToSegment( edge1Vert1, edge1Vert2, edge2Vert1, edge2Vert2, closestPoint1, closestPoint2 )
246         Если ( (closestPoint1.Equals(closestPoint2)) )
249           Объявляет — bool bSharedVertex = ((edge1Vert1.Equals(edge2Vert1)) || (edge1Vert1.Equals(edge2Vert2)) || (edge1Vert2.Equals(edge2Vert1)) || (edge1Vert2.Equals(edge2Vert2)));
253           Если ( !bSharedVertex )
255             Объявляет — bool bIntersectionIsVert = ((edge1Vert1.Equals(closestPoint2, THRESH_POINTS_ARE_SAME)) || (edge1Vert2.Equals(closestPoint2, THRESH_POINTS_ARE_SAME)) || (edge2Vert1.Equals(closestPoint2, THRESH_POINTS_ARE_SAME )) || (edge2Vert2.Equals(closestPoint2, THRESH_POINTS_ARE_SAME)) );
259             Если ( !bIntersectionIsVert )
262               Возвращает true
271 Возвращает false
```

<a id="sym-171971"></a>

## UGeomModifier::UpdatePivotOffset

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 274 · function

```
void UGeomModifier::UpdatePivotOffset()
```

AST · строки 274–314

```
276 Если (!GetDefault<ULevelEditorMiscSettings>()->bAutoMoveBSPPivotOffset)
278   Завершает вызов без значения
281 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
283 Цикл — for (FEdModeGeometry::TGeomObjectIterator It(Mode->GeomObjectItor()); It; ++It)
285   Объявляет — FGeomObjectPtr GeomObject = *It;
286   Объявляет — ABrush* Brush = GeomObject->GetActualBrush();
288   Объявляет — TSet<FVector> UniqueVertices;
289   Объявляет — FVector VertexCenter = FVector::ZeroVector;
291   Если (Brush->Brush && Brush->Brush->Polys)
293     Перебор — for (const auto& Element : Brush->Brush->Polys->Element)
295       Перебор — for (const auto& Vertex : Element.Vertices)
297         Вызывает UniqueVertices.Add((FVector)Vertex)
301     Перебор — for (const auto& Vertex : UniqueVertices)
303       Обновляет VertexCenter операцией += с Vertex
306     Если (UniqueVertices.Num() > 0)
308       Обновляет VertexCenter операцией /= с UniqueVertices.Num()
312   Вызывает Brush->SetPivotOffset(VertexCenter)
```

<a id="sym-171972"></a>

## __anon93432ff50111::StaticTransaction

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 326 · function

```
FScopedTransaction * & __anon93432ff50111::StaticTransaction()
```

Границы Ctags · строки 326–330

```
328 Объявляет — static FScopedTransaction* STransaction = NULL;
329 Возвращает STransaction
```

<a id="sym-171973"></a>

## __anon93432ff50111::EndTransaction

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 335 · function

```
void __anon93432ff50111::EndTransaction()
```

AST · строки 335–339

```
337 Операция — delete StaticTransaction()
338 Записывает в StaticTransaction() значение NULL
```

<a id="sym-171974"></a>

## __anon93432ff50111::BeginTransaction

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 344 · function

```
void __anon93432ff50111::BeginTransaction(const FText & Description)
```

AST · строки 344–350

```
346 Если ( !StaticTransaction() )
348   Записывает в StaticTransaction() значение new FScopedTransaction( Description )
```

<a id="sym-171975"></a>

## UGeomModifier::StartTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 354 · function

```
void UGeomModifier::StartTrans()
```

AST · строки 354–375

```
356 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
358   Завершает вызов без значения
361 Вызывает StoreAllCurrentGeomSelections()
364 Вызывает BeginTransaction( FText::Format( NSLOCTEXT("UnrealEd", "Modifier_F", "Modifier [{0}]"), GetModifierDescription() ) )
367 Объявляет — FEdModeGeometry* CurMode = static_cast<FEdModeGeometry*>( GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry) );
368 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( CurMode->GeomObjectItor() ) ; Itor ; ++Itor )
370   Объявляет — FGeomObjectPtr go = *Itor;
371   Объявляет — ABrush* Actor = go->GetActualBrush();
373   Вызывает Actor->Modify(false)
```

<a id="sym-171976"></a>

## UGeomModifier::EndTrans

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 378 · function

```
void UGeomModifier::EndTrans()
```

Передаёт управление EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает EndTransaction()
```

<a id="sym-171977"></a>

## UGeomModifier::StoreCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 384 · function

```
void UGeomModifier::StoreCurrentGeomSelections(TArray<struct FGeomSelection> & SelectionArray,FGeomObjectPtr go)
```

AST · строки 384–422

```
386 Вызывает SelectionArray.Empty()
387 Объявляет — FGeomSelection* gs = NULL;
389 Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
391   Объявляет — FGeomVertex* gv = &go->VertexPool[v];
392   Если ( gv->IsSelected() )
394     Записывает в gs значение new( SelectionArray )FGeomSelection
395     Записывает в gs->Type значение GS_Vertex
396     Записывает в gs->Index значение v
397     Записывает в gs->SelectionIndex значение gv->GetSelectionIndex()
400 Цикл — for( int32 e = 0 ; e < go->EdgePool.Num() ; ++e )
402   Объявляет — FGeomEdge* ge = &go->EdgePool[e];
403   Если ( ge->IsSelected() )
405     Записывает в gs значение new( SelectionArray )FGeomSelection
406     Записывает в gs->Type значение GS_Edge
407     Записывает в gs->Index значение e
408     Записывает в gs->SelectionIndex значение ge->GetSelectionIndex()
411 Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
413   Объявляет — FGeomPoly* gp = &go->PolyPool[p];
414   Если ( gp->IsSelected() )
416     Записывает в gs значение new( SelectionArray )FGeomSelection
417     Записывает в gs->Type значение GS_Poly
418     Записывает в gs->Index значение p
419     Записывает в gs->SelectionIndex значение gp->GetSelectionIndex()
```

<a id="sym-171978"></a>

## UGeomModifier::StoreAllCurrentGeomSelections

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 424 · function

```
void UGeomModifier::StoreAllCurrentGeomSelections()
```

AST · строки 424–443

```
426 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
428   Завершает вызов без значения
431 Объявляет — FEdModeGeometry* CurMode = static_cast<FEdModeGeometry*>( GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry) );
434 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( CurMode->GeomObjectItor() ) ; Itor ; ++Itor )
436   Объявляет — FGeomObjectPtr go = *Itor;
437   Вызывает go->CompileSelectionOrder()
439   Объявляет — ABrush* Actor = go->GetActualBrush();
441   Вызывает StoreCurrentGeomSelections( Actor->SavedSelections , go )
```

<a id="sym-171979"></a>

## UGeomModifier_Edit::UGeomModifier_Edit

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 446 · function

```
UGeomModifier_Edit::UGeomModifier_Edit(const FObjectInitializer & ObjectInitializer)
```

AST · строки 446–452

```
447 Инициализирует — : Super(ObjectInitializer)
449 Записывает в Description значение NSLOCTEXT("UnrealEd", "Edit", "Edit")
450 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Edit", "Tooltip", "Select faces, edges, or vertices directly in the viewport.  Use the manipulator to translate, rotate or scale existing geometry.")
451 Записывает в ToolbarIconName значение TEXT("GeometryMode.EditTool")
```

<a id="sym-171980"></a>

## UGeomModifier_Edit::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 454 · function

```
bool UGeomModifier_Edit::SupportsCurrentSelection()
```

AST · строки 454–457

```
456 Возвращает GEditor->GetSelectedActors()->CountSelections<ABrush>() > 0
```

<a id="sym-171981"></a>

## UGeomModifier_Edit::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 459 · function

```
bool UGeomModifier_Edit::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 459–657

```
461 Если ( UGeomModifier::InputDelta( InViewportClient, InViewport, InDrag, InRot, InScale ) )
463   Возвращает true
466 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
468   Возвращает false
471 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
472 Объявляет — FModeTool_GeometryModify* tool = (FModeTool_GeometryModify*)mode->GetCurrentTool();
474 Объявляет — TArray<FGeomVertex*> UniqueVertexList;
483 Объявляет — FGeomPoly* SelectedPoly = nullptr;
484 Объявляет — int32 NumSelectedPolys = 0;
486 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
488   Объявляет — FGeomObjectPtr go = *Itor;
490   Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
492     Объявляет — FGeomPoly* gp = &go->PolyPool[p];
493     Если ( gp->IsSelected() )
495       Записывает в SelectedPoly значение gp
496       Операция — NumSelectedPolys++
498       Цикл — for( int32 e = 0 ; e < gp->EdgeIndices.Num() ; ++e )
500         Объявляет — FGeomEdge* ge = &go->EdgePool[ gp->EdgeIndices[e] ];
501         Вызывает UniqueVertexList.AddUnique( &go->VertexPool[ ge->VertexIndices[0] ] )
502         Вызывает UniqueVertexList.AddUnique( &go->VertexPool[ ge->VertexIndices[1] ] )
507   Цикл — for( int32 e = 0 ; e < go->EdgePool.Num() ; ++e )
509     Объявляет — FGeomEdge* ge = &go->EdgePool[e];
510     Если ( ge->IsSelected() )
512       Вызывает UniqueVertexList.AddUnique( &go->VertexPool[ ge->VertexIndices[0] ] )
513       Вызывает UniqueVertexList.AddUnique( &go->VertexPool[ ge->VertexIndices[1] ] )
517   Цикл — for( int32 v = 0 ; v < go->VertexPool.Num() ; ++v )
519     Объявляет — FGeomVertex* gv = &go->VertexPool[v];
520     Если ( gv->IsSelected() )
522       Вызывает UniqueVertexList.AddUnique( gv )
530 Если ( !UniqueVertexList.Num() )
532   Возвращает false
535 Объявляет — const bool bShiftPressed = InViewportClient->IsShiftPressed();
539 Объявляет — FRotator FinalRot = InRot;
540 Если ( !bShiftPressed )
542   Записывает в FinalRot значение FRotator::ZeroRotator
545 Если ( InDrag.IsZero() && FinalRot.IsZero() && InScale.IsZero() )
548   Возвращает true
551 Вызывает StartTrans()
554 Записывает в tool->bGeomModified значение true
559 Объявляет — FBox VertBBox(ForceInit);
561 Цикл — for( int32 x = 0 ; x < UniqueVertexList.Num() ; ++x )
563   Обновляет VertBBox операцией += с (FVector)*UniqueVertexList[x]
566 Объявляет — FVector BBoxExtent = VertBBox.GetExtent();
573 Цикл — for( int32 x = 0 ; x < UniqueVertexList.Num() ; ++x )
575   Объявляет — FGeomVertex* vtx = UniqueVertexList[x];
576   Объявляет — const ABrush* Brush = vtx->GetParentObject()->GetActualBrush();
580   Если (!InDrag.IsZero())
582     Обновляет *vtx операцией += с (FVector3f)Brush->ActorToWorld().InverseTransformVector(InDrag)
587   Если ( !FinalRot.IsZero() )
589     Объявляет — const FRotationMatrix Matrix( FinalRot );
591     Объявляет — FVector Wk( vtx->X, vtx->Y, vtx->Z );
592     Записывает в Wk значение Brush->ActorToWorld().TransformPosition(Wk)
593     Обновляет Wk операцией -= с GLevelEditorModeTools().PivotLocation
594     Записывает в Wk значение Matrix.TransformPosition( Wk )
595     Обновляет Wk операцией += с GLevelEditorModeTools().PivotLocation
596     Записывает в *vtx значение (FVector3f)Brush->ActorToWorld().InverseTransformPosition((FVector)Wk)
601   Если ( !InScale.IsZero() && NumSelectedPolys == 1)
607     Объявляет — const FScaleMatrix Matrix(InScale + 1.0f);
608     Объявляет — const FVector PivotInModelSpace = Brush->ActorToWorld().InverseTransformPosition(GLevelEditorModeTools().PivotLocation);
609     Объявляет — const FRotationMatrix GeomBaseTransform = FRotationMatrix(SelectedPoly->GetWidgetRotation());
611     Объявляет — FVector Wk(vtx->X, vtx->Y, vtx->Z);
612     Обновляет Wk операцией -= с PivotInModelSpace
613     Записывает в Wk значение GeomBaseTransform.TransformPosition(Wk)
614     Записывает в Wk значение Matrix.TransformPosition(Wk)
615     Записывает в Wk значение GeomBaseTransform.InverseTransformPosition(Wk)
616     Обновляет Wk операцией += с PivotInModelSpace
617     Записывает в *vtx значение (FVector3f)Wk
621 Если ( DoEdgesOverlap() )
624   Цикл — for( int32 x = 0 ; x < UniqueVertexList.Num() ; ++x )
626     Объявляет — FGeomVertex* vtx = UniqueVertexList[x];
627     Объявляет — const ABrush* Brush = vtx->GetParentObject()->GetActualBrush();
628     Обновляет *vtx операцией -= с (FVector3f)Brush->ActorToWorld().InverseTransformVector(InDrag)
631   Обновляет GLevelEditorModeTools().PivotLocation операцией -= с InDrag
632   Обновляет GLevelEditorModeTools().SnappedLocation операцией -= с InDrag
635 Объявляет — const bool bIsCtrlPressed = InViewportClient->IsCtrlPressed();
636 Объявляет — const bool bIsAltPressed = InViewportClient->IsAltPressed();
638 Если (!InDrag.IsZero() && bShiftPressed && bIsCtrlPressed && !bIsAltPressed)
640   Объявляет — FVector CameraDelta(InDrag);
643   Если ( !InViewportClient->IsOrtho() || !(InViewport->KeyState(EKeys::LeftMouseButton) && InViewport->KeyState(EKeys::RightMouseButton)) )
645     Объявляет — const float CameraSpeed = InViewportClient->GetCameraSpeed();
646     Обновляет CameraDelta операцией *= с CameraSpeed
649   Вызывает InViewportClient->MoveViewportCamera( CameraDelta, InRot )
652 Вызывает EndTrans()
653 Записывает в bPendingPivotOffsetUpdate значение true
654 Вызывает GEditor->RedrawLevelEditingViewports(true)
656 Возвращает true
```

<a id="sym-171982"></a>

## UGeomModifier_Extrude::UGeomModifier_Extrude

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 662 · function

```
UGeomModifier_Extrude::UGeomModifier_Extrude(const FObjectInitializer & ObjectInitializer)
```

AST · строки 662–670

```
663 Инициализирует — : Super(ObjectInitializer)
665 Записывает в Description значение NSLOCTEXT("UnrealEd", "Extrude", "Extrude")
666 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Extrude", "Tooltip", "Moves the selected geometry element forward, creating new geometry behind it if necessary.")
667 Записывает в Length значение 16
668 Записывает в Segments значение 1
669 Записывает в ToolbarIconName значение TEXT("GeometryMode.ExtrudeTool")
```

<a id="sym-171983"></a>

## UGeomModifier_Extrude::InputDelta

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 672 · function

```
bool UGeomModifier_Extrude::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 672–696

```
674 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
676 Объявляет — const bool bGetRawValue = true;
677 Объявляет — const bool bIsLocalCoords = GLevelEditorModeTools().GetCoordSystem(bGetRawValue) == COORD_Local;
679 Если (!bIsLocalCoords)
682   Вызывает InViewportClient->LostFocus(InViewport)
683   Вызывает InViewportClient->ReceivedFocus(InViewport)
684   Вызывает CheckCoordinatesMode()
687 Если (!bIsLocalCoords || Mode->GetCurrentWidgetAxis() != EAxisList::X)
689   Записывает в InDrag значение FVector::ZeroVector
690   Записывает в InRot значение FRotator::ZeroRotator
691   Записывает в InScale значение FVector::ZeroVector
692   Возвращает false
695 Возвращает Super::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-171984"></a>

## UGeomModifier_Extrude::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 699 · function

```
bool UGeomModifier_Extrude::SupportsCurrentSelection()
```

AST · строки 699–703

```
701 Объявляет — FEdModeGeometry* Mode = (FEdModeGeometry*) GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
702 Возвращает Mode != nullptr && Mode->HavePolygonsSelected()
```

<a id="sym-171985"></a>

## UGeomModifier_Extrude::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 705 · function

```
void UGeomModifier_Extrude::WasActivated()
```

AST · строки 705–715

```
709 Объявляет — const bool bGetRawValue = true;
710 Записывает в SaveCoordSystem значение GLevelEditorModeTools().GetCoordSystem(bGetRawValue)
712 Вызывает CheckCoordinatesMode()
714 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-171986"></a>

## UGeomModifier_Extrude::WasDeactivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 717 · function

```
void UGeomModifier_Extrude::WasDeactivated()
```

AST · строки 717–723

```
720 Вызывает GLevelEditorModeTools().SetCoordSystem((ECoordSystem)SaveCoordSystem)
722 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-171987"></a>

## UGeomModifier_Extrude::CheckCoordinatesMode

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 725 · function

```
void UGeomModifier_Extrude::CheckCoordinatesMode()
```

AST · строки 725–737

```
727 Объявляет — const bool bGetRawValue = true;
728 Если ( GLevelEditorModeTools().GetCoordSystem(bGetRawValue) != COORD_Local )
730   Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ExtrudeCoordinateWarningBody","Extrude only works with Local Coordinates System"), LOCTEXT("ExtrudeCoordinateWarningTitle","Extrude Coordinates Mode Warning"), "ExtrudeCoordsWarning" );
731   Записывает в Info.ConfirmText значение LOCTEXT( "Close", "Close")
733   Объявляет — FSuppressableWarningDialog WarnAboutCoordinatesSystem( Info );
734   Вызывает WarnAboutCoordinatesSystem.ShowModal()
735   Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
```

<a id="sym-171988"></a>

## UGeomModifier_Extrude::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 740 · function

```
void UGeomModifier_Extrude::Initialize()
```

AST · строки 740–746

```
743 Вызывает CheckCoordinatesMode()
744 Объявляет — const int32 GridSize = static_cast<int32>(GEditor->GetGridSize());
745 Вызывает Apply( GridSize , 1 )
```

<a id="sym-171989"></a>

## UGeomModifier_Extrude::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 748 · function

```
bool UGeomModifier_Extrude::OnApply()
```

AST · строки 748–767

```
750 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
753 Объявляет — const bool bGetRawValue = true;
754 Объявляет — const ECoordSystem SaveCS = GLevelEditorModeTools().GetCoordSystem(bGetRawValue);
755 Вызывает GLevelEditorModeTools().SetCoordSystem(COORD_Local)
758 Вызывает Apply( Length, Segments )
761 Вызывает GLevelEditorModeTools().SetCoordSystem(SaveCS)
763 Вызывает GEditor->RebuildAlteredBSP()
764 Записывает в bPendingPivotOffsetUpdate значение true
766 Возвращает true
```

<a id="sym-171990"></a>

## ExtrudePolygonGroup

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 769 · function

```
void ExtrudePolygonGroup(ABrush * InBrush,FVector3f InGroupNormal,int32 InStartOffset,int32 InLength,TArray<FPoly> & InPolygonGroup)
```

AST · строки 769–804

```
771 Объявляет — TArray< TArray<FVector3f> > Windings;
773 Вызывает FPoly::GetOutsideWindings( InBrush, InPolygonGroup, Windings )
775 Цикл — for( int32 w = 0 ; w < Windings.Num() ; ++w )
777   Объявляет — TArray<FVector3f>* WindingVerts = &Windings[w];
779   Объявляет — FVector3f Offset = InGroupNormal * InLength;
780   Объявляет — FVector3f StartOffset = InGroupNormal * InStartOffset;
782   Цикл — for( int32 v = 0 ; v < WindingVerts->Num() ; ++v )
784     Объявляет — FVector3f vtx0 = StartOffset + (*WindingVerts)[ v ];
785     Объявляет — FVector3f vtx1 = StartOffset + (*WindingVerts)[ v ] + Offset;
786     Объявляет — FVector3f vtx2 = StartOffset + (*WindingVerts)[ (v + 1) % WindingVerts->Num() ] + Offset;
787     Объявляет — FVector3f vtx3 = StartOffset + (*WindingVerts)[ (v + 1) % WindingVerts->Num() ];
789     Объявляет — FPoly NewPoly;
790     Вызывает NewPoly.Init()
791     Записывает в NewPoly.Base значение (FVector3f)InBrush->GetActorLocation()
793     Вызывает NewPoly.Vertices.Add( vtx1 )
794     Вызывает NewPoly.Vertices.Add( vtx0 )
795     Вызывает NewPoly.Vertices.Add( vtx3 )
796     Вызывает NewPoly.Vertices.Add( vtx2 )
798     Если ( NewPoly.Finalize( InBrush, 1 ) == 0 )
800       Вызывает InBrush->Brush->Polys->Element.Add( NewPoly )
```

<a id="sym-171991"></a>

## UGeomModifier_Extrude::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 806 · function

```
void UGeomModifier_Extrude::Apply(int32 InLength,int32 InSegments)
```

AST с фрагментами · строки 806–921

```
808 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
810   Завершает вызов без значения
813 Объявляет — FEdModeGeometry* mode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
817 Записывает в InLength значение FMath::Max( 1, InLength )
818 Записывает в InSegments значение FMath::Max( 1, InSegments )
822 Объявляет — TArray<int32> SavedSelectionIndices;
824 Цикл — for( FEdModeGeometry::TGeomObjectIterator Itor( mode->GeomObjectItor() ) ; Itor ; ++Itor )
826   Объявляет — FGeomObjectPtr go = *Itor;
827   Объявляет — ABrush* Brush = go->GetActualBrush();
829   Вызывает go->SendToSource()
831   Объявляет — TArray<FPoly> Polygons;
833   Цикл — for( int32 p = 0 ; p < go->PolyPool.Num() ; ++p )
835     Объявляет — FGeomPoly* gp = &go->PolyPool[p];
837     Объявляет — FVector Normal = Brush->GetActorQuat().Inverse().RotateVector( mode->GetWidgetNormalFromCurrentAxis( gp ) );
839     Если ( gp->IsSelected() )
841       Вызывает SavedSelectionIndices.Add( p )
843       Объявляет — FPoly* Poly = gp->GetActualPoly();
845       Вызывает Polygons.Add( *Poly )
849       Цикл — for( int32 v = 0 ; v < Poly->Vertices.Num() ; ++v )
851         Объявляет — FVector3f* vtx = &Poly->Vertices[v];
853         Обновляет *vtx операцией += с FVector3f(Normal * (InLength * InSegments))
856       Обновляет Poly->Base операцией += с FVector3f(Normal * (InLength * InSegments))
860   Если ( Polygons.Num() )
862     Операция — struct FCompareFPolyNormal { FORCEINLINE bool operator()( const FPoly& A, const FPoly& B ) const { return (B.Normal - A.Normal).SizeSquared() < 0.f; } }
869     Вызывает Polygons.Sort( FCompareFPolyNormal() )
871     Объявляет — FVector3f NormalCompare = FVector3f::ZeroVector;
872     Объявляет — TArray<FPoly> PolygonGroup;
874     Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
876       Объявляет — FPoly* Poly = &Polygons[p];
878       Если ( p == 0 )
880         Записывает в NormalCompare значение Poly->Normal
883       Если ( NormalCompare.Equals( Poly->Normal ) )
885         Вызывает PolygonGroup.Add( *Poly )
887       Иначе
889         Если ( PolygonGroup.Num() )
891           Цикл — for( int32 s = 0 ; s < InSegments ; ++s )
893             Вызывает ExtrudePolygonGroup( Brush, NormalCompare, InLength * s, InLength, PolygonGroup )
897         Записывает в NormalCompare значение Poly->Normal
898         Вызывает PolygonGroup.Empty()
899         Вызывает PolygonGroup.Add( *Poly )
903     Если ( PolygonGroup.Num() )
905       Цикл — for( int32 s = 0 ; s < InSegments ; ++s )
907         Вызывает ExtrudePolygonGroup( Brush, NormalCompare, InLength * s, InLength, PolygonGroup )
912   Вызывает go->FinalizeSourceData()
913   Вызывает go->GetFromSource()
915   Цикл — for( int32 x = 0 ; x < SavedSelectionIndices.Num() ; ++x )
917     Объявляет — FGeomPoly* Poly = &go->PolyPool[ SavedSelectionIndices[x] ];
918     Вызывает Poly->Select(1)
```

<a id="sym-171992"></a>

## UGeomModifier_Extrude::Apply::FCompareFPolyNormal::operator ()

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 864 · function

```
bool UGeomModifier_Extrude::Apply::FCompareFPolyNormal::operator ()(const FPoly & A,const FPoly & B) const
```

AST · строки 864–867

```
866 Возвращает (B.Normal - A.Normal).SizeSquared() < 0.f
```

<a id="sym-171993"></a>

## UGeomModifier_Lathe::UGeomModifier_Lathe

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 923 · function

```
UGeomModifier_Lathe::UGeomModifier_Lathe(const FObjectInitializer & ObjectInitializer)
```

AST · строки 923–933

```
924 Инициализирует — : Super(ObjectInitializer)
926 Записывает в Description значение NSLOCTEXT("UnrealEd", "Lathe", "Lathe")
927 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Lathe", "Tooltip", "Take Brush Shapes (created via the Pen Tool with CreateBrushShape enabled) and revolve them around the pivot point to create curved brushes.  Create a pivot using ALT + MMB Drag, then switch to a Top-Down Viewport and hit Apply.")
928 Записывает в Axis значение EAxis::Y
929 Записывает в TotalSegments значение 16
930 Записывает в Segments значение 4
931 Записывает в AlignToSide значение false
932 Записывает в ToolbarIconName значение TEXT("GeometryMode.LatheTool")
```

<a id="sym-171994"></a>

## UGeomModifier_Lathe::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 936 · function

```
bool UGeomModifier_Lathe::SupportsCurrentSelection()
```

AST · строки 936–951

```
940 Цикл — for ( FSelectionIterator It( GEditor->GetSelectedActorIterator() ) ; It ; ++It )
942   Объявляет — ABrush* Brush = Cast<ABrush>( *It );
944   Если ( Brush && Brush->IsBrushShape() )
946     Возвращает true
950 Возвращает false
```

<a id="sym-171995"></a>

## UGeomModifier_Lathe::Initialize

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 953 · function

```
void UGeomModifier_Lathe::Initialize()
```

AST · строки 953–955

```
954 Пустое тело функции.
```

<a id="sym-171996"></a>

## UGeomModifier_Lathe::OnApply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 958 · function

```
bool UGeomModifier_Lathe::OnApply()
```

AST · строки 958–969

```
963 Вызывает Apply( TotalSegments, Segments, Axis )
965 Вызывает GEditor->RebuildAlteredBSP()
967 Записывает в bPendingPivotOffsetUpdate значение true
968 Возвращает true
```

<a id="sym-171997"></a>

## UGeomModifier_Lathe::Apply

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 971 · function

```
void UGeomModifier_Lathe::Apply(int32 InTotalSegments,int32 InSegments,EAxis::Type InAxis)
```

AST · строки 971–1250

```
973 Если ( !GLevelEditorModeTools().IsModeActive(FGeometryEditingModes::EM_Geometry) )
975   Завершает вызов без значения
980 Если ( !GLastKeyLevelEditingViewportClient || !GLastKeyLevelEditingViewportClient->IsOrtho() )
982   Завершает вызов без значения
986 Вызывает CacheBrushState()
988 Выбор ветви — switch( GLastKeyLevelEditingViewportClient->ViewportType )
990   Ветка LVT_OrthoXZ
991     Записывает в Axis значение EAxis::X
992     Выходит из ближайшего цикла или switch — break;
994   Ветка LVT_OrthoXY
995     Записывает в Axis значение EAxis::Y
996     Выходит из ближайшего цикла или switch — break;
998   Ветка LVT_OrthoYZ
999     Записывает в Axis значение EAxis::Z
1000     Выходит из ближайшего цикла или switch — break;
1003 Объявляет — FEdModeGeometry* GeomMode = (FEdModeGeometry*)GLevelEditorModeTools().GetActiveMode(FGeometryEditingModes::EM_Geometry);
1005 Записывает в InTotalSegments значение FMath::Max( 3, InTotalSegments )
1006 Записывает в InSegments значение FMath::Max( 1, InSegments )
1008 Если ( InSegments > InTotalSegments )
1010   Записывает в InTotalSegments значение InSegments
1015 Объявляет — ABrush* BuilderBrush = GeomMode->GetWorld()->GetDefaultBrush();
1017 Вызывает BuilderBrush->SetActorLocation(GeomMode->GetWidgetLocation(), false)
1018 Вызывает BuilderBrush->SetPivotOffset(FVector::ZeroVector)
1019 Вызывает BuilderBrush->SetFlags( RF_Transactional )
1020 Вызывает BuilderBrush->Brush->Polys->Element.Empty()
1023 Вызывает BuilderBrush->SetHidden(false)
1024 Записывает в BuilderBrush->bHiddenEdLayer значение false
1025 Вызывает BuilderBrush->SetIsTemporarilyHiddenInEditor( false )
1028 Объявляет — bool bNeedCaps = (InSegments < InTotalSegments);
1032 Цикл — for ( FSelectionIterator It( GEditor->GetSelectedActorIterator() ) ; It ; ++It )
1034   Объявляет — TArray<FEdge> EdgePool;
1036   Объявляет — ABrushShape* BrushShape = Cast<ABrushShape>( *It );
1038   Если ( BrushShape )
1040     Если ( BrushShape->Brush->Polys->Element.Num() < 1 )
1042       Переходит к следующей итерации — continue;
1045     Объявляет — TArray< TArray<FVector3f> > Windings;
1046     Вызывает FPoly::GetOutsideWindings( BrushShape, BrushShape->Brush->Polys->Element, Windings )
1048     Объявляет — FVector delta = GeomMode->GetWidgetLocation() - BrushShape->GetActorLocation();
1056     Объявляет — float AngleStep = 360.f / (float)InTotalSegments;
1057     Объявляет — float Angle = 0;
1059     Цикл — for( int32 w = 0 ; w < Windings.Num() ; ++w )
1061       Объявляет — TArray<FVector3f>* WindingVerts = &Windings[w];
1063       Объявляет — TArray<FVector> ShapeVertices;
1065       Цикл — for( int32 s = 0 ; s < (InSegments + 1 + (AlignToSide?1:0)) ; ++s )
1067         Объявляет — FRotator rot = FRotator( 0, Angle, 0 );
1068         Если ( Axis == EAxis::X )
1070           Записывает в rot значение FRotator( Angle, 0, 0 )
1072         Иначе
1072           Если ( Axis == EAxis::Z )
1074             Записывает в rot значение FRotator( 0, 0, Angle )
1077         Объявляет — FRotationMatrix RotationMatrix( rot );
1079         Цикл — for( int32 e = 0 ; e < WindingVerts->Num() ; ++e )
1081           Объявляет — FVector vtx = (FVector)(*WindingVerts)[e] - delta - BrushShape->GetPivotOffset();
1083           Записывает в vtx значение RotationMatrix.TransformPosition( vtx )
1085           Вызывает ShapeVertices.Add( vtx )
1088         Если ( AlignToSide && (s == 0 || s == InSegments) )
1090           Обновляет Angle операцией += с AngleStep / 2.0f
1092         Иначе
1094           Обновляет Angle операцией += с AngleStep
1098       Объявляет — int32 NumVertsInShape = WindingVerts->Num();
1100       Цикл — for( int32 s = 0 ; s < InSegments + (AlignToSide?1:0) ; ++s )
1102         Объявляет — int32 BaseIdx = s * WindingVerts->Num();
1104         Цикл — for( int32 v = 0 ; v < NumVertsInShape ; ++v )
1106           Объявляет — FVector vtx0 = ShapeVertices[ BaseIdx + v ];
1107           Объявляет — FVector vtx1 = ShapeVertices[ BaseIdx + NumVertsInShape + v ];
1108           Объявляет — FVector vtx2 = ShapeVertices[ BaseIdx + NumVertsInShape + ((v + 1) % NumVertsInShape) ];
1109           Объявляет — FVector vtx3 = ShapeVertices[ BaseIdx + ((v + 1) % NumVertsInShape) ];
1111           Объявляет — FPoly NewPoly;
1112           Вызывает NewPoly.Init()
1113           Записывает в NewPoly.Base значение (FVector3f)BuilderBrush->GetActorLocation()
1115           Вызывает NewPoly.Vertices.Add( (FVector3f)vtx0 )
1116           Вызывает NewPoly.Vertices.Add( (FVector3f)vtx1 )
1117           Вызывает NewPoly.Vertices.Add( (FVector3f)vtx2 )
1118           Вызывает NewPoly.Vertices.Add( (FVector3f)vtx3 )
1120           Если ( NewPoly.Finalize( BuilderBrush, 1 ) == 0 )
1122             Вызывает BuilderBrush->Brush->Polys->Element.Add( NewPoly )
1131     Если ( bNeedCaps )
1133       Цикл — for( int32 w = 0 ; w < Windings.Num() ; ++w )
1135         Объявляет — TArray<FVector3f>* WindingVerts = &Windings[w];
1141         Объявляет — FPoly Poly;
1142         Вызывает Poly.Init()
1143         Записывает в Poly.Base значение (FVector3f)BrushShape->GetActorLocation()
1147         Цикл — for( int32 v = 0 ; v < WindingVerts->Num() ; ++v )
1149           Вызывает Poly.Vertices.Add(FVector3f((FVector)(*WindingVerts)[v] - delta - BrushShape->GetPivotOffset()))
1152         Вызывает Poly.Finalize( BuilderBrush, 1 )
1156         Объявляет — TArray<FPoly> Polygons;
1157         Вызывает Poly.Triangulate( BuilderBrush, Polygons )
1158         Вызывает FPoly::OptimizeIntoConvexPolys( BuilderBrush, Polygons )
1162         Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
1164           Объявляет — FPoly Polygon = Polygons[p];
1166           Если (Polygon.Finalize(BuilderBrush, 1) == 0)
1168             Вызывает BuilderBrush->Brush->Polys->Element.Add(Polygon)
1176         Вызывает Poly.Init()
1177         Записывает в Poly.Base значение (FVector3f)BrushShape->GetActorLocation()
1181         Объявляет — FRotator3f rot = FRotator3f( 0, AngleStep * InSegments, 0 );
1182         Если ( Axis == EAxis::X )
1184           Записывает в rot значение FRotator3f( AngleStep * InSegments, 0, 0 )
1186         Иначе
1186           Если ( Axis == EAxis::Z )
1188             Записывает в rot значение FRotator3f( 0, 0, AngleStep * InSegments )
1191         Объявляет — FRotationMatrix44f RotationMatrix( rot );
1193         Цикл — for( int32 v = 0 ; v < WindingVerts->Num() ; ++v )
1195           Вызывает Poly.Vertices.Add(RotationMatrix.TransformPosition(FVector3f((FVector)(*WindingVerts)[v] - delta - BrushShape->GetPivotOffset())))
1198         Вызывает Poly.Finalize( BuilderBrush, 1 )
1202         Вызывает Polygons.Empty()
1203         Вызывает Poly.Triangulate( BuilderBrush, Polygons )
1204         Вызывает FPoly::OptimizeIntoConvexPolys( BuilderBrush, Polygons )
1208         Цикл — for( int32 p = 0 ; p < Polygons.Num() ; ++p )
1210           Объявляет — FPoly Polygon = Polygons[p];
1211           Вызывает Polygon.Reverse()
1213           Если (Polygon.Finalize(BuilderBrush, 1) == 0)
1215             Вызывает BuilderBrush->Brush->Polys->Element.Add(Polygon)
1225 Вызывает BuilderBrush->Brush->BuildBound()
1227 Вызывает BuilderBrush->ReregisterAllComponents()
1229 Вызывает GeomMode->FinalizeSourceData()
1230 Вызывает GeomMode->GetFromSource()
1232 Вызывает GEditor->SelectNone( true, true )
1233 Вызывает GEditor->SelectActor( BuilderBrush, true, true )
1235 Если ( DoEdgesOverlap() )
1237   Вызывает RestoreBrushState()
1239 Иначе
1241   Вызывает GEditor->RedrawLevelEditingViewports(true)
1245 Вызывает GEditor->Exec(GeomMode->GetWorld(), TEXT("BRUSH ADD SELECTNEWBRUSH"))
1248 Вызывает BuilderBrush->SetIsTemporarilyHiddenInEditor(true)
1249 Вызывает GEditor->SelectActor(BuilderBrush, false, false)
```

<a id="sym-171998"></a>

## UGeomModifier_Pen::UGeomModifier_Pen

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1255 · function

```
UGeomModifier_Pen::UGeomModifier_Pen(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1255–1265

```
1256 Инициализирует — : Super(ObjectInitializer)
1258 Записывает в Description значение NSLOCTEXT("UnrealEd", "Pen", "Pen")
1259 Записывает в Tooltip значение NSLOCTEXT("UnrealEd.GeomModifier_Pen", "Tooltip", "Create new geometry by drawing the vertices directly into an orthographic viewport. Press space bar to place a vertex, and Enter to close the polygon.")
1260 Записывает в bCreateBrushShape значение false
1261 Записывает в bAutoExtrude значение true
1262 Записывает в ExtrudeDepth значение 256
1263 Записывает в bCreateConvexPolygons значение true
1264 Записывает в ToolbarIconName значение TEXT("GeometryMode.PenTool")
```

<a id="sym-171999"></a>

## UGeomModifier_Pen::SupportsCurrentSelection

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1270 · function

```
bool UGeomModifier_Pen::SupportsCurrentSelection()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1270–1273

```
1272 Возвращает true
```

<a id="sym-172000"></a>

## UGeomModifier_Pen::WasActivated

Plugins/Editor/GeometryMode/Source/GeometryMode/Private/GeometryModifiers.cpp, строка 1279 · function

```
void UGeomModifier_Pen::WasActivated()
```

Передаёт управление ShapeVertices.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1282

```
1281 Вызывает ShapeVertices.Empty()
```

