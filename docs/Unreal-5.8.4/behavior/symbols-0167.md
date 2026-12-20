# Записи 166001–167000

[По модулям](README.md) · [Предыдущий том](symbols-0166.md) · [Следующий том](symbols-0168.md)

<a id="sym-166001"></a>

## FConsoleVariablesEditorModule::FindCommandInfoByName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 46 · prototype

```
TWeakPtr<FConsoleVariablesEditorCommandInfo> FConsoleVariablesEditorModule::FindCommandInfoByName(const FString & NameToSearch,ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-0166.md#sym-165286)

Комментарий исходника

```
Find a tracked console variable by the command string with optional case sensitivity.
```

<a id="sym-166002"></a>

## FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 54 · prototype

```
TArray<TWeakPtr<FConsoleVariablesEditorCommandInfo>> FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens(const TArray<FString> & InTokens,ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-0166.md#sym-165287)

Комментарий исходника

```
Find all tracked console variables matching a specific search query with optional case sensitivity.
Individual members of InTokens will be considered "AnyOf" or "OR" searches. If SearchTerms contains any individual member it will match.
Members will be tested for a space character (" "). If a space is found, a subsearch will be run.
This subsearch will be an "AllOf" or "AND" type search in which all strings, separated by a space, must be found in the search terms.
```

<a id="sym-166003"></a>

## FConsoleVariablesEditorModule::GetPresetAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 57 · prototype

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::GetPresetAsset() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165289)

<a id="sym-166004"></a>

## FConsoleVariablesEditorModule::GetGlobalSearchAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 58 · prototype

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::GetGlobalSearchAsset() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165290)

<a id="sym-166005"></a>

## FConsoleVariablesEditorModule::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 60 · prototype

```
FReply FConsoleVariablesEditorModule::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165291)

<a id="sym-166006"></a>

## FConsoleVariablesEditorModule::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 65 · prototype

```
void FConsoleVariablesEditorModule::RebuildList(const FString InConsoleCommandToScrollTo="",bool bShouldCacheValues=true) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165292)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing variables.
@param bShouldCacheValues If true, the current list's current values will be cached and then restored when the list is rebuilt. Otherwise preset values will be used.
```

<a id="sym-166007"></a>

## FConsoleVariablesEditorModule::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 71 · prototype

```
void FConsoleVariablesEditorModule::RefreshList() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165293)

Комментарий исходника

```
Refresh filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-166008"></a>

## FConsoleVariablesEditorModule::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 73 · prototype

```
void FConsoleVariablesEditorModule::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset)
```

[Разбор связанной реализации](symbols-0166.md#sym-165294)

<a id="sym-166009"></a>

## FConsoleVariablesEditorModule::PopulateGlobalSearchAssetWithVariablesMatchingTokens

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 76 · prototype

```
bool FConsoleVariablesEditorModule::PopulateGlobalSearchAssetWithVariablesMatchingTokens(const TArray<FString> & InTokens)
```

[Разбор связанной реализации](symbols-0166.md#sym-165295)

Комментарий исходника

```
Fills Global Search Asset's Saved Commands with variables matching the specified query. Returns false if no matches were found.
```

<a id="sym-166010"></a>

## FConsoleVariablesEditorModule::SendMultiUserConsoleVariableChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 78 · prototype

```
void FConsoleVariablesEditorModule::SendMultiUserConsoleVariableChange(ERemoteCVarChangeType InChangeType,const FString & InVariableName,const FString & InValueAsString,EConsoleVariableFlags InFlags)
```

[Разбор связанной реализации](symbols-0166.md#sym-165296)

<a id="sym-166011"></a>

## FConsoleVariablesEditorModule::OnRemoteCvarChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 79 · prototype

```
void FConsoleVariablesEditorModule::OnRemoteCvarChanged(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

[Разбор связанной реализации](symbols-0166.md#sym-165297)

<a id="sym-166012"></a>

## FConsoleVariablesEditorModule::AddReferencedObjects

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 81 · prototype

```
void FConsoleVariablesEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0166.md#sym-165307)

<a id="sym-166013"></a>

## FConsoleVariablesEditorModule::GetReferencerName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 82 · prototype

```
FString FConsoleVariablesEditorModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165308)

<a id="sym-166014"></a>

## FConsoleVariablesEditorModule::OnConsoleVariableChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 84 · prototype

```
void FConsoleVariablesEditorModule::OnConsoleVariableChanged(FConsoleVariablesEditorCommandInfo & CommandInfo,IConsoleVariable * ChangedVariable)
```

[Разбор связанной реализации](symbols-0166.md#sym-165301)

<a id="sym-166015"></a>

## FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 90 · prototype

```
FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar()
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-166016"></a>

## FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 91 · prototype

```
FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar(const FScopeMultiUserReceiveCVar &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-166017"></a>

## FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::operator =

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 92 · prototype

```
FScopeMultiUserReceiveCVar & FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::operator =(const FScopeMultiUserReceiveCVar &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-166018"></a>

## FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 94 · function

```
FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::FScopeMultiUserReceiveCVar(FString InCommand,TMap<FString,int32> & InTable)
```

AST · строки 94–107

```
95 Инициализирует — : TrackedCommand(MoveTemp(InCommand)), InboundCommandTable(InTable)
98 Если (int32* Value = InboundCommandTable.Find(TrackedCommand))
100   Записывает в *Value значение *Value + 1
102 Иначе
104   Объявляет — int32& NewValue = InboundCommandTable.Add(TrackedCommand);
105   Записывает в NewValue значение 1
```

<a id="sym-166019"></a>

## FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::~FScopeMultiUserReceiveCVar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 109 · function

```
FConsoleVariablesEditorModule::FScopeMultiUserReceiveCVar::~FScopeMultiUserReceiveCVar()
```

AST · строки 109–119

```
111 Если (int32* Value = InboundCommandTable.Find(TrackedCommand))
113   Записывает в *Value значение *Value - 1
114   Если (*Value == 0)
116     Вызывает InboundCommandTable.Remove(TrackedCommand)
```

<a id="sym-166020"></a>

## FConsoleVariablesEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 125 · prototype

```
void FConsoleVariablesEditorModule::OnFEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0166.md#sym-165298)

<a id="sym-166021"></a>

## FConsoleVariablesEditorModule::RegisterMenuItem

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 127 · prototype

```
void FConsoleVariablesEditorModule::RegisterMenuItem()
```

[Разбор связанной реализации](symbols-0166.md#sym-165299)

<a id="sym-166022"></a>

## FConsoleVariablesEditorModule::RegisterProjectSettings

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 128 · prototype

```
void FConsoleVariablesEditorModule::RegisterProjectSettings() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165300)

<a id="sym-166023"></a>

## FConsoleVariablesEditorModule::OnConsoleObjectUnregistered

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 129 · prototype

```
void FConsoleVariablesEditorModule::OnConsoleObjectUnregistered(const TCHAR * InName,IConsoleObject * InConsoleObject)
```

[Разбор связанной реализации](symbols-0166.md#sym-165302)

<a id="sym-166024"></a>

## FConsoleVariablesEditorModule::AllocateTransientPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 131 · prototype

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::AllocateTransientPreset(const FName DesiredName) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165303)

<a id="sym-166025"></a>

## FConsoleVariablesEditorModule::CreateEditingPresets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 132 · prototype

```
void FConsoleVariablesEditorModule::CreateEditingPresets()
```

[Разбор связанной реализации](symbols-0166.md#sym-165304)

<a id="sym-166026"></a>

## FConsoleVariablesEditorModule::SpawnMainPanelTab

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 134 · prototype

```
TSharedRef<SDockTab> FConsoleVariablesEditorModule::SpawnMainPanelTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0166.md#sym-165305)

<a id="sym-166027"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 136 · prototype

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesEditor()
```

[Разбор связанной реализации](symbols-0166.md#sym-165306)

<a id="sym-166028"></a>

## UConsoleVariablesEditorProjectSettings::UConsoleVariablesEditorProjectSettings

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorProjectSettings.h, строка 41 · function

```
UConsoleVariablesEditorProjectSettings::UConsoleVariablesEditorProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–47

```
43 Записывает в UncheckedRowDisplayType значение EConsoleVariablesEditorRowDisplayType::ShowCurrentValue
44 Записывает в PresetImportMode значение EConsoleVariablesEditorPresetImportMode::AddToExisting
46 Записывает в bAddAllChangedConsoleVariablesToCurrentPreset значение true
```

<a id="sym-166029"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 23 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::Construct(const FArguments & InArgs)
```

AST · строки 23–170

```
26 Записывает в bHideOnFocusLost значение InArgs._HideOnFocusLost
27 Записывает в bCommitOnFocusLost значение InArgs._CommitOnFocusLost
28 Записывает в bClearOnCommit значение InArgs._ClearOnCommit
29 Записывает в IsEnabledAttribute значение InArgs._IsEnabled
30 Записывает в Font значение InArgs._Font
31 Записывает в HintText значение InArgs._HintText
32 Записывает в TextAttribute значение InArgs._Text
33 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
34 Записывает в OnTextChanged значение InArgs._OnTextChanged
36 Операция — ChildSlot [ SAssignNew( SuggestionBox, SMenuAnchor ) .Method(GIsEditor ? EPopupMethod::CreateNewWindow : EPopupMethod::UseCurrentWindow) .Placement( MenuPlacement_BelowAnchor ) [ SAssignNew(InputText, SEditableTextBox) .IsEnabled(IsEnabledAttribute) .Text(TextAttribute) .ToolTipText_Lambda([this]() { const FString SanitizedCommand = GetSanitizedCommand(InputText->GetText().ToString()); FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get(); const TWeakPtr<FConsoleVariablesEditorCommandInfo> MatchingCommand = ConsoleVariablesEditorModule.FindCommandInfoByName(SanitizedCommand); if (MatchingCommand.IsValid()) { return FText::FromString(MatchingCommand.Pin()->GetHelpText()); } return FText(); }) .Font(Font.HasValidFont() ? Font : FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Log.Normal").Font) .HintText(!HintText.IsEmpty() ? HintText : LOCTEXT("ConsoleCommandExecutorHintText", "Enter Console Command")) .OnTextChanged(this, &SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged) .OnKeyCharHandler(this, &SConsoleVariablesEditorCustomConsoleInputBox::OnKeyCharHandler) .OnKeyDownHandler(this, &SConsoleVariablesEditorCustomConsoleInputBox::OnKeyDownHandler) .OnTextCommitted_Lambda([this] (const FText& InText, const ETextCommit::Type CommitType) { // Hide widget when focus is lost if (CommitType == ETextCommit::OnUserMovedFocus) { // If the newly focused widget is the suggestion list, we want the suggestion list to handle what's next if (FSlateApplication::Get().GetUserFocusedWidget(0) != SuggestionListView && FSlateApplication::Get().GetUserFocusedWidget(0) != InputText) { SuggestionBox->SetIsOpen(false); if (bCommitOnFocusLost) { CommitInput(); } if (bHideOnFocusLost) { SetVisibility(EVisibility::Collapsed); } } } }) .ClearKeyboardFocusOnCommit(false) ] .MenuContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding( FMargin(2) ) [ SNew(SBox) .HeightOverride(250) // avoids flickering, ideally this would be adaptive to the content without flickering .MinDesiredWidth(300) .MaxDesiredWidth_Lambda([this] () { // Limit the width of the suggestions list to the work area that this widget currently resides on const FSlateRect WidgetRect( GetCachedGeometry().GetAbsolutePosition(), GetCachedGeometry().GetAbsolutePosition() + GetCachedGeometry().GetAbsoluteSize()); const FSlateRect WidgetWorkArea = FSlateApplication::Get().GetWorkArea(WidgetRect); return FMath::Max(300.0f, WidgetWorkArea.GetSize().X - 12.0f); }) [ SAssignNew(SuggestionListView, SListView< TSharedPtr<FString> >) .ListItemsSource(&Suggestions.SuggestionsList) .SelectionMode( ESelectionMode::Single ) // Ideally the mouse over would not highlight while keyboard controls the UI .OnGenerateRow_Lambda([this] (TSharedPtr<FString> Text, const TSharedRef<STableViewBase>& OwnerTable) { check(Text.IsValid()); const FString SanitizedText = GetSanitizedCommand(*Text); const FText DisplayText = FText::FromString(SanitizedText); FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get(); TSharedPtr<IToolTip> ToolTip; if (const TWeakPtr<FConsoleVariablesEditorCommandInfo> MatchingCommand = ConsoleVariablesEditorModule.FindCommandInfoByName(SanitizedText); MatchingCommand.IsValid()) { ToolTip = SConsoleVariablesEditorTooltipWidget::MakeTooltip( SanitizedText, MatchingCommand.Pin()->GetHelpText()); } return SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(STextBlock) .Text(DisplayText) .TextStyle(FAppStyle::Get(), "Log.Normal") .HighlightText(Suggestions.SuggestionsHighlight) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTip(ToolTip.IsValid() ? ToolTip : nullptr) ]; }) .OnSelectionChanged_Lambda([this] (TSharedPtr<FString> NewValue, ESelectInfo::Type SelectInfo) { if(bIgnoreUIUpdate) { return; } Suggestions.SelectedSuggestion = Suggestions.SuggestionsList.IndexOfByPredicate([&NewValue](const TSharedPtr<FString>& InSuggestion) { return InSuggestion == NewValue; }); MarkActiveSuggestion(); // Just close the suggestion box and add the marked suggestion to the list and close up if( SelectInfo == ESelectInfo::OnMouseClick ) { CommitInput(); if (bHideOnFocusLost) { SetVisibility(EVisibility::Collapsed); } } }) ] ] ) ]
```

<a id="sym-166030"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 46 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0102()
```

Лямбда AST · строки 46–57

```
45 Захват лямбды — [this]
47 Объявляет — const FString SanitizedCommand = GetSanitizedCommand(InputText->GetText().ToString());
49 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
50 Объявляет — const TWeakPtr<FConsoleVariablesEditorCommandInfo> MatchingCommand = ConsoleVariablesEditorModule.FindCommandInfoByName(SanitizedCommand);
51 Если (MatchingCommand.IsValid())
53   Возвращает FText::FromString(MatchingCommand.Pin()->GetHelpText())
56 Возвращает FText()
```

<a id="sym-166031"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 64 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0202(const FText& InText, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 64–85

```
63 Захват лямбды — [this]
66 Если (CommitType == ETextCommit::OnUserMovedFocus)
69   Если (FSlateApplication::Get().GetUserFocusedWidget(0) != SuggestionListView && FSlateApplication::Get().GetUserFocusedWidget(0) != InputText)
72     Вызывает SuggestionBox->SetIsOpen(false)
74     Если (bCommitOnFocusLost)
76       Вызывает CommitInput()
79     Если (bHideOnFocusLost)
81       Вызывает SetVisibility(EVisibility::Collapsed)
```

<a id="sym-166032"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 99 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0302()
```

Лямбда AST · строки 99–106

```
98 Захват лямбды — [this]
101 Объявляет — const FSlateRect WidgetRect( GetCachedGeometry().GetAbsolutePosition(), GetCachedGeometry().GetAbsolutePosition() + GetCachedGeometry().GetAbsoluteSize());
104 Объявляет — const FSlateRect WidgetWorkArea = FSlateApplication::Get().GetWorkArea(WidgetRect);
105 Возвращает FMath::Max(300.0f, WidgetWorkArea.GetSize().X - 12.0f)
```

<a id="sym-166033"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 112 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0402(TSharedPtr<FString> Text, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 112–140

```
111 Захват лямбды — [this]
113 Вызывает check(Text.IsValid())
115 Объявляет — const FString SanitizedText = GetSanitizedCommand(*Text);
116 Объявляет — const FText DisplayText = FText::FromString(SanitizedText);
118 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
120 Объявляет — TSharedPtr<IToolTip> ToolTip;
122 Если (const TWeakPtr<FConsoleVariablesEditorCommandInfo> MatchingCommand = ConsoleVariablesEditorModule.FindCommandInfoByName(SanitizedText); MatchingCommand.IsValid())
125   Записывает в ToolTip значение SConsoleVariablesEditorTooltipWidget::MakeTooltip( SanitizedText, MatchingCommand.Pin()->GetHelpText())
130 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(STextBlock) .Text(DisplayText) .TextStyle(FAppStyle::Get(), "Log.Normal") .HighlightText(Suggestions.SuggestionsHighlight) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTip(ToolTip.IsValid() ? ToolTip : nullptr) ]
```

<a id="sym-166034"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 142 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0502(TSharedPtr<FString> NewValue, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 142–165

```
141 Захват лямбды — [this]
143 Если (bIgnoreUIUpdate)
145   Завершает вызов без значения
148 Записывает в Suggestions.SelectedSuggestion значение Suggestions.SuggestionsList.IndexOfByPredicate([&NewValue](const TSharedPtr<FString>& InSuggestion) { return InSuggestion == NewValue; })
153 Вызывает MarkActiveSuggestion()
156 Если ( SelectInfo == ESelectInfo::OnMouseClick )
158   Вызывает CommitInput()
160   Если (bHideOnFocusLost)
162     Вызывает SetVisibility(EVisibility::Collapsed)
```

<a id="sym-166035"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0502::__anon779af7df0602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 149 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::Construct::__anon779af7df0502::__anon779af7df0602(const TSharedPtr<FString>& InSuggestion)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [&NewValue]
150 Возвращает InSuggestion == NewValue
```

<a id="sym-166036"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::~SConsoleVariablesEditorCustomConsoleInputBox

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 172 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::~SConsoleVariablesEditorCustomConsoleInputBox()
```

AST · строки 172–177

```
174 Вызывает InputText.Reset()
175 Вызывает SuggestionBox.Reset()
176 Вызывает SuggestionListView.Reset()
```

<a id="sym-166037"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnPreviewKeyDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 179 · function

```
FReply SConsoleVariablesEditorCustomConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 179–242

```
181 Если (SuggestionBox->IsOpen())
183   Если (KeyEvent.GetKey() == EKeys::Up || KeyEvent.GetKey() == EKeys::Down)
185     Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.GetKey() == EKeys::Up ? -1 : +1)
186     Вызывает MarkActiveSuggestion()
188     Возвращает FReply::Handled()
190   Иначе
190     Если (KeyEvent.GetKey() == EKeys::Tab)
192       Если (Suggestions.HasSuggestions())
194         Если (Suggestions.HasSelectedSuggestion())
196           Вызывает Suggestions.StepSelectedSuggestion(KeyEvent.IsShiftDown() ? -1 : +1)
198         Иначе
200           Записывает в Suggestions.SelectedSuggestion значение 0
202         Вызывает MarkActiveSuggestion()
205       Возвращает FReply::Handled()
207     Иначе
207       Если (KeyEvent.GetKey() == EKeys::Escape)
209         Вызывает SuggestionBox->SetIsOpen(false)
210         Возвращает FReply::Handled()
213 Иначе
215   Если (KeyEvent.GetKey() == EKeys::Up)
218     Объявляет — const bool bShowHistory = InputText->GetText().IsEmpty() || KeyEvent.IsControlDown();
219     Если (bShowHistory)
221       Объявляет — TArray<FString> History;
222       Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT(""), History)
224       Вызывает SetSuggestions(History, FText::GetEmpty())
226       Если (Suggestions.HasSuggestions())
228         Вызывает Suggestions.StepSelectedSuggestion(-1)
229         Вызывает MarkActiveSuggestion()
234     Если (bShowHistory)
236       Возвращает FReply::Handled()
241 Возвращает FReply::Unhandled()
```

<a id="sym-166038"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::TakeKeyboardFocus

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 244 · function

```
bool SConsoleVariablesEditorCustomConsoleInputBox::TakeKeyboardFocus() const
```

AST · строки 244–249

```
246 Вызывает check(InputText.IsValid())
248 Возвращает FSlateApplication::Get().SetKeyboardFocus(InputText.ToSharedRef())
```

<a id="sym-166039"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 251 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged(const FText & InText)
```

AST · строки 251–303

```
253 Если (bIgnoreUIUpdate)
255   Завершает вызов без значения
258 Объявляет — const FString& InputTextStr = InText.ToString();
259 Если (!InputTextStr.IsEmpty())
261   Объявляет — TArray<FString> AutoCompleteList;
263   Объявляет — auto OnConsoleVariable = [&AutoCompleteList](const TCHAR *Name, IConsoleObject* CVar) { if (CVar->IsEnabled()) { AutoCompleteList.Add(Name); } };
271   Вызывает IConsoleManager::Get().ForEachConsoleObjectThatContains(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), *InputTextStr)
273   Вызывает AutoCompleteList.Sort([InputTextStr](const FString& A, const FString& B) { if (A.StartsWith(InputTextStr)) { if (!B.StartsWith(InputTextStr)) { return true; } } else { if (B.StartsWith(InputTextStr)) { return false; } } return A < B; })
295   Вызывает SetSuggestions(AutoCompleteList, InText)
297 Иначе
299   Вызывает ClearSuggestions()
302 Вызывает OnTextChanged.ExecuteIfBound(InText)
```

<a id="sym-166040"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged::__anon779af7df0702

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 264 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged::__anon779af7df0702(const TCHAR *Name, IConsoleObject* CVar)
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [&AutoCompleteList]
265 Если (CVar->IsEnabled())
267   Вызывает AutoCompleteList.Add(Name)
```

<a id="sym-166041"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged::__anon779af7df0802

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 274 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged::__anon779af7df0802(const FString& A, const FString& B)
```

Лямбда AST · строки 274–292

```
273 Захват лямбды — [InputTextStr]
275 Если (A.StartsWith(InputTextStr))
277   Если (!B.StartsWith(InputTextStr))
279     Возвращает true
282 Иначе
284   Если (B.StartsWith(InputTextStr))
286     Возвращает false
290 Возвращает A < B
```

<a id="sym-166042"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnKeyCharHandler

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 305 · function

```
FReply SConsoleVariablesEditorCustomConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

AST · строки 305–320

```
308 Если (InCharacterEvent.GetCharacter() == '\t')
310   Возвращает FReply::Handled()
313 Если (InCharacterEvent.GetModifierKeys().AnyModifiersDown() && InCharacterEvent.GetCharacter() == ' ')
316   Возвращает FReply::Handled()
319 Возвращает FReply::Unhandled()
```

<a id="sym-166043"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnKeyDownHandler

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 322 · function

```
FReply SConsoleVariablesEditorCustomConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & KeyPressed)
```

AST · строки 322–330

```
324 Если (KeyPressed.GetKey().GetFName() == TEXT("Enter"))
326   Вызывает CommitInput()
329 Возвращает FReply::Unhandled()
```

<a id="sym-166044"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::SetSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 332 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::SetSuggestions(TArray<FString> & Elements,FText Highlight)
```

AST · строки 332–371

```
334 Объявляет — FString SelectionText;
335 Если (Suggestions.HasSelectedSuggestion())
337   Записывает в SelectionText значение *Suggestions.GetSelectedSuggestion()
340 Вызывает Suggestions.Reset()
341 Записывает в Suggestions.SuggestionsHighlight значение Highlight
343 Цикл — for(int32 i = 0; i < Elements.Num(); ++i)
345   Вызывает Suggestions.SuggestionsList.Add(MakeShared<FString>(Elements[i]))
347   Если (Elements[i] == SelectionText)
349     Записывает в Suggestions.SelectedSuggestion значение i
352 Вызывает SuggestionListView->RequestListRefresh()
354 Если (Suggestions.HasSuggestions())
357   Вызывает SuggestionBox->SetIsOpen(true, false)
358   Если (Suggestions.HasSelectedSuggestion())
360     Вызывает SuggestionListView->RequestScrollIntoView(Suggestions.GetSelectedSuggestion())
362   Иначе
364     Вызывает SuggestionListView->ScrollToTop()
367 Иначе
369   Вызывает SuggestionBox->SetIsOpen(false)
```

<a id="sym-166045"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::MarkActiveSuggestion

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 373 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::MarkActiveSuggestion()
```

AST · строки 373–403

```
375 Записывает в bIgnoreUIUpdate значение true
376 Если (Suggestions.HasSelectedSuggestion())
378   Объявляет — TSharedPtr<FString> SelectedSuggestion = Suggestions.GetSelectedSuggestion();
380   Вызывает SuggestionListView->SetSelection(SelectedSuggestion)
381   Вызывает SuggestionListView->RequestScrollIntoView(SelectedSuggestion)
383   Объявляет — const FText SelectedText = FText::FromString(*SelectedSuggestion);
384   Вызывает OnTextChanged.ExecuteIfBound(SelectedText)
386   Если (!TextAttribute.IsBound())
389     Вызывает InputText->SetText(SelectedText)
391   Иначе
395     Вызывает TakeKeyboardFocus()
398 Иначе
400   Вызывает SuggestionListView->ClearSelection()
402 Записывает в bIgnoreUIUpdate значение false
```

<a id="sym-166046"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::ClearSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 405 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::ClearSuggestions()
```

AST · строки 405–409

```
407 Вызывает SuggestionBox->SetIsOpen(false)
408 Вызывает Suggestions.Reset()
```

<a id="sym-166047"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::CommitInput

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 411 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::CommitInput()
```

AST · строки 411–434

```
413 Объявляет — const FText CommittedText = InputText->GetText();
414 Записывает в bIgnoreUIUpdate значение true
416 Если (bClearOnCommit)
418   Вызывает OnTextChanged.ExecuteIfBound(FText::GetEmpty())
420   Если (!TextAttribute.IsBound())
422     Вызывает InputText->SetText(FText::GetEmpty())
425 Иначе
427   Вызывает OnTextChanged.ExecuteIfBound(CommittedText)
430 Вызывает OnTextCommitted.ExecuteIfBound(CommittedText)
432 Вызывает SuggestionBox->SetIsOpen( false )
433 Записывает в bIgnoreUIUpdate значение false
```

<a id="sym-166048"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::GetSanitizedCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.cpp, строка 436 · function

```
FString SConsoleVariablesEditorCustomConsoleInputBox::GetSanitizedCommand(const FString & InCommand) const
```

AST · строки 436–444

```
438 Объявляет — FString SanitizedText = InCommand;
439 Вызывает SanitizedText.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
440 Вызывает SanitizedText.ReplaceInline(TEXT("\r"), TEXT(" "), ESearchCase::CaseSensitive)
441 Вызывает SanitizedText.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive)
443 Возвращает SanitizedText
```

<a id="sym-166049"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::DECLARE_DELEGATE_OneParam

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 16 · prototype

```
SConsoleVariablesEditorCustomConsoleInputBox::DECLARE_DELEGATE_OneParam(FOnTextCommitted,const FText &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextCommitted,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-166050"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::DECLARE_DELEGATE_OneParam

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 17 · prototype

```
SConsoleVariablesEditorCustomConsoleInputBox::DECLARE_DELEGATE_OneParam(FOnTextChanged,const FText &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextChanged,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-166051"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 19 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::SLATE_BEGIN_ARGS(SConsoleVariablesEditorCustomConsoleInputBox)
```

AST · строки 19–21

```
20 Инициализирует — : _CommitOnFocusLost(false)
21 Пустое тело функции.
```

<a id="sym-166052"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::FSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 53 · function

```
SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::FSuggestions()
```

AST · строки 53–56

```
54 Инициализирует — : SelectedSuggestion(INDEX_NONE)
55 Пустое тело функции.
```

<a id="sym-166053"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::Reset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 58 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::Reset()
```

AST · строки 58–63

```
60 Записывает в SelectedSuggestion значение INDEX_NONE
61 Вызывает SuggestionsList.Reset()
62 Записывает в SuggestionsHighlight значение FText::GetEmpty()
```

<a id="sym-166054"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::HasSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 65 · function

```
bool SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::HasSuggestions() const
```

AST · строки 65–68

```
67 Возвращает SuggestionsList.Num() > 0
```

<a id="sym-166055"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::HasSelectedSuggestion

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 70 · function

```
bool SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::HasSelectedSuggestion() const
```

Возвращает результат SuggestionsList.IsValidIndex с аргументами SelectedSuggestion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion)
```

<a id="sym-166056"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::StepSelectedSuggestion

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 75 · function

```
void SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::StepSelectedSuggestion(const int32 Step)
```

AST · строки 75–86

```
77 Обновляет SelectedSuggestion операцией += с Step
78 Если (SelectedSuggestion < 0)
80   Записывает в SelectedSuggestion значение SuggestionsList.Num() - 1
82 Иначе
82   Если (SelectedSuggestion >= SuggestionsList.Num())
84     Записывает в SelectedSuggestion значение 0
```

<a id="sym-166057"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::GetSelectedSuggestion

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 88 · function

```
TSharedPtr<FString> SConsoleVariablesEditorCustomConsoleInputBox::FSuggestions::GetSelectedSuggestion() const
```

AST · строки 88–91

```
90 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion) ? SuggestionsList[SelectedSuggestion] : nullptr
```

<a id="sym-166058"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 103 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0167.md#sym-166029)

<a id="sym-166059"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::~SConsoleVariablesEditorCustomConsoleInputBox

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 105 · prototype

```
UE_API SConsoleVariablesEditorCustomConsoleInputBox::~SConsoleVariablesEditorCustomConsoleInputBox()
```

[Разбор связанной реализации](symbols-0167.md#sym-166036)

<a id="sym-166060"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnPreviewKeyDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 108 · prototype

```
UE_API FReply SConsoleVariablesEditorCustomConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166037)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-166061"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::TakeKeyboardFocus

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 111 · prototype

```
UE_API bool SConsoleVariablesEditorCustomConsoleInputBox::TakeKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166038)

<a id="sym-166062"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 113 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::OnInputTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0167.md#sym-166039)

<a id="sym-166063"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnKeyCharHandler

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 115 · prototype

```
UE_API FReply SConsoleVariablesEditorCustomConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166042)

<a id="sym-166064"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::OnKeyDownHandler

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 117 · prototype

```
UE_API FReply SConsoleVariablesEditorCustomConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & KeyPressed)
```

[Разбор связанной реализации](symbols-0167.md#sym-166043)

<a id="sym-166065"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::SetSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 119 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::SetSuggestions(TArray<FString> & Elements,FText Highlight)
```

[Разбор связанной реализации](symbols-0167.md#sym-166044)

<a id="sym-166066"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::MarkActiveSuggestion

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 121 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-0167.md#sym-166045)

<a id="sym-166067"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::ClearSuggestions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 123 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::ClearSuggestions()
```

[Разбор связанной реализации](symbols-0167.md#sym-166046)

<a id="sym-166068"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::CommitInput

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 125 · prototype

```
UE_API void SConsoleVariablesEditorCustomConsoleInputBox::CommitInput()
```

[Разбор связанной реализации](symbols-0167.md#sym-166047)

<a id="sym-166069"></a>

## SConsoleVariablesEditorCustomConsoleInputBox::GetSanitizedCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/Views/Widgets/SConsoleVariablesEditorCustomConsoleInputBox.h, строка 128 · prototype

```
UE_API FString SConsoleVariablesEditorCustomConsoleInputBox::GetSanitizedCommand(const FString & InCommand) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166048)

<a id="sym-166070"></a>

## UConsoleVariablesAsset::SetVariableCollectionDescription

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 11 · function

```
void UConsoleVariablesAsset::SetVariableCollectionDescription(const FString & InVariableCollectionDescription)
```

Выполняет присваивание VariableCollectionDescription из InVariableCollectionDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в VariableCollectionDescription значение InVariableCollectionDescription
```

<a id="sym-166071"></a>

## UConsoleVariablesAsset::GetSavedCommandsAsStringArray

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 16 · function

```
TArray<FString> UConsoleVariablesAsset::GetSavedCommandsAsStringArray(bool bOnlyIncludeChecked) const
```

AST · строки 16–35

```
18 Объявляет — TArray<FString> ReturnValue;
21 Объявляет — TArray<FConsoleVariablesEditorAssetSaveData> SavedCommandsLocal = SavedCommands;
22 Цикл — for (int32 CommandIndex = 0; CommandIndex < SavedCommandsLocal.Num(); CommandIndex++)
24   Объявляет — const FConsoleVariablesEditorAssetSaveData& Command = SavedCommandsLocal[CommandIndex];
26   Если (bOnlyIncludeChecked && Command.CheckedState != ECheckBoxState::Checked)
28     Переходит к следующей итерации — continue;
31   Вызывает ReturnValue.Add(FString::Printf(TEXT("%s %s"), *Command.CommandName, *Command.CommandValueAsString))
34 Возвращает ReturnValue
```

<a id="sym-166072"></a>

## UConsoleVariablesAsset::GetSavedCommandsAsCommaSeparatedString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 37 · function

```
FString UConsoleVariablesAsset::GetSavedCommandsAsCommaSeparatedString(bool bOnlyIncludeChecked) const
```

AST · строки 37–40

```
39 Возвращает FString::Join(GetSavedCommandsAsStringArray(bOnlyIncludeChecked), TEXT(","))
```

<a id="sym-166073"></a>

## UConsoleVariablesAsset::GetConsoleVariablesForTrack

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 42 · function

```
void UConsoleVariablesAsset::GetConsoleVariablesForTrack(bool bOnlyIncludeChecked,TArray<TTuple<FString,FString>> & OutVariables)
```

AST · строки 42–53

```
44 Перебор — for (const FConsoleVariablesEditorAssetSaveData& Command : SavedCommands)
46   Если (bOnlyIncludeChecked && Command.CheckedState != ECheckBoxState::Checked)
48     Переходит к следующей итерации — continue;
51   Вызывает OutVariables.Add(MakeTuple(Command.CommandName, Command.CommandValueAsString))
```

<a id="sym-166074"></a>

## UConsoleVariablesAsset::IsConsoleVariableEnabled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 55 · function

```
bool UConsoleVariablesAsset::IsConsoleVariableEnabled(const FString & ConsoleVariableName)
```

AST · строки 55–66

```
57 Перебор — for (const FConsoleVariablesEditorAssetSaveData& Command : SavedCommands)
59   Если (Command.CommandName == ConsoleVariableName)
61     Возвращает Command.CheckedState == ECheckBoxState::Checked
65 Возвращает false
```

<a id="sym-166075"></a>

## UConsoleVariablesAsset::ExecuteSavedCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 68 · function

```
void UConsoleVariablesAsset::ExecuteSavedCommands(UObject * WorldContextObject,bool bOnlyIncludeChecked) const
```

AST · строки 68–83

```
70 Если (const TObjectPtr<UWorld> World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
72   Объявляет — TArray<FString> Commands = GetSavedCommandsAsStringArray(bOnlyIncludeChecked);
74   Перебор — for (const FString& Command : Commands)
76     Вызывает GEngine->Exec(World, *Command)
79 Иначе
81   Вызывает UE_LOGF(LogConsoleVariablesEditorRuntime, Error, "%s: Could not get world from WorldContextObject", __FUNCTION__)
```

<a id="sym-166076"></a>

## UConsoleVariablesAsset::ReplaceSavedCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 85 · function

```
void UConsoleVariablesAsset::ReplaceSavedCommands(const TArray<FConsoleVariablesEditorAssetSaveData> & Replacement)
```

Выполняет присваивание SavedCommands из Replacement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в SavedCommands значение Replacement
```

<a id="sym-166077"></a>

## UConsoleVariablesAsset::FindSavedDataByCommandString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 90 · function

```
bool UConsoleVariablesAsset::FindSavedDataByCommandString(const FString & InCommandString,FConsoleVariablesEditorAssetSaveData & OutValue,const ESearchCase::Type SearchCase) const
```

AST · строки 90–107

```
93 Если (!SavedCommands.IsEmpty())
95   Объявляет — const FStringView InCommandTrimmed = FStringView(InCommandString).TrimStartAndEnd();
96   Перебор — for (const FConsoleVariablesEditorAssetSaveData& Command : SavedCommands)
98     Если (FStringView(Command.CommandName).TrimStartAndEnd().Equals(InCommandTrimmed, SearchCase))
100       Записывает в OutValue значение Command
101       Возвращает true
106 Возвращает false
```

<a id="sym-166078"></a>

## UConsoleVariablesAsset::AddOrSetConsoleObjectSavedData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 109 · function

```
void UConsoleVariablesAsset::AddOrSetConsoleObjectSavedData(const FConsoleVariablesEditorAssetSaveData & InData)
```

AST · строки 109–122

```
111 Вызывает RemoveConsoleVariable(InData.CommandName)
112 Вызывает SavedCommands.Add(InData)
115 Объявляет — TArray<FConsoleVariablesEditorAssetSaveData> SavedCommandsLocal = SavedCommands;
116 Цикл — for (int32 CommandIndex = 0; CommandIndex < SavedCommandsLocal.Num(); CommandIndex++)
118   Объявляет — FConsoleVariablesEditorAssetSaveData& SavedCommand = SavedCommandsLocal[CommandIndex];
119   Вызывает UE_LOGF(LogConsoleVariablesEditorRuntime, VeryVerbose, "%s: Command named '%ls' at Index %i", __FUNCTION__, *SavedCommand.CommandName, CommandIndex)
```

<a id="sym-166079"></a>

## UConsoleVariablesAsset::RemoveConsoleVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 124 · function

```
bool UConsoleVariablesAsset::RemoveConsoleVariable(const FString & InCommandString)
```

AST · строки 124–140

```
126 Объявляет — FConsoleVariablesEditorAssetSaveData ExistingData;
127 Объявляет — int32 RemoveCount = 0;
128 Цикл с условием — while (FindSavedDataByCommandString(InCommandString, ExistingData, ESearchCase::IgnoreCase))
130   Вызывает UE_LOGF(LogConsoleVariablesEditorRuntime, VeryVerbose, "%s: Removing %ls from editable asset", __FUNCTION__, *InCommandString)
133   Если (SavedCommands.Remove(ExistingData) > 0)
135     Операция — RemoveCount++
139 Возвращает RemoveCount > 0
```

<a id="sym-166080"></a>

## UConsoleVariablesAsset::CopyFrom

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 142 · function

```
void UConsoleVariablesAsset::CopyFrom(const UConsoleVariablesAsset * InAssetToCopy)
```

AST · строки 142–146

```
144 Записывает в VariableCollectionDescription значение InAssetToCopy->GetVariableCollectionDescription()
145 Записывает в SavedCommands значение InAssetToCopy->GetSavedCommands()
```

<a id="sym-166081"></a>

## UConsoleVariablesAsset::AddFrom

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 148 · function

```
void UConsoleVariablesAsset::AddFrom(const UConsoleVariablesAsset * InAssetToCopy)
```

AST · строки 148–169

```
150 Перебор — for (const FConsoleVariablesEditorAssetSaveData& NewCommand : InAssetToCopy->GetSavedCommands())
152   Объявляет — FConsoleVariablesEditorAssetSaveData* ExistingCommand = SavedCommands.FindByPredicate( [NewCommand](const FConsoleVariablesEditorAssetSaveData& ExistingCommand) { return ExistingCommand.CommandName.Compare(NewCommand.CommandName) == 0; } );
159   Если (ExistingCommand)
161     Записывает в ExistingCommand->CommandValueAsString значение NewCommand.CommandValueAsString
162     Записывает в ExistingCommand->CheckedState значение ECheckBoxState::Checked
164   Иначе
166     Вызывает SavedCommands.Add(NewCommand)
```

<a id="sym-166082"></a>

## UConsoleVariablesAsset::AddFrom::__anon3e9a39bb0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesAsset.cpp, строка 154 · function

```
UConsoleVariablesAsset::AddFrom::__anon3e9a39bb0102(const FConsoleVariablesEditorAssetSaveData& ExistingCommand)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [NewCommand]
155 Возвращает ExistingCommand.CommandName.Compare(NewCommand.CommandName) == 0
```

<a id="sym-166083"></a>

## FConsoleVariablesEditorRuntimeModule::FConsoleVariablesEditorRuntimeModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesEditorRuntimeModule.cpp, строка 7 · function

```
FConsoleVariablesEditorRuntimeModule::FConsoleVariablesEditorRuntimeModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-166084"></a>

## FConsoleVariablesEditorRuntimeModule::FConsoleVariablesEditorRuntimeModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Private/ConsoleVariablesEditorRuntimeModule.h, строка 12 · prototype

```
FConsoleVariablesEditorRuntimeModule::FConsoleVariablesEditorRuntimeModule()
```

[Разбор связанной реализации](symbols-0167.md#sym-166083)

<a id="sym-166085"></a>

## FConsoleVariablesEditorAssetSaveData::operator ==

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 19 · function

```
bool FConsoleVariablesEditorAssetSaveData::operator ==(const FConsoleVariablesEditorAssetSaveData & Comparator) const
```

Возвращает результат CommandName.Equals с аргументами Comparator.CommandName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CommandName.Equals(Comparator.CommandName)
```

<a id="sym-166086"></a>

## UConsoleVariablesAsset::SetVariableCollectionDescription

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 44 · prototype

```
UE_API void UConsoleVariablesAsset::SetVariableCollectionDescription(const FString & InVariableCollectionDescription)
```

[Разбор связанной реализации](symbols-0167.md#sym-166070)

Комментарий исходника

```
Sets a description for this variable collection.
```

<a id="sym-166087"></a>

## UConsoleVariablesAsset::GetVariableCollectionDescription

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 47 · function

```
FString UConsoleVariablesAsset::GetVariableCollectionDescription() const
```

AST · строки 47–50

```
49 Возвращает VariableCollectionDescription
```

<a id="sym-166088"></a>

## UConsoleVariablesAsset::GetSavedCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 54 · function

```
const TArray<FConsoleVariablesEditorAssetSaveData> & UConsoleVariablesAsset::GetSavedCommands() const
```

Границы Ctags · строки 54–57

```
56 Возвращает SavedCommands
```

<a id="sym-166089"></a>

## UConsoleVariablesAsset::GetSavedCommandsAsStringArray

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 63 · prototype

```
UE_API TArray<FString> UConsoleVariablesAsset::GetSavedCommandsAsStringArray(bool bOnlyIncludeChecked=false) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166071)

Комментарий исходника

```
Returns the saved list of console variables as an array of FString.
@param bOnlyIncludeChecked If true, only commands and variables with a Checked checkstate in the Console Variables Editor UI will be included. Otherwise, all will be included.
```

<a id="sym-166090"></a>

## UConsoleVariablesAsset::GetSavedCommandsAsCommaSeparatedString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 69 · prototype

```
UE_API FString UConsoleVariablesAsset::GetSavedCommandsAsCommaSeparatedString(bool bOnlyIncludeChecked=false) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166072)

Комментарий исходника

```
Returns the saved list of console variables as a concatenated comma-separated string. Useful for passing commands and variables to a command line.
@param bOnlyIncludeChecked If true, only commands and variables with a Checked checkstate in the Console Variables Editor UI will be included. Otherwise, all will be included.
```

<a id="sym-166091"></a>

## UConsoleVariablesAsset::ExecuteSavedCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 75 · prototype

```
UE_API void UConsoleVariablesAsset::ExecuteSavedCommands(UObject * WorldContextObject,bool bOnlyIncludeChecked=false) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166075)

Комментарий исходника

```
Executes all saved commands in this asset, optionally only including those with a Checked checkstate in the UI.
@param bOnlyIncludeChecked If true, only commands and variables with a Checked checkstate in the Console Variables Editor UI will be included. Otherwise, all will be included.
```

<a id="sym-166092"></a>

## UConsoleVariablesAsset::ReplaceSavedCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 79 · prototype

```
UE_API void UConsoleVariablesAsset::ReplaceSavedCommands(const TArray<FConsoleVariablesEditorAssetSaveData> & Replacement)
```

[Разбор связанной реализации](symbols-0167.md#sym-166076)

Комментарий исходника

```
Completely replaces the saved data with new saved data
```

<a id="sym-166093"></a>

## UConsoleVariablesAsset::GetSavedCommandsCount

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 83 · function

```
int32 UConsoleVariablesAsset::GetSavedCommandsCount() const
```

AST · строки 83–86

```
85 Возвращает GetSavedCommands().Num()
```

<a id="sym-166094"></a>

## UConsoleVariablesAsset::FindSavedDataByCommandString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 90 · prototype

```
UE_API bool UConsoleVariablesAsset::FindSavedDataByCommandString(const FString & InCommandString,FConsoleVariablesEditorAssetSaveData & OutValue,const ESearchCase::Type SearchCase=ESearchCase::IgnoreCase) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166077)

Комментарий исходника

```
Outputs the FConsoleVariablesEditorAssetSaveData matching InCommand. Returns whether a match was found. Case sensitive.
```

<a id="sym-166095"></a>

## UConsoleVariablesAsset::AddOrSetConsoleObjectSavedData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 95 · prototype

```
UE_API void UConsoleVariablesAsset::AddOrSetConsoleObjectSavedData(const FConsoleVariablesEditorAssetSaveData & InData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166078)

Комментарий исходника

```
Set the value of a saved console variable if the name matches; add a new console variable to the list if a match is not found.
```

<a id="sym-166096"></a>

## UConsoleVariablesAsset::RemoveConsoleVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 99 · prototype

```
UE_API bool UConsoleVariablesAsset::RemoveConsoleVariable(const FString & InCommandString)
```

[Разбор связанной реализации](symbols-0167.md#sym-166079)

Комментарий исходника

```
Returns true if the element was found and successfully removed.
```

<a id="sym-166097"></a>

## UConsoleVariablesAsset::CopyFrom

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 103 · prototype

```
UE_API void UConsoleVariablesAsset::CopyFrom(const UConsoleVariablesAsset * InAssetToCopy)
```

[Разбор связанной реализации](symbols-0167.md#sym-166080)

Комментарий исходника

```
Copy list of variables from input asset to this asset
```

<a id="sym-166098"></a>

## UConsoleVariablesAsset::AddFrom

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 107 · prototype

```
UE_API void UConsoleVariablesAsset::AddFrom(const UConsoleVariablesAsset * InAssetToCopy)
```

[Разбор связанной реализации](symbols-0167.md#sym-166081)

Комментарий исходника

```
Add list of variables from input asset to this asset's list
```

<a id="sym-166099"></a>

## UConsoleVariablesAsset::GetConsoleVariablesForTrack

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 112 · prototype

```
UE_API void UConsoleVariablesAsset::GetConsoleVariablesForTrack(bool bOnlyIncludeChecked,TArray<TPair<FString,FString>> & OutVariables)
```

Комментарий исходника

```
~ IMovieSceneConsoleVariableTrackInterface overrides
```

<a id="sym-166100"></a>

## UConsoleVariablesAsset::IsConsoleVariableEnabled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesAsset.h, строка 113 · prototype

```
UE_API bool UConsoleVariablesAsset::IsConsoleVariableEnabled(const FString & ConsoleVariableName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166074)

<a id="sym-166101"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/Public/ConsoleVariablesEditorRuntimeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogConsoleVariablesEditorRuntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-166102"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogContentBrowserAliasDataSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-166103"></a>

## ContentBrowserAliasDataSource::__anon0012806f0102

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 30 · function

```
ContentBrowserAliasDataSource::__anon0012806f0102(const TArray<FString>& )
```

Лямбда AST · строки 30–35

```
29 Захват лямбды — []
31 Если (UContentBrowserAliasDataSource* AliasDataSource = FModuleManager::Get().LoadModuleChecked<FContentBrowserAliasDataSourceModule>("ContentBrowserAliasDataSource").TryGetAliasDataSource())
33   Вызывает AliasDataSource->LogAliases()
```

<a id="sym-166104"></a>

## ContentBrowserAliasDataSource::GetAliasName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 38 · prototype

```
FName ContentBrowserAliasDataSource::GetAliasName(const AliasType &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 790](symbols-0167.md#sym-166154)

<a id="sym-166105"></a>

## ContentBrowserAliasDataSource::GetAliasName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 41 · function

```
FName ContentBrowserAliasDataSource::GetAliasName(const FName & Alias)
```

AST · строки 41–44

```
43 Возвращает Alias
```

<a id="sym-166106"></a>

## ContentBrowserAliasDataSource::GetAliasName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 47 · function

```
FName ContentBrowserAliasDataSource::GetAliasName(const FContentBrowserLocalizedAlias & Alias)
```

AST · строки 47–50

```
49 Возвращает Alias.Alias
```

<a id="sym-166107"></a>

## ContentBrowserAliasDataSource::GetAliasDisplayNameOverride

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 53 · prototype

```
FText ContentBrowserAliasDataSource::GetAliasDisplayNameOverride(const AliasType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-166108"></a>

## ContentBrowserAliasDataSource::GetAliasDisplayNameOverride

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 56 · function

```
FText ContentBrowserAliasDataSource::GetAliasDisplayNameOverride(const FName & Alias)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FText::GetEmpty()
```

<a id="sym-166109"></a>

## ContentBrowserAliasDataSource::GetAliasDisplayNameOverride

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 62 · function

```
FText ContentBrowserAliasDataSource::GetAliasDisplayNameOverride(const FContentBrowserLocalizedAlias & Alias)
```

AST · строки 62–65

```
64 Возвращает Alias.DisplayName
```

<a id="sym-166110"></a>

## UContentBrowserAliasDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 70 · function

```
void UContentBrowserAliasDataSource::Initialize(const bool InAutoRegister)
```

AST · строки 70–85

```
72 Вызывает Super::Initialize(InAutoRegister)
73 Если (GIsEditor && !IsRunningCommandlet())
75   Записывает в AssetRegistry значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get()
76   Записывает в AssetTools значение &FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get()
77   Записывает в ContentBrowserModule значение &FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser")
79   Вызывает AssetRegistry->OnAssetAdded().AddUObject(this, &UContentBrowserAliasDataSource::OnAssetAdded)
80   Вызывает AssetRegistry->OnAssetRemoved().AddUObject(this, &UContentBrowserAliasDataSource::OnAssetRemoved)
81   Вызывает AssetRegistry->OnAssetUpdated().AddUObject(this, &UContentBrowserAliasDataSource::OnAssetUpdated)
82   Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddUObject(this, &UContentBrowserAliasDataSource::OnAssetLoaded)
83   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UContentBrowserAliasDataSource::OnObjectPropertyChanged)
```

<a id="sym-166111"></a>

## UContentBrowserAliasDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 87 · function

```
void UContentBrowserAliasDataSource::Shutdown()
```

AST · строки 87–100

```
89 Если (FModuleManager::Get().IsModuleLoaded(AssetRegistryConstants::ModuleName) && AssetRegistry)
91   Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
92   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
93   Вызывает AssetRegistry->OnAssetUpdated().RemoveAll(this)
96 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
97 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
99 Вызывает Super::Shutdown()
```

<a id="sym-166112"></a>

## UContentBrowserAliasDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 102 · function

```
void UContentBrowserAliasDataSource::BuildRootPathVirtualTree()
```

AST · строки 102–111

```
104 Вызывает Super::BuildRootPathVirtualTree()
106 Вызывает PathTree.EnumerateSubPaths("/", [this](FName Path) { RootPathAdded(FNameBuilder(Path)); return true; }, false)
```

<a id="sym-166113"></a>

## UContentBrowserAliasDataSource::BuildRootPathVirtualTree::__anon0012806f0202

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 107 · function

```
UContentBrowserAliasDataSource::BuildRootPathVirtualTree::__anon0012806f0202(FName Path)
```

Лямбда AST · строки 107–110

```
106 Захват лямбды — [this]
108 Вызывает RootPathAdded(FNameBuilder(Path))
109 Возвращает true
```

<a id="sym-166114"></a>

## UContentBrowserAliasDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 113 · function

```
void UContentBrowserAliasDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

AST · строки 113–166

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAliasDataSource::CompileFilter)
117 Объявляет — UContentBrowserAssetDataSource::FAssetFilterInputParams Params;
118 Если (UContentBrowserAssetDataSource::PopulateAssetFilterInputParams(Params, this, AssetRegistry, InFilter, OutCompiledFilter, &FCollectionManagerModule::GetModule().Get(), &FilterCache))
121   Объявляет — const bool bCreatedPathFilter = UContentBrowserAssetDataSource::CreatePathFilter(Params, InPath, InFilter, OutCompiledFilter, [this](FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive) { PathTree.EnumerateSubPaths(Path, Callback, bRecursive); });
126   Если (bCreatedPathFilter)
128     Объявляет — auto CustomSubPathEnumeration = [this, &Params](FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive) { // Same as CreatePathFilter - CompileFilter calls EnumerateSubPaths internally so this needs to intercept // the filter compilation and use its own PathTree to generate the sub paths. AssetRegistry->EnumerateSubPaths(Path, Callback,bRecursive); PathTree.EnumerateSubPaths(Path, Callback, bRecursive); };
136     Объявляет — auto CustomCollectionEnumeration = [this](const FCollectionRef& Collection, ECollectionRecursionFlags::Flags RecursionMode, TFunctionRef<void(const FSoftObjectPath&)> Callback) { if (!bFilterShouldMatchCollectionContent) { return; } TArray<FSoftObjectPath> ObjectPaths; Collection.Container->GetObjectsInCollection(Collection.Name, Collection.Type, ObjectPaths, RecursionMode); for (const FSoftObjectPath& ObjectPath : ObjectPaths) { if (const TArray<FName>* FoundAliases = AliasesForObjectPath.Find(ObjectPath)) { for (const FName Alias : *FoundAliases) { if (const FAliasData* AliasData = AllAliases.Find(FContentBrowserUniqueAlias(ObjectPath, Alias))) { Callback(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(AliasData->PackageName, AliasData->AssetData.AssetName))); } } } } };
161     Объявляет — UContentBrowserAssetDataSource::FSubPathEnumerationFunc CustomSubPathEnumerationRef = CustomSubPathEnumeration;
162     Объявляет — UContentBrowserAssetDataSource::FCollectionEnumerationFunc CustomCollectionEnumerationRef = CustomCollectionEnumeration;
163     Вызывает UContentBrowserAssetDataSource::CreateAssetFilter(Params, InPath, InFilter, OutCompiledFilter, &CustomSubPathEnumerationRef, &CustomCollectionEnumerationRef)
```

<a id="sym-166115"></a>

## UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0302

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 122 · function

```
UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0302(FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Вызывает PathTree.EnumerateSubPaths(Path, Callback, bRecursive)
```

<a id="sym-166116"></a>

## UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0402

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 129 · function

```
UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0402(FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive)
```

Лямбда AST · строки 129–134

```
128 Захват лямбды — [this, &Params]
132 Вызывает AssetRegistry->EnumerateSubPaths(Path, Callback,bRecursive)
133 Вызывает PathTree.EnumerateSubPaths(Path, Callback, bRecursive)
```

<a id="sym-166117"></a>

## UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0502

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 137 · function

```
UContentBrowserAliasDataSource::CompileFilter::__anon0012806f0502(const FCollectionRef& Collection, ECollectionRecursionFlags::Flags RecursionMode, TFunctionRef<void(const FSoftObjectPath&)> Callback)
```

Лямбда AST · строки 137–159

```
136 Захват лямбды — [this]
138 Если (!bFilterShouldMatchCollectionContent)
140   Завершает вызов без значения
143 Объявляет — TArray<FSoftObjectPath> ObjectPaths;
144 Вызывает Collection.Container->GetObjectsInCollection(Collection.Name, Collection.Type, ObjectPaths, RecursionMode)
146 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
148   Если (const TArray<FName>* FoundAliases = AliasesForObjectPath.Find(ObjectPath))
150     Перебор — for (const FName Alias : *FoundAliases)
152       Если (const FAliasData* AliasData = AllAliases.Find(FContentBrowserUniqueAlias(ObjectPath, Alias)))
154         Вызывает Callback(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(AliasData->PackageName, AliasData->AssetData.AssetName)))
```

<a id="sym-166118"></a>

## UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 168 · function

```
void UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 168–236

```
170 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
171 Если (!FilterList)
173   Завершает вызов без значения
176 Объявляет — const FContentBrowserCompiledAssetDataFilter* AssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledAssetDataFilter>();
177 Если (!AssetDataFilter)
179   Завершает вызов без значения
182 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
185   Объявляет — auto EnumerateSubPaths = [this](FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive) { PathTree.EnumerateSubPaths(Path, Callback, bRecursive); };
189   Объявляет — auto CreateFolderItem = [this](FName Path) -> FContentBrowserItemData { return CreateAssetFolderItem(Path); };
193   Вызывает UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter(this, AssetDataFilter, TGetOrEnumerateSink(InCallback), EnumerateSubPaths, CreateFolderItem)
196 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !AssetDataFilter->bFilterExcludesAllAssets && !AssetDataFilter->InclusiveFilter.IsEmpty())
198   Если (AssetDataFilter->InclusiveFilter.PackagePaths.Num() > 0)
202     Перебор — for (const FName PackagePath : AssetDataFilter->InclusiveFilter.PackagePaths)
204       Объявляет — const TArray<FContentBrowserUniqueAlias>* Aliases = AliasesInPackagePath.Find(PackagePath);
205       Если (Aliases)
207         Перебор — for (const FContentBrowserUniqueAlias& Alias : *Aliases)
209           Объявляет — const FAliasData& AliasData = AllAliases[Alias];
210           Если (DoesAliasPassFilter(AliasData, *AssetDataFilter))
212             Если (!InCallback(CreateAssetFileItem(Alias)))
214               Завершает вызов без значения
221   Иначе
224     Перебор — for (const TPair<FContentBrowserUniqueAlias, FAliasData>& Pair : AllAliases)
226       Если (DoesAliasPassFilter(Pair.Value, *AssetDataFilter))
228         Если (!InCallback(CreateAssetFileItem(Pair.Key)))
230           Завершает вызов без значения
```

<a id="sym-166119"></a>

## UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter::__anon0012806f0602

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 186 · function

```
UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter::__anon0012806f0602(FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Вызывает PathTree.EnumerateSubPaths(Path, Callback, bRecursive)
```

<a id="sym-166120"></a>

## UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter::__anon0012806f0702

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 190 · function

```
FContentBrowserItemData UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter::__anon0012806f0702(FName Path)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Возвращает CreateAssetFolderItem(Path)
```

<a id="sym-166121"></a>

## UContentBrowserAliasDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 238 · function

```
void UContentBrowserAliasDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 238–265

```
240 Объявляет — FName InternalPath;
241 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
243   Завершает вызов без значения
246 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
248   Если (PathTree.PathExists(InternalPath))
250     Вызывает InCallback(CreateAssetFolderItem(InternalPath))
254 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
256   Если (const FContentBrowserUniqueAlias* Alias = AliasForInternalPath.Find(InternalPath))
258     Объявляет — FContentBrowserItemData Item = CreateAssetFileItem(*Alias);
259     Если (ensureMsgf(Item.IsValid(), TEXT("Could not find alias data for: %s"), *InternalPath.ToString()))
261       Вызывает InCallback(MoveTemp(Item))
```

<a id="sym-166122"></a>

## UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 267 · function

```
void UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 267–331

```
269 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !AliasesForObjectPath.IsEmpty())
271   Объявляет — auto EnumerateItemsAtObjectPath = [this, &InCallback](const FSoftObjectPath& ObjectPath) { if (ObjectPath.IsValid()) { if (const TArray<FName>* FoundAliases = AliasesForObjectPath.Find(ObjectPath)) { for (const FName Alias : *FoundAliases) { FContentBrowserItemData Item = CreateAssetFileItem(FContentBrowserUniqueAlias(ObjectPath, Alias)); if (ensureMsgf(Item.IsValid(), TEXT("Could not find alias data for: %s"), *Alias.ToString())) { InCallback(MoveTemp(Item)); } } return true; } } return false; };
293   Объявляет — FSoftObjectPath ObjectPath(FPackageName::ExportTextPathToObjectPath(InPath));
295   Если (EnumerateItemsAtObjectPath(ObjectPath))
297     Завершает вызов без значения
302   Если (ensure(AssetRegistry))
304     Объявляет — FName PackageName;
305     Если (FPackageName::IsValidLongPackageName(InPath))
307       Записывает в PackageName значение FName(InPath, FNAME_Find)
309     Иначе
311       Объявляет — FNameBuilder PackageNameBuilder;
312       Если (FPackageName::TryConvertFilenameToLongPackageName(InPath, PackageNameBuilder))
314         Записывает в PackageName значение FName(PackageNameBuilder, FNAME_Find)
318     Если (!PackageName.IsNone())
320       Объявляет — TArray<FAssetData> Assets;
321       Если (AssetRegistry->GetAssetsByPackageName(PackageName, Assets))
323         Перебор — for (const FAssetData& AssetData : Assets)
325           Вызывает EnumerateItemsAtObjectPath(AssetData.GetSoftObjectPath())
```

<a id="sym-166123"></a>

## UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath::__anon0012806f0802

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 272 · function

```
UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath::__anon0012806f0802(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 272–289

```
271 Захват лямбды — [this, &InCallback]
273 Если (ObjectPath.IsValid())
275   Если (const TArray<FName>* FoundAliases = AliasesForObjectPath.Find(ObjectPath))
277     Перебор — for (const FName Alias : *FoundAliases)
279       Объявляет — FContentBrowserItemData Item = CreateAssetFileItem(FContentBrowserUniqueAlias(ObjectPath, Alias));
280       Если (ensureMsgf(Item.IsValid(), TEXT("Could not find alias data for: %s"), *Alias.ToString()))
282         Вызывает InCallback(MoveTemp(Item))
285     Возвращает true
288 Возвращает false
```

<a id="sym-166124"></a>

## UContentBrowserAliasDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 333 · function

```
bool UContentBrowserAliasDataSource::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags,const FContentBrowserFolderContentsFilter & ContentsFilter)
```

AST · строки 333–337

```
335 Объявляет — FName InternalPath;
336 Возвращает TryConvertVirtualPathToInternal(Path, InternalPath) && PathTree.PathExists(InternalPath)
```

<a id="sym-166125"></a>

## UContentBrowserAliasDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 339 · function

```
bool UContentBrowserAliasDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

AST · строки 339–382

```
341 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
342 Если (!FilterList)
344   Возвращает false
347 Объявляет — const FContentBrowserCompiledAssetDataFilter* AssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledAssetDataFilter>();
348 Если (!AssetDataFilter)
350   Возвращает false
353 Выбор ветви — switch (InItem.GetItemType())
355   Ветка EContentBrowserItemFlags::Type_Folder
356     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
358       Возвращает UContentBrowserAssetDataSource::DoesItemPassFolderFilter(this, InItem, *AssetDataFilter)
360     Выходит из ближайшего цикла или switch — break;
362   Ветка EContentBrowserItemFlags::Type_File
363     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !AssetDataFilter->bFilterExcludesAllAssets)
365       Если (TSharedPtr<const FContentBrowserAliasItemDataPayload> AliasPayload = StaticCastSharedPtr<const FContentBrowserAliasItemDataPayload>(InItem.GetPayload()))
367         Объявляет — FAliasData* FoundAlias = AllAliases.Find(AliasPayload->Alias);
372         Если (FoundAlias)
374           Возвращает DoesAliasPassFilter(*FoundAlias, *AssetDataFilter)
378     Выходит из ближайшего цикла или switch — break;
381 Возвращает false
```

<a id="sym-166126"></a>

## UContentBrowserAliasDataSource::DoesAliasPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 384 · function

```
bool UContentBrowserAliasDataSource::DoesAliasPassFilter(const FAliasData & AliasData,const FContentBrowserCompiledAssetDataFilter & Filter) const
```

AST · строки 384–392

```
388 Объявляет — FAssetData AliasAssetData(AliasData.PackageName, AliasData.PackagePath, AliasData.AssetData.AssetName, AliasData.AssetData.AssetClassPath, AliasData.AssetData.TagsAndValues.CopyMap());
390 Возвращает (Filter.InclusiveFilter.IsEmpty() || AssetRegistry->IsAssetIncludedByFilter(AliasAssetData, Filter.InclusiveFilter)) // Passes Inclusive && (Filter.ExclusiveFilter.IsEmpty() || !AssetRegistry->IsAssetIncludedByFilter(AliasAssetData, Filter.ExclusiveFilter))
```

<a id="sym-166127"></a>

## UContentBrowserAliasDataSource::GetAliasesForPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 394 · function

```
TArray<FContentBrowserItemPath> UContentBrowserAliasDataSource::GetAliasesForPath(const FSoftObjectPath & ObjectPath) const
```

AST · строки 394–412

```
396 Объявляет — TArray<FContentBrowserItemPath> OutAliases;
398 Если (const TArray<FName>* FoundAliases = AliasesForObjectPath.Find(ObjectPath))
400   Вызывает OutAliases.Reserve(FoundAliases->Num())
402   Перебор — for (const FName Alias : *FoundAliases)
404     Если (const FAliasData* AliasData = AllAliases.Find(FContentBrowserUniqueAlias(ObjectPath, Alias)))
406       Вызывает OutAliases.Add(FContentBrowserItemPath(AliasData->InternalPath, EContentBrowserPathType::Internal))
411 Возвращает OutAliases
```

<a id="sym-166128"></a>

## UContentBrowserAliasDataSource::GetItemAliasedPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 414 · function

```
bool UContentBrowserAliasDataSource::GetItemAliasedPath(const FContentBrowserItemData & InItemData,FSoftObjectPath & OutObjectPath) const
```

AST · строки 414–428

```
416 Если (InItemData.GetOwnerDataSource() == this && InItemData.IsFile())
418   Если (const TSharedPtr<const FContentBrowserAliasItemDataPayload> AliasPayload = StaticCastSharedPtr<const FContentBrowserAliasItemDataPayload>(InItemData.GetPayload()))
420     Если (AliasPayload->Alias.Key.IsValid())
422       Записывает в OutObjectPath значение AliasPayload->Alias.Key
423       Возвращает true
427 Возвращает Super::GetItemAliasedPath(InItemData, OutObjectPath)
```

<a id="sym-166129"></a>

## UContentBrowserAliasDataSource::HasAliasesForPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 430 · function

```
bool UContentBrowserAliasDataSource::HasAliasesForPath(const FSoftObjectPath & ObjectPath) const
```

Возвращает результат AliasesForObjectPath.Contains с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает AliasesForObjectPath.Contains(ObjectPath)
```

<a id="sym-166130"></a>

## UContentBrowserAliasDataSource::AddAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 435 · function

```
void UContentBrowserAliasDataSource::AddAliases(const FAssetData & Asset,const TArray<FName> & Aliases,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

Передаёт управление AddAliasesImpl с аргументами Asset, Aliases, bInIsFromMetaData, bSkipPrimaryAssetValidation. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает AddAliasesImpl(Asset, Aliases, bInIsFromMetaData, bSkipPrimaryAssetValidation)
```

<a id="sym-166131"></a>

## UContentBrowserAliasDataSource::AddAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 440 · function

```
void UContentBrowserAliasDataSource::AddAliases(const FAssetData & Asset,const TArray<FContentBrowserLocalizedAlias> & Aliases,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

Передаёт управление AddAliasesImpl с аргументами Asset, Aliases, bInIsFromMetaData, bSkipPrimaryAssetValidation. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает AddAliasesImpl(Asset, Aliases, bInIsFromMetaData, bSkipPrimaryAssetValidation)
```

<a id="sym-166132"></a>

## UContentBrowserAliasDataSource::AddAliasesImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 446 · function

```
void UContentBrowserAliasDataSource::AddAliasesImpl(const FAssetData & Asset,const TArray<AliasType> & Aliases,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

AST · строки 446–452

```
448 Перебор — for (const AliasType& Alias : Aliases)
450   Вызывает AddAlias(Asset, Alias, bInIsFromMetaData, bSkipPrimaryAssetValidation)
```

<a id="sym-166133"></a>

## UContentBrowserAliasDataSource::AddAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 454 · function

```
void UContentBrowserAliasDataSource::AddAlias(const FAssetData & Asset,const FName Alias,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

Передаёт управление AddAliasImpl с аргументами Asset, Alias, bInIsFromMetaData, bSkipPrimaryAssetValidation. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает AddAliasImpl(Asset, Alias, bInIsFromMetaData, bSkipPrimaryAssetValidation)
```

<a id="sym-166134"></a>

## UContentBrowserAliasDataSource::AddAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 459 · function

```
void UContentBrowserAliasDataSource::AddAlias(const FAssetData & Asset,const FContentBrowserLocalizedAlias & Alias,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

Передаёт управление AddAliasImpl с аргументами Asset, Alias, bInIsFromMetaData, bSkipPrimaryAssetValidation. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает AddAliasImpl(Asset, Alias, bInIsFromMetaData, bSkipPrimaryAssetValidation)
```

<a id="sym-166135"></a>

## UContentBrowserAliasDataSource::AddAliasImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 465 · function

```
void UContentBrowserAliasDataSource::AddAliasImpl(const FAssetData & Asset,const AliasType & AliasToAdd,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

AST · строки 465–534

```
467 Объявляет — const FName Alias = ContentBrowserAliasDataSource::GetAliasName(AliasToAdd);
468 Объявляет — const FText AliasDisplayNameOverride = ContentBrowserAliasDataSource::GetAliasDisplayNameOverride(AliasToAdd);
470 Объявляет — auto LogErrorMessage = [&Alias, &Asset](const TCHAR* Reason) { UE_LOGF(LogContentBrowserAliasDataSource, Warning, "Cannot add alias %ls for %ls because: %ls", *Alias.ToString(), *Asset.GetObjectPathString(), Reason); };
475 Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(Asset.GetSoftObjectPath(), Alias);
476 Если (AllAliases.Contains(UniqueAlias))
478   Вызывает LogErrorMessage(TEXT("An alias with that name already exists"))
479   Завершает вызов без значения
482 Если (!bSkipPrimaryAssetValidation && !ContentBrowserAssetData::IsPrimaryAsset(Asset))
484   Вызывает LogErrorMessage(TEXT("It is not a primary asset"))
485   Завершает вызов без значения
488 Объявляет — const FString AliasString = Alias.ToString();
489 Если (AliasString[0] != TEXT('/'))
491   Вызывает LogErrorMessage(TEXT("The alias is not a valid path"))
492   Завершает вызов без значения
495 Объявляет — TArray<FString> Tokens;
498 Вызывает AliasString.ParseIntoArray(Tokens, TEXT("/"), false)
500 Если (Tokens.Num() < 3)
502   Вызывает LogErrorMessage(TEXT("The alias is not a valid path"))
503   Завершает вызов без значения
507 Цикл — for (int32 i = 1; i < Tokens.Num(); ++i)
509   Если (Tokens[i].Len() == 0)
511     Вызывает LogErrorMessage(TEXT("The alias is not a valid path"))
512     Завершает вызов без значения
515 Объявляет — FStringView AliasStringView(AliasString);
517 Вызывает RootPathAdded(AliasStringView.Left(Tokens[1].Len() + 1))
520 Объявляет — const FName PackagePath(AliasString.Len() - Tokens.Last().Len() - 1, AliasStringView.GetData());
521 Вызывает PathTree.CachePath(PackagePath, [this](FName AddedPath) { QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFolderItem(AddedPath))); })
526 Вызывает AliasesInPackagePath.FindOrAdd(PackagePath).Add(UniqueAlias)
527 Вызывает AliasesForObjectPath.FindOrAdd(Asset.GetSoftObjectPath()).Add(Alias)
528 Объявляет — FAliasData& AliasData = AllAliases.Add(UniqueAlias, FAliasData(Asset, PackagePath, AliasDisplayNameOverride.IsEmpty() ? FText::AsCultureInvariant(*Tokens.Last()) : AliasDisplayNameOverride, bInIsFromMetaData));
529 Вызывает AliasForInternalPath.Add(AliasData.InternalPath, UniqueAlias)
530 Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFileItem(UniqueAlias)))
```

<a id="sym-166136"></a>

## UContentBrowserAliasDataSource::AddAliasImpl::__anon0012806f0902

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 471 · function

```
UContentBrowserAliasDataSource::AddAliasImpl::__anon0012806f0902(const TCHAR* Reason)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&Alias, &Asset]
472 Вызывает UE_LOGF(LogContentBrowserAliasDataSource, Warning, "Cannot add alias %ls for %ls because: %ls", *Alias.ToString(), *Asset.GetObjectPathString(), Reason)
```

<a id="sym-166137"></a>

## UContentBrowserAliasDataSource::AddAliasImpl::__anon0012806f0a02

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 522 · function

```
UContentBrowserAliasDataSource::AddAliasImpl::__anon0012806f0a02(FName AddedPath)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [this]
523 Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFolderItem(AddedPath)))
```

<a id="sym-166138"></a>

## UContentBrowserAliasDataSource::RemoveFoldersRecursively

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 536 · function

```
void UContentBrowserAliasDataSource::RemoveFoldersRecursively(FStringView LeafFolder)
```

AST · строки 536–571

```
539 Объявляет — const FName LeafFolderName(LeafFolder.Len(), LeafFolder.GetData());
540 Если (LeafFolderName != NAME_None && !AliasesInPackagePath.Contains(LeafFolderName))
543   Объявляет — bool bHasChildren = false;
544   Вызывает PathTree.EnumerateSubPaths(LeafFolderName, [&bHasChildren](FName SubPath) { bHasChildren = true; return false; }, false)
549   Если (!bHasChildren)
552     Вызывает PathTree.RemovePath(LeafFolderName, [](FName Path) {})
553     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateAssetFolderItem(LeafFolderName)))
556     Объявляет — int32 LastSlash = INDEX_NONE;
557     Вызывает LeafFolder.FindLastChar(TEXT('/'), LastSlash)
558     Объявляет — FStringView NewLeafFolder = LeafFolder.Left(LastSlash);
561     Если (LastSlash == 1)
563       Вызывает RootPathRemoved(NewLeafFolder)
565     Иначе
567       Вызывает RemoveFoldersRecursively(NewLeafFolder)
```

<a id="sym-166139"></a>

## UContentBrowserAliasDataSource::RemoveFoldersRecursively::__anon0012806f0b02

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 545 · function

```
UContentBrowserAliasDataSource::RemoveFoldersRecursively::__anon0012806f0b02(FName SubPath)
```

Лямбда AST · строки 545–548

```
544 Захват лямбды — [&bHasChildren]
546 Записывает в bHasChildren значение true
547 Возвращает false
```

<a id="sym-166140"></a>

## UContentBrowserAliasDataSource::RemoveFoldersRecursively::__anon0012806f0c02

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 552 · function

```
UContentBrowserAliasDataSource::RemoveFoldersRecursively::__anon0012806f0c02(FName Path)
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — []
552 Пустое тело функции.
```

<a id="sym-166141"></a>

## UContentBrowserAliasDataSource::RemoveAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 573 · function

```
void UContentBrowserAliasDataSource::RemoveAlias(FName ObjectPath,const FName Alias)
```

AST · строки 573–576

```
575 Вызывает RemoveAlias(FSoftObjectPath(ObjectPath.ToString()), Alias)
```

<a id="sym-166142"></a>

## UContentBrowserAliasDataSource::RemoveAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 578 · function

```
void UContentBrowserAliasDataSource::RemoveAlias(const FSoftObjectPath & ObjectPath,const FName Alias)
```

AST · строки 578–616

```
580 Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(ObjectPath, Alias);
581 Объявляет — FAliasData AliasData;
583 Объявляет — FContentBrowserItemData ItemData = CreateAssetFileItem(UniqueAlias);
584 Если (AllAliases.RemoveAndCopyValue(UniqueAlias, AliasData))
586   Вызывает check(AliasData.AssetData.GetSoftObjectPath() == ObjectPath)
588   Объявляет — TArray<FName>& Aliases = AliasesForObjectPath[ObjectPath];
589   Вызывает Aliases.Remove(Alias)
590   Если (Aliases.IsEmpty())
592     Вызывает AliasesForObjectPath.Remove(ObjectPath)
597   Объявляет — TArray<FContentBrowserUniqueAlias>& Aliases = AliasesInPackagePath[AliasData.PackagePath];
598   Вызывает Aliases.Remove(UniqueAlias)
599   Если (Aliases.IsEmpty())
601     Вызывает AliasesInPackagePath.Remove(AliasData.PackagePath)
605   Вызывает AliasForInternalPath.Remove(AliasData.InternalPath)
607   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(ItemData))
609   Объявляет — FNameBuilder AliasAsString(Alias);
610   Объявляет — FStringView AliasStringView(AliasAsString);
612   Объявляет — int32 LastSlash = INDEX_NONE;
613   Вызывает AliasStringView.FindLastChar(TEXT('/'), LastSlash)
614   Вызывает RemoveFoldersRecursively(AliasStringView.Left(LastSlash))
```

<a id="sym-166143"></a>

## UContentBrowserAliasDataSource::AddAliasFolderDisplayName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 618 · function

```
void UContentBrowserAliasDataSource::AddAliasFolderDisplayName(const FName AliasFolder,const FText & DisplayName)
```

AST · строки 618–632

```
620 Если (const FText* ExistingDisplayName = AliasFolderDisplayNames.Find(AliasFolder); ExistingDisplayName && ExistingDisplayName->IdenticalTo(DisplayName, ETextIdenticalModeFlags::LexicalCompareInvariants))
623   Завершает вызов без значения
626 Вызывает AliasFolderDisplayNames.Add(AliasFolder, DisplayName)
628 Если (PathTree.PathExists(AliasFolder))
630   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFolderItem(AliasFolder)))
```

<a id="sym-166144"></a>

## UContentBrowserAliasDataSource::RemoveAliasFolderDisplayName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 634 · function

```
void UContentBrowserAliasDataSource::RemoveAliasFolderDisplayName(const FName AliasFolder)
```

AST · строки 634–642

```
636 Вызывает AliasFolderDisplayNames.Remove(AliasFolder)
638 Если (PathTree.PathExists(AliasFolder))
640   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFolderItem(AliasFolder)))
```

<a id="sym-166145"></a>

## UContentBrowserAliasDataSource::RebuildAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 644 · function

```
void UContentBrowserAliasDataSource::RebuildAliases()
```

AST · строки 644–655

```
646 Записывает в PathTree значение FPathTree()
647 Вызывает AllAliases.Reset()
648 Вызывает AliasesForObjectPath.Reset()
649 Вызывает AliasesInPackagePath.Reset()
650 Вызывает AliasFolderDisplayNames.Reset()
651 Вызывает FilterCache.Reset()
652 Вызывает RootPathVirtualTree.Reset()
654 Вызывает OnRebuildAliases().Broadcast()
```

<a id="sym-166146"></a>

## UContentBrowserAliasDataSource::RemoveAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 657 · function

```
void UContentBrowserAliasDataSource::RemoveAliases(FName ObjectPath)
```

AST · строки 657–660

```
659 Вызывает RemoveAliases(FSoftObjectPath(ObjectPath.ToString()))
```

<a id="sym-166147"></a>

## UContentBrowserAliasDataSource::RemoveAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 662 · function

```
void UContentBrowserAliasDataSource::RemoveAliases(const FSoftObjectPath & ObjectPath)
```

AST · строки 662–674

```
664 Объявляет — const TArray<FName>* AliasesPtr = AliasesForObjectPath.Find(ObjectPath);
665 Если (AliasesPtr)
668   Объявляет — const TArray<FName> Aliases = *AliasesPtr;
669   Перебор — for (const FName Alias : Aliases)
671     Вызывает RemoveAlias(ObjectPath, Alias)
```

<a id="sym-166148"></a>

## UContentBrowserAliasDataSource::OnAssetAdded

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 676 · function

```
void UContentBrowserAliasDataSource::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 676–688

```
678 Объявляет — FString AliasTagValue;
679 Если (InAssetData.GetTagValue(AliasTagName, AliasTagValue))
681   Объявляет — TArray<FString> AliasList;
682   Вызывает AliasTagValue.ParseIntoArray(AliasList, TEXT(","))
683   Перебор — for (FString Alias : AliasList)
685     Вызывает AddAlias(InAssetData, *Alias, true)
```

<a id="sym-166149"></a>

## UContentBrowserAliasDataSource::OnAssetRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 690 · function

```
void UContentBrowserAliasDataSource::OnAssetRemoved(const FAssetData & InAssetData)
```

Передаёт управление RemoveAliases с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает RemoveAliases(InAssetData)
```

<a id="sym-166150"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesFromMetaData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 695 · function

```
void UContentBrowserAliasDataSource::ReconcileAliasesFromMetaData(const FAssetData & Asset)
```

AST · строки 695–762

```
697 Объявляет — const TArray<FName>* ExistingAliasesPtr = AliasesForObjectPath.Find(Asset.GetSoftObjectPath());
698 Если (ExistingAliasesPtr)
700   Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(Asset.GetSoftObjectPath(), NAME_None);
702   Объявляет — FString AliasTagValue;
703   Если (Asset.GetTagValue(AliasTagName, AliasTagValue))
706     Объявляет — TArray<FString> AliasesFromTag;
707     Вызывает AliasTagValue.ParseIntoArray(AliasesFromTag, TEXT(","))
709     Объявляет — TArray<FName> AliasNamesFromTag;
710     Вызывает AliasNamesFromTag.Reserve(AliasesFromTag.Num())
711     Перебор — for (const FString& AliasFromTag : AliasesFromTag)
713       Вызывает AliasNamesFromTag.Add(*AliasFromTag)
716     Объявляет — TArray<FName> AliasesOnlyInExisting, AliasesOnlyInNew;
717     Перебор — for (const FName Alias : *ExistingAliasesPtr)
719       Записывает в UniqueAlias.Value значение Alias
720       Если (AllAliases[UniqueAlias].bIsFromMetaData)
722         Если (!AliasNamesFromTag.Contains(Alias))
724           Вызывает AliasesOnlyInExisting.Add(Alias)
729     Перебор — for (const FName Alias : AliasNamesFromTag)
731       Если (!ExistingAliasesPtr->Contains(Alias))
733         Вызывает AliasesOnlyInNew.Add(Alias)
737     Перебор — for (const FName ExistingAlias : AliasesOnlyInExisting)
739       Вызывает RemoveAlias(Asset.GetSoftObjectPath(), ExistingAlias)
741     Вызывает AddAliases(Asset, AliasesOnlyInNew, true)
743   Иначе
746     Объявляет — TArray<FName> ExistingAliases = *ExistingAliasesPtr;
747     Перебор — for (const FName Alias : ExistingAliases)
749       Записывает в UniqueAlias.Value значение Alias
750       Если (AllAliases[UniqueAlias].bIsFromMetaData)
752         Вызывает RemoveAlias(Asset.GetSoftObjectPath(), Alias)
757 Иначе
760   Вызывает OnAssetAdded(Asset)
```

<a id="sym-166151"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 764 · function

```
void UContentBrowserAliasDataSource::ReconcileAliasesForAsset(const FAssetData & Asset,const TArray<FName> & NewAliases)
```

Передаёт управление ReconcileAliasesForAssetImpl с аргументами Asset, NewAliases. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает ReconcileAliasesForAssetImpl(Asset, NewAliases)
```

<a id="sym-166152"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 769 · function

```
void UContentBrowserAliasDataSource::ReconcileAliasesForAsset(const FAssetData & Asset,const TArray<FContentBrowserLocalizedAlias> & NewAliases)
```

Передаёт управление ReconcileAliasesForAssetImpl с аргументами Asset, NewAliases. Сам вызов записан как отдельная инструкция.

AST · строки 769–772

```
771 Вызывает ReconcileAliasesForAssetImpl(Asset, NewAliases)
```

<a id="sym-166153"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 775 · function

```
void UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl(const FAssetData & Asset,const TArray<AliasType> & NewAliases)
```

AST · строки 775–816

```
777 Если (ensure(Asset.IsValid()))
779   Объявляет — const TArray<FName>* ExistingAliasesPtr = AliasesForObjectPath.Find(Asset.GetSoftObjectPath());
780   Если (ExistingAliasesPtr)
782     Объявляет — TArray<FName> AliasesOnlyInExisting;
783     Объявляет — TArray<AliasType> AliasesOnlyInNew;
784     Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(Asset.GetSoftObjectPath(), NAME_None);
785     Перебор — for (const FName Alias : *ExistingAliasesPtr)
787       Записывает в UniqueAlias.Value значение Alias
788       Если (!AllAliases[UniqueAlias].bIsFromMetaData)
790         Если (!NewAliases.ContainsByPredicate([&Alias](const AliasType& NewAlias) { return ContentBrowserAliasDataSource::GetAliasName(NewAlias) == Alias; }))
792           Вызывает AliasesOnlyInExisting.Add(Alias)
797     Перебор — for (const AliasType& Alias : NewAliases)
799       Если (!ExistingAliasesPtr->Contains(ContentBrowserAliasDataSource::GetAliasName(Alias)))
801         Вызывает AliasesOnlyInNew.Add(Alias)
805     Перебор — for (const FName ExistingAlias : AliasesOnlyInExisting)
807       Вызывает RemoveAlias(Asset.GetSoftObjectPath(), ExistingAlias)
809     Вызывает AddAliases(Asset, AliasesOnlyInNew)
811   Иначе
813     Вызывает AddAliases(Asset, NewAliases)
```

<a id="sym-166154"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl::__anon0012806f0d02

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 790 · function

```
UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl::__anon0012806f0d02(const AliasType& NewAlias)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — [&Alias]
790 Возвращает ContentBrowserAliasDataSource::GetAliasName(NewAlias) == Alias
```

<a id="sym-166155"></a>

## UContentBrowserAliasDataSource::LogAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 818 · function

```
void UContentBrowserAliasDataSource::LogAliases() const
```

AST · строки 818–838

```
820 Объявляет — TArray<FContentBrowserUniqueAlias> Aliases;
821 Вызывает AllAliases.GenerateKeyArray(Aliases)
822 Вызывает Aliases.Sort( [](const FContentBrowserUniqueAlias& A, const FContentBrowserUniqueAlias& B) { return A.Key == B.Key ? A.Value.LexicalLess(B.Value) : A.Key.LexicalLess(B.Key); })
828 Объявляет — TStringBuilder<FName::StringBufferSize * 2> StringBuilder;
829 Перебор — for (const FContentBrowserUniqueAlias& Alias : Aliases)
831   Вызывает StringBuilder.Reset()
832   Вызывает StringBuilder.Append(Alias.Key.ToString())
833   Вызывает StringBuilder.Append(TEXT(" -> \""))
834   Вызывает StringBuilder.Append(Alias.Value.ToString())
835   Вызывает StringBuilder.AppendChar(TCHAR('"'))
836   Вызывает UE_LOGF(LogContentBrowserAliasDataSource, Log, "%ls", StringBuilder.ToString())
```

<a id="sym-166156"></a>

## UContentBrowserAliasDataSource::LogAliases::__anon0012806f0e02

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 824 · function

```
UContentBrowserAliasDataSource::LogAliases::__anon0012806f0e02(const FContentBrowserUniqueAlias& A, const FContentBrowserUniqueAlias& B)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — []
825 Возвращает A.Key == B.Key ? A.Value.LexicalLess(B.Value) : A.Key.LexicalLess(B.Key)
```

<a id="sym-166157"></a>

## UContentBrowserAliasDataSource::SetFilterShouldMatchCollectionContent

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 840 · function

```
void UContentBrowserAliasDataSource::SetFilterShouldMatchCollectionContent(bool bInFilterShouldMatchCollectionContent)
```

Выполняет присваивание bFilterShouldMatchCollectionContent из bInFilterShouldMatchCollectionContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 840–843

```
842 Записывает в bFilterShouldMatchCollectionContent значение bInFilterShouldMatchCollectionContent
```

<a id="sym-166158"></a>

## UContentBrowserAliasDataSource::OnAssetUpdated

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 845 · function

```
void UContentBrowserAliasDataSource::OnAssetUpdated(const FAssetData & InAssetData)
```

AST · строки 845–850

```
847 Вызывает ReconcileAliasesFromMetaData(InAssetData)
848 Вызывает UpdateAliasesCachedAssetData(InAssetData)
849 Вызывает MakeItemModifiedUpdate(InAssetData.GetSoftObjectPath())
```

<a id="sym-166159"></a>

## UContentBrowserAliasDataSource::UpdateAliasesCachedAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 852 · function

```
void UContentBrowserAliasDataSource::UpdateAliasesCachedAssetData(const FAssetData & InAssetData)
```

AST · строки 852–867

```
854 Объявляет — const FSoftObjectPath ObjectPath = InAssetData.GetSoftObjectPath();
855 Если (const TArray<FName>* Aliases = AliasesForObjectPath.Find(ObjectPath))
857   Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(ObjectPath, NAME_None);
858   Перебор — for (const FName Alias : *Aliases)
860     Записывает в UniqueAlias.Value значение Alias
861     Если (FAliasData* AliasData = AllAliases.Find(UniqueAlias))
863       Записывает в AliasData->AssetData значение InAssetData
```

<a id="sym-166160"></a>

## UContentBrowserAliasDataSource::MakeItemModifiedUpdate

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 869 · function

```
void UContentBrowserAliasDataSource::MakeItemModifiedUpdate(const FSoftObjectPath & ObjectPath)
```

AST · строки 869–880

```
871 Если (const TArray<FName>* Aliases = AliasesForObjectPath.Find(ObjectPath))
873   Объявляет — FContentBrowserUniqueAlias UniqueAlias = MakeTuple(ObjectPath, NAME_None);
874   Перебор — for (const FName Alias : *Aliases)
876     Записывает в UniqueAlias.Value значение Alias
877     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFileItem(UniqueAlias)))
```

<a id="sym-166161"></a>

## UContentBrowserAliasDataSource::OnAssetLoaded

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 882 · function

```
void UContentBrowserAliasDataSource::OnAssetLoaded(UObject * InAsset)
```

AST · строки 882–891

```
884 Если (InAsset && !InAsset->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing))
886   Объявляет — const FAssetData LoadedAssetData(InAsset);
887   Вызывает ReconcileAliasesFromMetaData(LoadedAssetData)
888   Вызывает UpdateAliasesCachedAssetData(LoadedAssetData)
889   Вызывает MakeItemModifiedUpdate(InAsset)
```

<a id="sym-166162"></a>

## UContentBrowserAliasDataSource::OnObjectPropertyChanged

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 893 · function

```
void UContentBrowserAliasDataSource::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 893–901

```
895 Если (InObject && InObject->IsAsset() && AliasesForObjectPath.Contains(InObject))
897   Объявляет — const FAssetData LoadedAssetData(InObject);
898   Вызывает UpdateAliasesCachedAssetData(LoadedAssetData)
899   Вызывает MakeItemModifiedUpdate(InObject)
```

<a id="sym-166163"></a>

## UContentBrowserAliasDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 903 · function

```
bool UContentBrowserAliasDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

Возвращает результат ContentBrowserAssetData::GetItemAttribute с аргументами ContentBrowserModule, this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает ContentBrowserAssetData::GetItemAttribute(ContentBrowserModule, this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue)
```

<a id="sym-166164"></a>

## UContentBrowserAliasDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 908 · function

```
bool UContentBrowserAliasDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

Возвращает результат ContentBrowserAssetData::GetItemAttributes с аргументами this, InItem, InIncludeMetaData, OutAttributeValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–911

```
910 Возвращает ContentBrowserAssetData::GetItemAttributes(this, InItem, InIncludeMetaData, OutAttributeValues)
```

<a id="sym-166165"></a>

## UContentBrowserAliasDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 913 · function

```
bool UContentBrowserAliasDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

AST · строки 913–920

```
915 Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
917   Возвращает ContentBrowserAssetData::GetItemPhysicalPath(this, InItem, OutDiskPath)
919 Возвращает false
```

<a id="sym-166166"></a>

## UContentBrowserAliasDataSource::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 922 · function

```
bool UContentBrowserAliasDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

Возвращает результат ContentBrowserAssetData::IsItemDirty с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает ContentBrowserAssetData::IsItemDirty(this, InItem)
```

<a id="sym-166167"></a>

## UContentBrowserAliasDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 927 · function

```
bool UContentBrowserAliasDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 927–956

```
929 Если (TSharedPtr<const FContentBrowserAliasItemDataPayload> AliasPayload = StaticCastSharedPtr<const FContentBrowserAliasItemDataPayload>(InItem.GetPayload()))
932   Объявляет — const TSharedRef<FPathPermissionList>& WritableFolderFilter = AssetTools->GetWritableFolderPermissionList();
933   Если (!WritableFolderFilter->PassesStartsWithFilter(AliasPayload->Alias.Value))
935     Если (OutErrorMsg)
937       Записывает в *OutErrorMsg значение FText::Format(NSLOCTEXT("ContentBrowserAliasDataSource", "Error_FolderIsLocked", "Alias asset '{0}' is in a read only folder. Unable to edit read only assets."), FText::FromName(AliasPayload->Alias.Value))
939     Возвращает false
942   Если (UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem())
944     Объявляет — const TSharedRef<FPathPermissionList>& EditableFolderFilter = ContentBrowserDataSubsystem->GetEditableFolderPermissionList();
945     Если (!EditableFolderFilter->PassesStartsWithFilter(AliasPayload->Alias.Value))
947       Если (OutErrorMsg)
949         Записывает в *OutErrorMsg значение FText::Format(NSLOCTEXT("ContentBrowserAliasDataSource", "Error_FolderIsNotEditable", "Alias asset '{0}' is in a folder that does not allow edits. Unable to edit read only assets."), FText::FromName(AliasPayload->Alias.Value))
951       Возвращает false
955 Возвращает ContentBrowserAssetData::CanEditItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166168"></a>

## UContentBrowserAliasDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 958 · function

```
bool UContentBrowserAliasDataSource::EditItem(const FContentBrowserItemData & InItem)
```

AST · строки 958–961

```
960 Возвращает ContentBrowserAssetData::EditItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166169"></a>

## UContentBrowserAliasDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 963 · function

```
bool UContentBrowserAliasDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::EditItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает ContentBrowserAssetData::EditItems(AssetTools, this, InItems)
```

<a id="sym-166170"></a>

## UContentBrowserAliasDataSource::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 968 · function

```
bool UContentBrowserAliasDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanViewItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает ContentBrowserAssetData::CanViewItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166171"></a>

## UContentBrowserAliasDataSource::ViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 973 · function

```
bool UContentBrowserAliasDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

AST · строки 973–976

```
975 Возвращает ContentBrowserAssetData::ViewItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166172"></a>

## UContentBrowserAliasDataSource::BulkViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 978 · function

```
bool UContentBrowserAliasDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::ViewItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает ContentBrowserAssetData::ViewItems(AssetTools, this, InItems)
```

<a id="sym-166173"></a>

## UContentBrowserAliasDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 983 · function

```
bool UContentBrowserAliasDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanPreviewItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает ContentBrowserAssetData::CanPreviewItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166174"></a>

## UContentBrowserAliasDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 988 · function

```
bool UContentBrowserAliasDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

AST · строки 988–991

```
990 Возвращает ContentBrowserAssetData::PreviewItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166175"></a>

## UContentBrowserAliasDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 993 · function

```
bool UContentBrowserAliasDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::PreviewItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает ContentBrowserAssetData::PreviewItems(AssetTools, this, InItems)
```

<a id="sym-166176"></a>

## UContentBrowserAliasDataSource::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 998 · function

```
bool UContentBrowserAliasDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanSaveItem с аргументами AssetTools, this, InItem, InSaveFlags, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–1001

```
1000 Возвращает ContentBrowserAssetData::CanSaveItem(AssetTools, this, InItem, InSaveFlags, OutErrorMsg)
```

<a id="sym-166177"></a>

## UContentBrowserAliasDataSource::SaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1003 · function

```
bool UContentBrowserAliasDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 1003–1006

```
1005 Возвращает ContentBrowserAssetData::SaveItems(AssetTools, this, MakeArrayView(&InItem, 1), InSaveFlags)
```

<a id="sym-166178"></a>

## UContentBrowserAliasDataSource::BulkSaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1008 · function

```
bool UContentBrowserAliasDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

Возвращает результат ContentBrowserAssetData::SaveItems с аргументами AssetTools, this, InItems, InSaveFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1011

```
1010 Возвращает ContentBrowserAssetData::SaveItems(AssetTools, this, InItems, InSaveFlags)
```

<a id="sym-166179"></a>

## UContentBrowserAliasDataSource::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1013 · function

```
bool UContentBrowserAliasDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanPrivatizeItem с аргументами AssetTools, AssetRegistry, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает ContentBrowserAssetData::CanPrivatizeItem(AssetTools, AssetRegistry, this, InItem, OutErrorMsg)
```

<a id="sym-166180"></a>

## UContentBrowserAliasDataSource::PrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1018 · function

```
bool UContentBrowserAliasDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

AST · строки 1018–1021

```
1020 Возвращает ContentBrowserAssetData::PrivatizeItems(AssetTools, AssetRegistry, this, MakeArrayView(&InItem, 1), InAssetAccessSpecifier)
```

<a id="sym-166181"></a>

## UContentBrowserAliasDataSource::BulkPrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1023 · function

```
bool UContentBrowserAliasDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

Возвращает результат ContentBrowserAssetData::PrivatizeItems с аргументами AssetTools, AssetRegistry, this, InItems, InAssetAccessSpecifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1023–1026

```
1025 Возвращает ContentBrowserAssetData::PrivatizeItems(AssetTools, AssetRegistry, this, InItems, InAssetAccessSpecifier)
```

<a id="sym-166182"></a>

## UContentBrowserAliasDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1028 · function

```
bool UContentBrowserAliasDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1028–1035

```
1030 Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
1032   Возвращает ContentBrowserAssetData::AppendItemReference(AssetRegistry, this, InItem, InOutStr)
1034 Возвращает false
```

<a id="sym-166183"></a>

## UContentBrowserAliasDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1037 · function

```
bool UContentBrowserAliasDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1037–1044

```
1039 Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
1041   Возвращает ContentBrowserAssetData::AppendItemObjectPath(AssetRegistry, this, InItem, InOutStr)
1043 Возвращает false
```

<a id="sym-166184"></a>

## UContentBrowserAliasDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1046 · function

```
bool UContentBrowserAliasDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1046–1053

```
1048 Если (InItem.GetItemType() == EContentBrowserItemFlags::Type_File)
1050   Возвращает ContentBrowserAssetData::AppendItemPackageName(AssetRegistry, this, InItem, InOutStr)
1052 Возвращает false
```

<a id="sym-166185"></a>

## UContentBrowserAliasDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1055 · function

```
bool UContentBrowserAliasDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

Возвращает результат ContentBrowserAssetData::UpdateItemThumbnail с аргументами this, InItem, InThumbnail. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1058

```
1057 Возвращает ContentBrowserAssetData::UpdateItemThumbnail(this, InItem, InThumbnail)
```

<a id="sym-166186"></a>

## UContentBrowserAliasDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1060 · function

```
bool UContentBrowserAliasDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

AST · строки 1060–1068

```
1062 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = ContentBrowserAssetData::GetAssetFileItemPayload(this, InItem))
1064   Записывает в OutCollectionId значение AssetPayload->GetAssetData().GetSoftObjectPath()
1065   Возвращает true
1067 Возвращает false
```

<a id="sym-166187"></a>

## UContentBrowserAliasDataSource::GetItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1070 · function

```
bool UContentBrowserAliasDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

Возвращает результат ContentBrowserAssetData::GetAssetAccessSpecifier с аргументами this, InItem, OutAssetAccessSpecifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает ContentBrowserAssetData::GetAssetAccessSpecifier(this, InItem, OutAssetAccessSpecifier)
```

<a id="sym-166188"></a>

## UContentBrowserAliasDataSource::CanModifyItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1075 · function

```
bool UContentBrowserAliasDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

Возвращает результат ContentBrowserAssetData::CanModifyAssetAccessSpecifier с аргументами AssetTools, this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1078

```
1077 Возвращает ContentBrowserAssetData::CanModifyAssetAccessSpecifier(AssetTools, this, InItem)
```

<a id="sym-166189"></a>

## UContentBrowserAliasDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1080 · function

```
bool UContentBrowserAliasDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1080–1083

```
1082 Возвращает false
```

<a id="sym-166190"></a>

## UContentBrowserAliasDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1085 · function

```
bool UContentBrowserAliasDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

AST · строки 1085–1093

```
1087 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = ContentBrowserAssetData::GetAssetFileItemPayload(this, InItem))
1089   Записывает в OutAssetData значение AssetPayload->GetAssetData()
1090   Возвращает true
1092 Возвращает false
```

<a id="sym-166191"></a>

## UContentBrowserAliasDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1095 · function

```
bool UContentBrowserAliasDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1095–1098

```
1097 Возвращает false
```

<a id="sym-166192"></a>

## UContentBrowserAliasDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1100 · function

```
bool UContentBrowserAliasDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1100–1103

```
1102 Возвращает false
```

<a id="sym-166193"></a>

## UContentBrowserAliasDataSource::RemoveUnusedCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1105 · function

```
void UContentBrowserAliasDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

Передаёт управление FilterCache.RemoveUnusedCachedData с аргументами IDOwner, InVirtualPathsInUse, DataFilter. Сам вызов записан как отдельная инструкция.

AST · строки 1105–1108

```
1107 Вызывает FilterCache.RemoveUnusedCachedData(IDOwner, InVirtualPathsInUse, DataFilter)
```

<a id="sym-166194"></a>

## UContentBrowserAliasDataSource::ClearCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1110 · function

```
void UContentBrowserAliasDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

Передаёт управление FilterCache.ClearCachedData с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

AST · строки 1110–1113

```
1112 Вызывает FilterCache.ClearCachedData(IDOwner)
```

<a id="sym-166195"></a>

## UContentBrowserAliasDataSource::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1115 · function

```
FContentBrowserItemData UContentBrowserAliasDataSource::CreateAssetFolderItem(const FName InInternalFolderPath)
```

AST · строки 1115–1129

```
1117 Объявляет — FName VirtualizedPath;
1118 Вызывает TryConvertInternalPathToVirtual(InInternalFolderPath, VirtualizedPath)
1120 Объявляет — const FString FolderItemName = FPackageName::GetShortName(InInternalFolderPath);
1121 Возвращает FContentBrowserItemData( this, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Asset, VirtualizedPath, *FolderItemName, AliasFolderDisplayNames.FindRef(InInternalFolderPath), MakeShared<FContentBrowserAssetFolderItemDataPayload>(InInternalFolderPath), { InInternalFolderPath })
```

<a id="sym-166196"></a>

## UContentBrowserAliasDataSource::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSource.cpp, строка 1131 · function

```
FContentBrowserItemData UContentBrowserAliasDataSource::CreateAssetFileItem(const FContentBrowserUniqueAlias & Alias)
```

AST · строки 1131–1153

```
1133 Объявляет — const FAliasData* AliasData = AllAliases.Find(Alias);
1135 Если (AliasData)
1137   Вызывает LLM_SCOPE(ELLMTag::UI)
1138   Объявляет — FName VirtualizedPath;
1139   Вызывает TryConvertInternalPathToVirtual(AliasData->InternalPath, VirtualizedPath)
1143   Возвращает FContentBrowserItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset, VirtualizedPath, AliasData->AssetData.AssetName, AliasData->AliasDisplayName, MakeShared<FContentBrowserAliasItemDataPayload>(AliasData->AssetData, Alias), { AliasData->InternalPath })
1152 Возвращает FContentBrowserItemData()
```

<a id="sym-166197"></a>

## FContentBrowserAliasDataSourceModule::StartupModule

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSourceModule.cpp, строка 5 · function

```
void FContentBrowserAliasDataSourceModule::StartupModule()
```

AST · строки 5–11

```
7 Вызывает UObject::GetMetaDataTagsForAssetRegistry().Add(UContentBrowserAliasDataSource::AliasTagName)
9 Вызывает AliasDataSource.Reset(NewObject<UContentBrowserAliasDataSource>(GetTransientPackage(), "AliasData"))
10 Вызывает AliasDataSource->Initialize()
```

<a id="sym-166198"></a>

## FContentBrowserAliasDataSourceModule::PreUnloadCallback

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSourceModule.cpp, строка 13 · function

```
void FContentBrowserAliasDataSourceModule::PreUnloadCallback()
```

Передаёт управление AliasDataSource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает AliasDataSource.Reset()
```

<a id="sym-166199"></a>

## FContentBrowserAliasDataSourceModule::TryGetAliasDataSource

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSourceModule.cpp, строка 18 · function

```
UContentBrowserAliasDataSource * FContentBrowserAliasDataSourceModule::TryGetAliasDataSource()
```

AST · строки 18–33

```
21 Если (!GExitPurge)
23   Если (UContentBrowserAliasDataSource* Obj = AliasDataSource.Get())
25     Если (IsValid(Obj))
27       Возвращает Obj
32 Возвращает nullptr
```

<a id="sym-166200"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Private/ContentBrowserAliasDataSourceModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FContentBrowserAliasDataSourceModule,ContentBrowserAliasDataSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-166201"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentBrowserAliasDataSource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-166202"></a>

## FContentBrowserAliasItemDataPayload::FContentBrowserAliasItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 32 · function

```
FContentBrowserAliasItemDataPayload::FContentBrowserAliasItemDataPayload(const FAssetData & InAssetData,const FContentBrowserUniqueAlias & InAlias)
```

AST · строки 32–35

```
33 Инициализирует — : FContentBrowserAssetFileItemDataPayload(InAssetData), Alias(InAlias)
34 Пустое тело функции.
```

<a id="sym-166203"></a>

## UContentBrowserAliasDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 58 · prototype

```
UE_API void UContentBrowserAliasDataSource::Initialize(const bool InAutoRegister=true)
```

[Разбор связанной реализации](symbols-0167.md#sym-166110)

Комментарий исходника

```
~ Begin UContentBrowserDataSource interface
```

<a id="sym-166204"></a>

## UContentBrowserAliasDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 59 · prototype

```
UE_API void UContentBrowserAliasDataSource::Shutdown()
```

[Разбор связанной реализации](symbols-0167.md#sym-166111)

<a id="sym-166205"></a>

## UContentBrowserAliasDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 61 · prototype

```
UE_API void UContentBrowserAliasDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166114)

<a id="sym-166206"></a>

## UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 62 · prototype

```
UE_API void UContentBrowserAliasDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166118)

<a id="sym-166207"></a>

## UContentBrowserAliasDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 63 · prototype

```
UE_API void UContentBrowserAliasDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166121)

<a id="sym-166208"></a>

## UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 64 · prototype

```
UE_API void UContentBrowserAliasDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166122)

<a id="sym-166209"></a>

## UContentBrowserAliasDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 66 · prototype

```
UE_API bool UContentBrowserAliasDataSource::IsFolderVisible(const FName Path,const EContentBrowserIsFolderVisibleFlags Flags,const FContentBrowserFolderContentsFilter & ContentsFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166124)

<a id="sym-166210"></a>

## UContentBrowserAliasDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 68 · prototype

```
UE_API bool UContentBrowserAliasDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166125)

<a id="sym-166211"></a>

## UContentBrowserAliasDataSource::GetAliasesForPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 71 · prototype

```
UE_API TArray<FContentBrowserItemPath> UContentBrowserAliasDataSource::GetAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166127)

<a id="sym-166212"></a>

## UContentBrowserAliasDataSource::GetItemAliasedPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 72 · prototype

```
UE_API bool UContentBrowserAliasDataSource::GetItemAliasedPath(const FContentBrowserItemData & InItemData,FSoftObjectPath & OutObjectPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166128)

<a id="sym-166213"></a>

## UContentBrowserAliasDataSource::HasAliasesForPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 74 · prototype

```
UE_API bool UContentBrowserAliasDataSource::HasAliasesForPath(const FSoftObjectPath & InInternalPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166129)

<a id="sym-166214"></a>

## UContentBrowserAliasDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 76 · prototype

```
UE_API bool UContentBrowserAliasDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166163)

<a id="sym-166215"></a>

## UContentBrowserAliasDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 77 · prototype

```
UE_API bool UContentBrowserAliasDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166164)

<a id="sym-166216"></a>

## UContentBrowserAliasDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 78 · prototype

```
UE_API bool UContentBrowserAliasDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166165)

<a id="sym-166217"></a>

## UContentBrowserAliasDataSource::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 79 · prototype

```
UE_API bool UContentBrowserAliasDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166166)

<a id="sym-166218"></a>

## UContentBrowserAliasDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 81 · prototype

```
UE_API bool UContentBrowserAliasDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166167)

<a id="sym-166219"></a>

## UContentBrowserAliasDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 82 · prototype

```
UE_API bool UContentBrowserAliasDataSource::EditItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166168)

<a id="sym-166220"></a>

## UContentBrowserAliasDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 83 · prototype

```
UE_API bool UContentBrowserAliasDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166169)

<a id="sym-166221"></a>

## UContentBrowserAliasDataSource::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 85 · prototype

```
UE_API bool UContentBrowserAliasDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166170)

<a id="sym-166222"></a>

## UContentBrowserAliasDataSource::ViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 86 · prototype

```
UE_API bool UContentBrowserAliasDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166171)

<a id="sym-166223"></a>

## UContentBrowserAliasDataSource::BulkViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 87 · prototype

```
UE_API bool UContentBrowserAliasDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166172)

<a id="sym-166224"></a>

## UContentBrowserAliasDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 89 · prototype

```
UE_API bool UContentBrowserAliasDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166173)

<a id="sym-166225"></a>

## UContentBrowserAliasDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 90 · prototype

```
UE_API bool UContentBrowserAliasDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166174)

<a id="sym-166226"></a>

## UContentBrowserAliasDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 91 · prototype

```
UE_API bool UContentBrowserAliasDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166175)

<a id="sym-166227"></a>

## UContentBrowserAliasDataSource::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 93 · prototype

```
UE_API bool UContentBrowserAliasDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166176)

<a id="sym-166228"></a>

## UContentBrowserAliasDataSource::SaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 94 · prototype

```
UE_API bool UContentBrowserAliasDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166177)

<a id="sym-166229"></a>

## UContentBrowserAliasDataSource::BulkSaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 95 · prototype

```
UE_API bool UContentBrowserAliasDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166178)

<a id="sym-166230"></a>

## UContentBrowserAliasDataSource::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 97 · prototype

```
UE_API bool UContentBrowserAliasDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166179)

<a id="sym-166231"></a>

## UContentBrowserAliasDataSource::PrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 98 · prototype

```
UE_API bool UContentBrowserAliasDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-0167.md#sym-166180)

<a id="sym-166232"></a>

## UContentBrowserAliasDataSource::BulkPrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 99 · prototype

```
UE_API bool UContentBrowserAliasDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-0167.md#sym-166181)

<a id="sym-166233"></a>

## UContentBrowserAliasDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 101 · prototype

```
UE_API bool UContentBrowserAliasDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166182)

<a id="sym-166234"></a>

## UContentBrowserAliasDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 102 · prototype

```
UE_API bool UContentBrowserAliasDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166183)

<a id="sym-166235"></a>

## UContentBrowserAliasDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 103 · prototype

```
UE_API bool UContentBrowserAliasDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166184)

<a id="sym-166236"></a>

## UContentBrowserAliasDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 104 · prototype

```
UE_API bool UContentBrowserAliasDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0167.md#sym-166185)

<a id="sym-166237"></a>

## UContentBrowserAliasDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 106 · prototype

```
UE_API bool UContentBrowserAliasDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

[Разбор связанной реализации](symbols-0167.md#sym-166186)

<a id="sym-166238"></a>

## UContentBrowserAliasDataSource::GetItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 108 · prototype

```
bool UContentBrowserAliasDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-0167.md#sym-166187)

<a id="sym-166239"></a>

## UContentBrowserAliasDataSource::CanModifyItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 109 · prototype

```
bool UContentBrowserAliasDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166188)

<a id="sym-166240"></a>

## UContentBrowserAliasDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 112 · prototype

```
UE_API bool UContentBrowserAliasDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166189)

Комментарий исходника

```
Legacy functions seem necessary for FrontendFilters to work
```

<a id="sym-166241"></a>

## UContentBrowserAliasDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 113 · prototype

```
UE_API bool UContentBrowserAliasDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166190)

<a id="sym-166242"></a>

## UContentBrowserAliasDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 114 · prototype

```
UE_API bool UContentBrowserAliasDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166191)

<a id="sym-166243"></a>

## UContentBrowserAliasDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 115 · prototype

```
UE_API bool UContentBrowserAliasDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166192)

<a id="sym-166244"></a>

## UContentBrowserAliasDataSource::RemoveUnusedCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 118 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166193)

<a id="sym-166245"></a>

## UContentBrowserAliasDataSource::ClearCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 120 · prototype

```
UE_API void UContentBrowserAliasDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-0167.md#sym-166194)

<a id="sym-166246"></a>

## UContentBrowserAliasDataSource::AddAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 130 · prototype

```
UE_API void UContentBrowserAliasDataSource::AddAliases(const FAssetData & Asset,const TArray<FName> & Aliases,const bool bInIsFromMetaData=false,const bool bSkipPrimaryAssetValidation=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166130)

Комментарий исходника

```
Add a list of aliases for a given asset.

@param Asset 						The asset to add aliases for.
@param Aliases 						The aliases to add
@param bInIsFromMetaData 			Should only be `true` if the list of aliases came from the `AliasTagName` metadata.
@param bSkipPrimaryAssetValidation 	Use this if the asset being added is not a primary asset/is a re-director but should still be included in the Content Browser. (e.g. Verse classes)
```

<a id="sym-166247"></a>

## UContentBrowserAliasDataSource::AddAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 131 · prototype

```
UE_API void UContentBrowserAliasDataSource::AddAliases(const FAssetData & Asset,const TArray<FContentBrowserLocalizedAlias> & Aliases,const bool bInIsFromMetaData=false,const bool bSkipPrimaryAssetValidation=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166131)

<a id="sym-166248"></a>

## UContentBrowserAliasDataSource::AddAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 133 · prototype

```
UE_API void UContentBrowserAliasDataSource::AddAlias(const FAssetData & Asset,const FName Alias,const bool bInIsFromMetaData=false,const bool bSkipPrimaryAssetValidation=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166133)

Комментарий исходника

```
Add an alias for a given asset. bInIsFromMetaData should only be true if the alias came from the AliasTagName metadata.
```

<a id="sym-166249"></a>

## UContentBrowserAliasDataSource::AddAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 134 · prototype

```
UE_API void UContentBrowserAliasDataSource::AddAlias(const FAssetData & Asset,const FContentBrowserLocalizedAlias & Alias,const bool bInIsFromMetaData=false,const bool bSkipPrimaryAssetValidation=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166134)

<a id="sym-166250"></a>

## UContentBrowserAliasDataSource::RemoveAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 136 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveAlias(const FSoftObjectPath & ObjectPath,const FName Alias)
```

[Разбор связанной реализации](symbols-0167.md#sym-166142)

Комментарий исходника

```
Remove the given alias from the data source
```

<a id="sym-166251"></a>

## UContentBrowserAliasDataSource::RemoveAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 138 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveAliases(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166147)

Комментарий исходника

```
Remove all aliases for the given object
```

<a id="sym-166252"></a>

## UContentBrowserAliasDataSource::RemoveAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 140 · function

```
void UContentBrowserAliasDataSource::RemoveAliases(const FAssetData & Asset)
```

AST · строки 140–140

```
140 Вызывает RemoveAliases(Asset.GetSoftObjectPath())
```

<a id="sym-166253"></a>

## UContentBrowserAliasDataSource::RemoveAlias

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 143 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveAlias(const FName ObjectPath,const FName Alias)
```

[Разбор связанной реализации](symbols-0167.md#sym-166141)

<a id="sym-166254"></a>

## UContentBrowserAliasDataSource::RemoveAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 145 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveAliases(const FName ObjectPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166146)

<a id="sym-166255"></a>

## UContentBrowserAliasDataSource::AddAliasFolderDisplayName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 151 · prototype

```
UE_API void UContentBrowserAliasDataSource::AddAliasFolderDisplayName(const FName AliasFolder,const FText & DisplayName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166143)

Комментарий исходника

```
Add a display name override for the given alias folder, eg /MyAliases.
@note To provide a display name override for an alias itself, use the overloads that take a FContentBrowserLocalizedAlias.
```

<a id="sym-166256"></a>

## UContentBrowserAliasDataSource::RemoveAliasFolderDisplayName

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 155 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveAliasFolderDisplayName(const FName AliasFolder)
```

[Разбор связанной реализации](symbols-0167.md#sym-166144)

Комментарий исходника

```
Remove a display name override for the given alias folder, eg /MyAliases.
```

<a id="sym-166257"></a>

## UContentBrowserAliasDataSource::RebuildAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 158 · prototype

```
UE_API void UContentBrowserAliasDataSource::RebuildAliases()
```

[Разбор связанной реализации](symbols-0167.md#sym-166145)

Комментарий исходника

```
When called, removes all aliases and triggers delegate for various systems to re-add aliases
```

<a id="sym-166258"></a>

## UContentBrowserAliasDataSource::OnRebuildAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 161 · function

```
FSimpleMulticastDelegate & UContentBrowserAliasDataSource::OnRebuildAliases()
```

Границы Ctags · строки 161–161

```
161 Возвращает RebuildAliasesDelegate
```

<a id="sym-166259"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesFromMetaData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 164 · prototype

```
UE_API void UContentBrowserAliasDataSource::ReconcileAliasesFromMetaData(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0167.md#sym-166150)

Комментарий исходника

```
Get all aliases from metadata for the given asset, then calls AddAlias or RemoveAlias for every alias that doesn't match the stored data.
```

<a id="sym-166260"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 166 · prototype

```
UE_API void UContentBrowserAliasDataSource::ReconcileAliasesForAsset(const FAssetData & Asset,const TArray<FName> & NewAliases)
```

[Разбор связанной реализации](symbols-0167.md#sym-166151)

Комментарий исходника

```
Calls AddAlias or RemoveAlias for every alias that doesn't match the stored data for the given asset.
```

<a id="sym-166261"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 167 · prototype

```
UE_API void UContentBrowserAliasDataSource::ReconcileAliasesForAsset(const FAssetData & Asset,const TArray<FContentBrowserLocalizedAlias> & NewAliases)
```

[Разбор связанной реализации](symbols-0167.md#sym-166152)

<a id="sym-166262"></a>

## UContentBrowserAliasDataSource::LogAliases

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 170 · prototype

```
UE_API void UContentBrowserAliasDataSource::LogAliases() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166155)

Комментарий исходника

```
Logs all the content browser aliases
```

<a id="sym-166263"></a>

## UContentBrowserAliasDataSource::SetFilterShouldMatchCollectionContent

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 172 · prototype

```
UE_API void UContentBrowserAliasDataSource::SetFilterShouldMatchCollectionContent(bool bInFilterShouldMatchCollectionContent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166157)

<a id="sym-166264"></a>

## UContentBrowserAliasDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 175 · prototype

```
UE_API void UContentBrowserAliasDataSource::BuildRootPathVirtualTree()
```

[Разбор связанной реализации](symbols-0167.md#sym-166112)

<a id="sym-166265"></a>

## UContentBrowserAliasDataSource::AddAliasImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 179 · prototype

```
void UContentBrowserAliasDataSource::AddAliasImpl(const FAssetData & Asset,const AliasType & Alias,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

[Разбор связанной реализации](symbols-0167.md#sym-166135)

<a id="sym-166266"></a>

## UContentBrowserAliasDataSource::AddAliasesImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 181 · prototype

```
void UContentBrowserAliasDataSource::AddAliasesImpl(const FAssetData & Asset,const TArray<AliasType> & Aliases,const bool bInIsFromMetaData,const bool bSkipPrimaryAssetValidation)
```

[Разбор связанной реализации](symbols-0167.md#sym-166132)

<a id="sym-166267"></a>

## UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 183 · prototype

```
void UContentBrowserAliasDataSource::ReconcileAliasesForAssetImpl(const FAssetData & Asset,const TArray<AliasType> & NewAliases)
```

[Разбор связанной реализации](symbols-0167.md#sym-166153)

<a id="sym-166268"></a>

## UContentBrowserAliasDataSource::OnAssetAdded

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 185 · prototype

```
UE_API void UContentBrowserAliasDataSource::OnAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166148)

<a id="sym-166269"></a>

## UContentBrowserAliasDataSource::OnAssetRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 186 · prototype

```
UE_API void UContentBrowserAliasDataSource::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166149)

<a id="sym-166270"></a>

## UContentBrowserAliasDataSource::OnAssetUpdated

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 187 · prototype

```
UE_API void UContentBrowserAliasDataSource::OnAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166158)

<a id="sym-166271"></a>

## UContentBrowserAliasDataSource::OnAssetLoaded

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 188 · prototype

```
UE_API void UContentBrowserAliasDataSource::OnAssetLoaded(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0167.md#sym-166161)

<a id="sym-166272"></a>

## UContentBrowserAliasDataSource::OnObjectPropertyChanged

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 189 · prototype

```
UE_API void UContentBrowserAliasDataSource::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0167.md#sym-166162)

<a id="sym-166273"></a>

## UContentBrowserAliasDataSource::RemoveFoldersRecursively

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 192 · prototype

```
UE_API void UContentBrowserAliasDataSource::RemoveFoldersRecursively(FStringView LeafFolder)
```

[Разбор связанной реализации](symbols-0167.md#sym-166138)

Комментарий исходника

```
Helper function to remove a folder from the PathTree including all parent folders that are now empty as a result of the removal
```

<a id="sym-166274"></a>

## UContentBrowserAliasDataSource::UpdateAliasesCachedAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 194 · prototype

```
UE_API void UContentBrowserAliasDataSource::UpdateAliasesCachedAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166159)

<a id="sym-166275"></a>

## UContentBrowserAliasDataSource::MakeItemModifiedUpdate

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 195 · prototype

```
UE_API void UContentBrowserAliasDataSource::MakeItemModifiedUpdate(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166160)

<a id="sym-166276"></a>

## UContentBrowserAliasDataSource::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 197 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAliasDataSource::CreateAssetFolderItem(const FName InFolderPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166195)

<a id="sym-166277"></a>

## UContentBrowserAliasDataSource::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 198 · prototype

```
UE_API FContentBrowserItemData UContentBrowserAliasDataSource::CreateAssetFileItem(const FContentBrowserUniqueAlias & Alias)
```

[Разбор связанной реализации](symbols-0167.md#sym-166196)

<a id="sym-166278"></a>

## UContentBrowserAliasDataSource::FAliasData::FAliasData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 206 · function

```
UContentBrowserAliasDataSource::FAliasData::FAliasData()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-166279"></a>

## UContentBrowserAliasDataSource::FAliasData::FAliasData

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 207 · function

```
UContentBrowserAliasDataSource::FAliasData::FAliasData(const FAssetData & InAssetData,const FName InPackagePath,const FText & InDisplayName,const bool bInIsFromMetaData=false)
```

AST · строки 207–228

```
208 Инициализирует — : AssetData(InAssetData), PackagePath(InPackagePath), AliasDisplayName(InDisplayName), bIsFromMetaData(bInIsFromMetaData)
210 Объявляет — FNameBuilder AssetNameBuilder(InAssetData.AssetName);
214 Объявляет — FNameBuilder AssetPathBuilder;
215 Вызывает InAssetData.AppendObjectPath(AssetPathBuilder)
216 Вызывает AssetNameBuilder.Appendf(TEXT("_%08X"), GetTypeHash(AssetPathBuilder.ToView()))
219 Объявляет — FNameBuilder PathBuilder(PackagePath);
220 Операция — PathBuilder << TEXT('/')
221 Операция — PathBuilder << AssetNameBuilder.ToView()
222 Записывает в PackageName значение FName(PathBuilder.ToView())
224 Операция — PathBuilder << TEXT('.')
225 Операция — PathBuilder << AssetNameBuilder.ToView()
226 Записывает в InternalPath значение FName(PathBuilder.ToView())
```

<a id="sym-166280"></a>

## UContentBrowserAliasDataSource::DoesAliasPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSource.h, строка 243 · prototype

```
UE_API bool UContentBrowserAliasDataSource::DoesAliasPassFilter(const FAliasData & AliasData,const FContentBrowserCompiledAssetDataFilter & Filter) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166126)

<a id="sym-166281"></a>

## FContentBrowserAliasDataSourceModule::StartupModule

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSourceModule.h, строка 12 · prototype

```
void FContentBrowserAliasDataSourceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0167.md#sym-166197)

<a id="sym-166282"></a>

## FContentBrowserAliasDataSourceModule::PreUnloadCallback

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSourceModule.h, строка 13 · prototype

```
void FContentBrowserAliasDataSourceModule::PreUnloadCallback()
```

[Разбор связанной реализации](symbols-0167.md#sym-166198)

<a id="sym-166283"></a>

## FContentBrowserAliasDataSourceModule::GetAliasDataSource

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSourceModule.h, строка 16 · function

```
TWeakObjectPtr<UContentBrowserAliasDataSource> FContentBrowserAliasDataSourceModule::GetAliasDataSource()
```

Возвращает результат AliasDataSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает AliasDataSource.Get()
```

<a id="sym-166284"></a>

## FContentBrowserAliasDataSourceModule::TryGetAliasDataSource

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserAliasDataSourceModule.h, строка 18 · prototype

```
UContentBrowserAliasDataSource * FContentBrowserAliasDataSourceModule::TryGetAliasDataSource()
```

[Разбор связанной реализации](symbols-0167.md#sym-166199)

<a id="sym-166285"></a>

## FContentBrowserLocalizedAlias::operator ==

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserLocalizedAlias.h, строка 14 · function

```
bool FContentBrowserLocalizedAlias::operator ==(const FContentBrowserLocalizedAlias & Other) const
```

Результат определяет оператор == для левого операнда Alias и правого операнда Other.Alias.

AST · строки 14–17

```
16 Возвращает Alias == Other.Alias
```

<a id="sym-166286"></a>

## FContentBrowserLocalizedAlias::operator !=

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserLocalizedAlias.h, строка 19 · function

```
bool FContentBrowserLocalizedAlias::operator !=(const FContentBrowserLocalizedAlias & Other) const
```

Результат определяет оператор != для левого операнда Alias и правого операнда Other.Alias.

AST · строки 19–22

```
21 Возвращает Alias != Other.Alias
```

<a id="sym-166287"></a>

## GetTypeHash

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/Public/ContentBrowserLocalizedAlias.h, строка 24 · function

```
uint32 GetTypeHash(const FContentBrowserLocalizedAlias & This)
```

Возвращает результат GetTypeHash с аргументами This.Alias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetTypeHash(This.Alias)
```

<a id="sym-166288"></a>

## FAssetFileContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 82 · function

```
void FAssetFileContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FAssetData> & InSelectedAssets,const FOnShowAssetsInPathsView & InOnShowAssetsInPathsView)
```

AST · строки 82–103

```
84 Записывает в SelectedAssets значение InSelectedAssets
85 Записывает в OnShowAssetsInPathsView значение InOnShowAssetsInPathsView
88 Объявляет — const UContentBrowserDataMenuContext_FileMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
89 Если (Context && Context->bContainsUnsupportedAssets)
91   Завершает вызов без значения
94 Если (Context)
96   Записывает в OnRefreshView значение Context->OnRefreshView
99 Если (SelectedAssets.Num() > 0)
101   Вызывает AddMenuOptions(InMenu)
```

<a id="sym-166289"></a>

## FAssetFileContextMenu::AddMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 105 · function

```
void FAssetFileContextMenu::AddMenuOptions(UToolMenu * Menu)
```

AST · строки 105–127

```
107 Объявляет — const UContentBrowserDataMenuContext_FileMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
108 Вызывает checkf(Context, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
110 Записывает в ParentWidget значение Context->ParentWidget
114 Вызывает CacheCanExecuteVars()
117 Если (Context->bCanBeModified)
119   Вызывает AddImportedAssetMenuOptions(Menu)
123 Вызывает AddCommonMenuOptions(Menu)
126 Вызывает AddDocumentationMenuOptions(Menu)
```

<a id="sym-166290"></a>

## FAssetFileContextMenu::AddImportedAssetMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 129 · function

```
bool FAssetFileContextMenu::AddImportedAssetMenuOptions(UToolMenu * Menu)
```

AST · строки 129–274

```
131 Если (AreImportedAssetActionsVisible())
133   Объявляет — FToolMenuSection& Section = Menu->AddSection("ImportedAssetActions", LOCTEXT("ImportedAssetActionsMenuHeading", "Imported Asset"));
134   Записывает в Section.InsertPosition значение FToolMenuInsert("CommonAssetActions", EToolMenuInsertType::Before)
136   Объявляет — auto CreateSubMenu = [this](UToolMenu* SubMenu, bool bReimportWithNewFile) { //Get the data, we cannot use the closure since the lambda will be call when the function scope will be gone TArray<FString> ResolvedFilePaths; TArray<FString> SourceFileLabels; int32 ValidSelectedAssetCount = 0; GetSelectedAssetSourceFilePaths(ResolvedFilePaths, SourceFileLabels, ValidSelectedAssetCount); if (SourceFileLabels.Num() > 0 ) { FToolMenuSection& SubSection = SubMenu->AddSection("Section"); for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFileLabels.Num(); ++SourceFileIndex) { FText ReimportLabel = FText::Format(LOCTEXT("ReimportNoLabel", "SourceFile {0}"), SourceFileIndex); FText ReimportLabelTooltip; if (ValidSelectedAssetCount == 1) { ReimportLabelTooltip = FText::Format(LOCTEXT("ReimportNoLabelTooltip", "Reimport File: {0}"), FText::FromString(ResolvedFilePaths[SourceFileIndex])); } if (SourceFileLabels[SourceFileIndex].Len() > 0) { ReimportLabel = FText::Format(LOCTEXT("ReimportLabel", "{0}"), FText::FromString(SourceFileLabels[SourceFileIndex])); if (ValidSelectedAssetCount == 1) { ReimportLabelTooltip = FText::Format(LOCTEXT("ReimportLabelTooltip", "Reimport {0} File: {1}"), FText::FromString(SourceFileLabels[SourceFileIndex]), FText::FromString(ResolvedFilePaths[SourceFileIndex])); } } if (bReimportWithNewFile) { SubSection.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimportWithNewFile, SourceFileIndex), FCanExecuteAction() ) ); } else { SubSection.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimport, SourceFileIndex), FCanExecuteAction() ) ); } } } };
193   Объявляет — TArray<FString> ResolvedFilePaths;
194   Объявляет — TArray<FString> SourceFileLabels;
195   Объявляет — int32 ValidSelectedAssetCount = 0;
196   Вызывает GetSelectedAssetSourceFilePaths(ResolvedFilePaths, SourceFileLabels, ValidSelectedAssetCount)
199   Если (ValidSelectedAssetCount == 1 && SourceFileLabels.Num() > 1)
201     Вызывает Section.AddSubMenu( "Reimport", LOCTEXT("Reimport", "Reimport"), FText(), FNewToolMenuDelegate::CreateLambda(CreateSubMenu, false), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"))
209     Вызывает Section.AddSubMenu( "ReimportWithNewFile", LOCTEXT("ReimportWithNewFile", "Reimport With New File"), FText(), FNewToolMenuDelegate::CreateLambda(CreateSubMenu, true), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"))
217   Иначе
219     Вызывает Section.AddMenuEntry( "Reimport", LOCTEXT("Reimport", "Reimport"), LOCTEXT("ReimportTooltip", "Reimport the selected asset(s) from the source file on disk."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimport, (int32)INDEX_NONE), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteReimportAssetActions, ResolvedFilePaths) ) )
229     Если (ValidSelectedAssetCount == 1)
232       Вызывает Section.AddMenuEntry( "ReimportWithNewFile", LOCTEXT("ReimportWithNewFile", "Reimport With New File"), LOCTEXT("ReimportWithNewFileTooltip", "Reimport the selected asset from a new source file on disk."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimportWithNewFile, (int32)INDEX_NONE), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteReimportAssetActions, ResolvedFilePaths) ) )
246   Вызывает Section.AddMenuEntry( "FindSourceFile", LOCTEXT("FindSourceFile", "Open Source Location"), LOCTEXT("FindSourceFileTooltip", "Opens the folder containing the source of the selected asset(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenSourceLocation"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteFindSourceInExplorer, ResolvedFilePaths), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteImportedAssetActions, ResolvedFilePaths) ) )
258   Вызывает Section.AddMenuEntry( "OpenInExternalEditor", LOCTEXT("OpenInExternalEditor", "Open In External Editor"), LOCTEXT("OpenInExternalEditorTooltip", "Open the selected asset(s) in the default external editor."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.OpenInExternalEditor"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteOpenInExternalEditor, ResolvedFilePaths), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteImportedAssetActions, ResolvedFilePaths) ) )
270   Возвращает true
273 Возвращает false
```

<a id="sym-166291"></a>

## FAssetFileContextMenu::AddImportedAssetMenuOptions::__anon082d35210102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 137 · function

```
FAssetFileContextMenu::AddImportedAssetMenuOptions::__anon082d35210102(UToolMenu* SubMenu, bool bReimportWithNewFile)
```

Лямбда AST · строки 137–191

```
136 Захват лямбды — [this]
139 Объявляет — TArray<FString> ResolvedFilePaths;
140 Объявляет — TArray<FString> SourceFileLabels;
141 Объявляет — int32 ValidSelectedAssetCount = 0;
142 Вызывает GetSelectedAssetSourceFilePaths(ResolvedFilePaths, SourceFileLabels, ValidSelectedAssetCount)
143 Если (SourceFileLabels.Num() > 0 )
145   Объявляет — FToolMenuSection& SubSection = SubMenu->AddSection("Section");
146   Цикл — for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFileLabels.Num(); ++SourceFileIndex)
148     Объявляет — FText ReimportLabel = FText::Format(LOCTEXT("ReimportNoLabel", "SourceFile {0}"), SourceFileIndex);
149     Объявляет — FText ReimportLabelTooltip;
150     Если (ValidSelectedAssetCount == 1)
152       Записывает в ReimportLabelTooltip значение FText::Format(LOCTEXT("ReimportNoLabelTooltip", "Reimport File: {0}"), FText::FromString(ResolvedFilePaths[SourceFileIndex]))
154     Если (SourceFileLabels[SourceFileIndex].Len() > 0)
156       Записывает в ReimportLabel значение FText::Format(LOCTEXT("ReimportLabel", "{0}"), FText::FromString(SourceFileLabels[SourceFileIndex]))
157       Если (ValidSelectedAssetCount == 1)
159         Записывает в ReimportLabelTooltip значение FText::Format(LOCTEXT("ReimportLabelTooltip", "Reimport {0} File: {1}"), FText::FromString(SourceFileLabels[SourceFileIndex]), FText::FromString(ResolvedFilePaths[SourceFileIndex]))
162     Если (bReimportWithNewFile)
164       Вызывает SubSection.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimportWithNewFile, SourceFileIndex), FCanExecuteAction() ) )
175     Иначе
177       Вызывает SubSection.AddMenuEntry( NAME_None, ReimportLabel, ReimportLabelTooltip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReimport, SourceFileIndex), FCanExecuteAction() ) )
```

<a id="sym-166292"></a>

## FAssetFileContextMenu::AddCommonMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 276 · function

```
bool FAssetFileContextMenu::AddCommonMenuOptions(UToolMenu * Menu)
```

AST · строки 276–316

```
278 Объявляет — UContentBrowserDataMenuContext_FileMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
279 Объявляет — const bool bCanBeModified = !Context || Context->bCanBeModified;
282 Объявляет — FToolMenuSection& Section = Menu->AddSection("CommonAssetActions", LOCTEXT("CommonAssetActionsMenuHeading", "Common"));
285 Вызывает Section.AddSubMenu( "AssetActionsSubMenu", LOCTEXT("AssetActionsSubMenuLabel", "Asset Actions"), LOCTEXT("AssetActionsSubMenuToolTip", "Other asset actions"), FNewToolMenuDelegate::CreateSP(this, &FAssetFileContextMenu::MakeAssetActionsSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP( this, &FAssetFileContextMenu::CanExecuteAssetActions ) ), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust") )
299 Если (bCanBeModified)
302   Вызывает Section.AddSubMenu( "LocalizationSubMenu", LOCTEXT("LocalizationSubMenuLabel", "Asset Localization"), LOCTEXT("LocalizationSubMenuToolTip", "Manage the localization of this asset"), FNewToolMenuDelegate::CreateSP(this, &FAssetFileContextMenu::MakeAssetLocalizationSubMenu), FUIAction(), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Localization") )
315 Возвращает true
```

<a id="sym-166293"></a>

## FAssetFileContextMenu::MakeAssetActionsSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 318 · function

```
void FAssetFileContextMenu::MakeAssetActionsSubMenu(UToolMenu * Menu)
```

AST · строки 318–591

```
320 Объявляет — FWarnIfAssetsLoadedInScope WarnIfAssetsLoaded;
322 Объявляет — UContentBrowserDataMenuContext_FileMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
323 Объявляет — const bool bCanBeModified = !Context || Context->bCanBeModified;
326 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetActionsSection");
328 Если (bCanBeModified)
331   Вызывает Section.AddMenuEntry( "CreateBlueprintUsing", LOCTEXT("CreateBlueprintUsing", "Create Blueprint Using This..."), LOCTEXT("CreateBlueprintUsingTooltip", "Create a new Blueprint and add this asset to it"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteCreateBlueprintUsing), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteCreateBlueprintUsing) ) )
344 Если (bCanBeModified && !SelectedAssets.IsEmpty())
346   Объявляет — const FContentBrowserAssetDataSourceCommands& AssetDataSourceCommands = FContentBrowserAssetDataSourceCommands::Get();
347   Вызывает Section.AddMenuEntry(AssetDataSourceCommands.CaptureThumbnail)
351 Если (bCanBeModified && CanClearCustomThumbnails())
353   Вызывает Section.AddMenuEntry( "ClearCustomThumbnail", LOCTEXT("ClearCustomThumbnail", "Clear Thumbnail"), LOCTEXT("ClearCustomThumbnailTooltip", "Clears all custom thumbnails for selected assets."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteClearThumbnail)) )
365 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetContextFindActions", LOCTEXT("AssetContextFindActionsMenuHeading", "Find"));
367 Вызывает Section.AddMenuEntry( "FindAssetInWorld", LOCTEXT("FindAssetInWorld", "Select Actors Using This Asset"), LOCTEXT("FindAssetInWorldTooltip", "Selects all actors referencing this asset."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteFindAssetInWorld), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteFindAssetInWorld) ) )
380 Если (bCanBeModified)
382   Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetContextMoveActions", LOCTEXT("AssetContextMoveActionsMenuHeading", "Move"));
383   Объявляет — const bool bCanExportAllSelectedAssets = FAssetToolsModule::GetModule().Get().CanExportAssets(SelectedAssets);
385   Если (bCanExportAllSelectedAssets)
388     Вызывает Section.AddMenuEntry( "Export", LOCTEXT("Export", "Export..."), LOCTEXT("ExportTooltip", "Export the selected assets to file."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteExport ) ) )
397     Если (SelectedAssets.Num() > 1)
399       Вызывает Section.AddMenuEntry( "BulkExport", LOCTEXT("BulkExport", "Bulk Export..."), LOCTEXT("BulkExportTooltip", "Export the selected assets to file in the selected directory"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteBulkExport ) ) )
410   Вызывает Section.AddMenuEntry( "MigrateAsset", LOCTEXT("MigrateAsset", "Migrate..."), LOCTEXT("MigrateAssetTooltip", "Copies all selected assets and their dependencies to another project"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.Migrate"), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteMigrateAsset ) ) )
421 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetContextAdvancedActions", LOCTEXT("AssetContextAdvancedActionsMenuHeading", "Advanced"));
424 Вызывает Section.AddMenuEntry( "Reload", LOCTEXT("Reload", "Reload"), LOCTEXT("ReloadTooltip", "Reload the selected assets from their file on disk."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReload), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteReload) ) )
435 Если (IsRunningHybridCookedEditor())
438   Вызывает Section.AddMenuEntry( "ReloadUncooked", LOCTEXT("ReloadUncooked", "Reload Uncooked Version"), LOCTEXT("ReloadUncookedTooltip", "Reload the selected assets from their uncooked file on disk."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteReloadUncooked), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteReloadUncooked) ) )
452 Вызывает Section.AddMenuEntry( "Load", LOCTEXT("Load", "Load"), LOCTEXT("LoadTooltip", "Loads the selected assets into memory without opening any asset editors.\nShift+Click to fully load the selected assets so that UE no longer has a write lock on their on-disk files."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteLoad), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecuteLoad) ) )
464 Если (bCanBeModified)
466   Вызывает Section.AddMenuEntry( "ReplaceReferences", LOCTEXT("ReplaceReferences", "Replace References"), LOCTEXT("ConsolidateTooltip", "Replace references to the selected assets."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteConsolidate) ) )
478 Объявляет — bool bCanUsePropertyMatrix = bCanBeModified && FModuleManager::LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" ).GetCanUsePropertyMatrix();
479 Если (bCanUsePropertyMatrix)
482   Перебор — for (const FAssetData& Asset : SelectedAssets)
484     Если (Asset.AssetClassPath == UMaterialInstanceConstant::StaticClass()->GetClassPathName() || Asset.AssetClassPath == UMaterialFunction::StaticClass()->GetClassPathName() || Asset.AssetClassPath == UMaterialFunctionInstance::StaticClass()->GetClassPathName())
486       Записывает в bCanUsePropertyMatrix значение false
487       Выходит из ближайшего цикла или switch — break;
492 Если (bCanUsePropertyMatrix)
494   Объявляет — TAttribute<FText>::FGetter DynamicTooltipGetter;
495   Вызывает DynamicTooltipGetter.BindSP(this, &FAssetFileContextMenu::GetExecutePropertyMatrixTooltip)
496   Объявляет — TAttribute<FText> DynamicTooltipAttribute = TAttribute<FText>::Create(DynamicTooltipGetter);
498   Вызывает Section.AddMenuEntry( "PropertyMatrix", LOCTEXT("PropertyMatrix", "Edit Selection in Property Matrix"), DynamicTooltipAttribute, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecutePropertyMatrix), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanExecutePropertyMatrix) ) )
510 Если (bCanBeModified)
513   Вызывает Section.AddMenuEntry( "ShowAssetMetaData", LOCTEXT("ShowAssetMetaData", "Show Metadata"), LOCTEXT("ShowAssetMetaDataTooltip", "Show the asset metadata dialog."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteShowAssetMetaData) ) )
522 Если (bCanBeModified)
524   Вызывает Section.AddMenuEntry( "CopyAssetRegistryTags", LOCTEXT("CopyAssetRegistryTags", "Copy Asset Registry Tags"), LOCTEXT("CopyAssetRegistryTagsTooltip", "Copies to clipboard all asset registry tags that belong to this asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteCopyAssetRegistryTags)) )
534 Если (bCanBeModified && GetDefault<UEditorExperimentalSettings>()->bContextMenuChunkAssignments)
536   Вызывает Section.AddMenuEntry( "AssignAssetChunk", LOCTEXT("AssignAssetChunk", "Assign to Chunk..."), LOCTEXT("AssignAssetChunkTooltip", "Assign this asset to a specific Chunk"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteAssignChunkID) ) )
544   Вызывает Section.AddSubMenu( "RemoveAssetFromChunk", LOCTEXT("RemoveAssetFromChunk", "Remove from Chunk..."), LOCTEXT("RemoveAssetFromChunkTooltip", "Removed an asset from a Chunk it's assigned to."), FNewToolMenuDelegate::CreateRaw(this, &FAssetFileContextMenu::MakeChunkIDListMenu) )
551   Вызывает Section.AddMenuEntry( "RemoveAllChunkAssignments", LOCTEXT("RemoveAllChunkAssignments", "Remove from all Chunks"), LOCTEXT("RemoveAllChunkAssignmentsTooltip", "Removed an asset from all Chunks it's assigned to."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteRemoveAllChunkID) ) )
561 Если (bCanBeModified && GetDefault<UEditorExperimentalSettings>()->bTextAssetFormatSupport)
563   Объявляет — FToolMenuSection& FormatActionsSection = Menu->AddSection("AssetContextTextAssetFormatActions", LOCTEXT("AssetContextTextAssetFormatActionsHeading", "Text Assets"));
565   Вызывает FormatActionsSection.AddMenuEntry( "ExportToTextFormat", LOCTEXT("ExportToTextFormat", "Export to text format"), LOCTEXT("ExportToTextFormatTooltip", "Exports the selected asset(s) to the experimental text asset format"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExportSelectedAssetsToText)) )
573   Вызывает FormatActionsSection.AddMenuEntry( "ViewSelectedAssetAsText", LOCTEXT("ViewSelectedAssetAsText", "View as text"), LOCTEXT("ViewSelectedAssetAsTextTooltip", "Opens a window showing the selected asset in text format"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ViewSelectedAssetAsText), FCanExecuteAction::CreateSP(this, &FAssetFileContextMenu::CanViewSelectedAssetAsText)) )
582   Вызывает FormatActionsSection.AddMenuEntry( "RunTextAssetRoundtrip", LOCTEXT("TextFormatRountrip", "Run Text Asset Roundtrip"), LOCTEXT("TextFormatRountripTooltip", "Save the select asset backwards or forwards between text and binary formats and check for determinism"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::DoTextFormatRoundtrip)) )
```

<a id="sym-166294"></a>

## FAssetFileContextMenu::ExportSelectedAssetsToText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 593 · function

```
void FAssetFileContextMenu::ExportSelectedAssetsToText()
```

AST · строки 593–619

```
595 Объявляет — FString FailedPackage;
596 Перебор — for (const FAssetData& Asset : SelectedAssets)
598   Объявляет — UPackage* Package = Asset.GetPackage();
599   Объявляет — FString Filename = FPackageName::LongPackageNameToFilename(Package->GetPathName(), FPackageName::GetTextAssetPackageExtension());
600   Если (!SavePackageHelper(Package, Filename))
602     Записывает в FailedPackage значение Package->GetPathName()
603     Выходит из ближайшего цикла или switch — break;
607 Если (FailedPackage.Len() > 0)
609   Объявляет — FNotificationInfo Info(LOCTEXT("ExportedTextAssetFailed", "Exported selected asset(s) failed"));
610   Записывает в Info.ExpireDuration значение 3.0f
611   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
613 Иначе
615   Объявляет — FNotificationInfo Info(LOCTEXT("ExportedTextAssetsSuccessfully", "Exported selected asset(s) successfully"));
616   Записывает в Info.ExpireDuration значение 3.0f
617   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-166295"></a>

## FAssetFileContextMenu::ViewSelectedAssetAsText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 621 · function

```
void FAssetFileContextMenu::ViewSelectedAssetAsText()
```

AST · строки 621–637

```
623 Если (SelectedAssets.Num() == 1)
625   Объявляет — UPackage* Package = SelectedAssets[0].GetPackage();
626   Объявляет — FString TargetFilename = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), nullptr, *FPackageName::GetTextAssetPackageExtension());
627   Если (SavePackageHelper(Package, TargetFilename))
629     Объявляет — FString TextFormat;
630     Если (FFileHelper::LoadFileToString(TextFormat, *TargetFilename))
632       Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("TextAssetViewerTitle", "Viewing AS Text Asset..."), SNew(STextBlock).Text(FText::FromString(TextFormat)))
634     Вызывает IFileManager::Get().Delete(*TargetFilename)
```

<a id="sym-166296"></a>

## FAssetFileContextMenu::CanViewSelectedAssetAsText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 639 · function

```
bool FAssetFileContextMenu::CanViewSelectedAssetAsText() const
```

AST · строки 639–642

```
641 Возвращает SelectedAssets.Num() == 1
```

<a id="sym-166297"></a>

## FAssetFileContextMenu::DoTextFormatRoundtrip

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 644 · function

```
void FAssetFileContextMenu::DoTextFormatRoundtrip()
```

AST · строки 644–670

```
646 Объявляет — UTextAssetCommandlet::FProcessingArgs Args;
647 Записывает в Args.NumSaveIterations значение 1
648 Записывает в Args.bIncludeEngineContent значение true
649 Записывает в Args.bVerifyJson значение true
650 Записывает в Args.CSVFilename значение TEXT("")
651 Записывает в Args.ProcessingMode значение ETextAssetCommandletMode::RoundTrip
652 Записывает в Args.bFilenameIsFilter значение false
654 Перебор — for (const FAssetData& Asset : SelectedAssets)
656   Объявляет — UPackage* Package = Asset.GetPackage();
657   Записывает в Args.Filename значение FPackageName::LongPackageNameToFilename(Package->GetPathName())
658   Если (!UTextAssetCommandlet::DoTextAssetProcessing(Args))
660     Объявляет — FNotificationInfo Info(LOCTEXT("RountripTextAssetFailed", "Roundtripping of selected asset(s) failed"));
661     Записывает в Info.ExpireDuration значение 3.0f
662     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
663     Завершает вызов без значения
667 Объявляет — FNotificationInfo Info(LOCTEXT("RoundtripTextAssetsSuccessfully", "Roundtripped selected asset(s) successfully"));
668 Записывает в Info.ExpireDuration значение 3.0f
669 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-166298"></a>

## FAssetFileContextMenu::CanExecuteAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 672 · function

```
bool FAssetFileContextMenu::CanExecuteAssetActions() const
```

AST · строки 672–675

```
674 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-166299"></a>

## FAssetFileContextMenu::MakeAssetLocalizationSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 677 · function

```
void FAssetFileContextMenu::MakeAssetLocalizationSubMenu(UToolMenu * Menu)
```

AST с фрагментами · строки 677–931

```
679 Объявляет — FWarnIfAssetsLoadedInScope WarnIfAssetsLoaded;
681 Объявляет — TArray<FCultureRef> CurrentCultures;
685 Объявляет — TSet<FString> CultureNames;
687 Объявляет — bool bIncludeEngineCultures = false;
688 Объявляет — bool bIncludeProjectCultures = false;
690 Объявляет — TSet<FString> Roots;
691 Перебор — for (const FAssetData& Asset : SelectedAssets)
693   Объявляет — const FString AssetPath = Asset.GetObjectPathString();
695   Если (AssetViewUtils::IsEngineFolder(AssetPath))
697     Записывает в bIncludeEngineCultures значение true
699   Иначе
701     Записывает в bIncludeProjectCultures значение true
704   Объявляет — FString AssetLocalizationRoot;
705   Если (FPackageLocalizationUtil::GetLocalizedRoot(AssetPath, FString(), AssetLocalizationRoot))
707     Вызывает Roots.Add(AssetLocalizationRoot)
711 Перебор — for (const FString& AssetLocalizationRoot : Roots)
713   Объявляет — FString AssetLocalizationFileRoot;
714   Если (FPackageName::TryConvertLongPackageNameToFilename(AssetLocalizationRoot, AssetLocalizationFileRoot))
716     Объявляет — TArray<FString> CulturePaths;
717     Вызывает CulturePaths.Add(MoveTemp(AssetLocalizationFileRoot))
718     Вызывает CultureNames.Append(TextLocalizationResourceUtil::GetLocalizedCultureNames(CulturePaths))
722 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::None;
723 Если (bIncludeEngineCultures)
725   Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Engine
727 Если (bIncludeProjectCultures)
729   Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Game
731 Вызывает CultureNames.Append(FTextLocalizationManager::Get().GetLocalizedCultureNames(LocLoadFlags))
733 Записывает в CurrentCultures значение FInternationalization::Get().GetAvailableCultures(CultureNames.Array(), false)
734 Если (CurrentCultures.Num() == 0)
736   Вызывает CurrentCultures.Add(FInternationalization::Get().GetCurrentCulture())
741 Вызывает CurrentCultures.Sort([](const FCultureRef& FirstCulture, const FCultureRef& SecondCulture) -> bool { const FText FirstDisplayName = FText::FromString(FirstCulture->GetDisplayName()); const FText SecondDisplayName = FText::FromString(SecondCulture->GetDisplayName()); return FirstDisplayName.CompareTo(SecondDisplayName) < 0; })
748 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
751 Объявляет — FSourceAssetsState SourceAssetsState;
752 Объявляет — TArray<FLocalizedAssetsState> LocalizedAssetsState;
753 Перебор — for (const FCultureRef& CurrentCulture : CurrentCultures)
755   Объявляет — FLocalizedAssetsState& LocalizedAssetsStateForCulture = LocalizedAssetsState[LocalizedAssetsState.AddDefaulted()];
756   Записывает в LocalizedAssetsStateForCulture.Culture значение CurrentCulture
758   Перебор — for (const FAssetData& Asset : SelectedAssets)
761     Объявляет — const bool bCanLocalizeAsset = AssetToolsModule.Get().CanLocalize(Asset.GetClass());
763     Если (!bCanLocalizeAsset)
765       Переходит к следующей итерации — continue;
768     Объявляет — const FString ObjectPath = Asset.GetObjectPathString();
769     Если (FPackageName::IsLocalizedPackage(ObjectPath))
772       Объявляет — FString SourceObjectPath;
773       Если (FPackageLocalizationUtil::ConvertLocalizedToSource(ObjectPath, SourceObjectPath))
775         Вызывает SourceAssetsState.CurrentAssets.Add(FSoftObjectPath(SourceObjectPath))
778     Иначе
780       Вызывает SourceAssetsState.SelectedAssets.Add(Asset.GetSoftObjectPath())
783       Объявляет — FString LocalizedObjectPath;
784       Если (FPackageLocalizationUtil::ConvertSourceToLocalized(ObjectPath, CurrentCulture->GetName(), LocalizedObjectPath))
788         Объявляет — FAssetData LocalizedAssetData = IAssetRegistry::GetChecked().GetAssetByObjectPath(FSoftObjectPath(LocalizedObjectPath));
789         Если (!LocalizedAssetData.IsValid())
791           Если (const FString VerseIdentifier = CurrentCulture->GetVerseIdentifier(); VerseIdentifier != CurrentCulture->GetName())
794             Вызывает verify(FPackageLocalizationUtil::ConvertSourceToLocalized(ObjectPath, VerseIdentifier, LocalizedObjectPath))
795             Записывает в LocalizedAssetData значение IAssetRegistry::GetChecked().GetAssetByObjectPath(FSoftObjectPath(LocalizedObjectPath))
799         Если (LocalizedAssetData.IsValid())
801           Вызывает LocalizedAssetsStateForCulture.CurrentAssets.Add(FSoftObjectPath(LocalizedObjectPath))
808 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
811   Объявляет — FToolMenuSection& Section = Menu->AddSection("LocalizationId", LOCTEXT("LocalizationIdHeading", "Localization ID"));
814   Если (SelectedAssets.Num() == 1)
816     Объявляет — FAssetData LocalizationAsset = SelectedAssets[0];
817     Вызывает Section.AddMenuEntry( "CopyLocalizationId", LOCTEXT("CopyLocalizationId", "Copy Localization ID"), LOCTEXT("CopyLocalizationIdTooltip", "Load the asset and copy the localization ID to the clipboard."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([LocalizationAsset]() { const FString LocalizationId = TextNamespaceUtil::GetPackageNamespace(LocalizationAsset.FastGetAsset(true)); FPlatformApplicationMisc::ClipboardCopy(*LocalizationId); })) )
831   Вызывает Section.AddMenuEntry( "ResetLocalizationId", LOCTEXT("ResetLocalizationId", "Reset Localization ID"), LOCTEXT("ResetLocalizationIdTooltip", "Reset the localization ID. Note: This will re-key all the text within this asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteResetLocalizationId)) )
843 Если (SelectedAssets.Num() == 1)
845   Объявляет — FString PackageFilename;
846   Если (FPackageName::DoesPackageExist(SelectedAssets[0].PackageName.ToString(), &PackageFilename))
848     Объявляет — FToolMenuSection& Section = Menu->AddSection("LocalizationCache", LOCTEXT("LocalizationCacheHeading", "Localization Cache"));
851     Вызывает Section.AddMenuEntry( "ShowLocalizationCache", LOCTEXT("ShowLocalizationCache", "Show Localization Cache"), LOCTEXT("ShowLocalizationCacheTooltip", "Show the cached list of localized texts stored in the package header."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteShowLocalizationCache, SelectedAssets[0], PackageFilename)) )
863 Если (SourceAssetsState.CurrentAssets.Num() > 0)
865   Объявляет — FToolMenuSection& Section = Menu->AddSection("ManageSourceAsset", LOCTEXT("ManageSourceAssetHeading", "Manage Source Asset"));
867   Вызывает Section.AddMenuEntry( "ShowSourceAsset", LOCTEXT("ShowSourceAsset", "Show Source Asset"), LOCTEXT("ShowSourceAssetTooltip", "Show the source asset in the Content Browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser"), PRAGMA_DISABLE_DEPRECATION_WARNINGS FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteFindInAssetTree, SourceAssetsState.CurrentAssets.Array())) PRAGMA_ENABLE_DEPRECATION_WARNINGS )
877   Вызывает Section.AddMenuEntry( "EditSourceAsset", LOCTEXT("EditSourceAsset", "Edit Source Asset"), LOCTEXT("EditSourceAssetTooltip", "Edit the source asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Edit"), PRAGMA_DISABLE_DEPRECATION_WARNINGS FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteOpenEditorsForAssets, SourceAssetsState.CurrentAssets.Array())) PRAGMA_ENABLE_DEPRECATION_WARNINGS )
890 Если (SourceAssetsState.SelectedAssets.Num() > 0)
892   Объявляет — FToolMenuSection& Section = Menu->AddSection("ManageLocalizedAsset", LOCTEXT("ManageLocalizedAssetHeading", "Manage Localized Asset"));
894   Вызывает Section.AddSubMenu( "CreateLocalizedAsset", LOCTEXT("CreateLocalizedAsset", "Create Localized Asset"), LOCTEXT("CreateLocalizedAssetTooltip", "Create a new localized asset."), FNewToolMenuDelegate::CreateSP(this, &FAssetFileContextMenu::MakeCreateLocalizedAssetSubMenu, SourceAssetsState.SelectedAssets, LocalizedAssetsState), FUIAction(), EUserInterfaceActionType::Button )
903   Объявляет — int32 NumLocalizedAssets = 0;
904   Перебор — for (const FLocalizedAssetsState& LocalizedAssetsStateForCulture : LocalizedAssetsState)
906     Обновляет NumLocalizedAssets операцией += с LocalizedAssetsStateForCulture.CurrentAssets.Num()
909   Если (NumLocalizedAssets > 0)
911     Вызывает Section.AddSubMenu( "ShowLocalizedAsset", LOCTEXT("ShowLocalizedAsset", "Show Localized Asset"), LOCTEXT("ShowLocalizedAssetTooltip", "Show the localized asset in the Content Browser."), FNewToolMenuDelegate::CreateSP(this, &FAssetFileContextMenu::MakeShowLocalizedAssetSubMenu, LocalizedAssetsState), FUIAction(), EUserInterfaceActionType::Button )
920     Вызывает Section.AddSubMenu( "EditLocalizedAsset", LOCTEXT("EditLocalizedAsset", "Edit Localized Asset"), LOCTEXT("EditLocalizedAssetTooltip", "Edit the localized asset."), FNewToolMenuDelegate::CreateSP(this, &FAssetFileContextMenu::MakeEditLocalizedAssetSubMenu, LocalizedAssetsState), FUIAction(), EUserInterfaceActionType::Button )
```

<a id="sym-166300"></a>

## FAssetFileContextMenu::MakeAssetLocalizationSubMenu::__anon082d35210202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 742 · function

```
bool FAssetFileContextMenu::MakeAssetLocalizationSubMenu::__anon082d35210202(const FCultureRef& FirstCulture, const FCultureRef& SecondCulture)
```

Лямбда AST · строки 742–746

```
741 Захват лямбды — []
743 Объявляет — const FText FirstDisplayName = FText::FromString(FirstCulture->GetDisplayName());
744 Объявляет — const FText SecondDisplayName = FText::FromString(SecondCulture->GetDisplayName());
745 Возвращает FirstDisplayName.CompareTo(SecondDisplayName) < 0
```

<a id="sym-166301"></a>

## FAssetFileContextMenu::MakeAssetLocalizationSubMenu::__anon082d35210302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 823 · function

```
FAssetFileContextMenu::MakeAssetLocalizationSubMenu::__anon082d35210302()
```

Лямбда AST · строки 823–826

```
822 Захват лямбды — [LocalizationAsset]
824 Объявляет — const FString LocalizationId = TextNamespaceUtil::GetPackageNamespace(LocalizationAsset.FastGetAsset(true));
825 Вызывает FPlatformApplicationMisc::ClipboardCopy(*LocalizationId)
```

<a id="sym-166302"></a>

## FAssetFileContextMenu::MakeCreateLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 933 · function

```
void FAssetFileContextMenu::MakeCreateLocalizedAssetSubMenu(UToolMenu * Menu,TSet<FSoftObjectPath> InSelectedSourceAssets,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

AST · строки 933–951

```
935 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
937 Перебор — for (const FLocalizedAssetsState& LocalizedAssetsStateForCulture : InLocalizedAssetsState)
940   Если (LocalizedAssetsStateForCulture.CurrentAssets.Num() < InSelectedSourceAssets.Num())
942     Вызывает Section.AddMenuEntry( NAME_None, FText::FromString(LocalizedAssetsStateForCulture.Culture->GetDisplayName()), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteCreateLocalizedAsset, InSelectedSourceAssets, LocalizedAssetsStateForCulture)) )
```

<a id="sym-166303"></a>

## FAssetFileContextMenu::MakeShowLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 953 · function

```
void FAssetFileContextMenu::MakeShowLocalizedAssetSubMenu(UToolMenu * Menu,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

AST с фрагментами · строки 953–972

```
955 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
957 Перебор — for (const FLocalizedAssetsState& LocalizedAssetsStateForCulture : InLocalizedAssetsState)
959   Если (LocalizedAssetsStateForCulture.CurrentAssets.Num() > 0)
961     Вызывает Section.AddMenuEntry( NAME_None, FText::FromString(LocalizedAssetsStateForCulture.Culture->GetDisplayName()), FText::GetEmpty(), FSlateIcon(), PRAGMA_DISABLE_DEPRECATION_WARNINGS FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteFindInAssetTree, LocalizedAssetsStateForCulture.CurrentAssets.Array())) PRAGMA_ENABLE_DEPRECATION_WARNINGS )
```

<a id="sym-166304"></a>

## FAssetFileContextMenu::MakeEditLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 974 · function

```
void FAssetFileContextMenu::MakeEditLocalizedAssetSubMenu(UToolMenu * Menu,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

AST с фрагментами · строки 974–993

```
976 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
978 Перебор — for (const FLocalizedAssetsState& LocalizedAssetsStateForCulture : InLocalizedAssetsState)
980   Если (LocalizedAssetsStateForCulture.CurrentAssets.Num() > 0)
982     Вызывает Section.AddMenuEntry( NAME_None, FText::FromString(LocalizedAssetsStateForCulture.Culture->GetDisplayName()), FText::GetEmpty(), FSlateIcon(), PRAGMA_DISABLE_DEPRECATION_WARNINGS FUIAction(FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteOpenEditorsForAssets, LocalizedAssetsStateForCulture.CurrentAssets.Array())) PRAGMA_ENABLE_DEPRECATION_WARNINGS )
```

<a id="sym-166305"></a>

## FAssetFileContextMenu::ExecuteCreateLocalizedAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 995 · function

```
void FAssetFileContextMenu::ExecuteCreateLocalizedAsset(TSet<FSoftObjectPath> InSelectedSourceAssets,FLocalizedAssetsState InLocalizedAssetsStateForCulture)
```

AST · строки 995–1041

```
997 Объявляет — TArray<UPackage*> PackagesToSave;
998 Объявляет — TArray<FAssetData> NewObjects;
1000 Перебор — for (const FSoftObjectPath& SourceAsset: InSelectedSourceAssets)
1002   Если (InLocalizedAssetsStateForCulture.CurrentAssets.Contains(SourceAsset))
1005     Переходит к следующей итерации — continue;
1008   Объявляет — UObject* SourceAssetObject = LoadObject<UObject>(nullptr, *SourceAsset.ToString());
1009   Если (!SourceAssetObject)
1012     Переходит к следующей итерации — continue;
1016   Объявляет — FString LocalizedPackageName;
1017   Если (!FPackageLocalizationUtil::ConvertSourceToLocalized(SourceAssetObject->GetOutermost()->GetPathName(), InLocalizedAssetsStateForCulture.Culture->GetPreferredOnDiskIdentifier(), LocalizedPackageName))
1019     Переходит к следующей итерации — continue;
1022   Объявляет — ObjectTools::FPackageGroupName NewAssetName;
1023   Записывает в NewAssetName.PackageName значение LocalizedPackageName
1024   Записывает в NewAssetName.ObjectName значение SourceAssetObject->GetName()
1026   Объявляет — TSet<UPackage*> PackagesNotDuplicated;
1027   Объявляет — UObject* NewObject = ObjectTools::DuplicateSingleObject(SourceAssetObject, NewAssetName, PackagesNotDuplicated);
1028   Если (NewObject)
1030     Вызывает PackagesToSave.Add(NewObject->GetOutermost())
1031     Вызывает NewObjects.Add(FAssetData(NewObject))
1035 Если (PackagesToSave.Num() > 0)
1037   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, /*bCheckDirty*/false, /*bPromptToSave*/false)
1040 Вызывает OnShowAssetsInPathsView.ExecuteIfBound(NewObjects)
```

<a id="sym-166306"></a>

## FAssetFileContextMenu::ExecuteFindInAssetTree

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1043 · function

```
void FAssetFileContextMenu::ExecuteFindInAssetTree(TArray<FSoftObjectPath> InAssets)
```

AST · строки 1043–1054

```
1045 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1047 Объявляет — FARFilter ARFilter;
1048 Записывает в ARFilter.SoftObjectPaths значение InAssets
1050 Объявляет — TArray<FAssetData> FoundLocalizedAssetData;
1051 Вызывает AssetRegistryModule.Get().GetAssets(ARFilter, FoundLocalizedAssetData)
1053 Вызывает OnShowAssetsInPathsView.ExecuteIfBound(FoundLocalizedAssetData)
```

<a id="sym-166307"></a>

## FAssetFileContextMenu::ExecuteOpenEditorsForAssets

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1056 · function

```
void FAssetFileContextMenu::ExecuteOpenEditorsForAssets(TArray<FSoftObjectPath> InAssets)
```

AST · строки 1056–1059

```
1058 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorsForAssets(InAssets)
```

<a id="sym-166308"></a>

## FAssetFileContextMenu::AddDocumentationMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1061 · function

```
bool FAssetFileContextMenu::AddDocumentationMenuOptions(UToolMenu * Menu)
```

AST · строки 1061–1190

```
1063 Объявляет — bool bAddedOption = false;
1066 Объявляет — UClass* SelectedClass = (SelectedAssets.Num() > 0 ? SelectedAssets[0].GetClass() : nullptr);
1067 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1069   Если (SelectedClass != AssetData.GetClass())
1071     Записывает в SelectedClass значение nullptr
1072     Выходит из ближайшего цикла или switch — break;
1077 Если ( SelectedClass != nullptr )
1080   Объявляет — const bool bIsBlueprint = SelectedClass->IsChildOf<UBlueprint>();
1081   Если (bIsBlueprint)
1083     Объявляет — const FString ParentClassPath = SelectedAssets[0].GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint,ParentClass));
1084     Если (!ParentClassPath.IsEmpty())
1086       Записывает в SelectedClass значение FindObject<UClass>(nullptr,*ParentClassPath)
1090   Если (!bIsBlueprint && FSourceCodeNavigation::IsCompilerAvailable() && ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed())
1092     Объявляет — FString ClassHeaderPath;
1093     Если ( FSourceCodeNavigation::FindClassHeaderPath( SelectedClass, ClassHeaderPath ) && IFileManager::Get().FileSize( *ClassHeaderPath ) != INDEX_NONE )
1095       Записывает в bAddedOption значение true
1097       Объявляет — const FString CodeFileName = FPaths::GetCleanFilename( *ClassHeaderPath );
1099       Объявляет — FToolMenuSection& Section = Menu->AddSection( "AssetCode"/*, LOCTEXT("AssetCodeHeading", "C++")*/ );
1101       Вызывает Section.AddMenuEntry( "GoToCodeForAsset", FText::Format( LOCTEXT("GoToCodeForAsset", "Open {0}"), FText::FromString( CodeFileName ) ), FText::Format( LOCTEXT("GoToCodeForAsset_ToolTip", "Opens the header file for this asset ({0}) in a code editing program"), FText::FromString( CodeFileName ) ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.C++"), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToCodeForAsset, SelectedClass ) ) )
1112   Объявляет — const FString DocumentationLink = FEditorClassUtils::GetDocumentationLink(SelectedClass);
1113   Если (bIsBlueprint || !DocumentationLink.IsEmpty())
1115     Записывает в bAddedOption значение true
1117     Объявляет — FToolMenuSection& Section = Menu->AddSection( "AssetDocumentation"/*, LOCTEXT("AseetDocsHeading", "Documentation")*/ );
1119     Если (bIsBlueprint)
1121       Если (!DocumentationLink.IsEmpty())
1123         Вызывает Section.AddMenuEntry( "GoToDocsForAssetWithClass", FText::Format( LOCTEXT("GoToDocsForAssetWithClass", "View Documentation - {0}"), SelectedClass->GetDisplayNameText() ), FText::Format( LOCTEXT("GoToDocsForAssetWithClass_ToolTip", "Click to open documentation for {0}"), SelectedClass->GetDisplayNameText() ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, SelectedClass ) ) )
1132       Объявляет — UEnum* BlueprintTypeEnum = StaticEnum<EBlueprintType>();
1133       Объявляет — const FString EnumString = SelectedAssets[0].GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint,BlueprintType));
1134       Объявляет — EBlueprintType BlueprintType = (!EnumString.IsEmpty() ? (EBlueprintType)BlueprintTypeEnum->GetValueByName(*EnumString) : BPTYPE_Normal);
1136       Выбор ветви — switch (BlueprintType)
1138         Ветка BPTYPE_FunctionLibrary
1139           Вызывает Section.AddMenuEntry( "GoToDocsForMacroBlueprint", LOCTEXT("GoToDocsForMacroBlueprint", "View Documentation - Function Library"), LOCTEXT("GoToDocsForMacroBlueprint_ToolTip", "Click to open documentation on blueprint function libraries"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, UBlueprint::StaticClass(), FString(TEXT("UBlueprint_FunctionLibrary")) ) ) )
1146           Выходит из ближайшего цикла или switch — break;
1147         Ветка BPTYPE_Interface
1148           Вызывает Section.AddMenuEntry( "GoToDocsForInterfaceBlueprint", LOCTEXT("GoToDocsForInterfaceBlueprint", "View Documentation - Interface"), LOCTEXT("GoToDocsForInterfaceBlueprint_ToolTip", "Click to open documentation on blueprint interfaces"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, UBlueprint::StaticClass(), FString(TEXT("UBlueprint_Interface")) ) ) )
1155           Выходит из ближайшего цикла или switch — break;
1156         Ветка BPTYPE_MacroLibrary
1157           Вызывает Section.AddMenuEntry( "GoToDocsForMacroLibrary", LOCTEXT("GoToDocsForMacroLibrary", "View Documentation - Macro"), LOCTEXT("GoToDocsForMacroLibrary_ToolTip", "Click to open documentation on blueprint macros"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, UBlueprint::StaticClass(), FString(TEXT("UBlueprint_Macro")) ) ) )
1164           Выходит из ближайшего цикла или switch — break;
1165         Ветка default
1166           Вызывает Section.AddMenuEntry( "GoToDocsForBlueprint", LOCTEXT("GoToDocsForBlueprint", "View Documentation - Blueprint"), LOCTEXT("GoToDocsForBlueprint_ToolTip", "Click to open documentation on blueprints"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, UBlueprint::StaticClass(), FString(TEXT("UBlueprint")) ) ) )
1175     Иначе
1177       Вызывает Section.AddMenuEntry( "GoToDocsForAsset", LOCTEXT("GoToDocsForAsset", "View Documentation"), LOCTEXT("GoToDocsForAsset_ToolTip", "Click to open documentation"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Documentation" ), FUIAction( FExecuteAction::CreateSP( this, &FAssetFileContextMenu::ExecuteGoToDocsForAsset, SelectedClass ) ) )
1189 Возвращает bAddedOption
```

<a id="sym-166309"></a>

## FAssetFileContextMenu::AreImportedAssetActionsVisible

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1192 · function

```
bool FAssetFileContextMenu::AreImportedAssetActionsVisible() const
```

AST · строки 1192–1211

```
1194 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1197 Перебор — for (auto& SelectedAsset : SelectedAssets)
1199   Объявляет — auto AssetClass = SelectedAsset.GetClass();
1200   Если (AssetClass)
1202     Объявляет — auto AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetClass).Pin();
1203     Если (!AssetTypeActions.IsValid() || !AssetTypeActions->IsImportedAsset())
1205       Возвращает false
1210 Возвращает true
```

<a id="sym-166310"></a>

## FAssetFileContextMenu::CanExecuteImportedAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1213 · function

```
bool FAssetFileContextMenu::CanExecuteImportedAssetActions(const TArray<FString> ResolvedFilePaths) const
```

AST · строки 1213–1230

```
1215 Если (ResolvedFilePaths.Num() == 0)
1217   Возвращает false
1221 Перебор — for (const auto& SourceFilePath : ResolvedFilePaths)
1223   Если (!SourceFilePath.Len() || IFileManager::Get().FileSize(*SourceFilePath) == INDEX_NONE)
1225     Возвращает false
1229 Возвращает true
```

<a id="sym-166311"></a>

## FAssetFileContextMenu::CanExecuteReimportAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1232 · function

```
bool FAssetFileContextMenu::CanExecuteReimportAssetActions(const TArray<FString> ResolvedFilePaths) const
```

AST · строки 1232–1249

```
1234 Если (ResolvedFilePaths.Num() == 0)
1236   Возвращает false
1240 Перебор — for (const auto& SourceFilePath : ResolvedFilePaths)
1242   Если (!SourceFilePath.Len())
1244     Возвращает false
1248 Возвращает true
```

<a id="sym-166312"></a>

## FAssetFileContextMenu::ExecuteReimport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1251 · function

```
void FAssetFileContextMenu::ExecuteReimport(int32 SourceFileIndex)
```

AST · строки 1251–1264

```
1254 Объявляет — TArray<UObject *> CopyOfSelectedAssets;
1255 Перебор — for (const FAssetData &SelectedAsset : SelectedAssets)
1257   Объявляет — UObject *Asset = SelectedAsset.GetAsset();
1258   Если (Asset)
1260     Вызывает CopyOfSelectedAssets.Add(Asset)
1263 Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(CopyOfSelectedAssets, true, SourceFileIndex, false)
```

<a id="sym-166313"></a>

## FAssetFileContextMenu::ExecuteReimportWithNewFile

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1266 · function

```
void FAssetFileContextMenu::ExecuteReimportWithNewFile(int32 SourceFileIndex)
```

AST · строки 1266–1309

```
1269 Вызывает check(SelectedAssets.Num() == 1)
1271 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(SelectedAssets[0]))
1273   Объявляет — FAssetData SelectedAsset = SelectedAssets[0];
1275   Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
1276   Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&SelectedAsset, 1)
1279   Записывает в GetSourceFilesArgs.FilePathFormat значение EPathUse::Display
1281   Объявляет — int32 SourceFileCount = 0;
1282   Вызывает AssetDefinition->GetSourceFiles(GetSourceFilesArgs, [&SourceFileCount, SourceFileIndex](const FAssetSourceFilesResult& AssetImportInfo) { ++SourceFileCount; if (SourceFileIndex < SourceFileCount) { return false; } return true; })
1293   Объявляет — int32 SourceFileIndexToReplace = SourceFileIndex;
1295   Если (SourceFileIndex == INDEX_NONE)
1298     Записывает в SourceFileIndexToReplace значение 0
1300   Иначе
1303     Вызывает check(SourceFileIndex >= 0 && SourceFileIndex < SourceFileCount)
1306   Объявляет — TArray<UObject*> LoadedAssets = { SelectedAsset.GetAsset() };
1307   Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(LoadedAssets, true, SourceFileIndexToReplace, true)
```

<a id="sym-166314"></a>

## FAssetFileContextMenu::ExecuteReimportWithNewFile::__anon082d35210402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1283 · function

```
FAssetFileContextMenu::ExecuteReimportWithNewFile::__anon082d35210402(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 1283–1291

```
1282 Захват лямбды — [&SourceFileCount, SourceFileIndex]
1284 Операция — ++SourceFileCount
1285 Если (SourceFileIndex < SourceFileCount)
1287   Возвращает false
1290 Возвращает true
```

<a id="sym-166315"></a>

## FAssetFileContextMenu::ExecuteFindSourceInExplorer

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1311 · function

```
void FAssetFileContextMenu::ExecuteFindSourceInExplorer(const TArray<FString> ResolvedFilePaths)
```

AST · строки 1311–1318

```
1314 Перебор — for (const auto& SourceFilePath : ResolvedFilePaths)
1316   Вызывает FPlatformProcess::ExploreFolder(*FPaths::GetPath(SourceFilePath))
```

<a id="sym-166316"></a>

## FAssetFileContextMenu::ExecuteOpenInExternalEditor

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1320 · function

```
void FAssetFileContextMenu::ExecuteOpenInExternalEditor(const TArray<FString> ResolvedFilePaths)
```

AST · строки 1320–1327

```
1323 Перебор — for (const auto& SourceFilePath : ResolvedFilePaths)
1325   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*SourceFilePath, NULL, ELaunchVerb::Edit)
```

<a id="sym-166317"></a>

## FAssetFileContextMenu::GetSelectedAssetsByClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1329 · function

```
void FAssetFileContextMenu::GetSelectedAssetsByClass(TMap<UClass *,TArray<FAssetData>> & OutSelectedAssetsByClass) const
```

AST · строки 1329–1340

```
1332 Перебор — for (const FAssetData& SelectedAsset : SelectedAssets)
1334   Если (UClass* AssetClass = SelectedAsset.GetClass())
1336     Объявляет — TArray<FAssetData>& SelectedAssetsForClass = OutSelectedAssetsByClass.FindOrAdd(AssetClass);
1337     Вызывает SelectedAssetsForClass.Add(SelectedAsset)
```

<a id="sym-166318"></a>

## FAssetFileContextMenu::GetSelectedAssetSourceFilePaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1342 · function

```
void FAssetFileContextMenu::GetSelectedAssetSourceFilePaths(TArray<FString> & OutFilePaths,TArray<FString> & OutUniqueSourceFileLabels,int32 & OutValidSelectedAssetCount) const
```

AST · строки 1342–1376

```
1344 Вызывает OutFilePaths.Empty()
1345 Вызывает OutUniqueSourceFileLabels.Empty()
1346 Объявляет — TMap<UClass*, TArray<FAssetData>> SelectedAssetsByClass;
1347 Вызывает GetSelectedAssetsByClass(SelectedAssetsByClass)
1349 Записывает в OutValidSelectedAssetCount значение 0
1351 Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
1353 Перебор — for (const auto& AssetsByClassPair : SelectedAssetsByClass)
1355   Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetsByClassPair.Key))
1357     Перебор — for (const FAssetData& AssetData : AssetsByClassPair.Value)
1359       Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&AssetData, 1)
1361       Объявляет — EAssetCommandResult Result = AssetDefinition->GetSourceFiles(GetSourceFilesArgs, [&OutFilePaths, &OutUniqueSourceFileLabels](const FAssetSourceFilesResult& AssetImportInfo) { OutFilePaths.Add(AssetImportInfo.FilePath); OutUniqueSourceFileLabels.AddUnique(AssetImportInfo.DisplayLabel); return true; });
1368       Если (Result == EAssetCommandResult::Handled)
1371         Операция — ++OutValidSelectedAssetCount
```

<a id="sym-166319"></a>

## FAssetFileContextMenu::GetSelectedAssetSourceFilePaths::__anon082d35210502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1362 · function

```
FAssetFileContextMenu::GetSelectedAssetSourceFilePaths::__anon082d35210502(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 1362–1366

```
1361 Захват лямбды — [&OutFilePaths, &OutUniqueSourceFileLabels]
1363 Вызывает OutFilePaths.Add(AssetImportInfo.FilePath)
1364 Вызывает OutUniqueSourceFileLabels.AddUnique(AssetImportInfo.DisplayLabel)
1365 Возвращает true
```

<a id="sym-166320"></a>

## FAssetFileContextMenu::ExecuteCreateBlueprintUsing

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1378 · function

```
void FAssetFileContextMenu::ExecuteCreateBlueprintUsing()
```

AST · строки 1378–1385

```
1380 Если (SelectedAssets.Num() == 1)
1382   Объявляет — UObject* Asset = SelectedAssets[0].GetAsset();
1383   Вызывает FKismetEditorUtilities::CreateBlueprintUsingAsset(Asset, true)
```

<a id="sym-166321"></a>

## FAssetFileContextMenu::GetSelectedAssets

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1387 · function

```
void FAssetFileContextMenu::GetSelectedAssets(TArray<UObject * > & Assets,bool SkipRedirectors) const
```

AST · строки 1387–1402

```
1389 Объявляет — AssetViewUtils::FLoadAssetsSettings Settings{ // Default settings };
1392 Если (SkipRedirectors)
1394   Объявляет — TArray<FAssetData> FilteredAssets;
1395   Вызывает Algo::CopyIf(SelectedAssets, FilteredAssets, [](const FAssetData& Asset) { return !Asset.IsRedirector(); })
1396   Вызывает AssetViewUtils::LoadAssetsIfNeeded(FilteredAssets, Assets, Settings)
1398 Иначе
1400   Вызывает AssetViewUtils::LoadAssetsIfNeeded(SelectedAssets, Assets, Settings)
```

<a id="sym-166322"></a>

## FAssetFileContextMenu::GetSelectedAssets::__anon082d35210602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1395 · function

```
FAssetFileContextMenu::GetSelectedAssets::__anon082d35210602(const FAssetData& Asset)
```

Лямбда AST · строки 1395–1395

```
1395 Захват лямбды — []
1395 Возвращает !Asset.IsRedirector()
```

<a id="sym-166323"></a>

## FAssetFileContextMenu::GetSelectedAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1404 · function

```
void FAssetFileContextMenu::GetSelectedAssetData(TArray<FAssetData> & AssetDataList,bool SkipRedirectors) const
```

AST · строки 1404–1425

```
1406 Если (SkipRedirectors)
1408   Объявляет — TArray<FString> SelectedAssetPaths;
1409   Вызывает AssetDataList.Reserve(SelectedAssets.Num())
1410   Перебор — for (const FAssetData& SelectedAsset : SelectedAssets)
1412     Если (SkipRedirectors && (SelectedAsset.AssetClassPath == UObjectRedirector::StaticClass()->GetClassPathName()))
1415       Переходит к следующей итерации — continue;
1418     Вызывает AssetDataList.Add(SelectedAsset)
1421 Иначе
1423   Записывает в AssetDataList значение SelectedAssets
```

<a id="sym-166324"></a>

## WorldReferenceGenerator::BuildReferencingData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1430 · function

```
void WorldReferenceGenerator::BuildReferencingData()
```

AST · строки 1430–1459

```
1432 Вызывает MarkAllObjects()
1434 Объявляет — const int32 MaxRecursionDepth = 0;
1435 Объявляет — const bool bIncludeClasses = true;
1436 Объявляет — const bool bIncludeDefaults = false;
1437 Объявляет — const bool bReverseReferenceGraph = true;
1440 Объявляет — UWorld* World = GWorld;
1443 Объявляет — FReferencedAssets* WorldReferencer = new(Referencers)FReferencedAssets(World);
1444 Вызывает FFindAssetsArchive(World, WorldReferencer->AssetList, &ReferenceGraph, MaxRecursionDepth, bIncludeClasses, bIncludeDefaults, bReverseReferenceGraph)
1447 Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
1449   Если (StreamingLevel)
1451     Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
1454       Объявляет — FReferencedAssets* LevelReferencer = new(Referencers) FReferencedAssets(Level);
1455       Вызывает FFindAssetsArchive(Level, LevelReferencer->AssetList, &ReferenceGraph, MaxRecursionDepth, bIncludeClasses, bIncludeDefaults, bReverseReferenceGraph)
```

<a id="sym-166325"></a>

## WorldReferenceGenerator::MarkAllObjects

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1461 · function

```
void WorldReferenceGenerator::MarkAllObjects()
```

AST · строки 1461–1468

```
1464 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
1466   Вызывает It->Mark(OBJECTMARK_TagExp)
```

<a id="sym-166326"></a>

## WorldReferenceGenerator::Generate

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1470 · function

```
void WorldReferenceGenerator::Generate(const UObject * AssetToFind,TSet<const UObject * > & OutObjects)
```

AST · строки 1470–1496

```
1473 Если (!AssetToFind->HasAnyMarks(OBJECTMARK_TagExp))
1475   Завершает вызов без значения
1478 Вызывает AssetToFind->UnMark(OBJECTMARK_TagExp)
1481 Если (AssetToFind->IsA(AActor::StaticClass()))
1483   Вызывает OutObjects.Add(AssetToFind)
1484   Завершает вызов без значения
1488 Объявляет — auto* ReferencingObjects = ReferenceGraph.Find(AssetToFind);
1489 Если (ReferencingObjects)
1491   Перебор — for (const auto& SetIt : *ReferencingObjects)
1493     Вызывает Generate(SetIt, OutObjects)
```

<a id="sym-166327"></a>

## FAssetFileContextMenu::ExecuteFindAssetInWorld

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1499 · function

```
void FAssetFileContextMenu::ExecuteFindAssetInWorld()
```

AST · строки 1499–1552

```
1501 Объявляет — TArray<UObject*> AssetsToFind;
1502 Объявляет — const bool SkipRedirectors = true;
1503 Вызывает GetSelectedAssets(AssetsToFind, SkipRedirectors)
1505 Объявляет — const bool NoteSelectionChange = true;
1506 Объявляет — const bool DeselectBSPSurfs = true;
1507 Объявляет — const bool WarnAboutManyActors = false;
1508 Вызывает GEditor->SelectNone(NoteSelectionChange, DeselectBSPSurfs, WarnAboutManyActors)
1510 Если (AssetsToFind.Num() > 0)
1512   Объявляет — FScopedSlowTask SlowTask(2 + AssetsToFind.Num(), NSLOCTEXT("AssetContextMenu", "FindAssetInWorld", "Finding actors that use this asset..."));
1513   Вызывает SlowTask.MakeDialog()
1515   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
1517   Объявляет — TSet<const UObject*> OutObjects;
1518   Объявляет — WorldReferenceGenerator ObjRefGenerator;
1520   Вызывает SlowTask.EnterProgressFrame()
1521   Вызывает ObjRefGenerator.BuildReferencingData()
1523   Перебор — for (UObject* AssetToFind : AssetsToFind)
1525     Вызывает SlowTask.EnterProgressFrame()
1526     Вызывает ObjRefGenerator.MarkAllObjects()
1527     Вызывает ObjRefGenerator.Generate(AssetToFind, OutObjects)
1530   Вызывает SlowTask.EnterProgressFrame()
1532   Если (OutObjects.Num() > 0)
1534     Объявляет — const bool InSelected = true;
1535     Объявляет — const bool Notify = false;
1538     Перебор — for (const UObject* Object : OutObjects)
1540       Вызывает GEditor->SelectActor(const_cast<AActor*>(CastChecked<AActor>(Object)), InSelected, Notify)
1543     Вызывает GEditor->NoteSelectionChange()
1545   Иначе
1547     Объявляет — FNotificationInfo Info(LOCTEXT("NoReferencingActorsFound", "No actors found."));
1548     Записывает в Info.ExpireDuration значение 3.0f
1549     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-166328"></a>

## FAssetFileContextMenu::ExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1554 · function

```
void FAssetFileContextMenu::ExecutePropertyMatrix()
```

AST · строки 1554–1565

```
1556 Объявляет — TArray<UObject*> ObjectsForPropertiesMenu;
1557 Объявляет — const bool SkipRedirectors = true;
1558 Вызывает GetSelectedAssets(ObjectsForPropertiesMenu, SkipRedirectors)
1560 Если ( ObjectsForPropertiesMenu.Num() > 0 )
1562   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
1563   Вызывает PropertyEditorModule.CreatePropertyEditorToolkit(TSharedPtr<IToolkitHost>(), ObjectsForPropertiesMenu )
```

<a id="sym-166329"></a>

## FAssetFileContextMenu::ExecuteShowAssetMetaData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1567 · function

```
void FAssetFileContextMenu::ExecuteShowAssetMetaData()
```

AST · строки 1567–1605

```
1569 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1571   Объявляет — UObject* Asset = AssetData.GetAsset();
1572   Если (Asset)
1574     Объявляет — TMap<FName, FString>* TagValues = FMetaData::GetMapForObject(Asset);
1575     Если (TagValues)
1578       Объявляет — FString Title = FString::Printf(TEXT("Metadata: %s"), *AssetData.AssetName.ToString());
1580       Объявляет — TSharedPtr< SWindow > Window = SNew(SWindow) .Title(FText::FromString(Title)) .SupportsMaximize(false) .SupportsMinimize(false) .MinWidth(500.0f) .MinHeight(250.0f) [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SMetaDataView, *TagValues) ] ];
1595       Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
1597     Иначе
1599       Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("NoMetaDataFound", "No metadata found for asset {0}."), FText::FromString(Asset->GetName())));
1600       Записывает в Info.ExpireDuration значение 3.0f
1601       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-166330"></a>

## FAssetFileContextMenu::ExecuteCopyAssetRegistryTags

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1607 · function

```
void FAssetFileContextMenu::ExecuteCopyAssetRegistryTags()
```

AST · строки 1607–1639

```
1609 Объявляет — const TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1610 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1612   Объявляет — TSharedPtr<FJsonObject> AssetObject;
1614   Если (SelectedAssets.Num() != 1)
1616     Записывает в AssetObject значение MakeShared<FJsonObject>()
1617     Вызывает JsonObject->SetObjectField(AssetData.PackageName.ToString(), AssetObject)
1619   Иначе
1621     Записывает в AssetObject значение JsonObject
1624   Вызывает AssetData.EnumerateTags([&AssetObject](const TPair<FName, FAssetTagValueRef>& TagPair) { AssetObject->SetStringField(TagPair.Key.ToString(), TagPair.Value.AsString()); })
1630 Объявляет — FString JsonString;
1631 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString);
1632 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
1634 Вызывает FPlatformApplicationMisc::ClipboardCopy(*JsonString)
1636 Объявляет — FNotificationInfo Info(LOCTEXT("CopyAssetRegistryTagsNotification", "Asset Registry Tags have been copied to clipboard."));
1637 Записывает в Info.ExpireDuration значение 3.0f
1638 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-166331"></a>

## FAssetFileContextMenu::ExecuteCopyAssetRegistryTags::__anon082d35210702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1625 · function

```
FAssetFileContextMenu::ExecuteCopyAssetRegistryTags::__anon082d35210702(const TPair<FName, FAssetTagValueRef>& TagPair)
```

Лямбда AST · строки 1625–1627

```
1624 Захват лямбды — [&AssetObject]
1626 Вызывает AssetObject->SetStringField(TagPair.Key.ToString(), TagPair.Value.AsString())
```

<a id="sym-166332"></a>

## FAssetFileContextMenu::CanModifyPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1641 · function

```
bool FAssetFileContextMenu::CanModifyPath(const FString & InPath) const
```

AST · строки 1641–1650

```
1643 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1644 Если (!AssetToolsModule.Get().GetWritableFolderPermissionList()->PassesStartsWithFilter(InPath))
1646   Возвращает false
1649 Возвращает true
```

<a id="sym-166333"></a>

## FAssetFileContextMenu::ExecuteDiffSelected

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1652 · function

```
void FAssetFileContextMenu::ExecuteDiffSelected() const
```

AST · строки 1652–1670

```
1654 Если (SelectedAssets.Num() >= 2)
1656   Объявляет — UObject* FirstObjectSelected = SelectedAssets[0].GetAsset();
1657   Объявляет — UObject* SecondObjectSelected = SelectedAssets[1].GetAsset();
1659   Если ((FirstObjectSelected != NULL) && (SecondObjectSelected != NULL))
1662     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1664     Объявляет — FRevisionInfo CurrentRevision;
1665     Записывает в CurrentRevision.Revision значение TEXT("")
1667     Вызывает AssetToolsModule.Get().DiffAssets(FirstObjectSelected, SecondObjectSelected, CurrentRevision, CurrentRevision)
```

<a id="sym-166334"></a>

## FAssetFileContextMenu::CanExecuteLoad

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1672 · function

```
bool FAssetFileContextMenu::CanExecuteLoad() const
```

AST · строки 1672–1675

```
1674 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-166335"></a>

## FAssetFileContextMenu::ExecuteLoad

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1677 · function

```
void FAssetFileContextMenu::ExecuteLoad()
```

AST · строки 1677–1698

```
1679 Объявляет — const bool bFullyLoad = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
1681 Объявляет — FScopedSlowTask SlowTask(SelectedAssets.Num(), LOCTEXT("LoadingSelectedAssets", "Loading Selected Assets..."));
1682 Вызывает SlowTask.MakeDialogDelayed(1.0f)
1684 Объявляет — TArray<UObject*> LoadedAssets;
1685 Перебор — for (const FAssetData& SelectedAsset : SelectedAssets)
1687   Если (UObject* LoadedAsset = SelectedAsset.GetAsset())
1689     Вызывает LoadedAssets.Add(LoadedAsset)
1691   Вызывает SlowTask.EnterProgressFrame(1)
1694 Если (bFullyLoad)
1696   Вызывает UEditorLoadingAndSavingUtils::FullyLoadAssets(LoadedAssets)
```

<a id="sym-166336"></a>

## FAssetFileContextMenu::CanExecuteReload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1700 · function

```
bool FAssetFileContextMenu::CanExecuteReload() const
```

AST · строки 1700–1703

```
1702 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-166337"></a>

## ProcessObjectForUncook

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1705 · function

```
void ProcessObjectForUncook(const UObject * Obj,TArray<UPackage * > & PackagesToReload)
```

AST · строки 1705–1723

```
1707 Если (Obj == nullptr)
1709   Завершает вызов без значения
1713 Вызывает FHybridPackageStoreBackend::ForceLoadPackageAsLoose(Obj->GetPackage()->GetPackageId())
1715 Объявляет — UPackage* Pkg = Obj->GetPackage();
1716 Если (Pkg->HasAnyPackageFlags(PKG_Cooked))
1718   Вызывает PackagesToReload.AddUnique(Pkg)
```

<a id="sym-166338"></a>

## ReloadPackages

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1725 · function

```
void ReloadPackages(TArray<FAssetData> & Assets,bool bUncookPackages)
```

AST · строки 1725–1796

```
1728 Если (GIsEditor)
1730   Объявляет — UEditorEngine* Editor = GEditor;
1731   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
1732   Если (PIEWorldContext)
1734     Объявляет — FNotificationInfo Notification(LOCTEXT("CannotReloadAssetInPIE", "Assets cannot be reloaded while in PIE."));
1735     Записывает в Notification.ExpireDuration значение 3.0f
1736     Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
1737     Завершает вызов без значения
1741 Если (Assets.Num() > 0)
1743   Объявляет — TArray<UPackage*> PackagesToReload;
1745   Цикл — for (auto AssetIt = Assets.CreateConstIterator(); AssetIt; ++AssetIt)
1747     Объявляет — const FAssetData& AssetData = *AssetIt;
1749     Если (AssetData.AssetClassPath == UObjectRedirector::StaticClass()->GetClassPathName())
1752       Переходит к следующей итерации — continue;
1755     Если (AssetData.AssetClassPath == UUserDefinedStruct::StaticClass()->GetClassPathName())
1757       Объявляет — FNotificationInfo Notification(LOCTEXT("CannotReloadUserStruct", "User created structures cannot be safely reloaded."));
1758       Записывает в Notification.ExpireDuration значение 3.0f
1759       Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
1760       Переходит к следующей итерации — continue;
1763     Если (AssetData.AssetClassPath == UUserDefinedEnum::StaticClass()->GetClassPathName())
1765       Объявляет — FNotificationInfo Notification(LOCTEXT("CannotReloadUserEnum", "User created enumerations cannot be safely reloaded."));
1766       Записывает в Notification.ExpireDuration значение 3.0f
1767       Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
1768       Переходит к следующей итерации — continue;
1772     Если (!bUncookPackages)
1774       Вызывает PackagesToReload.AddUnique(AssetData.GetPackage())
1777     Иначе
1781       Объявляет — UObject* AssetObj = AssetData.FastGetAsset();
1782       Если (AssetObj == nullptr)
1784         Вызывает UPackageTools::ReloadPackages({ AssetData.GetPackage() } )
1787       Вызывает ProcessObjectForUncook(AssetData.FastGetAsset(), PackagesToReload)
1791   Если (PackagesToReload.Num() > 0)
1793     Вызывает UPackageTools::ReloadPackages(PackagesToReload)
```

<a id="sym-166339"></a>

## FAssetFileContextMenu::ExecuteReload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1798 · function

```
void FAssetFileContextMenu::ExecuteReload()
```

Передаёт управление ReloadPackages с аргументами SelectedAssets, /*bUncook*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1801

```
1800 Вызывает ReloadPackages(SelectedAssets, /*bUncook*/false)
```

<a id="sym-166340"></a>

## FAssetFileContextMenu::CanExecuteReloadUncooked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1803 · function

```
bool FAssetFileContextMenu::CanExecuteReloadUncooked() const
```

AST · строки 1803–1806

```
1805 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-166341"></a>

## FAssetFileContextMenu::ExecuteReloadUncooked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1808 · function

```
void FAssetFileContextMenu::ExecuteReloadUncooked()
```

AST · строки 1808–1812

```
1810 Вызывает ReloadPackages(SelectedAssets, /*bUncook*/true)
1811 Вызывает OnRefreshView.ExecuteIfBound()
```

<a id="sym-166342"></a>

## FAssetFileContextMenu::ExecuteConsolidate

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1815 · function

```
void FAssetFileContextMenu::ExecuteConsolidate()
```

AST · строки 1815–1825

```
1817 Объявляет — TArray<UObject*> ObjectsToConsolidate;
1818 Объявляет — const bool SkipRedirectors = true;
1819 Вызывает GetSelectedAssets(ObjectsToConsolidate, SkipRedirectors)
1821 Если ( ObjectsToConsolidate.Num() > 0 )
1823   Вызывает FConsolidateToolWindow::AddConsolidationObjects( ObjectsToConsolidate )
```

<a id="sym-166343"></a>

## FAssetFileContextMenu::ExecuteCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1827 · function

```
void FAssetFileContextMenu::ExecuteCaptureThumbnail()
```

AST · строки 1827–1845

```
1829 Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
1831 Если ( ensure(GCurrentLevelEditingViewportClient) && ensure(Viewport) )
1834   Объявляет — FLevelEditorViewportClient* OldViewportClient = GCurrentLevelEditingViewportClient;
1836   Записывает в GCurrentLevelEditingViewportClient значение NULL
1837   Вызывает Viewport->Draw()
1839   Вызывает AssetViewUtils::CaptureThumbnailFromViewport(Viewport, SelectedAssets)
1842   Записывает в GCurrentLevelEditingViewportClient значение OldViewportClient
1843   Вызывает Viewport->Draw()
```

<a id="sym-166344"></a>

## FAssetFileContextMenu::ExecuteClearThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1847 · function

```
void FAssetFileContextMenu::ExecuteClearThumbnail()
```

Передаёт управление AssetViewUtils::ClearCustomThumbnails с аргументами SelectedAssets. Сам вызов записан как отдельная инструкция.

AST · строки 1847–1850

```
1849 Вызывает AssetViewUtils::ClearCustomThumbnails(SelectedAssets)
```

<a id="sym-166345"></a>

## FAssetFileContextMenu::ExecuteMigrateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1852 · function

```
void FAssetFileContextMenu::ExecuteMigrateAsset()
```

AST · строки 1852–1864

```
1855 Объявляет — TArray<FName> PackageNames;
1856 Вызывает PackageNames.Reserve(SelectedAssets.Num())
1857 Цикл — for (int32 AssetIdx = 0; AssetIdx < SelectedAssets.Num(); ++AssetIdx)
1859   Вызывает PackageNames.Add(SelectedAssets[AssetIdx].PackageName)
1862 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1863 Вызывает AssetToolsModule.Get().MigratePackages( PackageNames )
```

<a id="sym-166346"></a>

## FAssetFileContextMenu::ExecuteGoToCodeForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1866 · function

```
void FAssetFileContextMenu::ExecuteGoToCodeForAsset(UClass * SelectedClass)
```

AST · строки 1866–1877

```
1868 Если (SelectedClass)
1870   Объявляет — FString ClassHeaderPath;
1871   Если ( FSourceCodeNavigation::FindClassHeaderPath( SelectedClass, ClassHeaderPath ) && IFileManager::Get().FileSize( *ClassHeaderPath ) != INDEX_NONE )
1873     Объявляет — const FString AbsoluteHeaderPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ClassHeaderPath);
1874     Вызывает FSourceCodeNavigation::OpenSourceFile( AbsoluteHeaderPath )
```

<a id="sym-166347"></a>

## FAssetFileContextMenu::ExecuteGoToDocsForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1879 · function

```
void FAssetFileContextMenu::ExecuteGoToDocsForAsset(UClass * SelectedClass)
```

AST · строки 1879–1882

```
1881 Вызывает ExecuteGoToDocsForAsset(SelectedClass, FString())
```

<a id="sym-166348"></a>

## FAssetFileContextMenu::ExecuteGoToDocsForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1884 · function

```
void FAssetFileContextMenu::ExecuteGoToDocsForAsset(UClass * SelectedClass,const FString ExcerptSection)
```

AST · строки 1884–1895

```
1886 Если (SelectedClass)
1888   Объявляет — FString DocumentationLink = FEditorClassUtils::GetDocumentationLink(SelectedClass, ExcerptSection);
1889   Если (!DocumentationLink.IsEmpty())
1891     Объявляет — FString DocumentationLinkBaseUrl = FEditorClassUtils::GetDocumentationLinkBaseUrl(SelectedClass);
1892     Вызывает IDocumentation::Get()->Open(DocumentationLink, FDocumentationSourceInfo(TEXT("cb_docs")), DocumentationLinkBaseUrl)
```

<a id="sym-166349"></a>

## FAssetFileContextMenu::ExecuteResetLocalizationId

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1898 · function

```
void FAssetFileContextMenu::ExecuteResetLocalizationId()
```

AST · строки 1898–1918

```
1900 Объявляет — const FText ResetLocalizationIdMsg = LOCTEXT("ResetLocalizationIdMsg", "This will reset the localization ID of the selected assets and cause all text within them to lose their existing translations.\n\nAre you sure you want to do this?");
1901 Если (FMessageDialog::Open(EAppMsgType::YesNo, ResetLocalizationIdMsg) != EAppReturnType::Yes)
1903   Завершает вызов без значения
1906 Перебор — for (const FAssetData& AssetData : SelectedAssets)
1908   Объявляет — UObject* Asset = AssetData.GetAsset();
1909   Если (Asset)
1911     Если (!TextNamespaceUtil::HasDeterministicPackageNamespace(Asset))
1913       Вызывает Asset->Modify()
1914       Вызывает TextNamespaceUtil::ResetPackageNamespace(Asset)
```

<a id="sym-166350"></a>

## FAssetFileContextMenu::ExecuteShowLocalizationCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1921 · function

```
void FAssetFileContextMenu::ExecuteShowLocalizationCache(const FAssetData InAsset,const FString InPackageFilename)
```

AST · строки 1921–2027

```
1923 Объявляет — TStringBuilder<2048> LocalizationCacheStr;
1924 Объявляет — auto AppendLocalizationCache = [&LocalizationCacheStr](const FString& CachedLocalizationId, const TArray<FGatherableTextData>& GatherableTextDataArray) { // Convert the gathered text array into a readable format LocalizationCacheStr.Appendf(TEXT("Package: %s"), *CachedLocalizationId); for (const FGatherableTextData& GatherableTextData : GatherableTextDataArray) { if (LocalizationCacheStr.Len() > 0) { LocalizationCacheStr += TEXTVIEW("\n\n"); } TStringBuilder<512> KeysStr; TStringBuilder<512> EditorOnlyKeysStr; for (const FTextSourceSiteContext& TextSourceSiteContext : GatherableTextData.SourceSiteContexts) { TStringBuilder<512>* KeysStrPtr = TextSourceSiteContext.IsEditorOnly ? &EditorOnlyKeysStr : &KeysStr; if (KeysStrPtr->Len() > 0) { *KeysStrPtr += TEXTVIEW(", "); } *KeysStrPtr += TextSourceSiteContext.KeyName; } LocalizationCacheStr.Appendf(TEXT("Namespace: %s\n"), *GatherableTextData.NamespaceName); if (KeysStr.Len() > 0) { LocalizationCacheStr.Appendf(TEXT("Keys: %s\n"), *KeysStr); } if (EditorOnlyKeysStr.Len() > 0) { LocalizationCacheStr.Appendf(TEXT("Keys (Editor-Only): %s\n"), *EditorOnlyKeysStr); } LocalizationCacheStr.Appendf(TEXT("Source: %s"), *GatherableTextData.SourceData.SourceString); } };
1962 Объявляет — FString CachedLocalizationId;
1963 Объявляет — TArray<FGatherableTextData> GatherableTextDataArray;
1965 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InPackageFilename));
1966 Если (FileReader)
1969   Объявляет — FPackageFileSummary PackageFileSummary;
1970   Операция — *FileReader << PackageFileSummary
1971   Вызывает FileReader->SetCustomVersions(PackageFileSummary.GetCustomVersionContainer())
1973   Записывает в CachedLocalizationId значение PackageFileSummary.LocalizationId
1975   Если (PackageFileSummary.GatherableTextDataOffset > 0)
1977     Вызывает FileReader->Seek(PackageFileSummary.GatherableTextDataOffset)
1979     Вызывает GatherableTextDataArray.SetNum(PackageFileSummary.GatherableTextDataCount)
1980     Цикл — for (int32 GatherableTextDataIndex = 0; GatherableTextDataIndex < PackageFileSummary.GatherableTextDataCount; ++GatherableTextDataIndex)
1982       Операция — *FileReader << GatherableTextDataArray[GatherableTextDataIndex]
1987 Обновляет LocalizationCacheStr операцией += с TEXTVIEW("== On-Disk Cache ==\n\n")
1988 Вызывает AppendLocalizationCache(CachedLocalizationId, GatherableTextDataArray)
1993 Обновляет LocalizationCacheStr операцией += с TEXTVIEW("\n\n\n\n== In-Memory Cache ==\n\n")
1995 Если (UObject* Asset = InAsset.FastGetAsset())
1997   Объявляет — TArray<FGatherableTextData> GatherableTextDataArray;
1999   Объявляет — EPropertyLocalizationGathererResultFlags GatherableTextResultFlags = EPropertyLocalizationGathererResultFlags::Empty;
2000   Объявляет — FPropertyLocalizationDataGatherer _(GatherableTextDataArray, Asset->GetPackage(), GatherableTextResultFlags);
2002   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
2003     Объявляет — const FString CachedLocalizationId = TextNamespaceUtil::GetPackageNamespace(Asset);
2004     Вызывает AppendLocalizationCache(CachedLocalizationId, GatherableTextDataArray)
2007 Иначе
2009   Обновляет LocalizationCacheStr операцией += с TEXTVIEW("<Asset Not Loaded>")
2014 Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("LocalizationCache", "Localization Cache"), SNew(SBox) .MaxDesiredWidth(800.0f) .MaxDesiredHeight(400.0f) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .AutoWrapText(true) .Text(FText::AsCultureInvariant(LocalizationCacheStr)) ], SGenericDialogWidget::FArguments() .UseScrollBox(false) )
```

<a id="sym-166351"></a>

## FAssetFileContextMenu::ExecuteShowLocalizationCache::__anon082d35210802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 1925 · function

```
FAssetFileContextMenu::ExecuteShowLocalizationCache::__anon082d35210802(const FString& CachedLocalizationId, const TArray<FGatherableTextData>& GatherableTextDataArray)
```

Лямбда AST · строки 1925–1958

```
1924 Захват лямбды — [&LocalizationCacheStr]
1927 Вызывает LocalizationCacheStr.Appendf(TEXT("Package: %s"), *CachedLocalizationId)
1928 Перебор — for (const FGatherableTextData& GatherableTextData : GatherableTextDataArray)
1930   Если (LocalizationCacheStr.Len() > 0)
1932     Обновляет LocalizationCacheStr операцией += с TEXTVIEW("\n\n")
1935   Объявляет — TStringBuilder<512> KeysStr;
1936   Объявляет — TStringBuilder<512> EditorOnlyKeysStr;
1937   Перебор — for (const FTextSourceSiteContext& TextSourceSiteContext : GatherableTextData.SourceSiteContexts)
1939     Объявляет — TStringBuilder<512>* KeysStrPtr = TextSourceSiteContext.IsEditorOnly ? &EditorOnlyKeysStr : &KeysStr;
1940     Если (KeysStrPtr->Len() > 0)
1942       Обновляет *KeysStrPtr операцией += с TEXTVIEW(", ")
1944     Обновляет *KeysStrPtr операцией += с TextSourceSiteContext.KeyName
1947   Вызывает LocalizationCacheStr.Appendf(TEXT("Namespace: %s\n"), *GatherableTextData.NamespaceName)
1948   Если (KeysStr.Len() > 0)
1950     Вызывает LocalizationCacheStr.Appendf(TEXT("Keys: %s\n"), *KeysStr)
1952   Если (EditorOnlyKeysStr.Len() > 0)
1954     Вызывает LocalizationCacheStr.Appendf(TEXT("Keys (Editor-Only): %s\n"), *EditorOnlyKeysStr)
1956   Вызывает LocalizationCacheStr.Appendf(TEXT("Source: %s"), *GatherableTextData.SourceData.SourceString)
```

<a id="sym-166352"></a>

## FAssetFileContextMenu::ExecuteExport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2029 · function

```
void FAssetFileContextMenu::ExecuteExport()
```

AST · строки 2029–2041

```
2031 Объявляет — TArray<UObject*> ObjectsToExport;
2032 Объявляет — const bool SkipRedirectors = false;
2033 Вызывает GetSelectedAssets(ObjectsToExport, SkipRedirectors)
2035 Если ( ObjectsToExport.Num() > 0 )
2037   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
2039   Вызывает AssetToolsModule.Get().ExportAssetsWithDialog(ObjectsToExport, true)
```

<a id="sym-166353"></a>

## FAssetFileContextMenu::ExecuteBulkExport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2043 · function

```
void FAssetFileContextMenu::ExecuteBulkExport()
```

AST · строки 2043–2055

```
2045 Объявляет — TArray<UObject*> ObjectsToExport;
2046 Объявляет — const bool SkipRedirectors = false;
2047 Вызывает GetSelectedAssets(ObjectsToExport, SkipRedirectors)
2049 Если ( ObjectsToExport.Num() > 0 )
2051   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
2053   Вызывает AssetToolsModule.Get().ExportAssetsWithDialog(ObjectsToExport, false)
```

<a id="sym-166354"></a>

## FAssetFileContextMenu::CanExecuteCreateBlueprintUsing

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2057 · function

```
bool FAssetFileContextMenu::CanExecuteCreateBlueprintUsing() const
```

AST · строки 2057–2072

```
2060 Если (SelectedAssets.Num() == 1)
2064   Если (UClass* AssetClass = SelectedAssets[0].GetClass(EResolveClass::No))
2067     Возвращает FComponentAssetBrokerage::GetPrimaryComponentForAsset(AssetClass) != nullptr
2071 Возвращает false
```

<a id="sym-166355"></a>

## FAssetFileContextMenu::CanExecuteFindAssetInWorld

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2074 · function

```
bool FAssetFileContextMenu::CanExecuteFindAssetInWorld() const
```

AST · строки 2074–2077

```
2076 Возвращает bAtLeastOneNonRedirectorSelected
```

<a id="sym-166356"></a>

## FAssetFileContextMenu::CanExecuteProperties

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2079 · function

```
bool FAssetFileContextMenu::CanExecuteProperties() const
```

AST · строки 2079–2082

```
2081 Возвращает bAtLeastOneNonRedirectorSelected
```

<a id="sym-166357"></a>

## FAssetFileContextMenu::CanExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2084 · function

```
bool FAssetFileContextMenu::CanExecutePropertyMatrix(FText & OutErrorMessage) const
```

AST · строки 2084–2110

```
2086 Объявляет — bool bResult = bAtLeastOneNonRedirectorSelected;
2087 Если (bAtLeastOneNonRedirectorSelected)
2089   Объявляет — const bool SkipRedirectors = true;
2090   Объявляет — TArray<FAssetData> AssetDataList;
2091   Вызывает GetSelectedAssetData(AssetDataList, SkipRedirectors)
2094   Объявляет — static FName GeneratedClassName = TEXT("GeneratedClass");
2095   Перебор — for (const FAssetData& AssetData : AssetDataList)
2097     Объявляет — FString GeneratedClassValue;
2098     Если (AssetData.GetTagValue(GeneratedClassName, GeneratedClassValue))
2100       Если (GeneratedClassValue.IsEmpty() || GeneratedClassValue == TEXT("None"))
2102         Записывает в OutErrorMessage значение LOCTEXT("InvalidBlueprint", "A selected Blueprint is invalid.")
2103         Записывает в bResult значение false
2104         Выходит из ближайшего цикла или switch — break;
2109 Возвращает bResult
```

<a id="sym-166358"></a>

## FAssetFileContextMenu::CanExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2112 · function

```
bool FAssetFileContextMenu::CanExecutePropertyMatrix() const
```

AST · строки 2112–2116

```
2114 Объявляет — FText ErrorMessageDummy;
2115 Возвращает CanExecutePropertyMatrix(ErrorMessageDummy)
```

<a id="sym-166359"></a>

## FAssetFileContextMenu::GetExecutePropertyMatrixTooltip

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2118 · function

```
FText FAssetFileContextMenu::GetExecutePropertyMatrixTooltip() const
```

AST · строки 2118–2126

```
2120 Объявляет — FText ResultTooltip;
2121 Если (CanExecutePropertyMatrix(ResultTooltip))
2123   Записывает в ResultTooltip значение LOCTEXT("PropertyMatrixTooltip", "Bulk edit the selected assets in the Property Matrix")
2125 Возвращает ResultTooltip
```

<a id="sym-166360"></a>

## FAssetFileContextMenu::CanExecuteCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2128 · function

```
bool FAssetFileContextMenu::CanExecuteCaptureThumbnail() const
```

Результат определяет оператор != для левого операнда GCurrentLevelEditingViewportClient и правого операнда NULL.

AST · строки 2128–2131

```
2130 Возвращает GCurrentLevelEditingViewportClient != NULL
```

<a id="sym-166361"></a>

## FAssetFileContextMenu::CanClearCustomThumbnails

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2133 · function

```
bool FAssetFileContextMenu::CanClearCustomThumbnails() const
```

AST · строки 2133–2144

```
2135 Цикл — for ( auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt )
2137   Если ( AssetViewUtils::AssetHasCustomThumbnail(*AssetIt) )
2139     Возвращает true
2143 Возвращает false
```

<a id="sym-166362"></a>

## FAssetFileContextMenu::CacheCanExecuteVars

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2146 · function

```
void FAssetFileContextMenu::CacheCanExecuteVars()
```

AST · строки 2146–2170

```
2148 Записывает в bAtLeastOneNonRedirectorSelected значение false
2150 Цикл — for (auto AssetIt = SelectedAssets.CreateConstIterator(); AssetIt; ++AssetIt)
2152   Объявляет — const FAssetData& AssetData = *AssetIt;
2153   Если ( !AssetData.IsValid() )
2155     Переходит к следующей итерации — continue;
2158   Если ( !bAtLeastOneNonRedirectorSelected && AssetData.AssetClassPath != UObjectRedirector::StaticClass()->GetClassPathName() )
2160     Записывает в bAtLeastOneNonRedirectorSelected значение true
2163   Если ( bAtLeastOneNonRedirectorSelected )
2167     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-166363"></a>

## FAssetFileContextMenu::GetSelectedPackageNames

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2172 · function

```
void FAssetFileContextMenu::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

AST · строки 2172–2178

```
2174 Цикл — for (int32 AssetIdx = 0; AssetIdx < SelectedAssets.Num(); ++AssetIdx)
2176   Вызывает OutPackageNames.Add(SelectedAssets[AssetIdx].PackageName.ToString())
```

<a id="sym-166364"></a>

## FAssetFileContextMenu::GetSelectedPackages

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2180 · function

```
void FAssetFileContextMenu::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

AST · строки 2180–2191

```
2182 Цикл — for (int32 AssetIdx = 0; AssetIdx < SelectedAssets.Num(); ++AssetIdx)
2184   Объявляет — UPackage* Package = FindPackage(NULL, *SelectedAssets[AssetIdx].PackageName.ToString());
2186   Если ( Package )
2188     Вызывает OutPackages.Add(Package)
```

<a id="sym-166365"></a>

## FAssetFileContextMenu::MakeChunkIDListMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2193 · function

```
void FAssetFileContextMenu::MakeChunkIDListMenu(UToolMenu * Menu)
```

AST · строки 2193–2222

```
2195 Объявляет — TArray<int32> FoundChunks;
2196 Перебор — for (const auto& SelectedAsset : SelectedAssets)
2198   Объявляет — UPackage* Package = FindPackage(NULL, *SelectedAsset.PackageName.ToString());
2200   Если (Package)
2202     Перебор — for (auto ChunkID : Package->GetChunkIDs())
2204       Вызывает FoundChunks.AddUnique(ChunkID)
2209 Объявляет — FToolMenuSection& Section = Menu->AddSection("Chunks");
2210 Перебор — for (auto ChunkID : FoundChunks)
2212   Вызывает Section.AddMenuEntry( NAME_None, FText::Format(LOCTEXT("PackageChunk", "Chunk {0}"), FText::AsNumber(ChunkID)), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAssetFileContextMenu::ExecuteRemoveChunkID, ChunkID) ) )
```

<a id="sym-166366"></a>

## FAssetFileContextMenu::ExecuteAssignChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2224 · function

```
void FAssetFileContextMenu::ExecuteAssignChunkID()
```

AST · строки 2224–2304

```
2226 Объявляет — TSharedPtr<SWidget> ParentWidgetPtr = ParentWidget.Pin();
2227 Если (SelectedAssets.Num() > 0 && ParentWidgetPtr)
2230   Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
2231   Объявляет — FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
2233   Объявляет — FVector2D AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition(Anchor, FVector2D(441, 537), true, FVector2D::ZeroVector, Orient_Horizontal);
2235   Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .AutoCenter(EAutoCenter::None) .ScreenPosition(AdjustedSummonLocation) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized) .Title(LOCTEXT("WindowHeader", "Enter Chunk ID"));
2243   Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MeshPaint_LabelStrength", "Chunk ID")) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinSliderValue(0) .MaxSliderValue(300) .MinValue(0) .MaxValue(300) .Value(this, &FAssetFileContextMenu::GetChunkIDSelection) .OnValueChanged(this, &FAssetFileContextMenu::OnChunkIDAssignChanged) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ChunkIDAssign_Yes", "OK")) .OnClicked(this, &FAssetFileContextMenu::OnChunkIDAssignCommit, Window) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ChunkIDAssign_No", "Cancel")) .OnClicked(this, &FAssetFileContextMenu::OnChunkIDAssignCancel, Window) ] ] )
2301   Записывает в ChunkIDSelected значение 0
2302   Вызывает FSlateApplication::Get().AddModalWindow(Window.ToSharedRef(), ParentWidgetPtr)
```

<a id="sym-166367"></a>

## FAssetFileContextMenu::ExecuteRemoveAllChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2306 · function

```
void FAssetFileContextMenu::ExecuteRemoveAllChunkID()
```

AST · строки 2306–2319

```
2308 Объявляет — TArray<int32> EmptyChunks;
2309 Перебор — for (const auto& SelectedAsset : SelectedAssets)
2311   Объявляет — UPackage* Package = FindPackage(NULL, *SelectedAsset.PackageName.ToString());
2313   Если (Package)
2315     Вызывает Package->SetChunkIDs(EmptyChunks)
2316     Вызывает Package->SetDirtyFlag(true)
```

<a id="sym-166368"></a>

## FAssetFileContextMenu::GetChunkIDSelection

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2321 · function

```
TOptional<int32> FAssetFileContextMenu::GetChunkIDSelection() const
```

AST · строки 2321–2324

```
2323 Возвращает ChunkIDSelected
```

<a id="sym-166369"></a>

## FAssetFileContextMenu::OnChunkIDAssignChanged

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2326 · function

```
void FAssetFileContextMenu::OnChunkIDAssignChanged(int32 NewChunkID)
```

Выполняет присваивание ChunkIDSelected из NewChunkID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2326–2329

```
2328 Записывает в ChunkIDSelected значение NewChunkID
```

<a id="sym-166370"></a>

## FAssetFileContextMenu::OnChunkIDAssignCommit

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2331 · function

```
FReply FAssetFileContextMenu::OnChunkIDAssignCommit(TSharedPtr<SWindow> Window)
```

AST · строки 2331–2349

```
2333 Перебор — for (const auto& SelectedAsset : SelectedAssets)
2335   Объявляет — UPackage* Package = FindPackage(NULL, *SelectedAsset.PackageName.ToString());
2337   Если (Package)
2339     Объявляет — TArray<int32> CurrentChunks = Package->GetChunkIDs();
2340     Вызывает CurrentChunks.AddUnique(ChunkIDSelected)
2341     Вызывает Package->SetChunkIDs(CurrentChunks)
2342     Вызывает Package->SetDirtyFlag(true)
2346 Вызывает Window->RequestDestroyWindow()
2348 Возвращает FReply::Handled()
```

<a id="sym-166371"></a>

## FAssetFileContextMenu::OnChunkIDAssignCancel

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2351 · function

```
FReply FAssetFileContextMenu::OnChunkIDAssignCancel(TSharedPtr<SWindow> Window)
```

AST · строки 2351–2356

```
2353 Вызывает Window->RequestDestroyWindow()
2355 Возвращает FReply::Handled()
```

<a id="sym-166372"></a>

## FAssetFileContextMenu::ExecuteRemoveChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFileContextMenu.cpp, строка 2358 · function

```
void FAssetFileContextMenu::ExecuteRemoveChunkID(int32 ChunkID)
```

AST · строки 2358–2377

```
2360 Перебор — for (const auto& SelectedAsset : SelectedAssets)
2362   Объявляет — UPackage* Package = FindPackage(NULL, *SelectedAsset.PackageName.ToString());
2364   Если (Package)
2366     Объявляет — int32 FoundIndex;
2367     Объявляет — TArray<int32> CurrentChunks = Package->GetChunkIDs();
2368     Вызывает CurrentChunks.Find(ChunkID, FoundIndex)
2369     Если (FoundIndex != INDEX_NONE)
2371       Вызывает CurrentChunks.RemoveAt(FoundIndex)
2372       Вызывает Package->SetChunkIDs(CurrentChunks)
2373       Вызывает Package->SetDirtyFlag(true)
```

<a id="sym-166373"></a>

## FAssetFolderContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 19 · function

```
void FAssetFolderContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths)
```

AST · строки 19–22

```
21 Вызывает MakeContextMenu(InMenu, InSelectedPackagePaths, TArray<FString>())
```

<a id="sym-166374"></a>

## FAssetFolderContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 24 · function

```
void FAssetFolderContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths,const TArray<FString> & InSelectedPackages)
```

AST · строки 24–33

```
26 Записывает в SelectedPaths значение InSelectedPackagePaths
27 Записывает в SelectedPackages значение InSelectedPackages
29 Если (SelectedPaths.Num() > 0)
31   Вызывает AddMenuOptions(InMenu)
```

<a id="sym-166375"></a>

## FAssetFolderContextMenu::AddMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 35 · function

```
void FAssetFolderContextMenu::AddMenuOptions(UToolMenu * Menu)
```

AST · строки 35–71

```
37 Объявляет — UContentBrowserDataMenuContext_FolderMenu* Context = Menu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
38 Вызывает checkf(Context, TEXT("Required context UContentBrowserDataMenuContext_FolderMenu was missing!"))
40 Если (Context->bCanBeModified)
44   Объявляет — FToolMenuSection& Section = Menu->AddSection("PathContextBulkOperations", LOCTEXT("AssetTreeBulkMenuHeading", "Bulk Operations") );
48   Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry( "FixUpRedirectorsInFolder", LOCTEXT("FixUpRedirectorsInFolder", "Update Redirector References"), LOCTEXT("FixUpRedirectorsInFolderTooltip", "Finds references to all redirectors in the selected items and resaves the referencing assets if possible, so that they reference the target of the redirector directly instead."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Adjust"), FUIAction(FExecuteAction::CreateSP(this, &FAssetFolderContextMenu::ExecuteFixUpRedirectorsInFolder)));
54   Записывает в Entry.InsertPosition значение FToolMenuInsert("Delete", EToolMenuInsertType::After)
57   Если (!SelectedPaths.IsEmpty() || !SelectedPackages.IsEmpty())
60     Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry( "MigrateFolder", LOCTEXT("MigrateFolder", "Migrate..."), LOCTEXT("MigrateFolderTooltip", "Copies assets found in the selection and their dependencies to another content folder."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.Migrate"), FUIAction( FExecuteAction::CreateSP( this, &FAssetFolderContextMenu::ExecuteMigrateFolder ) ) );
67     Записывает в Entry.InsertPosition значение FToolMenuInsert("FixUpRedirectorsInFolder", EToolMenuInsertType::After)
```

<a id="sym-166376"></a>

## FAssetFolderContextMenu::ExecuteMigrateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 73 · function

```
void FAssetFolderContextMenu::ExecuteMigrateFolder()
```

AST · строки 73–105

```
75 Объявляет — const FString& SourcesPath = GetFirstSelectedPath();
76 Если ( ensure(SourcesPath.Len()) )
79   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
80   Если ( AssetRegistryModule.Get().IsLoadingAssets() )
82     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT( "MigrateFolderAssetsNotDiscovered", "You must wait until asset discovery is complete to migrate a folder" ))
83     Завершает вызов без значения
87   Объявляет — TArray<FAssetData> AssetDataList;
88   Объявляет — TArray<FName> PackageNames;
89   Вызывает AssetViewUtils::GetAssetsInPaths(SelectedPaths, AssetDataList)
90   Цикл — for ( auto AssetIt = AssetDataList.CreateConstIterator(); AssetIt; ++AssetIt )
93     Если (AssetIt->GetOptionalOuterPathName().IsNone())
95       Вызывает PackageNames.Add((*AssetIt).PackageName)
99   Вызывает PackageNames.Append(SelectedPackages)
102   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
103   Вызывает AssetToolsModule.Get().MigratePackages( PackageNames )
```

<a id="sym-166377"></a>

## FAssetFolderContextMenu::ExecuteFixUpRedirectorsInFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 107 · function

```
void FAssetFolderContextMenu::ExecuteFixUpRedirectorsInFolder()
```

AST · строки 107–176

```
109 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
112 Объявляет — FARFilter Filter;
113 Записывает в Filter.bRecursivePaths значение true
115 Вызывает Filter.PackagePaths.Reserve(SelectedPaths.Num())
116 Перебор — for (const FString& Path : SelectedPaths)
118   Вызывает Filter.PackagePaths.Emplace(*Path)
121 Если (!SelectedPaths.IsEmpty())
123   Вызывает Filter.ClassPaths.Add(UObjectRedirector::StaticClass()->GetClassPathName())
127 Объявляет — TArray<FAssetData> AssetList;
128 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetList)
130 Вызывает Filter.Clear()
132 Вызывает Filter.PackageNames.Reserve(SelectedPackages.Num())
133 Перебор — for (const FString& PackageName : SelectedPackages)
135   Вызывает Filter.PackageNames.Emplace(*PackageName)
138 Если (!SelectedPackages.IsEmpty())
140   Вызывает Filter.ClassPaths.Add(UObjectRedirector::StaticClass()->GetClassPathName())
143 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetList)
145 Если (AssetList.Num() == 0)
147   Завершает вызов без значения
150 Объявляет — FScopedSlowTask SlowTask(3, LOCTEXT("FixupRedirectorsSlowTask", "Fixing up redirectors"));
151 Вызывает SlowTask.MakeDialog(true)
153 Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("FixupRedirectors_LoadAssets", "Loading Assets..."))
154 Объявляет — TArray<UObject*> Objects;
155 Объявляет — AssetViewUtils::FLoadAssetsSettings Settings{ .bFollowRedirectors = false, .bAllowCancel = true, };
159 Объявляет — AssetViewUtils::ELoadAssetsResult Result = AssetViewUtils::LoadAssetsIfNeeded(AssetList, Objects, Settings);
160 Если (Result != AssetViewUtils::ELoadAssetsResult::Cancelled && !SlowTask.ShouldCancel())
162   Объявляет — TArray<UObjectRedirector*> Redirectors;
163   Перебор — for (UObject* Object : Objects)
165     Если (UObjectRedirector* Redirector = Cast<UObjectRedirector>(Object))
167       Вызывает Redirectors.Add(Redirector)
171   Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("FixupRedirectors_FixupReferencers", "Fixing up referencers..."))
173   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
174   Вызывает AssetToolsModule.Get().FixupReferencers(Redirectors, true, ERedirectFixupMode::PromptForDeletingRedirectors)
```

<a id="sym-166378"></a>

## FAssetFolderContextMenu::GetFirstSelectedPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetFolderContextMenu.cpp, строка 178 · function

```
FString FAssetFolderContextMenu::GetFirstSelectedPath() const
```

AST · строки 178–181

```
180 Возвращает SelectedPaths.Num() > 0 ? SelectedPaths[0] : TEXT("")
```

<a id="sym-166379"></a>

## FAssetPropertyTagCache::Get

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 9 · function

```
FAssetPropertyTagCache & FAssetPropertyTagCache::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FAssetPropertyTagCache AssetPropertyTagCache;
12 Возвращает AssetPropertyTagCache
```

<a id="sym-166380"></a>

## FAssetPropertyTagCache::FindCacheForClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 15 · function

```
const FAssetPropertyTagCache::FClassPropertyTagCache * FAssetPropertyTagCache::FindCacheForClass(FTopLevelAssetPath InClassName)
```

AST · строки 15–20

```
17 Объявляет — FReadScopeLock ReadScope(Lock);
18 Объявляет — TSharedPtr<FClassPropertyTagCache> ClassCache = ClassToCacheMap.FindRef(InClassName);
19 Возвращает ClassCache.Get()
```

<a id="sym-166381"></a>

## FAssetPropertyTagCache::GetCacheForClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 22 · function

```
const FAssetPropertyTagCache::FClassPropertyTagCache & FAssetPropertyTagCache::GetCacheForClass(FTopLevelAssetPath InClassName)
```

Границы Ctags · строки 22–40

```
24 Объявляет — TSharedPtr<FClassPropertyTagCache> ClassCache;
26 Объявляет — FReadScopeLock ReadScope(Lock);
27 Записывает в ClassCache значение ClassToCacheMap.FindRef(InClassName)
29 Если (ClassCache.IsValid())
31   Возвращает *ClassCache
33 Вызывает TryCacheClass(InClassName)
35 Объявляет — FReadScopeLock ReadScope(Lock);
36 Записывает в ClassCache значение ClassToCacheMap.FindRef(InClassName)
38 Вызывает checkf(ClassCache.IsValid(), TEXT("Failed to create property tag cache for class %s"), *WriteToString<256>(InClassName))
39 Возвращает *ClassCache
```

<a id="sym-166382"></a>

## FAssetPropertyTagCache::CachePendingClasses

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 42 · function

```
void FAssetPropertyTagCache::CachePendingClasses()
```

AST · строки 42–54

```
44 Объявляет — TSet<FTopLevelAssetPath> PendingCopy;
46 Объявляет — FWriteScopeLock WriteScope(Lock);
47 Записывает в PendingCopy значение PendingClasses
50 Перебор — for (FTopLevelAssetPath Path : PendingCopy)
52   Вызывает TryCacheClass(Path)
```

<a id="sym-166383"></a>

## FAssetPropertyTagCache::TryCacheClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 56 · function

```
void FAssetPropertyTagCache::TryCacheClass(FTopLevelAssetPath InClassName)
```

AST · строки 56–164

```
58 Объявляет — TSharedPtr<FClassPropertyTagCache> ClassCache;
61 Объявляет — FReadScopeLock ReadScope(Lock);
62 Записывает в ClassCache значение ClassToCacheMap.FindRef(InClassName)
65 Если (ClassCache.IsValid())
67   Завершает вызов без значения
70 Объявляет — auto GetAssetClass = [&InClassName]() { UClass* FoundClass = FindObject<UClass>(InClassName); if (!FoundClass) { // Look for class redirectors FString NewPath = FLinkerLoad::FindNewPathNameForClass(InClassName.ToString(), false); if (!NewPath.IsEmpty()) { FoundClass = FindObject<UClass>(nullptr, *NewPath); } } return FoundClass; };
87 Если (UClass* AssetClass = GetAssetClass())
90   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, Verbose, "Creating asset property tag cache for %ls", *WriteToString<256>(InClassName))
92   Записывает в ClassCache значение MakeShared<FClassPropertyTagCache>()
93   Объявляет — FTopLevelAssetPath ActualClassPath(AssetClass);
96   Объявляет — UObject* AssetClassDefaultObject = AssetClass->GetDefaultObject();
97   Объявляет — FAssetRegistryTagsContextData TagsContext(AssetClassDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
98   Вызывает AssetClassDefaultObject->GetAssetRegistryTags(TagsContext)
99   Объявляет — TMap<FName, UObject::FAssetRegistryTagMetadata> AssetTagMetaData;
100   Вызывает AssetClassDefaultObject->GetAssetRegistryTagMetadata(AssetTagMetaData)
102   Вызывает ClassCache->TagNameToCachedDataMap.Reserve(TagsContext.Tags.Num())
103   Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
105     Объявляет — FPropertyTagCache& TagCache = ClassCache->TagNameToCachedDataMap.Add(TagPair.Key);
106     Записывает в TagCache.TagType значение TagPair.Value.Type
107     Записывает в TagCache.DisplayFlags значение TagPair.Value.DisplayFlags
109     Если (const UObject::FAssetRegistryTagMetadata* TagMetaData = AssetTagMetaData.Find(TagPair.Key))
111       Записывает в TagCache.DisplayName значение TagMetaData->DisplayName
112       Записывает в TagCache.TooltipText значение TagMetaData->TooltipText
113       Записывает в TagCache.Suffix значение TagMetaData->Suffix
114       Записывает в TagCache.ImportantValue значение TagMetaData->ImportantValue
116     Иначе
119       Объявляет — const FProperty* Property = FindFProperty<FProperty>(AssetClass, TagPair.Key);
120       Записывает в TagCache.TooltipText значение Property ? Property->GetToolTipText() : FText::FromString(FName::NameToDisplayString(TagPair.Key.ToString(), false))
124     Если (TagCache.DisplayName.IsEmpty())
126       Если (const FProperty* TagField = FindFProperty<FProperty>(AssetClass, TagPair.Key))
129         Записывает в TagCache.DisplayName значение TagField->GetDisplayNameText()
131       Иначе
134         Записывает в TagCache.DisplayName значение FText::AsCultureInvariant(FName::NameToDisplayString(TagPair.Key.ToString(), /*bIsBool*/false))
141     Объявляет — const FName SanitizedDisplayName = MakeObjectNameFromDisplayLabel(TagCache.DisplayName.ToString(), NAME_None);
142     Если (TagPair.Key != SanitizedDisplayName)
144       Вызывает ClassCache->DisplayNameToTagNameMap.Add(SanitizedDisplayName, TagPair.Key)
149   Объявляет — FWriteScopeLock WriteScope(Lock);
150   Вызывает ClassToCacheMap.Add(ActualClassPath, ClassCache)
151   Вызывает PendingClasses.Remove(ActualClassPath)
152   Если (InClassName != ActualClassPath)
154     Вызывает ClassToCacheMap.Add(InClassName, ClassCache)
155     Вызывает PendingClasses.Remove(InClassName)
158 Иначе
161   Объявляет — FWriteScopeLock WriteScope(Lock);
162   Вызывает PendingClasses.Add(InClassName)
```

<a id="sym-166384"></a>

## FAssetPropertyTagCache::TryCacheClass::__anonbab1effc0102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/AssetPropertyTagCache.cpp, строка 71 · function

```
FAssetPropertyTagCache::TryCacheClass::__anonbab1effc0102()
```

Лямбда AST · строки 71–85

```
70 Захват лямбды — [&InClassName]
72 Объявляет — UClass* FoundClass = FindObject<UClass>(InClassName);
74 Если (!FoundClass)
77   Объявляет — FString NewPath = FLinkerLoad::FindNewPathNameForClass(InClassName.ToString(), false);
78   Если (!NewPath.IsEmpty())
80     Записывает в FoundClass значение FindObject<UClass>(nullptr, *NewPath)
84 Возвращает FoundClass
```

<a id="sym-166385"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogContentBrowserAssetDataSource)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-166386"></a>

## ContentBrowserAssetData::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 42 · function

```
FContentBrowserItemData ContentBrowserAssetData::CreateAssetFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalFolderPath,const bool bIsCookedPath,const bool bIsPlugin)
```

AST · строки 42–61

```
49 Объявляет — const FString FolderItemName = FPackageName::GetShortName(InInternalFolderPath);
50 Объявляет — FText FolderDisplayNameOverride = ContentBrowserDataUtils::GetFolderItemDisplayNameOverride( InInternalFolderPath, FolderItemName, /*bIsClassesFolder*/ false, bIsCookedPath);
52 Возвращает FContentBrowserItemData( InOwnerDataSource, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Asset | (bIsPlugin ? EContentBrowserItemFlags::Category_Plugin : EContentBrowserItemFlags::None), InVirtualPath, *FolderItemName, MoveTemp(FolderDisplayNameOverride), MakeShared<FContentBrowserAssetFolderItemDataPayload>(InInternalFolderPath), { InInternalFolderPath })
```

<a id="sym-166387"></a>

## ContentBrowserAssetData::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 63 · function

```
FContentBrowserItemData ContentBrowserAssetData::CreateAssetFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FAssetData & InAssetData,const bool bIsPluginAsset)
```

AST · строки 63–79

```
70 Возвращает FContentBrowserItemData( InOwnerDataSource, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset | (bIsPluginAsset ? EContentBrowserItemFlags::Category_Plugin : EContentBrowserItemFlags::None), InVirtualPath, InAssetData.AssetName, FText(), MakeShared<FContentBrowserAssetFileItemDataPayload>(InAssetData), { InInternalPath })
```

<a id="sym-166388"></a>

## ContentBrowserAssetData::CreateUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 81 · function

```
FContentBrowserItemData ContentBrowserAssetData::CreateUnsupportedAssetFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FAssetData & InAssetData)
```

AST · строки 81–96

```
87 Возвращает FContentBrowserItemData( InOwnerDataSource, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset | EContentBrowserItemFlags::Misc_Unsupported, InVirtualPath, InAssetData.AssetName, FText(), MakeShared<FContentBrowserUnsupportedAssetFileItemDataPayload>(InAssetData), { InInternalPath })
```

<a id="sym-166389"></a>

## ContentBrowserAssetData::GetAssetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 99 · function

```
TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> ContentBrowserAssetData::GetAssetFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 99–109

```
101 Если (InItem.GetOwnerDataSource() == InOwnerDataSource // If both these flags are not present, it's a virtual folder && EnumHasAllFlags(InItem.GetItemFlags(), EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Asset) && InItem.IsSupported())
106   Возвращает StaticCastSharedPtr<const FContentBrowserAssetFolderItemDataPayload>(InItem.GetPayload())
108 Возвращает nullptr
```

<a id="sym-166390"></a>

## ContentBrowserAssetData::GetAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 111 · function

```
TSharedPtr<const FContentBrowserAssetFileItemDataPayload> ContentBrowserAssetData::GetAssetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 111–118

```
113 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && InItem.IsFile() && InItem.IsSupported())
115   Возвращает StaticCastSharedPtr<const FContentBrowserAssetFileItemDataPayload>(InItem.GetPayload())
117 Возвращает nullptr
```

<a id="sym-166391"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 120 · function

```
TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 120–128

```
122 Если (InItem.GetOwnerDataSource() == InOwnerDataSource && EnumHasAllFlags(InItem.GetItemFlags(), EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Misc_Unsupported))
124   Возвращает StaticCastSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload>(InItem.GetPayload())
127 Возвращает nullptr
```

<a id="sym-166392"></a>

## ContentBrowserAssetData::EnumerateAssetFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 130 · function

```
void ContentBrowserAssetData::EnumerateAssetFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback)
```

AST · строки 130–142

```
132 Перебор — for (const FContentBrowserItemData& Item : InItems)
134   Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, Item))
136     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
138       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-166393"></a>

## ContentBrowserAssetData::EnumerateAssetFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 144 · function

```
void ContentBrowserAssetData::EnumerateAssetFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback)
```

AST · строки 144–156

```
146 Перебор — for (const FContentBrowserItemData& Item : InItems)
148   Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, Item))
150     Если (!InAssetPayloadCallback(AssetPayload.ToSharedRef()))
152       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-166394"></a>

## ContentBrowserAssetData::EnumerateAssetItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 158 · function

```
void ContentBrowserAssetData::EnumerateAssetItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback)
```

AST · строки 158–161

```
160 Вызывает EnumerateAssetItemPayloads(InOwnerDataSource, InItems, InFolderPayloadCallback, InAssetPayloadCallback, [](const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>&){ return true; })
```

<a id="sym-166395"></a>

## ContentBrowserAssetData::EnumerateAssetItemPayloads::__anon0ef44e290102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 160 · function

```
ContentBrowserAssetData::EnumerateAssetItemPayloads::__anon0ef44e290102(const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>&)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает true
```

<a id="sym-166396"></a>

## ContentBrowserAssetData::EnumerateAssetItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 163 · function

```
void ContentBrowserAssetData::EnumerateAssetItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload> &)> InUnsupportedAssetPayloadCallback)
```

AST · строки 163–191

```
165 Перебор — for (const FContentBrowserItemData& Item : InItems)
167   Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, Item))
169     Если (!InFolderPayloadCallback(FolderPayload.ToSharedRef()))
171       Выходит из ближайшего цикла или switch — break;
175   Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, Item))
177     Если (!InAssetPayloadCallback(AssetPayload.ToSharedRef()))
179       Выходит из ближайшего цикла или switch — break;
183   Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, Item))
185     Если (!InUnsupportedAssetPayloadCallback(UnsupportedAssetPayload.ToSharedRef()))
187       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-166397"></a>

## ContentBrowserAssetData::IsPrimaryAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 193 · function

```
bool ContentBrowserAssetData::IsPrimaryAsset(const FAssetData & InAssetData)
```

Возвращает результат ContentBrowserDataUtils::IsPrimaryAsset с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает ContentBrowserDataUtils::IsPrimaryAsset(InAssetData)
```

<a id="sym-166398"></a>

## ContentBrowserAssetData::IsPrimaryAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 198 · function

```
bool ContentBrowserAssetData::IsPrimaryAsset(UObject * InObject)
```

Возвращает результат ContentBrowserDataUtils::IsPrimaryAsset с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает ContentBrowserDataUtils::IsPrimaryAsset(InObject)
```

<a id="sym-166399"></a>

## ContentBrowserAssetData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 203 · function

```
void ContentBrowserAssetData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

AST · строки 203–209

```
205 Если (OutErrorMsg)
207   Записывает в *OutErrorMsg значение MoveTemp(InErrorMsg)
```

<a id="sym-166400"></a>

## ContentBrowserAssetData::CanModifyPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 211 · function

```
bool ContentBrowserAssetData::CanModifyPath(IAssetTools * InAssetTools,const FName InFolderPath,FText * OutErrorMsg)
```

AST · строки 211–220

```
213 Объявляет — const TSharedRef<FPathPermissionList>& WritableFolderFilter = InAssetTools->GetWritableFolderPermissionList();
214 Если (!WritableFolderFilter->PassesStartsWithFilter(InFolderPath))
216   Вызывает SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsLocked", "Folder '{0}' is read only and its contents cannot be edited"), FText::FromName(InFolderPath)))
217   Возвращает false
219 Возвращает true
```

<a id="sym-166401"></a>

## ContentBrowserAssetData::CanModifyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 222 · function

```
bool ContentBrowserAssetData::CanModifyItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 222–235

```
224 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
226   Возвращает CanModifyAssetFolderItem(InAssetTools, *FolderPayload, OutErrorMsg)
229 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
231   Возвращает CanModifyAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
234 Возвращает false
```

<a id="sym-166402"></a>

## ContentBrowserAssetData::CanModifyAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 237 · function

```
bool ContentBrowserAssetData::CanModifyAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

AST · строки 237–240

```
239 Возвращает CanModifyPath(InAssetTools, InFolderPayload.GetInternalPath(), OutErrorMsg)
```

<a id="sym-166403"></a>

## ContentBrowserAssetData::CanModifyAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 242 · function

```
bool ContentBrowserAssetData::CanModifyAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 242–265

```
244 Если (!CanModifyPath(InAssetTools, InAssetPayload.GetAssetData().PackageName, OutErrorMsg))
246   Возвращает false
249 Если (const UClass* AssetClass = InAssetPayload.GetAssetData().GetClass())
251   Если (AssetClass->IsChildOf<UClass>())
253     Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotModifyGeneratedClasses", "Cannot modify generated classes"))
254     Возвращает false
258 Если (InAssetPayload.GetAssetData().HasAnyPackageFlags(PKG_Cooked | PKG_FilterEditorOnly))
260   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotModifyCookedAssets", "Cannot modify cooked assets"))
261   Возвращает false
264 Возвращает true
```

<a id="sym-166404"></a>

## ContentBrowserAssetData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 267 · function

```
bool ContentBrowserAssetData::CanEditItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 267–275

```
269 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
271   Возвращает CanEditAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
274 Возвращает false
```

<a id="sym-166405"></a>

## ContentBrowserAssetData::CanEditAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 277 · function

```
bool ContentBrowserAssetData::CanEditAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 277–297

```
279 Если (UContentBrowserDataSubsystem* ContentBrowserDataSubsystem = IContentBrowserDataModule::Get().GetSubsystem())
281   Объявляет — const TSharedRef<FPathPermissionList>& EditableFolderFilter = ContentBrowserDataSubsystem->GetEditableFolderPermissionList();
282   Объявляет — FName AssetPackageName = InAssetPayload.GetAssetData().PackageName;
284   Если (!EditableFolderFilter->PassesStartsWithFilter(AssetPackageName))
286     Вызывает SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotEditable", "Asset '{0}' is in a folder that does not allow edits. Unable to edit read only assets."), FText::FromName(AssetPackageName)))
287     Возвращает false
291 Если (!CanModifyAssetFileItem(InAssetTools, InAssetPayload, OutErrorMsg))
293   Возвращает false
296 Возвращает true
```

<a id="sym-166406"></a>

## ContentBrowserAssetData::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 299 · function

```
bool ContentBrowserAssetData::CanViewItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 299–307

```
301 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
303   Возвращает CanViewAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
306 Возвращает false
```

<a id="sym-166407"></a>

## ContentBrowserAssetData::CanViewAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 309 · function

```
bool ContentBrowserAssetData::CanViewAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 309–317

```
311 Объявляет — const TWeakPtr<IAssetTypeActions> AssetTypeActions = InAssetTools->GetAssetTypeActionsForClass(InAssetPayload.GetAssetData().GetClass());
312 Если (AssetTypeActions.IsValid())
314   Возвращает AssetTypeActions.Pin()->SupportsOpenedMethod(EAssetTypeActivationOpenedMethod::View)
316 Возвращает false
```

<a id="sym-166408"></a>

## ContentBrowserAssetData::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 319 · function

```
bool ContentBrowserAssetData::CanPreviewItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 319–327

```
321 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
323   Возвращает CanPreviewAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
326 Возвращает false
```

<a id="sym-166409"></a>

## ContentBrowserAssetData::CanPreviewAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 329 · function

```
bool ContentBrowserAssetData::CanPreviewAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–332

```
331 Возвращает true
```

<a id="sym-166410"></a>

## ContentBrowserAssetData::EditOrPreviewAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 334 · function

```
bool ContentBrowserAssetData::EditOrPreviewAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,EAssetTypeActivationMethod::Type ActivationMethod,const EAssetTypeActivationOpenedMethod OpenedMethod)
```

AST · строки 334–401

```
336 Если (InAssetPayloads.Num() == 0)
338   Возвращает false
341 Вызывает ensure(ActivationMethod != EAssetTypeActivationMethod::Type::DoubleClicked)
343 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
345 Объявляет — TMap<TSharedPtr<IAssetTypeActions>, TArray<FAssetData>> TypeActionsToAssetData;
347 Объявляет — const FText DefaultText = InAssetPayloads.Num() == 1 ? FText::Format(LOCTEXT("LoadingAssetName", "Loading {0}..."), FText::FromName(InAssetPayloads[0]->GetAssetData().AssetName)) : FText::Format(LOCTEXT("LoadingXAssets", "Loading {0} {0}|plural(one=Asset,other=Assets)..."), InAssetPayloads.Num());
351 Объявляет — FScopedSlowTask SlowTask(100, DefaultText);
352 Вызывает SlowTask.MakeDialogDelayed(0.1f)
356 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
358   Объявляет — const FAssetData& AssetData = AssetPayload->GetAssetData();
359   Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetPayload->GetAssetTypeActions();
360   Объявляет — TArray<FAssetData>& AssetList = TypeActionsToAssetData.FindOrAdd(AssetTypeActions);
361   Вызывает AssetList.AddUnique(AssetData)
365 Объявляет — const bool bHasOpenActivationMethod = (ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened);
366 Объявляет — bool bSuccessfulEditorOpen = true;
367 Перебор — for (auto& TypeActionToObjectsPair : TypeActionsToAssetData)
369   Вызывает SlowTask.EnterProgressFrame(25.0f / TypeActionsToAssetData.Num())
371   Объявляет — const TSharedPtr<IAssetTypeActions> TypeActions = TypeActionToObjectsPair.Key;
372   Объявляет — TArray<FAssetData>& AssetsToLoad = TypeActionToObjectsPair.Value;
373   Если (TypeActions.IsValid())
375     Записывает в AssetsToLoad значение TypeActions->GetValidAssetsForPreviewOrEdit(AssetsToLoad, ActivationMethod == EAssetTypeActivationMethod::Type::Previewed)
378   Объявляет — TArray<UObject*> ObjList;
379   Вызывает ObjList.Reserve(AssetsToLoad.Num())
381   Перебор — for (const FAssetData& AssetData : AssetsToLoad)
383     Вызывает SlowTask.EnterProgressFrame(75.0f / InAssetPayloads.Num(), FText::Format(LOCTEXT("LoadingAssetName", "Loading {0}..."), FText::FromName(AssetData.AssetName)))
385     Вызывает ObjList.Add(AssetData.GetAsset())
388   Объявляет — bool bOpenEditorForAssets = bHasOpenActivationMethod;
389   Если (TypeActions.IsValid())
391     Записывает в bOpenEditorForAssets значение !TypeActions->AssetsActivatedOverride(ObjList, ActivationMethod)
394   Если (bOpenEditorForAssets)
396     Обновляет bSuccessfulEditorOpen операцией &= с AssetEditorSubsystem->OpenEditorForAssets(ObjList, OpenedMethod)
400 Возвращает bSuccessfulEditorOpen
```

<a id="sym-166411"></a>

## ContentBrowserAssetData::EditOrPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 403 · function

```
bool ContentBrowserAssetData::EditOrPreviewItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,EAssetTypeActivationMethod::Type ActivationMethod,EAssetTypeActivationOpenedMethod OpenedMethod)
```

AST · строки 403–444

```
405 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> EditOrPreviewPayloads;
406 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> ViewPayloads;
408 Вызывает ensure(ActivationMethod != EAssetTypeActivationMethod::Type::DoubleClicked)
410 Объявляет — const bool bIsPreview = ActivationMethod == EAssetTypeActivationMethod::Type::Previewed;
411 Вызывает EnumerateAssetFileItemPayloads(InOwnerDataSource, InItems, [InAssetTools, bIsPreview, OpenedMethod, &EditOrPreviewPayloads, &ViewPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { if (bIsPreview) { if (CanPreviewAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { EditOrPreviewPayloads.Add(InAssetPayload); } } else if (OpenedMethod == EAssetTypeActivationOpenedMethod::Edit) { if (CanEditAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { EditOrPreviewPayloads.Add(InAssetPayload); } else if (CanViewAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { ViewPayloads.Add(InAssetPayload); } } else if (OpenedMethod == EAssetTypeActivationOpenedMethod::View) { if (CanViewAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { ViewPayloads.Add(InAssetPayload); } } return true; })
441 Объявляет — const bool bEditItems = EditOrPreviewAssetFileItems(EditOrPreviewPayloads, ActivationMethod, EAssetTypeActivationOpenedMethod::Edit);
442 Объявляет — const bool bViewItems = EditOrPreviewAssetFileItems(ViewPayloads, ActivationMethod, EAssetTypeActivationOpenedMethod::View);
443 Возвращает bEditItems || bViewItems
```

<a id="sym-166412"></a>

## ContentBrowserAssetData::EditOrPreviewItems::__anon0ef44e290202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 412 · function

```
ContentBrowserAssetData::EditOrPreviewItems::__anon0ef44e290202(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 412–439

```
411 Захват лямбды — [InAssetTools, bIsPreview, OpenedMethod, &EditOrPreviewPayloads, &ViewPayloads]
413 Если (bIsPreview)
415   Если (CanPreviewAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
417     Вызывает EditOrPreviewPayloads.Add(InAssetPayload)
420 Иначе
420   Если (OpenedMethod == EAssetTypeActivationOpenedMethod::Edit)
422     Если (CanEditAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
424       Вызывает EditOrPreviewPayloads.Add(InAssetPayload)
426     Иначе
426       Если (CanViewAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
428         Вызывает ViewPayloads.Add(InAssetPayload)
431   Иначе
431     Если (OpenedMethod == EAssetTypeActivationOpenedMethod::View)
433       Если (CanViewAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
435         Вызывает ViewPayloads.Add(InAssetPayload)
438 Возвращает true
```

<a id="sym-166413"></a>

## ContentBrowserAssetData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 446 · function

```
bool ContentBrowserAssetData::EditItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат EditOrPreviewItems с аргументами InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает EditOrPreviewItems(InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::Edit)
```

<a id="sym-166414"></a>

## ContentBrowserAssetData::EditAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 451 · function

```
bool ContentBrowserAssetData::EditAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

Возвращает результат EditOrPreviewAssetFileItems с аргументами InAssetPayloads, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает EditOrPreviewAssetFileItems(InAssetPayloads, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::Edit)
```

<a id="sym-166415"></a>

## ContentBrowserAssetData::ViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 456 · function

```
bool ContentBrowserAssetData::ViewItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат EditOrPreviewItems с аргументами InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает EditOrPreviewItems(InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::View)
```

<a id="sym-166416"></a>

## ContentBrowserAssetData::ViewAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 461 · function

```
bool ContentBrowserAssetData::ViewAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

Возвращает результат EditOrPreviewAssetFileItems с аргументами InAssetPayloads, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает EditOrPreviewAssetFileItems(InAssetPayloads, EAssetTypeActivationMethod::Type::Opened, EAssetTypeActivationOpenedMethod::View)
```

<a id="sym-166417"></a>

## ContentBrowserAssetData::PreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 466 · function

```
bool ContentBrowserAssetData::PreviewItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат EditOrPreviewItems с аргументами InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Previewed, EAssetTypeActivationOpenedMethod::Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает EditOrPreviewItems(InAssetTools, InOwnerDataSource, InItems, EAssetTypeActivationMethod::Type::Previewed, EAssetTypeActivationOpenedMethod::Edit)
```

<a id="sym-166418"></a>

## ContentBrowserAssetData::PreviewAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 471 · function

```
bool ContentBrowserAssetData::PreviewAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

Возвращает результат EditOrPreviewAssetFileItems с аргументами InAssetPayloads, EAssetTypeActivationMethod::Type::Previewed, EAssetTypeActivationOpenedMethod::Edit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает EditOrPreviewAssetFileItems(InAssetPayloads, EAssetTypeActivationMethod::Type::Previewed, EAssetTypeActivationOpenedMethod::Edit)
```

<a id="sym-166419"></a>

## ContentBrowserAssetData::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 476 · function

```
bool ContentBrowserAssetData::CanDuplicateItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 476–484

```
478 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
480   Возвращает CanDuplicateAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
483 Возвращает false
```

<a id="sym-166420"></a>

## ContentBrowserAssetData::CanDuplicateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 486 · function

```
bool ContentBrowserAssetData::CanDuplicateAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 486–512

```
488 Если (InAssetPayload.GetAssetData().IsRedirector())
490   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotDuplicateRedirectors", "Cannot duplicate redirectors"))
491   Возвращает false
494 Если (const UClass* AssetClass = InAssetPayload.GetAssetData().GetClass())
496   Если (AssetClass->IsChildOf<UClass>())
498     Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotDuplicateGeneratedClasses", "Cannot duplicate generated classes"))
499     Возвращает false
503 Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = InAssetPayload.GetAssetTypeActions())
505   Если (!AssetTypeActions->CanDuplicate(InAssetPayload.GetAssetData(), OutErrorMsg))
507     Возвращает false
511 Возвращает true
```

<a id="sym-166421"></a>

## ContentBrowserAssetData::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 514 · function

```
bool ContentBrowserAssetData::DuplicateItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,UObject * & OutSourceAsset,FAssetData & OutNewAsset)
```

AST · строки 514–525

```
516 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
518   Если (CanDuplicateAssetFileItem(InAssetTools, *AssetPayload, nullptr))
520     Возвращает DuplicateAssetFileItem(InAssetTools, *AssetPayload, OutSourceAsset, OutNewAsset)
524 Возвращает false
```

<a id="sym-166422"></a>

## ContentBrowserAssetData::DuplicateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 527 · function

```
bool ContentBrowserAssetData::DuplicateAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,UObject * & OutSourceAsset,FAssetData & OutNewAsset)
```

AST · строки 527–543

```
530 Если (UObject* Asset = InAssetPayload.LoadAsset({ ULevel::LoadAllExternalObjectsTag }))
533   Объявляет — FString DefaultAssetName;
534   Объявляет — FString PackageNameToUse;
535   Вызывает InAssetTools->CreateUniqueAssetName(Asset->GetOutermost()->GetPathName(), FString(), PackageNameToUse, DefaultAssetName)
537   Записывает в OutSourceAsset значение Asset
538   Записывает в OutNewAsset значение FAssetData(*PackageNameToUse, *FPackageName::GetLongPackagePath(PackageNameToUse), *DefaultAssetName, Asset->GetClass()->GetClassPathName())
539   Возвращает true
542 Возвращает false
```

<a id="sym-166423"></a>

## ContentBrowserAssetData::DuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 545 · function

```
bool ContentBrowserAssetData::DuplicateItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TArray<FAssetData> & OutNewAssets)
```

AST · строки 545–559

```
547 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> AssetPayloads;
549 Вызывает EnumerateAssetFileItemPayloads(InOwnerDataSource, InItems, [InAssetTools, &AssetPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { if (CanDuplicateAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { AssetPayloads.Add(InAssetPayload); } return true; })
558 Возвращает DuplicateAssetFileItems(AssetPayloads, OutNewAssets)
```

<a id="sym-166424"></a>

## ContentBrowserAssetData::DuplicateItems::__anon0ef44e290302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 550 · function

```
ContentBrowserAssetData::DuplicateItems::__anon0ef44e290302(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 550–556

```
549 Захват лямбды — [InAssetTools, &AssetPayloads]
551 Если (CanDuplicateAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
553   Вызывает AssetPayloads.Add(InAssetPayload)
555 Возвращает true
```

<a id="sym-166425"></a>

## ContentBrowserAssetData::DuplicateAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 561 · function

```
bool ContentBrowserAssetData::DuplicateAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,TArray<FAssetData> & OutNewAssets)
```

AST · строки 561–591

```
563 Объявляет — TArray<UObject*> ObjectsToDuplicate;
565 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
568   Если (UObject* Asset = AssetPayload->LoadAsset({ ULevel::LoadAllExternalObjectsTag }))
570     Вызывает ObjectsToDuplicate.Add(Asset)
574 Если (ObjectsToDuplicate.Num() > 0)
576   Объявляет — TArray<UObject*> NewObjects;
577   Вызывает ObjectTools::DuplicateObjects(ObjectsToDuplicate, FString(), FString(), /*bOpenDialog=*/false, &NewObjects)
579   Если (NewObjects.Num() > 0)
581     Перебор — for (UObject* NewAsset : NewObjects)
583       Вызывает OutNewAssets.Emplace(FAssetData(NewAsset))
586     Возвращает true
590 Возвращает false
```

<a id="sym-166426"></a>

## ContentBrowserAssetData::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 593 · function

```
bool ContentBrowserAssetData::CanSaveItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

AST · строки 593–601

```
595 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
597   Возвращает CanSaveAssetFileItem(InAssetTools, *AssetPayload, InSaveFlags, OutErrorMsg)
600 Возвращает false
```

<a id="sym-166427"></a>

## ContentBrowserAssetData::CanSaveAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 603 · function

```
bool ContentBrowserAssetData::CanSaveAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

AST · строки 603–631

```
605 Если (!CanModifyAssetFileItem(InAssetTools, InAssetPayload, OutErrorMsg))
607   Возвращает false
610 Если (EnumHasAnyFlags(InSaveFlags, EContentBrowserItemSaveFlags::SaveOnlyIfLoaded | EContentBrowserItemSaveFlags::SaveOnlyIfDirty))
613   Объявляет — UPackage* Package = InAssetPayload.GetPackage(/*bTryRecacheIfNull*/true);
614   Если (!Package)
616     Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotSaveUnloadedAsset", "Cannot save unloaded item"))
617     Возвращает false
620   Если (EnumHasAnyFlags(InSaveFlags, EContentBrowserItemSaveFlags::SaveOnlyIfDirty))
622     Если (!Package->IsDirty())
624       Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotSaveNonDirtyAsset", "Cannot save an unmodified item"))
625       Возвращает false
630 Возвращает true
```

<a id="sym-166428"></a>

## ContentBrowserAssetData::SaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 633 · function

```
bool ContentBrowserAssetData::SaveItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 633–647

```
635 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> AssetPayloads;
637 Вызывает EnumerateAssetFileItemPayloads(InOwnerDataSource, InItems, [InAssetTools, InSaveFlags, &AssetPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { if (CanSaveAssetFileItem(InAssetTools, *InAssetPayload, InSaveFlags, nullptr)) { AssetPayloads.Add(InAssetPayload); } return true; })
646 Возвращает SaveAssetFileItems(AssetPayloads, InSaveFlags)
```

<a id="sym-166429"></a>

## ContentBrowserAssetData::SaveItems::__anon0ef44e290402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 638 · function

```
ContentBrowserAssetData::SaveItems::__anon0ef44e290402(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 638–644

```
637 Захват лямбды — [InAssetTools, InSaveFlags, &AssetPayloads]
639 Если (CanSaveAssetFileItem(InAssetTools, *InAssetPayload, InSaveFlags, nullptr))
641   Вызывает AssetPayloads.Add(InAssetPayload)
643 Возвращает true
```

<a id="sym-166430"></a>

## ContentBrowserAssetData::SaveAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 649 · function

```
bool ContentBrowserAssetData::SaveAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 649–672

```
651 Объявляет — TArray<UPackage*> PackagesToSave;
653 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
655   Если (UPackage* Package = EnumHasAnyFlags(InSaveFlags, EContentBrowserItemSaveFlags::SaveOnlyIfLoaded) ? AssetPayload->GetPackage() : AssetPayload->LoadPackage())
657     Если (!EnumHasAnyFlags(InSaveFlags, EContentBrowserItemSaveFlags::SaveOnlyIfDirty) || Package->IsDirty())
659       Вызывает PackagesToSave.Add(Package)
664 Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
665 Записывает в SaveParams.bCheckDirty значение false
666 Записывает в SaveParams.bPromptToSave значение false
667 Записывает в SaveParams.bIsExplicitSave значение true
670 Возвращает PackagesToSave.Num() > 0 && FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, SaveParams) != FEditorFileUtils::PR_Failure
```

<a id="sym-166431"></a>

## ContentBrowserAssetData::IsRunningPIE

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 674 · function

```
bool ContentBrowserAssetData::IsRunningPIE(FText * OutErrorMsg)
```

AST · строки 674–685

```
676 Если (GIsEditor)
678   Если (FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext())
680     Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotDeleteAssetInPIE", "Assets cannot be deleted while in PIE"))
681     Возвращает true
684 Возвращает false
```

<a id="sym-166432"></a>

## ContentBrowserAssetData::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 687 · function

```
bool ContentBrowserAssetData::CanDeleteItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 687–705

```
689 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
691   Возвращает CanDeleteAssetFolderItem(InAssetTools, InAssetRegistry, *FolderPayload, OutErrorMsg)
694 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
696   Возвращает CanDeleteAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
699 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
701   Возвращает CanDeleteUnsupportedAssetFileItem(InAssetTools, *UnsupportedAssetPayload, OutErrorMsg)
704 Возвращает false
```

<a id="sym-166433"></a>

## ContentBrowserAssetData::CanDeleteAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 707 · function

```
bool ContentBrowserAssetData::CanDeleteAssetFolderItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

AST · строки 707–733

```
709 Если (!CanModifyAssetFolderItem(InAssetTools, InFolderPayload, OutErrorMsg))
711   Возвращает false
714 Если (ContentBrowserDataUtils::IsTopLevelFolder(InFolderPayload.GetInternalPath()))
716   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotDeleteRootFolders", "Cannot delete root folders"))
717   Возвращает false
720 Если (IsRunningPIE(OutErrorMsg))
722   Возвращает false
726 Объявляет — bool bCanModifyAllSubPaths = true;
727 Вызывает InAssetRegistry->EnumerateSubPaths(InFolderPayload.GetInternalPath(), [InAssetTools, OutErrorMsg, &bCanModifyAllSubPaths](FName InSubPath) { bCanModifyAllSubPaths &= CanModifyPath(InAssetTools, InSubPath, OutErrorMsg); return bCanModifyAllSubPaths; }, true)
732 Возвращает bCanModifyAllSubPaths
```

<a id="sym-166434"></a>

## ContentBrowserAssetData::CanDeleteAssetFolderItem::__anon0ef44e290502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 728 · function

```
ContentBrowserAssetData::CanDeleteAssetFolderItem::__anon0ef44e290502(FName InSubPath)
```

Лямбда AST · строки 728–731

```
727 Захват лямбды — [InAssetTools, OutErrorMsg, &bCanModifyAllSubPaths]
729 Обновляет bCanModifyAllSubPaths операцией &= с CanModifyPath(InAssetTools, InSubPath, OutErrorMsg)
730 Возвращает bCanModifyAllSubPaths
```

<a id="sym-166435"></a>

## ContentBrowserAssetData::CanDeleteAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 735 · function

```
bool ContentBrowserAssetData::CanDeleteAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 735–754

```
737 Если (!CanModifyAssetFileItem(InAssetTools, InAssetPayload, OutErrorMsg))
739   Возвращает false
742 Если (IsRunningPIE(OutErrorMsg))
744   Возвращает false
747 Если (InAssetPayload.GetAssetData().IsRedirector())
749   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotDeleteRedirectors", "Cannot delete redirectors"))
750   Возвращает false
753 Возвращает true
```

<a id="sym-166436"></a>

## ContentBrowserAssetData::CanDeleteUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 756 · function

```
bool ContentBrowserAssetData::CanDeleteUnsupportedAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FText * OutErrorMsg)
```

AST · строки 756–777

```
758 Объявляет — const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable();
760 Если (!AssetData)
763   Возвращает false
766 Если (!CanModifyPath(InAssetTools, AssetData->PackageName, OutErrorMsg))
768   Возвращает false
771 Если (IsRunningPIE(OutErrorMsg))
773   Возвращает false
776 Возвращает true
```

<a id="sym-166437"></a>

## ContentBrowserAssetData::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 779 · function

```
bool ContentBrowserAssetData::CanPrivatizeItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

AST · строки 779–792

```
781 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
783   Возвращает false
786 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
788   Возвращает CanPrivatizeAssetFileItem(InAssetTools, *AssetPayload, OutErrorMsg)
791 Возвращает false
```

<a id="sym-166438"></a>

## ContentBrowserAssetData::CanPrivatizeAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 794 · function

```
bool ContentBrowserAssetData::CanPrivatizeAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

AST · строки 794–813

```
796 Если (!CanModifyAssetFileItem(InAssetTools, InAssetPayload, OutErrorMsg))
798   Возвращает false
801 Если (IsRunningPIE(OutErrorMsg))
803   Возвращает false
806 Если (InAssetPayload.GetAssetData().IsRedirector())
808   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotPrivatizeRedirectors", "Cannot make redirectors private"))
809   Возвращает false
812 Возвращает true
```

<a id="sym-166439"></a>

## ContentBrowserAssetData::DeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 815 · function

```
bool ContentBrowserAssetData::DeleteItems(FContentBrowserModule * InContentBrowserModule,IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

AST · строки 815–866

```
817 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
818 Объявляет — TArray<FAssetData> AssetDatas;
819 Вызывает AssetDatas.Reserve(16)
821 Объявляет — auto ProcessAssetFolderItem = [InAssetTools, InAssetRegistry, &FolderPayloads](const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload) { if (CanDeleteAssetFolderItem(InAssetTools, InAssetRegistry, *InFolderPayload, nullptr)) { FolderPayloads.Add(InFolderPayload); } return true; };
830 Объявляет — auto ProcessAssetFileItem = [InAssetTools, &AssetDatas](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { if (CanDeleteAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { AssetDatas.Add(InAssetPayload->GetAssetData()); } return true; };
839 Объявляет — auto ProcessUnsupportedAssetFileItem = [InAssetTools, &AssetDatas](const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>& InUnsupportedAssetPayload) { if (CanDeleteUnsupportedAssetFileItem(InAssetTools, *InUnsupportedAssetPayload, nullptr)) { if (const FAssetData* AssetData = InUnsupportedAssetPayload->GetAssetDataIfAvailable()) { AssetDatas.Add(*AssetData); } } return true; };
851 Вызывает EnumerateAssetItemPayloads(InOwnerDataSource, InItems, ProcessAssetFolderItem, ProcessAssetFileItem, ProcessUnsupportedAssetFileItem)
853 Объявляет — bool bDidDelete = false;
855 Если (FolderPayloads.Num() > 0)
857   Обновляет bDidDelete операцией |= с DeleteAssetFolderItems(InContentBrowserModule, FolderPayloads)
860 Если (AssetDatas.Num() > 0)
862   Обновляет bDidDelete операцией |= с ObjectTools::DeleteAssets(AssetDatas) > 0
865 Возвращает bDidDelete
```

<a id="sym-166440"></a>

## ContentBrowserAssetData::DeleteItems::__anon0ef44e290602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 822 · function

```
ContentBrowserAssetData::DeleteItems::__anon0ef44e290602(const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 822–828

```
821 Захват лямбды — [InAssetTools, InAssetRegistry, &FolderPayloads]
823 Если (CanDeleteAssetFolderItem(InAssetTools, InAssetRegistry, *InFolderPayload, nullptr))
825   Вызывает FolderPayloads.Add(InFolderPayload)
827 Возвращает true
```

<a id="sym-166441"></a>

## ContentBrowserAssetData::DeleteItems::__anon0ef44e290702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 831 · function

```
ContentBrowserAssetData::DeleteItems::__anon0ef44e290702(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 831–837

```
830 Захват лямбды — [InAssetTools, &AssetDatas]
832 Если (CanDeleteAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
834   Вызывает AssetDatas.Add(InAssetPayload->GetAssetData())
836 Возвращает true
```

<a id="sym-166442"></a>

## ContentBrowserAssetData::DeleteItems::__anon0ef44e290802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 840 · function

```
ContentBrowserAssetData::DeleteItems::__anon0ef44e290802(const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>& InUnsupportedAssetPayload)
```

Лямбда AST · строки 840–849

```
839 Захват лямбды — [InAssetTools, &AssetDatas]
841 Если (CanDeleteUnsupportedAssetFileItem(InAssetTools, *InUnsupportedAssetPayload, nullptr))
843   Если (const FAssetData* AssetData = InUnsupportedAssetPayload->GetAssetDataIfAvailable())
845     Вызывает AssetDatas.Add(*AssetData)
848 Возвращает true
```

<a id="sym-166443"></a>

## ContentBrowserAssetData::PrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 868 · function

```
bool ContentBrowserAssetData::PrivatizeItems(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

AST · строки 868–901

```
870 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> AssetPayloads;
872 Объявляет — auto ProcessAssetFolderItem = [](const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload) { return true; };
877 Объявляет — auto ProcessAssetFileItem = [InAssetTools, &AssetPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { if (CanPrivatizeAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { AssetPayloads.Add(InAssetPayload); } return true; };
886 Вызывает EnumerateAssetItemPayloads(InOwnerDataSource, InItems, ProcessAssetFolderItem, ProcessAssetFileItem)
888 Если (AssetPayloads.IsEmpty())
890   Возвращает false
893 Объявляет — TArray<FAssetData> AssetsToPrivatize;
895 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : AssetPayloads)
897   Вызывает AssetsToPrivatize.Add(AssetPayload->GetAssetData())
900 Возвращает ObjectTools::PrivatizeAssets(AssetsToPrivatize, /*bShowConfirmation*/true, InAssetAccessSpecifier) > 0
```

<a id="sym-166444"></a>

## ContentBrowserAssetData::PrivatizeItems::__anon0ef44e290902

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 873 · function

```
ContentBrowserAssetData::PrivatizeItems::__anon0ef44e290902(const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 873–875

```
872 Захват лямбды — []
874 Возвращает true
```

<a id="sym-166445"></a>

## ContentBrowserAssetData::PrivatizeItems::__anon0ef44e290a02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 878 · function

```
ContentBrowserAssetData::PrivatizeItems::__anon0ef44e290a02(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 878–884

```
877 Захват лямбды — [InAssetTools, &AssetPayloads]
879 Если (CanPrivatizeAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
881   Вызывает AssetPayloads.Add(InAssetPayload)
883 Возвращает true
```

<a id="sym-166446"></a>

## ContentBrowserAssetData::DeleteAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 903 · function

```
bool ContentBrowserAssetData::DeleteAssetFolderItems(FContentBrowserModule * InContentBrowserModule,TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads)
```

AST · строки 903–920

```
905 Объявляет — TArray<FContentBrowserItemPath> ItemPathsToDelete;
906 Вызывает ItemPathsToDelete.Reserve(InFolderPayloads.Num())
908 Перебор — for (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& FolderPayload : InFolderPayloads)
910   Вызывает ItemPathsToDelete.Add(FContentBrowserItemPath(FolderPayload->GetInternalPath(), EContentBrowserPathType::Internal))
913 Вызывает InContentBrowserModule->GetOnDeleteFolders().Broadcast(ItemPathsToDelete)
915 Объявляет — TArray<FString> FoldersToDelete;
916 Вызывает Algo::Transform(ItemPathsToDelete, FoldersToDelete, [](FContentBrowserItemPath ItemPath) { return ItemPath.GetInternalPathString(); })
918 Возвращает FoldersToDelete.Num() > 0 && AssetViewUtils::DeleteFolders(FoldersToDelete)
```

<a id="sym-166447"></a>

## ContentBrowserAssetData::DeleteAssetFolderItems::__anon0ef44e290b02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 916 · function

```
ContentBrowserAssetData::DeleteAssetFolderItems::__anon0ef44e290b02(FContentBrowserItemPath ItemPath)
```

Лямбда AST · строки 916–916

```
916 Захват лямбды — []
916 Возвращает ItemPath.GetInternalPathString()
```

<a id="sym-166448"></a>

## ContentBrowserAssetData::DeleteAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 922 · function

```
bool ContentBrowserAssetData::DeleteAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

AST · строки 922–933

```
924 Объявляет — TArray<FAssetData> AssetsToDelete;
926 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
928   Вызывает AssetsToDelete.Add(AssetPayload->GetAssetData())
931 Возвращает AssetsToDelete.Num() > 0 && ObjectTools::DeleteAssets(AssetsToDelete) > 0
```

<a id="sym-166449"></a>

## ContentBrowserAssetData::DeleteUnsupportedAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 935 · function

```
bool ContentBrowserAssetData::DeleteUnsupportedAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>> InUnsupportedAssetPayloads)
```

AST · строки 935–949

```
937 Объявляет — TArray<FAssetData> AssetsToDelete;
939 Перебор — for (const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>& UnsupportedAssetPayload : InUnsupportedAssetPayloads)
941   Если (const FAssetData* AssetData = UnsupportedAssetPayload->GetAssetDataIfAvailable())
943     Вызывает AssetsToDelete.Add(*AssetData)
947 Возвращает AssetsToDelete.Num() > 0 && ObjectTools::DeleteAssets(AssetsToDelete) > 0
```

<a id="sym-166450"></a>

## ContentBrowserAssetData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 951 · function

```
bool ContentBrowserAssetData::CanRenameItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 951–955

```
953 Объявляет — constexpr bool bCheckUniqueName = true;
954 Возвращает CanRenameItem(InAssetTools, InOwnerDataSource, InItem, bCheckUniqueName, InNewName, OutErrorMsg)
```

<a id="sym-166451"></a>

## ContentBrowserAssetData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 957 · function

```
bool ContentBrowserAssetData::CanRenameItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 957–970

```
959 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
961   Возвращает CanRenameAssetFolderItem(InAssetTools, *FolderPayload, bCheckUniqueName, InNewName, OutErrorMsg)
964 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
966   Возвращает CanRenameAssetFileItem(InAssetTools, *AssetPayload, bCheckUniqueName, InNewName, InItem.IsTemporary(), OutErrorMsg)
969 Возвращает false
```

<a id="sym-166452"></a>

## ContentBrowserAssetData::CanRenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 972 · function

```
bool ContentBrowserAssetData::CanRenameAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 972–976

```
974 Объявляет — constexpr bool bCheckUniqueName = true;
975 Возвращает CanRenameAssetFolderItem(InAssetTools, InFolderPayload, bCheckUniqueName, InNewName, OutErrorMsg)
```

<a id="sym-166453"></a>

## ContentBrowserAssetData::CanRenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 978 · function

```
bool ContentBrowserAssetData::CanRenameAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

AST · строки 978–1005

```
980 Если (!CanModifyAssetFolderItem(InAssetTools, InFolderPayload, OutErrorMsg))
982   Возвращает false
985 Если (ContentBrowserDataUtils::IsTopLevelFolder(InFolderPayload.GetInternalPath()))
987   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotRenameRootFolders", "Cannot rename root folders"))
988   Возвращает false
991 Если (InNewName)
993   Объявляет — const FString FolderPath = FPaths::GetPath(InFolderPayload.GetInternalPath().ToString());
995   Объявляет — FText ValidationErrorMsg;
996   Объявляет — const bool bAllowExistingFolder = !bCheckUniqueName;
997   Если (!AssetViewUtils::IsValidFolderPathForCreate(FolderPath, *InNewName, ValidationErrorMsg, bAllowExistingFolder))
999     Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, ValidationErrorMsg)
1000     Возвращает false
1004 Возвращает true
```

<a id="sym-166454"></a>

## ContentBrowserAssetData::CanRenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1007 · function

```
bool ContentBrowserAssetData::CanRenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const FString * InNewName,const bool InIsTempoarary,FText * OutErrorMsg)
```

AST · строки 1007–1011

```
1009 Объявляет — constexpr bool bCheckUniqueName = true;
1010 Возвращает CanRenameAssetFileItem(InAssetTools, InAssetPayload, bCheckUniqueName, InNewName, InIsTempoarary, OutErrorMsg)
```

<a id="sym-166455"></a>

## ContentBrowserAssetData::CanRenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1013 · function

```
bool ContentBrowserAssetData::CanRenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool bCheckUniqueName,const FString * InNewName,const bool InIsTempoarary,FText * OutErrorMsg)
```

AST · строки 1013–1049

```
1015 Если (!CanModifyAssetFileItem(InAssetTools, InAssetPayload, OutErrorMsg))
1017   Возвращает false
1020 Если (InAssetPayload.GetAssetData().IsRedirector())
1022   Вызывает SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_CannotRenameRedirectors", "Cannot rename redirectors"))
1023   Возвращает false
1026 Если (InNewName && (InIsTempoarary || InNewName->Len() >= NAME_SIZE || InAssetPayload.GetAssetData().AssetName != FName(**InNewName)))
1028   Объявляет — const FString PackageName = InAssetPayload.GetAssetData().PackagePath.ToString() / *InNewName;
1029   Объявляет — const FString ObjectPath = FString::Printf(TEXT("%s.%s"), *PackageName, **InNewName);
1031   Объявляет — FText ValidationErrorMsg;
1032   Объявляет — const bool bAllowExistingAsset = !bCheckUniqueName;
1033   Если (!AssetViewUtils::IsValidObjectPathForCreate(ObjectPath, ValidationErrorMsg, bAllowExistingAsset))
1035     Вызывает SetOptionalErrorMessage(OutErrorMsg, ValidationErrorMsg)
1036     Возвращает false
1040 Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = InAssetPayload.GetAssetTypeActions())
1042   Если (!AssetTypeActions->CanRename(InAssetPayload.GetAssetData(), OutErrorMsg))
1044     Возвращает false
1048 Возвращает true
```

<a id="sym-166456"></a>

## ContentBrowserAssetData::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1051 · function

```
bool ContentBrowserAssetData::RenameItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString & InNewName)
```

AST · строки 1051–1072

```
1053 Объявляет — constexpr bool bCheckUniqueName = false;
1055 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1057   Если (CanRenameAssetFolderItem(InAssetTools, *FolderPayload, bCheckUniqueName, &InNewName, nullptr))
1059     Возвращает RenameAssetFolderItem(InAssetRegistry, *FolderPayload, InNewName)
1063 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1065   Если (CanRenameAssetFileItem(InAssetTools, *AssetPayload, bCheckUniqueName, &InNewName, InItem.IsTemporary(), nullptr))
1067     Возвращает RenameAssetFileItem(InAssetTools, *AssetPayload, InNewName)
1071 Возвращает false
```

<a id="sym-166457"></a>

## ContentBrowserAssetData::RenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1074 · function

```
bool ContentBrowserAssetData::RenameAssetFolderItem(IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const FString & InNewName)
```

AST · строки 1074–1091

```
1076 Объявляет — const FString OldPath = InFolderPayload.GetInternalPath().ToString();
1077 Объявляет — const FString NewPath = FPaths::GetPath(OldPath) / InNewName;
1080 Объявляет — FString NewPathOnDisk;
1081 Если (FPackageName::TryConvertLongPackageNameToFilename(NewPath, NewPathOnDisk) && IFileManager::Get().MakeDirectory(*NewPathOnDisk, true))
1083   Вызывает InAssetRegistry->AddPath(NewPath)
1084   Если (AssetViewUtils::RenameFolder(NewPath, OldPath))
1086     Возвращает true
1090 Возвращает false
```

<a id="sym-166458"></a>

## ContentBrowserAssetData::RenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1093 · function

```
bool ContentBrowserAssetData::RenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const FString & InNewName)
```

AST · строки 1093–1118

```
1096 Если (UObject* Asset = InAssetPayload.LoadAsset({ ULevel::LoadAllExternalObjectsTag }))
1098   Объявляет — TArray<UObject*> AssetsToRename = {Asset};
1099   Объявляет — FOnPreDestructiveAssetActionArgs PreDestructiveArgs(AssetsToRename, EDestructiveAssetActions::AssetRename);
1100   Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.Broadcast(PreDestructiveArgs)
1101   Если (!PreDestructiveArgs.Result.bSuccess)
1103     Вызывает UE_LOGF(LogContentBrowserAssetDataSource, Warning, "%ls", *PreDestructiveArgs.Result.ErrorMessage)
1104     Возвращает false
1107   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Asset->GetOutermost()->GetName());
1109   Объявляет — TArray<FAssetRenameData> AssetsAndNames;
1110   Объявляет — const bool bSoftReferenceOnly = false;
1111   Объявляет — const bool bAlsoRenameLocalizedVariants = true;
1112   Вызывает AssetsAndNames.Emplace(FAssetRenameData(Asset, PackagePath, InNewName, bSoftReferenceOnly, bAlsoRenameLocalizedVariants))
1114   Возвращает InAssetTools->RenameAssetsWithDialog(AssetsAndNames) == EAssetRenameResult::Success
1117 Возвращает false
```

<a id="sym-166459"></a>

## ContentBrowserAssetData::CopyItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1120 · function

```
bool ContentBrowserAssetData::CopyItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 1120–1158

```
1123 Если (!CanModifyPath(InAssetTools, InDestPath, nullptr))
1125   Возвращает false
1128 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
1129 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> AssetPayloads;
1131 Объявляет — auto ProcessAssetFolderItem = [&FolderPayloads](const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload) { FolderPayloads.Add(InFolderPayload); return true; };
1137 Объявляет — auto ProcessAssetFileItem = [&AssetPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { AssetPayloads.Add(InAssetPayload); return true; };
1143 Вызывает EnumerateAssetItemPayloads(InOwnerDataSource, InItems, ProcessAssetFolderItem, ProcessAssetFileItem)
1145 Объявляет — bool bDidCopy = false;
1147 Если (FolderPayloads.Num() > 0)
1149   Обновляет bDidCopy операцией |= с CopyAssetFolderItems(FolderPayloads, InDestPath)
1152 Если (AssetPayloads.Num() > 0)
1154   Обновляет bDidCopy операцией |= с CopyAssetFileItems(AssetPayloads, InDestPath)
1157 Возвращает bDidCopy
```

<a id="sym-166460"></a>

## ContentBrowserAssetData::CopyItems::__anon0ef44e290c02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1132 · function

```
ContentBrowserAssetData::CopyItems::__anon0ef44e290c02(const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 1132–1135

```
1131 Захват лямбды — [&FolderPayloads]
1133 Вызывает FolderPayloads.Add(InFolderPayload)
1134 Возвращает true
```

<a id="sym-166461"></a>

## ContentBrowserAssetData::CopyItems::__anon0ef44e290d02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1138 · function

```
ContentBrowserAssetData::CopyItems::__anon0ef44e290d02(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 1138–1141

```
1137 Захват лямбды — [&AssetPayloads]
1139 Вызывает AssetPayloads.Add(InAssetPayload)
1140 Возвращает true
```

<a id="sym-166462"></a>

## ContentBrowserAssetData::CopyAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1160 · function

```
bool ContentBrowserAssetData::CopyAssetFolderItems(TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads,const FName InDestPath)
```

AST · строки 1160–1171

```
1162 Объявляет — TArray<FString> FoldersToCopy;
1164 Перебор — for (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& FolderPayload : InFolderPayloads)
1166   Вызывает FoldersToCopy.Add(FolderPayload->GetInternalPath().ToString())
1169 Возвращает FoldersToCopy.Num() > 0 && AssetViewUtils::CopyFolders(FoldersToCopy, InDestPath.ToString())
```

<a id="sym-166463"></a>

## ContentBrowserAssetData::CopyAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1173 · function

```
bool ContentBrowserAssetData::CopyAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const FName InDestPath)
```

AST · строки 1173–1195

```
1175 Объявляет — TArray<UObject*> AssetsToCopy;
1177 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
1180   Если (UObject* Asset = AssetPayload->LoadAsset({ ULevel::LoadAllExternalObjectsTag }))
1182     Вызывает AssetsToCopy.Add(Asset)
1186 Если (AssetsToCopy.Num() > 0)
1188   Объявляет — TArray<UObject*> NewObjects;
1189   Вызывает ObjectTools::DuplicateObjects(AssetsToCopy, FString(), InDestPath.ToString(), /*bOpenDialog=*/false, &NewObjects)
1191   Возвращает NewObjects.Num() > 0
1194 Возвращает false
```

<a id="sym-166464"></a>

## ContentBrowserAssetData::MoveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1197 · function

```
bool ContentBrowserAssetData::MoveItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 1197–1243

```
1200 Если (!CanModifyPath(InAssetTools, InDestPath, nullptr))
1202   Возвращает false
1205 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFolderItemDataPayload>, TInlineAllocator<16>> FolderPayloads;
1206 Объявляет — TArray<TSharedRef<const FContentBrowserAssetFileItemDataPayload>, TInlineAllocator<16>> AssetPayloads;
1208 Объявляет — auto ProcessAssetFolderItem = [InAssetTools, &FolderPayloads](const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload) { // Moving has to be able to delete the original item if (CanModifyAssetFolderItem(InAssetTools, *InFolderPayload, nullptr)) { FolderPayloads.Add(InFolderPayload); } return true; };
1218 Объявляет — auto ProcessAssetFileItem = [InAssetTools, &AssetPayloads](const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload) { // Moving has to be able to delete the original item if (CanModifyAssetFileItem(InAssetTools, *InAssetPayload, nullptr)) { AssetPayloads.Add(InAssetPayload); } return true; };
1228 Вызывает EnumerateAssetItemPayloads(InOwnerDataSource, InItems, ProcessAssetFolderItem, ProcessAssetFileItem)
1230 Объявляет — bool bDidMove = false;
1232 Если (FolderPayloads.Num() > 0)
1234   Обновляет bDidMove операцией |= с MoveAssetFolderItems(FolderPayloads, InDestPath)
1237 Если (AssetPayloads.Num() > 0)
1239   Обновляет bDidMove операцией |= с MoveAssetFileItems(AssetPayloads, InDestPath)
1242 Возвращает bDidMove
```

<a id="sym-166465"></a>

## ContentBrowserAssetData::MoveItems::__anon0ef44e290e02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1209 · function

```
ContentBrowserAssetData::MoveItems::__anon0ef44e290e02(const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& InFolderPayload)
```

Лямбда AST · строки 1209–1216

```
1208 Захват лямбды — [InAssetTools, &FolderPayloads]
1211 Если (CanModifyAssetFolderItem(InAssetTools, *InFolderPayload, nullptr))
1213   Вызывает FolderPayloads.Add(InFolderPayload)
1215 Возвращает true
```

<a id="sym-166466"></a>

## ContentBrowserAssetData::MoveItems::__anon0ef44e290f02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1219 · function

```
ContentBrowserAssetData::MoveItems::__anon0ef44e290f02(const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& InAssetPayload)
```

Лямбда AST · строки 1219–1226

```
1218 Захват лямбды — [InAssetTools, &AssetPayloads]
1221 Если (CanModifyAssetFileItem(InAssetTools, *InAssetPayload, nullptr))
1223   Вызывает AssetPayloads.Add(InAssetPayload)
1225 Возвращает true
```

<a id="sym-166467"></a>

## ContentBrowserAssetData::MoveAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1245 · function

```
bool ContentBrowserAssetData::MoveAssetFolderItems(TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads,const FName InDestPath)
```

AST · строки 1245–1256

```
1247 Объявляет — TArray<FString> FoldersToMove;
1249 Перебор — for (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>& FolderPayload : InFolderPayloads)
1251   Вызывает FoldersToMove.Add(FolderPayload->GetInternalPath().ToString())
1254 Возвращает FoldersToMove.Num() > 0 && AssetViewUtils::MoveFolders(FoldersToMove, InDestPath.ToString())
```

<a id="sym-166468"></a>

## ContentBrowserAssetData::MoveAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1258 · function

```
bool ContentBrowserAssetData::MoveAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const FName InDestPath)
```

AST · строки 1258–1299

```
1260 Объявляет — TArray<UObject*> AssetsToMove;
1261 Вызывает AssetsToMove.Reserve(InAssetPayloads.Num())
1263 Объявляет — TArray<FTopLevelAssetPath> Destinations;
1264 Вызывает Destinations.Reserve(InAssetPayloads.Num())
1266 Объявляет — const FString DestPath = InDestPath.ToString();
1267 Перебор — for (const TSharedRef<const FContentBrowserAssetFileItemDataPayload>& AssetPayload : InAssetPayloads)
1270   Если (UObject* Asset = AssetPayload->LoadAsset({ ULevel::LoadAllExternalObjectsTag }))
1272     Вызывает AssetsToMove.Add(Asset)
1274     Объявляет — FSoftObjectPath SourceAssetPath(Asset);
1275     Объявляет — FNameBuilder SourcePackagePath(SourceAssetPath.GetLongPackageFName());
1276     Объявляет — FNameBuilder DestPackagePath;
1277     Вызывает DestPackagePath.Append(DestPath)
1278     Вызывает FPathViews::AppendPath(DestPackagePath, FPathViews::GetBaseFilename(SourcePackagePath.ToView()))
1279     Объявляет — FTopLevelAssetPath DestTopLevelAssetPath(FName(DestPackagePath.ToView()), SourceAssetPath.GetAssetFName());
1280     Вызывает Destinations.Add(DestTopLevelAssetPath)
1284 Объявляет — FOnPreDestructiveAssetActionArgs PreDestructiveArgs(AssetsToMove, EDestructiveAssetActions::AssetMove, Destinations);
1285 Вызывает FEditorDelegates::OnPreDestructiveAssetActionWithArgs.Broadcast(PreDestructiveArgs)
1286 Если (!PreDestructiveArgs.Result.bSuccess)
1288   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, Warning, "%ls", *PreDestructiveArgs.Result.ErrorMessage)
1289   Возвращает false
1292 Если (AssetsToMove.Num() > 0)
1294   Вызывает AssetViewUtils::MoveAssets(AssetsToMove, DestPath)
1295   Возвращает true
1298 Возвращает false
```

<a id="sym-166469"></a>

## ContentBrowserAssetData::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1301 · function

```
bool ContentBrowserAssetData::IsItemDirty(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 1301–1309

```
1303 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1305   Возвращает IsAssetFileItemDirty(*AssetPayload)
1308 Возвращает false
```

<a id="sym-166470"></a>

## ContentBrowserAssetData::IsAssetFileItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1311 · function

```
bool ContentBrowserAssetData::IsAssetFileItemDirty(const FContentBrowserAssetFileItemDataPayload & InAssetPayload)
```

AST · строки 1311–1333

```
1313 Если (const UPackage* AssetPackage = InAssetPayload.GetPackage())
1315   Если (const UAssetDefinition* AssetDefinition = InAssetPayload.GetAssetDefinition())
1317     Если (AssetDefinition->ShouldSaveExternalPackages())
1319       Перебор — for (const UPackage* ExternalPackage : AssetPackage->GetExternalPackages())
1321         Если (ExternalPackage && ExternalPackage->IsDirty())
1323           Возвращает true
1329   Возвращает AssetPackage->IsDirty()
1332 Возвращает false
```

<a id="sym-166471"></a>

## ContentBrowserAssetData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1335 · function

```
bool ContentBrowserAssetData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

AST · строки 1335–1343

```
1337 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1339   Возвращает UpdateAssetFileItemThumbnail(*AssetPayload, InThumbnail)
1342 Возвращает false
```

<a id="sym-166472"></a>

## ContentBrowserAssetData::UpdateAssetFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1345 · function

```
bool ContentBrowserAssetData::UpdateAssetFileItemThumbnail(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FAssetThumbnail & InThumbnail)
```

AST · строки 1345–1349

```
1347 Вызывает InAssetPayload.UpdateThumbnail(InThumbnail)
1348 Возвращает true
```

<a id="sym-166473"></a>

## ContentBrowserAssetData::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1351 · function

```
bool ContentBrowserAssetData::AppendItemReference(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1351–1369

```
1353 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1355   Возвращает AppendAssetFolderItemReference(InAssetRegistry, *FolderPayload, InOutStr)
1358 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1360   Возвращает AppendAssetFileItemReference(*AssetPayload, InOutStr)
1363 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1365   Возвращает AppendUnsupportedAssetFileItemReference(*UnsupportedAssetPayload, InOutStr)
1368 Возвращает false
```

<a id="sym-166474"></a>

## ContentBrowserAssetData::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1371 · function

```
bool ContentBrowserAssetData::AppendItemObjectPath(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1371–1389

```
1373 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1375   Возвращает AppendAssetFolderItemReference(InAssetRegistry, *FolderPayload, InOutStr)
1378 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1380   Возвращает AppendAssetFileObjectPath(*AssetPayload, InOutStr)
1383 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1385   Возвращает AppendUnsupportedAssetFileObjectPath(*UnsupportedAssetPayload, InOutStr)
1388 Возвращает false
```

<a id="sym-166475"></a>

## ContentBrowserAssetData::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1391 · function

```
bool ContentBrowserAssetData::AppendItemPackageName(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

AST · строки 1391–1409

```
1393 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1395   Возвращает AppendAssetFolderItemReference(InAssetRegistry, *FolderPayload, InOutStr)
1398 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1400   Возвращает AppendAssetFilePackageName(*AssetPayload, InOutStr)
1403 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1405   Возвращает AppendUnsupportedAssetFilePackageName(*UnsupportedAssetPayload, InOutStr)
1408 Возвращает false
```

<a id="sym-166476"></a>

## ContentBrowserAssetData::AppendAssetExportText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1411 · function

```
void ContentBrowserAssetData::AppendAssetExportText(const FAssetData & AssetData,FString & InOutStr)
```

AST · строки 1411–1425

```
1413 Если (InOutStr.IsEmpty())
1415   Вызывает AssetData.GetExportTextName(InOutStr)
1417 Иначе
1419   Если (InOutStr.Len() > 0)
1421     Обновляет InOutStr операцией += с LINE_TERMINATOR
1423   Обновляет InOutStr операцией += с AssetData.GetExportTextName()
```

<a id="sym-166477"></a>

## ContentBrowserAssetData::AppendAssetObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1427 · function

```
void ContentBrowserAssetData::AppendAssetObjectPath(const FAssetData & AssetData,FString & InOutStr)
```

AST · строки 1427–1434

```
1429 Если (!InOutStr.IsEmpty())
1431   Обновляет InOutStr операцией += с LINE_TERMINATOR
1433 Вызывает AssetData.AppendObjectPath(InOutStr)
```

<a id="sym-166478"></a>

## ContentBrowserAssetData::AppendAssetPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1436 · function

```
void ContentBrowserAssetData::AppendAssetPackageName(const FAssetData & AssetData,FString & InOutStr)
```

AST · строки 1436–1443

```
1438 Если (!InOutStr.IsEmpty())
1440   Обновляет InOutStr операцией += с LINE_TERMINATOR
1442 Вызывает AssetData.PackageName.AppendString(InOutStr)
```

<a id="sym-166479"></a>

## ContentBrowserAssetData::AppendAssetFolderItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1445 · function

```
bool ContentBrowserAssetData::AppendAssetFolderItemReference(IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FString & InOutStr)
```

AST · строки 1445–1460

```
1448 Объявляет — FARFilter AssetFilter;
1449 Вызывает AssetFilter.PackagePaths.Add(InFolderPayload.GetInternalPath())
1450 Вызывает InAssetRegistry->EnumerateAssets(AssetFilter, [&InOutStr](const FAssetData& AssetData) { if (ContentBrowserAssetData::IsPrimaryAsset(AssetData)) { AppendAssetExportText(AssetData, InOutStr); } return true; })
1459 Возвращает true
```

<a id="sym-166480"></a>

## ContentBrowserAssetData::AppendAssetFolderItemReference::__anon0ef44e291002

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1451 · function

```
ContentBrowserAssetData::AppendAssetFolderItemReference::__anon0ef44e291002(const FAssetData& AssetData)
```

Лямбда AST · строки 1451–1457

```
1450 Захват лямбды — [&InOutStr]
1452 Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData))
1454   Вызывает AppendAssetExportText(AssetData, InOutStr)
1456 Возвращает true
```

<a id="sym-166481"></a>

## ContentBrowserAssetData::AppendAssetFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1462 · function

```
bool ContentBrowserAssetData::AppendAssetFileItemReference(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

AST · строки 1462–1466

```
1464 Вызывает AppendAssetExportText(InAssetPayload.GetAssetData(), InOutStr)
1465 Возвращает true
```

<a id="sym-166482"></a>

## ContentBrowserAssetData::AppendAssetFileObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1468 · function

```
bool ContentBrowserAssetData::AppendAssetFileObjectPath(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

AST · строки 1468–1472

```
1470 Вызывает AppendAssetObjectPath(InAssetPayload.GetAssetData(), InOutStr)
1471 Возвращает true
```

<a id="sym-166483"></a>

## ContentBrowserAssetData::AppendAssetFilePackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1474 · function

```
bool ContentBrowserAssetData::AppendAssetFilePackageName(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

AST · строки 1474–1478

```
1476 Вызывает AppendAssetPackageName(InAssetPayload.GetAssetData(), InOutStr)
1477 Возвращает true
```

<a id="sym-166484"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1480 · function

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFileItemReference(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

AST · строки 1480–1489

```
1482 Если (const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable())
1484   Вызывает AppendAssetExportText(*AssetData, InOutStr)
1485   Возвращает true
1488 Возвращает false
```

<a id="sym-166485"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFileObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1491 · function

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFileObjectPath(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

AST · строки 1491–1500

```
1493 Если (const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable())
1495   Вызывает AppendAssetObjectPath(*AssetData, InOutStr)
1496   Возвращает true
1499 Возвращает false
```

<a id="sym-166486"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFilePackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1502 · function

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFilePackageName(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

AST · строки 1502–1511

```
1504 Если (const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable())
1506   Вызывает AppendAssetPackageName(*AssetData, InOutStr)
1507   Возвращает true
1510 Возвращает false
```

<a id="sym-166487"></a>

## ContentBrowserAssetData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1513 · function

```
bool ContentBrowserAssetData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

AST · строки 1513–1531

```
1515 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1517   Возвращает GetAssetFolderItemPhysicalPath(*FolderPayload, OutDiskPath)
1520 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1522   Возвращает GetAssetFileItemPhysicalPath(*AssetPayload, OutDiskPath)
1525 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1527   Возвращает GetUnsupportedAssetFileItemPhysicalPath(*UnsupportedAssetPayload, OutDiskPath)
1530 Возвращает false
```

<a id="sym-166488"></a>

## ContentBrowserAssetData::GetAssetFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1533 · function

```
bool ContentBrowserAssetData::GetAssetFolderItemPhysicalPath(const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

AST · строки 1533–1543

```
1535 Объявляет — const FString& FolderFilename = InFolderPayload.GetFilename();
1536 Если (!FolderFilename.IsEmpty())
1538   Записывает в OutDiskPath значение FolderFilename
1539   Возвращает true
1542 Возвращает false
```

<a id="sym-166489"></a>

## ContentBrowserAssetData::GetAssetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1545 · function

```
bool ContentBrowserAssetData::GetAssetFileItemPhysicalPath(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & OutDiskPath)
```

AST · строки 1545–1555

```
1547 Объявляет — const FString& AssetFilename = InAssetPayload.GetFilename();
1548 Если (!AssetFilename.IsEmpty())
1550   Записывает в OutDiskPath значение AssetFilename
1551   Возвращает true
1554 Возвращает false
```

<a id="sym-166490"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1557 · function

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemPhysicalPath(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & OutDiskPath)
```

AST · строки 1557–1567

```
1559 Объявляет — const FString& AssetFilename = InUnsupportedAssetPayload.GetFilename();
1560 Если (!AssetFilename.IsEmpty())
1562   Записывает в OutDiskPath значение AssetFilename
1563   Возвращает true
1566 Возвращает false
```

<a id="sym-166491"></a>

## ContentBrowserAssetData::GetClassItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1569 · function

```
void ContentBrowserAssetData::GetClassItemAttribute(const FAssetData & InAssetData,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1569–1584

```
1571 Вызывает check(InAssetData.IsValid())
1573 Вызывает OutAttributeValue.SetValue(InAssetData.AssetClassPath.ToString())
1575 Если (InIncludeMetaData)
1577   Объявляет — static const FText ClassDisplayName = LOCTEXT("AttributeDisplayName_Class", "Class");
1579   Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
1580   Записывает в AttributeMetaData.AttributeType значение UObject::FAssetRegistryTag::TT_Hidden
1581   Записывает в AttributeMetaData.DisplayName значение ClassDisplayName
1582   Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
```

<a id="sym-166492"></a>

## ContentBrowserAssetData::GetDiskSizeItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1586 · function

```
bool ContentBrowserAssetData::GetDiskSizeItemAttribute(const FAssetData & InAssetData,IAssetRegistry * InAssetRegistry,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1586–1608

```
1588 Вызывает check(InAssetData.IsValid())
1589 Вызывает check(InAssetRegistry)
1591 Если (TOptional<FAssetPackageData> PackageData = InAssetRegistry->GetAssetPackageDataCopy(InAssetData.PackageName))
1593   Вызывает OutAttributeValue.SetValue(PackageData->DiskSize)
1595   Если (InIncludeMetaData)
1597     Объявляет — static const FText DiskSizeDisplayName = LOCTEXT("AttributeDisplayName_DiskSize", "Disk Size");
1599     Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
1600     Записывает в AttributeMetaData.AttributeType значение UObject::FAssetRegistryTag::TT_Numerical
1601     Записывает в AttributeMetaData.DisplayFlags значение UObject::FAssetRegistryTag::TD_Memory
1602     Записывает в AttributeMetaData.DisplayName значение DiskSizeDisplayName
1603     Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
1605   Возвращает true
1607 Возвращает false
```

<a id="sym-166493"></a>

## ContentBrowserAssetData::GetVirtualizationItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1610 · function

```
bool ContentBrowserAssetData::GetVirtualizationItemAttribute(const FAssetData & InAssetData,IAssetRegistry * InAssetRegistry,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1610–1662

```
1612 Вызывает check(InAssetData.IsValid())
1613 Вызывает check(InAssetRegistry != nullptr)
1615 Если (TOptional<FAssetPackageData> PackageData = InAssetRegistry->GetAssetPackageDataCopy(InAssetData.PackageName))
1620   Если (UE::Virtualization::IVirtualizationSystem::Get().IsEnabled())
1622     Если (PackageData->FileVersionUE >= EUnrealEngineObjectUE5Version::PAYLOAD_TOC)
1624       Вызывает OutAttributeValue.SetValue(PackageData->HasVirtualizedPayloads() ? TEXT("True") : TEXT("False"))
1626     Иначе
1628       Вызывает OutAttributeValue.SetValue(LOCTEXT("AttributeDisplayName_OutOfDate", "Version too old, resave to enable"))
1631   Иначе
1633     Если (PackageData->HasVirtualizedPayloads())
1635       Вызывает OutAttributeValue.SetValue(TEXT("True"))
1637     Иначе
1640       Возвращает false
1644   Если (InIncludeMetaData)
1646     Объявляет — static const FText DisplayName = LOCTEXT("AttributeDisplayName_VirtualizedData", "Has Virtualized Data");
1648     Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
1649     Записывает в AttributeMetaData.AttributeType значение UObject::FAssetRegistryTag::TT_Alphabetical
1650     Записывает в AttributeMetaData.DisplayFlags значение UObject::FAssetRegistryTag::TD_None
1651     Записывает в AttributeMetaData.DisplayName значение DisplayName
1653     Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
1656   Возвращает true
1658 Иначе
1660   Возвращает false
```

<a id="sym-166494"></a>

## ContentBrowserAssetData::GetGenericItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1664 · function

```
void ContentBrowserAssetData::GetGenericItemAttribute(const FName InTagKey,const FString & InTagValue,const FAssetPropertyTagCache::FClassPropertyTagCache * InClassPropertyTagCache,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1664–1700

```
1666 Вызывает check(!InTagKey.IsNone())
1668 Если (FTextStringHelper::IsComplexText(*InTagValue))
1670   Объявляет — FText TmpText;
1671   Если (FTextStringHelper::ReadFromBuffer(*InTagValue, TmpText))
1673     Вызывает OutAttributeValue.SetValue(TmpText)
1676 Если (!OutAttributeValue.IsValid())
1678   Вызывает OutAttributeValue.SetValue(InTagValue)
1681 Если (InIncludeMetaData)
1683   Объявляет — FContentBrowserItemDataAttributeMetaData AttributeMetaData;
1684   Объявляет — const FAssetPropertyTagCache::FPropertyTagCache* PropertyTagCache = InClassPropertyTagCache ? InClassPropertyTagCache->GetCacheForTag(InTagKey) : nullptr;
1685   Если (PropertyTagCache)
1687     Записывает в AttributeMetaData.AttributeType значение PropertyTagCache->TagType
1688     Записывает в AttributeMetaData.DisplayFlags значение PropertyTagCache->DisplayFlags
1689     Записывает в AttributeMetaData.DisplayName значение PropertyTagCache->DisplayName
1690     Записывает в AttributeMetaData.TooltipText значение PropertyTagCache->TooltipText
1691     Записывает в AttributeMetaData.Suffix значение PropertyTagCache->Suffix
1692     Записывает в AttributeMetaData.bIsImportant значение !PropertyTagCache->ImportantValue.IsEmpty() && PropertyTagCache->ImportantValue == InTagValue
1694   Иначе
1696     Записывает в AttributeMetaData.DisplayName значение FText::AsCultureInvariant(FName::NameToDisplayString(InTagKey.ToString(), /*bIsBool*/false))
1698   Вызывает OutAttributeValue.SetMetaData(MoveTemp(AttributeMetaData))
```

<a id="sym-166495"></a>

## ContentBrowserAssetData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1702 · function

```
bool ContentBrowserAssetData::GetItemAttribute(FContentBrowserModule * InContentBrowserModule,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1702–1755

```
1705 Перебор — for(const FGetItemDataAttribute& Delegate : InContentBrowserModule->GetAllItemDataAttributeDelegates())
1707   Если (Delegate.Execute(InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue))
1709     Возвращает true
1713 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, InItem))
1715   Возвращает GetAssetFolderItemAttribute(*FolderPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1718 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1720   Возвращает GetAssetFileItemAttribute(*AssetPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1723 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1725   Возвращает GetUnsupportedAssetFileItemAttribute(*UnsupportedAssetPayload, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1728 Если (InItem.IsFolder() && InItem.IsDisplayOnlyFolder())
1730   Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsCustomVirtualFolder)
1735     Объявляет — static TSet<FName> ExcludeFoldersFromCustomIcon = []() { TSet<FName> Set; Set.Add("/"); Set.Add("/All"); Set.Add("/GameData"); Set.Add("/All/GameData"); Set.Add("/EngineData"); Set.Add("/All/EngineData"); Set.Add("/Plugins"); Set.Add("/All/Plugins"); return Set; }();
1748     Объявляет — bool bIsCustomVirtual = !ExcludeFoldersFromCustomIcon.Contains(InItem.GetVirtualPath());
1749     Вызывает OutAttributeValue.SetValue<bool>(bIsCustomVirtual)
1750     Возвращает true
1754 Возвращает false
```

<a id="sym-166496"></a>

## ContentBrowserAssetData::GetItemAttribute::__anon0ef44e291102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1735 · function

```
ContentBrowserAssetData::GetItemAttribute::__anon0ef44e291102()
```

Лямбда AST · строки 1735–1746

```
1735 Захват лямбды — []
1736 Объявляет — TSet<FName> Set;
1737 Вызывает Set.Add("/")
1738 Вызывает Set.Add("/All")
1739 Вызывает Set.Add("/GameData")
1740 Вызывает Set.Add("/All/GameData")
1741 Вызывает Set.Add("/EngineData")
1742 Вызывает Set.Add("/All/EngineData")
1743 Вызывает Set.Add("/Plugins")
1744 Вызывает Set.Add("/All/Plugins")
1745 Возвращает Set
```

<a id="sym-166497"></a>

## ContentBrowserAssetData::GetAssetFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1757 · function

```
bool ContentBrowserAssetData::GetAssetFolderItemAttribute(const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1757–1798

```
1761 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsDeveloperContent)
1763   Объявляет — const bool bIsDevelopersFolder = AssetViewUtils::IsDevelopersFolder(InFolderPayload.GetInternalPath().ToString());
1764   Вызывает OutAttributeValue.SetValue(bIsDevelopersFolder)
1765   Возвращает true
1768 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsLocalizedContent)
1770   Объявляет — const bool bIsLocalizedFolder = FPackageName::IsLocalizedPackage(InFolderPayload.GetInternalPath().ToString());
1771   Вызывает OutAttributeValue.SetValue(bIsLocalizedFolder)
1772   Возвращает true
1775 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsEngineContent)
1777   Объявляет — const bool bIsEngineFolder = AssetViewUtils::IsEngineFolder(InFolderPayload.GetInternalPath().ToString(), /*bIncludePlugins*/true);
1778   Вызывает OutAttributeValue.SetValue(bIsEngineFolder)
1779   Возвращает true
1782 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsProjectContent)
1784   Объявляет — const bool bIsProjectFolder = AssetViewUtils::IsProjectFolder(InFolderPayload.GetInternalPath().ToString(), /*bIncludePlugins*/true);
1785   Вызывает OutAttributeValue.SetValue(bIsProjectFolder)
1786   Возвращает true
1789 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsPluginContent)
1791   Объявляет — const bool bIsPluginFolder = AssetViewUtils::IsPluginFolder(InFolderPayload.GetInternalPath().ToString());
1792   Вызывает OutAttributeValue.SetValue(bIsPluginFolder)
1793   Возвращает true
1797 Возвращает false
```

<a id="sym-166498"></a>

## ContentBrowserAssetData::GetAssetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1800 · function

```
bool ContentBrowserAssetData::GetAssetFileItemAttribute(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1800–1857

```
1802 Если (GetAssetDataAttribute(InAssetPayload.GetAssetData(), InIncludeMetaData, InAttributeKey, OutAttributeValue))
1804   Возвращает true
1809 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeDisplayName)
1811   Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = InAssetPayload.GetAssetTypeActions())
1813     Объявляет — FText AssetDisplayName = AssetTypeActions->GetDisplayNameFromAssetData(InAssetPayload.GetAssetData());
1814     Если (!AssetDisplayName.IsEmpty())
1816       Вызывает OutAttributeValue.SetValue(MoveTemp(AssetDisplayName))
1818     Иначе
1820       Вызывает OutAttributeValue.SetValue(AssetTypeActions->GetName())
1822     Возвращает true
1824   Возвращает false
1827 Если (InAttributeKey == ContentBrowserItemAttributes::ItemDescription)
1829   Если (const UAssetDefinition* AssetDefinition = InAssetPayload.GetAssetDefinition())
1831     Объявляет — FWarnIfAssetsLoadedInScope WarnIfAssetLoadedInScope({ InAssetPayload.GetAssetData() });
1833     Объявляет — FText AssetDescription = AssetDefinition->GetAssetDescription(InAssetPayload.GetAssetData());
1834     Если (!AssetDescription.IsEmpty())
1836       Вызывает OutAttributeValue.SetValue(MoveTemp(AssetDescription))
1837       Возвращает true
1840   Возвращает false
1843 Если (InAttributeKey == ContentBrowserItemAttributes::ItemColor)
1845   Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = InAssetPayload.GetAssetTypeActions())
1847     Объявляет — const FLinearColor AssetColor = AssetTypeActions->GetTypeColor();
1848     Вызывает OutAttributeValue.SetValue(AssetColor.ToString())
1849     Возвращает true
1851   Возвращает false
1856 Возвращает false
```

<a id="sym-166499"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1859 · function

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemAttribute(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1859–1867

```
1861 Если (const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable())
1863   Возвращает GetAssetDataAttribute(*AssetData, InIncludeMetaData, InAttributeKey, OutAttributeValue)
1866 Возвращает false
```

<a id="sym-166500"></a>

## ContentBrowserAssetData::GetAssetDataAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1869 · function

```
bool ContentBrowserAssetData::GetAssetDataAttribute(const FAssetData & InAssetData,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

AST · строки 1869–1955

```
1873 Объявляет — static const FName NAME_Type = "Type";
1875 Если (InAttributeKey == ContentBrowserItemAttributes::ItemTypeName || InAttributeKey == NAME_Class || InAttributeKey == NAME_Type)
1877   Вызывает GetClassItemAttribute(InAssetData, InIncludeMetaData, OutAttributeValue)
1878   Возвращает true
1882 Если (InAttributeKey == ContentBrowserItemAttributes::ItemDiskSize)
1884   Возвращает GetDiskSizeItemAttribute(InAssetData, IAssetRegistry::Get(), InIncludeMetaData, OutAttributeValue)
1887 Если (InAttributeKey == ContentBrowserItemAttributes::VirtualizedData)
1889   Возвращает GetVirtualizationItemAttribute(InAssetData, IAssetRegistry::Get(), InIncludeMetaData, OutAttributeValue)
1892 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsDeveloperContent)
1894   Объявляет — const bool bIsDevelopersFolder = AssetViewUtils::IsDevelopersFolder(InAssetData.PackageName.ToString());
1895   Вызывает OutAttributeValue.SetValue(bIsDevelopersFolder)
1896   Возвращает true
1899 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsLocalizedContent)
1901   Объявляет — const bool bIsLocalizedFolder = FPackageName::IsLocalizedPackage(InAssetData.PackageName.ToString());
1902   Вызывает OutAttributeValue.SetValue(bIsLocalizedFolder)
1903   Возвращает true
1906 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsEngineContent)
1908   Объявляет — const bool bIsEngineFolder = AssetViewUtils::IsEngineFolder(InAssetData.PackageName.ToString(), /*bIncludePlugins*/true);
1909   Вызывает OutAttributeValue.SetValue(bIsEngineFolder)
1910   Возвращает true
1913 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsProjectContent)
1915   Объявляет — const bool bIsProjectFolder = AssetViewUtils::IsProjectFolder(InAssetData.PackageName.ToString(), /*bIncludePlugins*/true);
1916   Вызывает OutAttributeValue.SetValue(bIsProjectFolder)
1917   Возвращает true
1920 Если (InAttributeKey == ContentBrowserItemAttributes::ItemIsPluginContent)
1922   Объявляет — const bool bIsPluginFolder = AssetViewUtils::IsPluginFolder(InAssetData.PackageName.ToString());
1923   Вызывает OutAttributeValue.SetValue(bIsPluginFolder)
1924   Возвращает true
1930 Объявляет — const FAssetPropertyTagCache::FClassPropertyTagCache* ClassPropertyTagCache = FAssetPropertyTagCache::Get().FindCacheForClass(InAssetData.AssetClassPath);
1932 Объявляет — FName FoundAttributeKey = InAttributeKey;
1933 Объявляет — FAssetDataTagMapSharedView::FFindTagResult FoundValue = InAssetData.TagsAndValues.FindTag(FoundAttributeKey);
1934 Если (!FoundValue.IsSet())
1937   Если (ClassPropertyTagCache)
1940     Записывает в FoundAttributeKey значение ClassPropertyTagCache->GetTagNameFromAlias(FoundAttributeKey)
1941     Если (!FoundAttributeKey.IsNone())
1943       Записывает в FoundValue значение InAssetData.TagsAndValues.FindTag(FoundAttributeKey)
1947 Если (FoundValue.IsSet())
1949   Вызывает GetGenericItemAttribute(FoundAttributeKey, FoundValue.GetValue(), ClassPropertyTagCache, InIncludeMetaData, OutAttributeValue)
1950   Возвращает true
1954 Возвращает false
```

<a id="sym-166501"></a>

## ContentBrowserAssetData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1957 · function

```
bool ContentBrowserAssetData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1957–1970

```
1959 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
1961   Возвращает GetAssetFileItemAttributes(*AssetPayload, InIncludeMetaData, OutAttributeValues)
1964 Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InOwnerDataSource, InItem))
1966   Возвращает GetUnsupportedAssetFileItemAttributes(*UnsupportedAssetPayload, InIncludeMetaData, OutAttributeValues)
1969 Возвращает false
```

<a id="sym-166502"></a>

## ContentBrowserAssetData::GetAssetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1972 · function

```
bool ContentBrowserAssetData::GetAssetFileItemAttributes(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1972–1975

```
1974 Возвращает GetAssetDataAttributes(InAssetPayload.GetAssetData(), InIncludeMetaData, OutAttributeValues)
```

<a id="sym-166503"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1977 · function

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemAttributes(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1977–1985

```
1979 Если (const FAssetData* AssetData = InUnsupportedAssetPayload.GetAssetDataIfAvailable())
1981   Возвращает GetAssetDataAttributes(*AssetData, InIncludeMetaData, OutAttributeValues)
1984 Возвращает false
```

<a id="sym-166504"></a>

## ContentBrowserAssetData::GetAssetDataAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 1987 · function

```
bool ContentBrowserAssetData::GetAssetDataAttributes(const FAssetData & InAssetData,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

AST · строки 1987–2051

```
1992 Объявляет — FContentBrowserItemDataAttributeValue& ClassAttributeValue = OutAttributeValues.Add(NAME_Class);
1993 Вызывает GetClassItemAttribute(InAssetData, InIncludeMetaData, ClassAttributeValue)
1996 Объявляет — FContentBrowserItemDataAttributeValue DiskSizeAttributeValue;
1997 Если (GetDiskSizeItemAttribute(InAssetData, IAssetRegistry::Get(), InIncludeMetaData, DiskSizeAttributeValue))
1999   Вызывает OutAttributeValues.Add(ContentBrowserItemAttributes::ItemDiskSize, MoveTemp(DiskSizeAttributeValue))
2003 Объявляет — FContentBrowserItemDataAttributeValue VirtualizedAttributeValue;
2004 Если (GetVirtualizationItemAttribute(InAssetData, IAssetRegistry::Get(), InIncludeMetaData, VirtualizedAttributeValue))
2006   Вызывает OutAttributeValues.Add(ContentBrowserItemAttributes::VirtualizedData, MoveTemp(VirtualizedAttributeValue))
2011 Объявляет — static const FTopLevelAssetPath BlueprintAssetClass = FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint"));
2012 Объявляет — static const FName ParentClassTag = FName("ParentClass");
2014 Объявляет — const FAssetPropertyTagCache::FClassPropertyTagCache* ClassPropertyTagCache = FAssetPropertyTagCache::Get().FindCacheForClass(InAssetData.AssetClassPath);
2015 Объявляет — const FAssetPropertyTagCache::FClassPropertyTagCache* ParentClassPropertyTagCache = nullptr;
2017 Если (InAssetData.AssetClassPath == BlueprintAssetClass)
2019   Объявляет — FAssetTagValueRef ParentClassRef = InAssetData.TagsAndValues.FindTag(ParentClassTag);
2020   Если (ParentClassRef.IsSet())
2022     Объявляет — FString ParentClassName(ParentClassRef.AsString());
2023     Объявляет — FTopLevelAssetPath ParentClassPathName = UClass::TryConvertShortTypeNameToPathName<UClass>(ParentClassName, ELogVerbosity::Warning, TEXT("GetAssetFileItemAttributes"));
2024     Если (!ParentClassPathName.IsNull())
2026       Записывает в ParentClassPropertyTagCache значение FAssetPropertyTagCache::Get().FindCacheForClass(ParentClassPathName)
2028     Иначе
2030       Вызывает UE_LOGF(LogContentBrowserAssetDataSource, Warning, "Unable to convert short ParentClass name \"%ls\" to path name", *ParentClassName)
2038 Вызывает OutAttributeValues.Reserve(OutAttributeValues.Num() + InAssetData.TagsAndValues.Num())
2039 Перебор — for (const auto& TagAndValue : InAssetData.TagsAndValues)
2041   Объявляет — FContentBrowserItemDataAttributeValue& GenericAttributeValue = OutAttributeValues.Add(TagAndValue.Key);
2042   Вызывает GetGenericItemAttribute(TagAndValue.Key, TagAndValue.Value.AsString(), ClassPropertyTagCache, InIncludeMetaData, GenericAttributeValue)
2043   Если (ParentClassPropertyTagCache && ParentClassPropertyTagCache->GetCacheForTag(TagAndValue.Key))
2045     Вызывает GetGenericItemAttribute(TagAndValue.Key, TagAndValue.Value.AsString(), ParentClassPropertyTagCache, InIncludeMetaData, GenericAttributeValue)
2050 Возвращает true
```

<a id="sym-166505"></a>

## ContentBrowserAssetData::GetAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 2053 · function

```
bool ContentBrowserAssetData::GetAssetAccessSpecifier(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

AST · строки 2053–2062

```
2055 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
2057   Записывает в OutAssetAccessSpecifier значение AssetPayload->GetAssetData().GetAssetAccessSpecifier()
2058   Возвращает true
2061 Возвращает false
```

<a id="sym-166506"></a>

## ContentBrowserAssetData::CanModifyAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 2064 · function

```
bool ContentBrowserAssetData::CanModifyAssetAccessSpecifier(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

AST · строки 2064–2077

```
2066 Вызывает check(InAssetTools)
2068 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InOwnerDataSource, InItem))
2070   Объявляет — FNameBuilder AssetPath;
2071   Вызывает FTopLevelAssetPath(AssetPayload->GetAssetData().PackageName, AssetPayload->GetAssetData().AssetName).AppendString(AssetPath)
2073   Возвращает InAssetTools->CanAssetBePublic(AssetPath, nullptr)
2076 Возвращает false
```

<a id="sym-166507"></a>

## ContentBrowserAssetData::PopulateAssetFolderContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 2079 · function

```
void ContentBrowserAssetData::PopulateAssetFolderContextMenu(UContentBrowserDataSource * InOwnerDataSource,UToolMenu * InMenu,FAssetFolderContextMenu & InAssetFolderContextMenu)
```

AST · строки 2079–2107

```
2081 Объявляет — const UContentBrowserDataMenuContext_FolderMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
2082 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FolderMenu was missing!"))
2085 Объявляет — TArray<FString> SelectedPackagePaths;
2086 Объявляет — TArray<FString> SelectedAssetPackages;
2087 Перебор — for (const FContentBrowserItem& SelectedItem : ContextObject->SelectedItems)
2089   Перебор — for (const FContentBrowserItemData& SelectedItemData : SelectedItem.GetInternalItems())
2091     Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InOwnerDataSource, SelectedItemData))
2093       Вызывает SelectedPackagePaths.Add(FolderPayload->GetInternalPath().ToString())
2095     Иначе
2095       Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> ItemPayload = GetAssetFileItemPayload(InOwnerDataSource, SelectedItemData))
2097         Вызывает SelectedAssetPackages.Add(ItemPayload->GetAssetData().PackageName.ToString())
2102 Вызывает InAssetFolderContextMenu.MakeContextMenu( InMenu, SelectedPackagePaths, SelectedAssetPackages )
```

<a id="sym-166508"></a>

## ContentBrowserAssetData::PopulateAssetFileContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 2109 · function

```
void ContentBrowserAssetData::PopulateAssetFileContextMenu(UContentBrowserDataSource * InOwnerDataSource,UToolMenu * InMenu,FAssetFileContextMenu & InAssetFileContextMenu)
```

AST с фрагментами · строки 2109–2143

```
2111 Объявляет — const UContentBrowserDataMenuContext_FileMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
2112 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
2114 Объявляет — const UContentBrowserAssetContextMenuContext* AssetContextMenu = InMenu->FindContext<UContentBrowserAssetContextMenuContext>();
2115 Вызывает checkf(AssetContextMenu, TEXT("Required context UContentBrowserAssetContextMenuContext was missing!"))
2117 Объявляет — FAssetFileContextMenu::FOnShowAssetsInPathsView OnShowAssetsInPathsView = FAssetFileContextMenu::FOnShowAssetsInPathsView::CreateLambda([OwnerDataSource = TWeakObjectPtr<UContentBrowserDataSource>(InOwnerDataSource), OnShowInPathsView = ContextObject->OnShowInPathsView](const TArray<FAssetData>& InAssetsToShow) { UContentBrowserDataSource* OwnerDataSourcePtr = OwnerDataSource.Get(); if (OwnerDataSourcePtr && OnShowInPathsView.IsBound()) { TArray<FContentBrowserItem> ItemsToShow; for (const FAssetData& AssetToShow : InAssetsToShow) { FName VirtualPathToShow; if (OwnerDataSourcePtr->Legacy_TryConvertAssetDataToVirtualPath(AssetToShow, /*bUseFolderPaths*/false, VirtualPathToShow)) { PRAGMA_DISABLE_DEPRECATION_WARNINGS ItemsToShow.Emplace( CreateAssetFileItem(OwnerDataSourcePtr, VirtualPathToShow, AssetToShow.ObjectPath, AssetToShow)); PRAGMA_ENABLE_DEPRECATION_WARNINGS } } OnShowInPathsView.Execute(ItemsToShow); } });
2138 Вызывает InAssetFileContextMenu.MakeContextMenu( InMenu, AssetContextMenu->SelectedAssets, OnShowAssetsInPathsView )
```

<a id="sym-166509"></a>

## ContentBrowserAssetData::PopulateAssetFileContextMenu::__anon0ef44e291202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataCore.cpp, строка 2118 · function

```
ContentBrowserAssetData::PopulateAssetFileContextMenu::__anon0ef44e291202(const TArray<FAssetData>& InAssetsToShow)
```

Лямбда AST с фрагментами · строки 2118–2136

```
2117 Захват лямбды — [OwnerDataSource = TWeakObjectPtr<UContentBrowserDataSource>(InOwnerDataSource), OnShowInPathsView = ContextObject->OnShowInPathsView]
2119 Объявляет — UContentBrowserDataSource* OwnerDataSourcePtr = OwnerDataSource.Get();
2120 Если (OwnerDataSourcePtr && OnShowInPathsView.IsBound())
2122   Объявляет — TArray<FContentBrowserItem> ItemsToShow;
2123   Перебор — for (const FAssetData& AssetToShow : InAssetsToShow)
2125     Объявляет — FName VirtualPathToShow;
2126     Если (OwnerDataSourcePtr->Legacy_TryConvertAssetDataToVirtualPath(AssetToShow, /*bUseFolderPaths*/false, VirtualPathToShow))
2128       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ItemsToShow.Emplace( CreateAssetFileItem(OwnerDataSourcePtr, VirtualPathToShow, AssetToShow.ObjectPath, AssetToShow));
2131       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2134   Вызывает OnShowInPathsView.Execute(ItemsToShow)
```

<a id="sym-166510"></a>

## UE::ContentBrowserAssetDataSource::Private::GetFilenameFromPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 16 · function

```
void UE::ContentBrowserAssetDataSource::Private::GetFilenameFromPackageName(const FString & PackageName,FString & OutFileName,TFunctionRef<UPackage * ()> GetPackage)
```

AST · строки 16–28

```
19 Если (!FPackageName::DoesPackageExist(PackageName, &OutFileName))
21   Если (const UPackage* Package = GetPackage())
24     Объявляет — const FString* PackageExtension = Package->ContainsMap() ? &FPackageName::GetMapPackageExtension() : &FPackageName::GetAssetPackageExtension();
25     Вызывает FPackageName::TryConvertLongPackageNameToFilename(PackageName, OutFileName, *PackageExtension)
```

<a id="sym-166511"></a>

## FContentBrowserAssetFolderItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 31 · function

```
const FString & FContentBrowserAssetFolderItemDataPayload::GetFilename() const
```

Границы Ctags · строки 31–39

```
33 Если (!bHasCachedFilename)
35   Вызывает FPackageName::TryConvertLongPackageNameToFilename(InternalPath.ToString() / FString(), CachedFilename)
36   Записывает в bHasCachedFilename значение true
38 Возвращает CachedFilename
```

<a id="sym-166512"></a>

## FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 42 · function

```
FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload(FAssetData && InAssetData)
```

AST · строки 42–45

```
43 Инициализирует — : AssetData(MoveTemp(InAssetData))
44 Пустое тело функции.
```

<a id="sym-166513"></a>

## FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 47 · function

```
FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload(const FAssetData & InAssetData)
```

AST · строки 47–50

```
48 Инициализирует — : AssetData(InAssetData)
49 Пустое тело функции.
```

<a id="sym-166514"></a>

## FContentBrowserAssetFileItemDataPayload::GetPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 52 · function

```
UPackage * FContentBrowserAssetFileItemDataPayload::GetPackage(const bool bTryRecacheIfNull) const
```

AST · строки 52–68

```
54 Если (bHasCachedPackagePtr && CachedPackagePtr.IsStale())
56   Вызывает FlushCaches()
59 Если (!bHasCachedPackagePtr || (bTryRecacheIfNull && !CachedPackagePtr.IsValid()))
61   Если (!AssetData.PackageName.IsNone())
63     Записывает в CachedPackagePtr значение FindObjectSafe<UPackage>(nullptr, *FNameBuilder(AssetData.PackageName), EFindObjectFlags::ExactClass)
65   Записывает в bHasCachedPackagePtr значение true
67 Возвращает CachedPackagePtr.Get()
```

<a id="sym-166515"></a>

## FContentBrowserAssetFileItemDataPayload::LoadPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 70 · function

```
UPackage * FContentBrowserAssetFileItemDataPayload::LoadPackage(TSet<FName> LoadTags) const
```

AST · строки 70–83

```
72 Если (!bHasCachedPackagePtr || !CachedPackagePtr.IsValid())
74   Если (!AssetData.PackageName.IsNone())
76     Объявляет — FLinkerInstancingContext InstancingContext(MoveTemp(LoadTags));
77     Записывает в CachedPackagePtr значение ::LoadPackage(nullptr, *FNameBuilder(AssetData.PackageName), LOAD_None, nullptr, &InstancingContext)
78     Операция — (void)GetAsset(/*bTryRecacheIfNull*/true)
80   Записывает в bHasCachedPackagePtr значение true
82 Возвращает CachedPackagePtr.Get()
```

<a id="sym-166516"></a>

## FContentBrowserAssetFileItemDataPayload::GetAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 85 · function

```
UObject * FContentBrowserAssetFileItemDataPayload::GetAsset(const bool bTryRecacheIfNull) const
```

AST · строки 85–101

```
87 Если (bHasCachedAssetPtr && CachedAssetPtr.IsStale())
89   Вызывает FlushCaches()
92 Если (!bHasCachedAssetPtr || (bTryRecacheIfNull && !CachedAssetPtr.IsValid()))
94   Если (AssetData.IsValid())
96     Записывает в CachedAssetPtr значение FindObjectSafe<UObject>(nullptr, *AssetData.GetObjectPathString())
98   Записывает в bHasCachedAssetPtr значение true
100 Возвращает CachedAssetPtr.Get()
```

<a id="sym-166517"></a>

## FContentBrowserAssetFileItemDataPayload::LoadAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 103 · function

```
UObject * FContentBrowserAssetFileItemDataPayload::LoadAsset(TSet<FName> LoadTags) const
```

AST · строки 103–116

```
105 Если (!bHasCachedAssetPtr || !CachedAssetPtr.IsValid())
107   Если (AssetData.IsValid())
109     Объявляет — FLinkerInstancingContext InstancingContext(MoveTemp(LoadTags));
110     Записывает в CachedAssetPtr значение LoadObject<UObject>(nullptr, *AssetData.GetObjectPathString(), nullptr, LOAD_None, nullptr, &InstancingContext)
111     Операция — (void)GetPackage(/*bTryRecacheIfNull*/true)
113   Записывает в bHasCachedAssetPtr значение true
115 Возвращает CachedAssetPtr.Get()
```

<a id="sym-166518"></a>

## FContentBrowserAssetFileItemDataPayload::GetAssetTypeActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 118 · function

```
TSharedPtr<IAssetTypeActions> FContentBrowserAssetFileItemDataPayload::GetAssetTypeActions() const
```

AST · строки 118–131

```
120 Если (!bHasCachedAssetTypeActionsPtr)
122   Если (UClass* AssetClass = AssetData.GetClass())
124     Объявляет — static const FName NAME_AssetTools = "AssetTools";
125     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(NAME_AssetTools);
126     Записывает в CachedAssetTypeActionsPtr значение AssetToolsModule.Get().GetAssetTypeActionsForClass(AssetClass)
128   Записывает в bHasCachedAssetTypeActionsPtr значение true
130 Возвращает CachedAssetTypeActionsPtr.Pin()
```

<a id="sym-166519"></a>

## FContentBrowserAssetFileItemDataPayload::GetAssetDefinition

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 133 · function

```
const UAssetDefinition * FContentBrowserAssetFileItemDataPayload::GetAssetDefinition() const
```

AST · строки 133–141

```
135 Если (!bHasCachedAssetDefinitionPtr)
137   Записывает в CachedAssetDefinitionPtr значение UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData)
138   Записывает в bHasCachedAssetDefinitionPtr значение true
140 Возвращает CachedAssetDefinitionPtr.Get()
```

<a id="sym-166520"></a>

## FContentBrowserAssetFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 143 · function

```
const FString & FContentBrowserAssetFileItemDataPayload::GetFilename() const
```

Границы Ctags · строки 143–157

```
145 Если (!bHasCachedFilename)
147   Объявляет — auto GetPackageLambda = [this]() { return GetPackage(); };
152   Вызывает UE::ContentBrowserAssetDataSource::Private::GetFilenameFromPackageName(AssetData.PackageName.ToString(), CachedFilename, GetPackageLambda)
154   Записывает в bHasCachedFilename значение true
156 Возвращает CachedFilename
```

<a id="sym-166521"></a>

## FContentBrowserAssetFileItemDataPayload::GetFilename::__anonfd88afea0102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 148 · function

```
FContentBrowserAssetFileItemDataPayload::GetFilename::__anonfd88afea0102()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает GetPackage()
```

<a id="sym-166522"></a>

## FContentBrowserAssetFileItemDataPayload::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 159 · function

```
void FContentBrowserAssetFileItemDataPayload::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

AST · строки 159–175

```
161 Если (UObject* AssetPtr = GetAsset())
163   Объявляет — constexpr float TimeToBoostTextureResidency = 10.0f;
164   Если (UTexture2D* TextureAssetPtr = Cast<UTexture2D>(AssetPtr))
166     Вызывает TextureAssetPtr->SetForceMipLevelsToBeResident(TimeToBoostTextureResidency)
168   Иначе
168     Если (UMaterial* MaterialAssetPtr = Cast<UMaterial>(AssetPtr))
170       Вызывает MaterialAssetPtr->SetForceMipLevelsToBeResident(false, false, TimeToBoostTextureResidency)
174 Вызывает InThumbnail.SetAsset(AssetData)
```

<a id="sym-166523"></a>

## FContentBrowserAssetFileItemDataPayload::FlushCaches

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 177 · function

```
void FContentBrowserAssetFileItemDataPayload::FlushCaches() const
```

AST · строки 177–190

```
179 Записывает в bHasCachedPackagePtr значение false
180 Вызывает CachedPackagePtr.Reset()
182 Записывает в bHasCachedAssetPtr значение false
183 Вызывает CachedAssetPtr.Reset()
185 Записывает в bHasCachedAssetTypeActionsPtr значение false
186 Вызывает CachedAssetTypeActionsPtr.Reset()
188 Записывает в bHasCachedFilename значение false
189 Вызывает CachedFilename.Reset()
```

<a id="sym-166524"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::FContentBrowserAssetFileItemDataPayload_Creation

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 192 · function

```
FContentBrowserAssetFileItemDataPayload_Creation::FContentBrowserAssetFileItemDataPayload_Creation(FAssetData && InAssetData,UClass * InAssetClass,UFactory * InFactory)
```

AST · строки 192–197

```
193 Инициализирует — : FContentBrowserAssetFileItemDataPayload(MoveTemp(InAssetData)) , AssetClass(InAssetClass) , Factory(InFactory)
196 Пустое тело функции.
```

<a id="sym-166525"></a>

## FContentBrowserAssetFileItemDataPayload_Duplication::FContentBrowserAssetFileItemDataPayload_Duplication

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 200 · function

```
FContentBrowserAssetFileItemDataPayload_Duplication::FContentBrowserAssetFileItemDataPayload_Duplication(FAssetData && InAssetData,TWeakObjectPtr<UObject> InSourceObject)
```

AST · строки 200–204

```
201 Инициализирует — : FContentBrowserAssetFileItemDataPayload(MoveTemp(InAssetData)) , SourceObject(InSourceObject)
203 Пустое тело функции.
```

<a id="sym-166526"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 206 · function

```
FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload(FAssetData && InAssetData)
```

AST · строки 206–209

```
207 Инициализирует — : OptionalAssetData(MakeUnique<FAssetData>(MoveTemp(InAssetData)))
208 Пустое тело функции.
```

<a id="sym-166527"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 211 · function

```
FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload(const FAssetData & InAssetData)
```

AST · строки 211–214

```
212 Инициализирует — : OptionalAssetData(MakeUnique<FAssetData>(InAssetData))
213 Пустое тело функции.
```

<a id="sym-166528"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetAssetDataIfAvailable

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 216 · function

```
const FAssetData * FContentBrowserUnsupportedAssetFileItemDataPayload::GetAssetDataIfAvailable() const
```

Возвращает результат OptionalAssetData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает OptionalAssetData.Get()
```

<a id="sym-166529"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 221 · function

```
const FString & FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename() const
```

Границы Ctags · строки 221–238

```
223 Если (!bHasCachedFilename)
225   Объявляет — auto GetPackageLambda = [this]() { return GetPackage(); };
231   Объявляет — const FString PackageName = OptionalAssetData ? OptionalAssetData->PackageName.ToString() : FString();
233   Вызывает UE::ContentBrowserAssetDataSource::Private::GetFilenameFromPackageName(PackageName, CachedFilename, GetPackageLambda)
235   Записывает в bHasCachedFilename значение true
237 Возвращает CachedFilename
```

<a id="sym-166530"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename::__anonfd88afea0202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 226 · function

```
FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename::__anonfd88afea0202()
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Возвращает GetPackage()
```

<a id="sym-166531"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 240 · function

```
UPackage * FContentBrowserUnsupportedAssetFileItemDataPayload::GetPackage() const
```

AST · строки 240–259

```
242 Если (bHasCachedPackagePtr && CachedPackagePtr.IsStale())
244   Вызывает FlushCaches()
247 Если (!bHasCachedPackagePtr || !CachedPackagePtr.IsValid())
249   Если (const FAssetData* AssetData = OptionalAssetData.Get())
251     Если (!AssetData->PackageName.IsNone())
253       Записывает в CachedPackagePtr значение FindObjectSafe<UPackage>(nullptr, *FNameBuilder(AssetData->PackageName), EFindObjectFlags::ExactClass)
256   Записывает в bHasCachedPackagePtr значение true
258 Возвращает CachedPackagePtr.Get()
```

<a id="sym-166532"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FlushCaches

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataPayload.cpp, строка 261 · function

```
void FContentBrowserUnsupportedAssetFileItemDataPayload::FlushCaches() const
```

AST · строки 261–268

```
263 Записывает в bHasCachedPackagePtr значение false
264 Вызывает CachedPackagePtr.Reset()
266 Записывает в bHasCachedFilename значение false
267 Вызывает CachedFilename.Reset()
```

<a id="sym-166533"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 115 · prototype

```
ENUM_CLASS_FLAGS(EContentBrowserFolderAttributes)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-166534"></a>

## operator <<

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 118 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,EContentBrowserFolderAttributes Attribs)
```

Границы Ctags · строки 118–153

```
120 Объявляет — bool bFirst = true;
121 Перебор — for (EContentBrowserFolderAttributes Flag : MakeFlagsRange(Attribs))
123   Если (!bFirst)
125     Операция — Builder << TEXTVIEW("|")
127   Выбор ветви — switch (Flag)
129     Ветка EContentBrowserFolderAttributes::AlwaysVisible
130       Операция — Builder << TEXTVIEW("AlwaysVisible")
131       Выходит из ближайшего цикла или switch — break;
132     Ветка EContentBrowserFolderAttributes::HasAssets
133       Операция — Builder << TEXTVIEW("HasAssets")
134       Выходит из ближайшего цикла или switch — break;
135     Ветка EContentBrowserFolderAttributes::HasVisiblePublicContent
136       Операция — Builder << TEXTVIEW("HasVisiblePublicContent")
137       Выходит из ближайшего цикла или switch — break;
138     Ветка EContentBrowserFolderAttributes::HasSourceContent
139       Операция — Builder << TEXTVIEW("HasSourceContent")
140       Выходит из ближайшего цикла или switch — break;
141     Ветка EContentBrowserFolderAttributes::IsInPlugin
142       Операция — Builder << TEXTVIEW("IsInPlugin")
143       Выходит из ближайшего цикла или switch — break;
144     Ветка EContentBrowserFolderAttributes::HasRedirectors
145       Операция — Builder << TEXTVIEW("HasRedirectors")
146       Выходит из ближайшего цикла или switch — break;
147     Ветка default
148       Операция — Builder << TEXTVIEW("Unknown")
149       Выходит из ближайшего цикла или switch — break;
152 Возвращает Builder
```

<a id="sym-166535"></a>

## UContentBrowserAssetDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 158 · function

```
void UContentBrowserAssetDataSource::Initialize(const bool InAutoRegister)
```

AST · строки 158–311

```
160 Вызывает check(GIsEditor && !IsRunningCommandlet())
162 Вызывает Super::Initialize(InAutoRegister)
164 Записывает в AssetRegistry значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get()
165 Вызывает AssetRegistry->OnFileLoadProgressUpdated().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetRegistryFileLoadProgress)
166 Записывает в AssetTools значение &FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get()
167 Записывает в ContentBrowserModule значение &FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser")
170 Объявляет — TArray<FContentBrowserCommandExtender>& CommandExtenders = ContentBrowserModule->GetAllContentBrowserCommandExtenders();
171 Вызывает CommandExtenders.Add(FContentBrowserCommandExtender::CreateUObject(this, &UContentBrowserAssetDataSource::OnExtendContentBrowserCommands))
173 Записывает в CollectionManager значение &FCollectionManagerModule::GetModule().Get()
176 Вызывает AssetRegistry->OnAssetsAdded().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetsAdded)
177 Вызывает AssetRegistry->OnAssetRemoved().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetRemoved)
178 Вызывает AssetRegistry->OnAssetRenamed().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetRenamed)
179 Вызывает AssetRegistry->OnAssetUpdated().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetUpdated)
180 Вызывает AssetRegistry->OnAssetUpdatedOnDisk().AddUObject(this, &UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk)
181 Вызывает AssetRegistry->OnPathsAdded().AddUObject(this, &UContentBrowserAssetDataSource::OnPathsAdded)
182 Вызывает AssetRegistry->OnPathsRemoved().AddUObject(this, &UContentBrowserAssetDataSource::OnPathsRemoved)
185 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UContentBrowserAssetDataSource::OnObjectPropertyChanged)
188 Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &UContentBrowserAssetDataSource::OnObjectPreSave)
191 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.AddWeakLambda(this, [](FName, ECompiledInUObjectsRegisteredStatus){ FAssetPropertyTagCache::Get().CachePendingClasses(); })
196 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddWeakLambda(this, [](UObject* Object){ if (UClass* Class = Cast<UClass>(Object)) { FAssetPropertyTagCache::Get().TryCacheClass(FTopLevelAssetPath(Class)); } })
204 Вызывает FPackageName::OnContentPathMounted().AddUObject(this, &UContentBrowserAssetDataSource::OnContentPathMounted)
205 Вызывает FPackageName::OnContentPathDismounted().AddUObject(this, &UContentBrowserAssetDataSource::OnContentPathDismounted)
208 Вызывает AssetViewUtils::OnAlwaysShowPath().AddUObject(this, &UContentBrowserAssetDataSource::OnAlwaysShowPath)
211 Вызывает ContentBrowserDataLegacyBridge::OnCreateNewAsset().BindUObject(this, &UContentBrowserAssetDataSource::OnBeginCreateAsset)
214 Записывает в AssetFolderContextMenu значение MakeShared<FAssetFolderContextMenu>()
215 Записывает в AssetFileContextMenu значение MakeShared<FAssetFileContextMenu>()
219 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AddNewContextMenu"))
221   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserAssetDataSource* This = WeakThis.Get()) { This->PopulateAddNewContextMenu(InMenu); } }))
231 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.ToolBar"))
233   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserAssetDataSource* This = WeakThis.Get()) { This->PopulateContentBrowserToolBar(InMenu); } }))
243 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
245   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserAssetDataSource* This = WeakThis.Get()) { This->PopulateAssetFolderContextMenu(InMenu); } }))
254 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"))
256   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserAssetDataSource* This = WeakThis.Get()) { This->PopulateAssetFileContextMenu(InMenu); } }))
265 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.DragDropContextMenu"))
267   Вызывает Menu->AddDynamicSection(*FString::Printf(TEXT("DynamicSection_DataSource_%s"), *GetName()), FNewToolMenuDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)](UToolMenu* InMenu) { if (UContentBrowserAssetDataSource* This = WeakThis.Get()) { This->PopulateDragDropContextMenu(InMenu); } }))
277 Записывает в DiscoveryStatusText значение LOCTEXT("InitializingAssetDiscovery", "Initializing Asset Discovery...")
279 Объявляет — FAssetPropertyTagCache& PropertyTagCache = FAssetPropertyTagCache::Get();
283 Вызывает AssetRegistry->EnumerateAllCachedPaths([this](FName PathName) { FNameBuilder NameBuilder{PathName}; OnPathsAdded({NameBuilder.ToView()}); return true; })
288 Вызывает AssetRegistry->EnumerateAllAssets([this, &PropertyTagCache ](const FAssetData& InAssetData) { if (InAssetData.GetOptionalOuterPathName().IsNone()) { PropertyTagCache.TryCacheClass(InAssetData.AssetClassPath); } OnPathPopulated(InAssetData); return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::OnlyOnDiskAssets)
297 Вызывает RecentlyPopulatedAssetFolders.Empty()
299 Вызывает FPackageName::QueryRootContentPaths(RootContentPaths)
301 Вызывает BuildRootPathVirtualTree()
303 Перебор — for (const FString& RootContentPath : RootContentPaths)
306   Вызывает OnAlwaysShowPath(RootContentPath)
309   Вызывает AddRootContentPathToStateMachine(RootContentPath)
```

<a id="sym-166536"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 191 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10102(FName, ECompiledInUObjectsRegisteredStatus)
```

Лямбда AST · строки 191–193

```
191 Захват лямбды — []
192 Вызывает FAssetPropertyTagCache::Get().CachePendingClasses()
```

<a id="sym-166537"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 196 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10202(UObject* Object)
```

Лямбда AST · строки 196–201

```
196 Захват лямбды — []
197 Если (UClass* Class = Cast<UClass>(Object))
199   Вызывает FAssetPropertyTagCache::Get().TryCacheClass(FTopLevelAssetPath(Class))
```

<a id="sym-166538"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 222 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10302(UToolMenu* InMenu)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)]
223 Если (UContentBrowserAssetDataSource* This = WeakThis.Get())
225   Вызывает This->PopulateAddNewContextMenu(InMenu)
```

<a id="sym-166539"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 234 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10402(UToolMenu* InMenu)
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)]
235 Если (UContentBrowserAssetDataSource* This = WeakThis.Get())
237   Вызывает This->PopulateContentBrowserToolBar(InMenu)
```

<a id="sym-166540"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 246 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10502(UToolMenu* InMenu)
```

Лямбда AST · строки 246–251

```
245 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)]
247 Если (UContentBrowserAssetDataSource* This = WeakThis.Get())
249   Вызывает This->PopulateAssetFolderContextMenu(InMenu)
```

<a id="sym-166541"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 257 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10602(UToolMenu* InMenu)
```

Лямбда AST · строки 257–262

```
256 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)]
258 Если (UContentBrowserAssetDataSource* This = WeakThis.Get())
260   Вызывает This->PopulateAssetFileContextMenu(InMenu)
```

<a id="sym-166542"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 268 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10702(UToolMenu* InMenu)
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — [WeakThis = TWeakObjectPtr<UContentBrowserAssetDataSource>(this)]
269 Если (UContentBrowserAssetDataSource* This = WeakThis.Get())
271   Вызывает This->PopulateDragDropContextMenu(InMenu)
```

<a id="sym-166543"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 283 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10802(FName PathName)
```

Лямбда AST · строки 283–287

```
283 Захват лямбды — [this]
284 Объявляет — FNameBuilder NameBuilder{PathName};
285 Вызывает OnPathsAdded({NameBuilder.ToView()})
286 Возвращает true
```

<a id="sym-166544"></a>

## UContentBrowserAssetDataSource::Initialize::__anon070563d10902

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 289 · function

```
UContentBrowserAssetDataSource::Initialize::__anon070563d10902(const FAssetData& InAssetData)
```

Лямбда AST · строки 289–296

```
288 Захват лямбды — [this, &PropertyTagCache ]
290 Если (InAssetData.GetOptionalOuterPathName().IsNone())
292   Вызывает PropertyTagCache.TryCacheClass(InAssetData.AssetClassPath)
294 Вызывает OnPathPopulated(InAssetData)
295 Возвращает true
```

<a id="sym-166545"></a>

## UContentBrowserAssetDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 313 · function

```
void UContentBrowserAssetDataSource::Shutdown()
```

AST · строки 313–355

```
315 Записывает в CollectionManager значение nullptr
317 Записывает в AssetTools значение nullptr
318 Записывает в AssetRegistry значение nullptr
320 Вызывает RootContentPaths.Empty()
321 Вызывает RootContentPathsTrie.NextNodes.Empty()
323 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(AssetRegistryConstants::ModuleName))
325   Объявляет — IAssetRegistry* AssetRegistryMaybe = AssetRegistryModule->TryGet();
326   Если (AssetRegistryMaybe)
328     Вызывает AssetRegistryMaybe->OnFileLoadProgressUpdated().RemoveAll(this)
330     Вызывает AssetRegistryMaybe->OnAssetsAdded().RemoveAll(this)
331     Вызывает AssetRegistryMaybe->OnAssetRemoved().RemoveAll(this)
332     Вызывает AssetRegistryMaybe->OnAssetRenamed().RemoveAll(this)
333     Вызывает AssetRegistryMaybe->OnAssetUpdated().RemoveAll(this)
334     Вызывает AssetRegistryMaybe->OnAssetUpdatedOnDisk().RemoveAll(this)
335     Вызывает AssetRegistryMaybe->OnPathsAdded().RemoveAll(this)
336     Вызывает AssetRegistryMaybe->OnPathsRemoved().RemoveAll(this)
337     Вызывает AssetRegistryMaybe->OnFilesLoaded().RemoveAll(this)
341 Если (FContentBrowserModule* ContentBrowserModulePtr = FModuleManager::GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
343   Объявляет — TArray<FContentBrowserCommandExtender>& CommandExtenders = ContentBrowserModulePtr->GetAllContentBrowserCommandExtenders();
344   Вызывает CommandExtenders.RemoveAll([this](const FContentBrowserCommandExtender& Delegate) { return Delegate.GetUObject() == this; })
347 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
348 Вызывает FCoreUObjectDelegates::OnObjectPreSave.RemoveAll(this)
350 Вызывает AssetViewUtils::OnAlwaysShowPath().RemoveAll(this)
352 Вызывает ContentBrowserDataLegacyBridge::OnCreateNewAsset().Unbind()
354 Вызывает Super::Shutdown()
```

<a id="sym-166546"></a>

## UContentBrowserAssetDataSource::Shutdown::__anon070563d10a02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 344 · function

```
UContentBrowserAssetDataSource::Shutdown::__anon070563d10a02(const FContentBrowserCommandExtender& Delegate)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Возвращает Delegate.GetUObject() == this
```

<a id="sym-166547"></a>

## UContentBrowserAssetDataSource::PopulateAssetFilterInputParams

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 357 · function

```
bool UContentBrowserAssetDataSource::PopulateAssetFilterInputParams(FAssetFilterInputParams & Params,UContentBrowserDataSource * DataSource,IAssetRegistry * InAssetRegistry,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,ICollectionManager * CollectionManager,FAssetDataSourceFilterCache * InFilterCache)
```

AST с фрагментами · строки 357–413

```
359 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Params.CollectionManager = CollectionManager;
361 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Params.AssetFilterCache = InFilterCache;
365 Записывает в Params.bIncludeFolders значение EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders)
366 Записывает в Params.bIncludeFiles значение EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles)
367 Записывает в Params.bIncludeAssets значение EnumHasAnyFlags(InFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeAssets)
368 Записывает в Params.bIncludeRedirectors значение EnumHasAnyFlags(InFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeRedirectors)
371 Если (!Params.bIncludeAssets && !Params.bIncludeRedirectors)
373   Возвращает false
377 Если (!Params.bIncludeFolders && !Params.bIncludeFiles)
379   Возвращает false
382 Записывает в Params.CollectionFilter значение InFilter.ExtraFilters.FindFilter<FContentBrowserDataCollectionFilter>()
384 Записывает в Params.ObjectFilter значение InFilter.ExtraFilters.FindFilter<FContentBrowserDataObjectFilter>()
385 Записывает в Params.PackageFilter значение InFilter.ExtraFilters.FindFilter<FContentBrowserDataPackageFilter>()
386 Записывает в Params.ClassFilter значение InFilter.ExtraFilters.FindFilter<FContentBrowserDataClassFilter>()
388 Записывает в Params.PathPermissionList значение Params.PackageFilter && Params.PackageFilter->PathPermissionList && Params.PackageFilter->PathPermissionList->HasFiltering() ? Params.PackageFilter->PathPermissionList.Get() : nullptr
389 Записывает в Params.ClassPermissionList значение Params.ClassFilter && Params.ClassFilter->ClassPermissionList && Params.ClassFilter->ClassPermissionList->HasFiltering() ? Params.ClassFilter->ClassPermissionList.Get() : nullptr
392 Если (Params.PathPermissionList && Params.PathPermissionList->IsDenyListAll())
394   Возвращает false
397 Записывает в Params.DataSource значение DataSource
398 Записывает в Params.AssetRegistry значение InAssetRegistry
399 Записывает в Params.FilterList значение &OutCompiledFilter.CompiledFilters.FindOrAdd(DataSource)
400 Записывает в Params.AssetDataFilter значение &Params.FilterList->FindOrAddFilter<FContentBrowserCompiledAssetDataFilter>()
401 Записывает в Params.AssetDataFilter->bFilterExcludesAllAssets значение true
402 Записывает в Params.AssetDataFilter->ItemAttributeFilter значение InFilter.ItemAttributeFilter
403 Записывает в Params.AssetDataFilter->ItemCategoryFilter значение InFilter.ItemCategoryFilter
404 Вызывает Params.InternalPaths.Reset()
406 Записывает в Params.UnsupportedClassFilter значение InFilter.ExtraFilters.FindFilter<FContentBrowserDataUnsupportedClassFilter>()
407 Если (Params.UnsupportedClassFilter && Params.UnsupportedClassFilter->ClassPermissionList && Params.UnsupportedClassFilter->ClassPermissionList->HasFiltering())
409   Записывает в Params.ConvertToUnsupportedAssetDataFilter значение &Params.FilterList->FindOrAddFilter<FContentBrowserCompiledUnsupportedAssetDataFilter>()
412 Возвращает true
```

<a id="sym-166548"></a>

## UContentBrowserAssetDataSource::CreatePathFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 415 · function

```
bool UContentBrowserAssetDataSource::CreatePathFilter(FAssetFilterInputParams & Params,const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FSubPathEnumerationFunc SubPathEnumeration)
```

AST · строки 415–564

```
417 Записывает в Params.AssetDataFilter->bFilterExcludesAllAssets значение true
418 Записывает в Params.AssetDataFilter->ItemAttributeFilter значение InFilter.ItemAttributeFilter
420 Объявляет — FName ConvertedPath;
421 Объявляет — const EContentBrowserPathType ConvertedPathType = Params.DataSource->TryConvertVirtualPath(InPath, ConvertedPath);
423 Если (ConvertedPathType == EContentBrowserPathType::Internal)
425   Вызывает Params.InternalPaths.Add(ConvertedPath)
427 Иначе
427   Если (ConvertedPathType != EContentBrowserPathType::Virtual)
429     Возвращает false
432 Если (Params.bIncludeFolders)
436   Если (!InFilter.bRecursivePaths || !Params.bIncludeFiles)
439     Если (Params.PackageFilter)
441       Записывает в Params.AssetDataFilter->bRecursivePackagePathsToInclude значение Params.PackageFilter->bRecursivePackagePathsToInclude
442       Перебор — for (const FName PackagePathToInclude : Params.PackageFilter->PackagePathsToInclude)
444         Вызывает Params.AssetDataFilter->PackagePathsToInclude.AddAllowListItem(NAME_None, PackagePathToInclude)
447       Записывает в Params.AssetDataFilter->bRecursivePackagePathsToExclude значение Params.PackageFilter->bRecursivePackagePathsToExclude
448       Перебор — for (const FName PackagePathToExclude : Params.PackageFilter->PackagePathsToExclude)
450         Вызывает Params.AssetDataFilter->PackagePathsToExclude.AddDenyListItem(NAME_None, PackagePathToExclude)
453     Если (Params.PathPermissionList)
455       Записывает в Params.AssetDataFilter->PathPermissionList значение *Params.PathPermissionList
462   Если (InFilter.bRecursivePaths)
464     Записывает в Params.AssetDataFilter->bRunFolderQueryOnDemand значение true
465     Записывает в Params.AssetDataFilter->VirtualPathToScanOnDemand значение InPath.ToString()
467   Иначе
469     Если (ConvertedPathType == EContentBrowserPathType::Internal)
471       Вызывает SubPathEnumeration(ConvertedPath, [&Params](FName SubPath) { if (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, SubPath)) { Params.AssetDataFilter->CachedSubPaths.Add(SubPath); } return true; }, false)
481     Иначе
481       Если (ConvertedPathType == EContentBrowserPathType::Virtual)
483         Объявляет — FContentBrowserCompiledVirtualFolderFilter* VirtualFolderFilter = nullptr;
484         Вызывает Params.DataSource->GetRootPathVirtualTree().EnumerateSubPaths(InPath, [&Params, &VirtualFolderFilter](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone()) { if (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, InternalSubPath)) { Params.AssetDataFilter->CachedSubPaths.Add(InternalSubPath); } } else { // Determine if any internal path under VirtualSubPath passes bool bPassesFilter = false; Params.DataSource->GetRootPathVirtualTree().EnumerateSubPaths(VirtualSubPath, [&Params, &VirtualFolderFilter, &bPassesFilter](FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath) { bPassesFilter = bPassesFilter || (!RecursiveInternalSubPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, RecursiveInternalSubPath)); return bPassesFilter == false; }, true); if (bPassesFilter) { if (!VirtualFolderFilter) { VirtualFolderFilter = &Params.FilterList->FindOrAddFilter<FContentBrowserCompiledVirtualFolderFilter>(); } if (!VirtualFolderFilter->CachedSubPaths.Contains(VirtualSubPath)) { VirtualFolderFilter->CachedSubPaths.Add(VirtualSubPath, Params.DataSource->CreateVirtualFolderItem(VirtualSubPath)); } } } return true; }, false)
522 Иначе
522   Если (Params.bIncludeFiles)
524     Если (InFilter.bRecursivePaths)
526       Если (ConvertedPathType == EContentBrowserPathType::Internal)
530       Иначе
530         Если (ConvertedPathType == EContentBrowserPathType::Virtual)
533           Вызывает Params.DataSource->GetRootPathVirtualTree().EnumerateSubPaths(InPath, [&Params](FName VirtualSubPath, FName InternalSubPath) { if (!InternalSubPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, InternalSubPath)) { Params.InternalPaths.Add(InternalSubPath); } return true; }, true)
542           Если (Params.InternalPaths.Num() == 0)
545             Возвращает false
549     Иначе
551       Если (ConvertedPathType == EContentBrowserPathType::Internal)
555       Иначе
555         Если (ConvertedPathType == EContentBrowserPathType::Virtual)
558           Возвращает false
563 Возвращает true
```

<a id="sym-166549"></a>

## UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10b02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 472 · function

```
UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10b02(FName SubPath)
```

Лямбда AST · строки 472–479

```
471 Захват лямбды — [&Params]
473 Если (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, SubPath))
475   Вызывает Params.AssetDataFilter->CachedSubPaths.Add(SubPath)
478 Возвращает true
```

<a id="sym-166550"></a>

## UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10c02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 485 · function

```
UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10c02(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 485–518

```
484 Захват лямбды — [&Params, &VirtualFolderFilter]
486 Если (!InternalSubPath.IsNone())
488   Если (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, InternalSubPath))
490     Вызывает Params.AssetDataFilter->CachedSubPaths.Add(InternalSubPath)
493 Иначе
496   Объявляет — bool bPassesFilter = false;
497   Вызывает Params.DataSource->GetRootPathVirtualTree().EnumerateSubPaths(VirtualSubPath, [&Params, &VirtualFolderFilter, &bPassesFilter](FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath) { bPassesFilter = bPassesFilter || (!RecursiveInternalSubPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, RecursiveInternalSubPath)); return bPassesFilter == false; }, true)
503   Если (bPassesFilter)
505     Если (!VirtualFolderFilter)
507       Записывает в VirtualFolderFilter значение &Params.FilterList->FindOrAddFilter<FContentBrowserCompiledVirtualFolderFilter>()
510     Если (!VirtualFolderFilter->CachedSubPaths.Contains(VirtualSubPath))
512       Вызывает VirtualFolderFilter->CachedSubPaths.Add(VirtualSubPath, Params.DataSource->CreateVirtualFolderItem(VirtualSubPath))
517 Возвращает true
```

<a id="sym-166551"></a>

## UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10c02::__anon070563d10d02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 498 · function

```
UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10c02::__anon070563d10d02(FName RecursiveVirtualSubPath, FName RecursiveInternalSubPath)
```

Лямбда AST · строки 498–501

```
497 Захват лямбды — [&Params, &VirtualFolderFilter, &bPassesFilter]
499 Записывает в bPassesFilter значение bPassesFilter || (!RecursiveInternalSubPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, RecursiveInternalSubPath))
500 Возвращает bPassesFilter == false
```

<a id="sym-166552"></a>

## UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10e02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 534 · function

```
UContentBrowserAssetDataSource::CreatePathFilter::__anon070563d10e02(FName VirtualSubPath, FName InternalSubPath)
```

Лямбда AST · строки 534–540

```
533 Захват лямбды — [&Params]
535 Если (!InternalSubPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*Params.AssetDataFilter, InternalSubPath))
537   Вызывает Params.InternalPaths.Add(InternalSubPath)
539 Возвращает true
```

<a id="sym-166553"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 566 · function

```
bool UContentBrowserAssetDataSource::CreateAssetFilter(FAssetFilterInputParams & Params,FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FSubPathEnumerationFunc * GetSubPackagePathsFunc,FCollectionEnumerationFunc * GetCollectionObjectPathsFunc)
```

AST с фрагментами · строки 566–1221

```
568 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::CreateAssetFilter)
571 Если (!Params.bIncludeFiles)
573   Возвращает false
577 Если (Params.ClassPermissionList && Params.ClassPermissionList->IsDenyListAll() && !Params.UnsupportedClassFilter)
579   Возвращает false
583 Если (Params.PathPermissionList && !InFilter.bRecursivePaths)
585   Цикл — for (auto It = Params.InternalPaths.CreateIterator(); It; ++It)
587     Если (!Params.PathPermissionList->PassesStartsWithFilter(*It))
589       Вызывает It.RemoveCurrent()
593   Если (Params.InternalPaths.Num() == 0)
595     Возвращает false
599 Объявляет — auto DefaultEnumarePackagePaths = [&Params](FName InPath, TFunctionRef<bool(FName)> Callback, bool bIsRecursive) { Params.AssetRegistry->EnumerateSubPaths(InPath , [&Callback](FName ChildPath) { return Callback(ChildPath); } , bIsRecursive); };
609 Объявляет — FSubPathEnumerationFunc EnumeratePackagePaths = GetSubPackagePathsFunc ? *GetSubPackagePathsFunc : DefaultEnumarePackagePaths;
612 Объявляет — FARCompiledFilter CompiledInclusiveFilter;
616 Объявляет — FARFilter InclusiveFilter;
617 Если (Params.ObjectFilter)
619   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InclusiveFilter.ObjectPaths.Append(Params.ObjectFilter->ObjectNamesToInclude);
621   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InclusiveFilter.TagsAndValues.Append(Params.ObjectFilter->TagsAndValuesToInclude);
623   Обновляет InclusiveFilter.bIncludeOnlyOnDiskAssets операцией |= с Params.ObjectFilter->bOnDiskObjectsOnly
625 Если (Params.PackageFilter)
627   Вызывает InclusiveFilter.PackageNames.Append(Params.PackageFilter->PackageNamesToInclude)
628   Вызывает InclusiveFilter.PackagePaths.Append(Params.PackageFilter->PackagePathsToInclude)
629   Если (Params.PackageFilter->bRecursivePackagePathsToInclude)
631     Перебор — for (const FName Path : Params.PackageFilter->PackagePathsToInclude)
633       Вызывает EnumeratePackagePaths(Path, [&InclusiveFilter](FName ChildPath) { InclusiveFilter.PackagePaths.Add(ChildPath); return true; } , Params.PackageFilter->bRecursivePackagePathsToInclude)
642 Если (Params.ClassFilter)
644   Вызывает InclusiveFilter.ClassPaths.Append(Params.ClassFilter->ClassNamesToInclude)
645   Обновляет InclusiveFilter.bRecursiveClasses операцией |= с Params.ClassFilter->bRecursiveClassNamesToInclude
647 Если (Params.CollectionFilter)
649   Объявляет — TArray<FSoftObjectPath> ObjectPathsForCollections;
650   Если (GetObjectPathsForCollections(Params.CollectionFilter->Collections, Params.CollectionFilter->bIncludeChildCollections, GetCollectionObjectPathsFunc, ObjectPathsForCollections) && ObjectPathsForCollections.Num() == 0)
654     Возвращает false
656   Вызывает InclusiveFilter.SoftObjectPaths.Append(MoveTemp(ObjectPathsForCollections))
659 Ветка препроцессора — #if DO_ENSURE
661   Объявляет — static const FName RootPath = "/";
663   Перебор — for (const FName ItPath : Params.InternalPaths)
665     Вызывает ensure(ItPath == RootPath || !FStringView(FNameBuilder(ItPath)).EndsWith(TEXT('/')))
668   Перебор — for (const FName ItPath : InclusiveFilter.PackagePaths)
670     Вызывает ensure(ItPath == RootPath || !FStringView(FNameBuilder(ItPath)).EndsWith(TEXT('/')))
674 Вызывает Params.AssetRegistry->CompileFilter(InclusiveFilter, CompiledInclusiveFilter)
679 Если (Params.ConvertToUnsupportedAssetDataFilter)
681   Если (Params.UnsupportedClassFilter)
683     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
685       Если (ClassPermissionList->HasFiltering())
687         Если (Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.IsEmpty())
689           Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths
691         Иначе
693           Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths.Intersect(CompiledInclusiveFilter.ClassPaths)
703 Объявляет — FARCompiledFilter CompiledInternalPathFilter;
705 Если (!Params.AssetFilterCache || !Params.AssetFilterCache->GetCachedCompiledInternalPaths(InFilter, InPath, CompiledInternalPathFilter.PackagePaths))
712   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::CreateAssetFilter::CreateInternalPathFilter)
714   Вызывает CompiledInternalPathFilter.PackagePaths.Reserve(Params.InternalPaths.Num())
716   Объявляет — const int32 MaxDepthPathTestNeeded = ContentBrowserDataUtils::GetMaxFolderDepthRequiredForAttributeFilter();
719   Объявляет — FNameBuilder PathBufferStr;
720   Объявляет — TFunction<void (FName, int32)> TestAndGatherChildPaths;
721   Записывает в TestAndGatherChildPaths значение [&InFilter, &CompiledInternalPathFilter, &TestAndGatherChildPaths, &EnumeratePackagePaths, &PathBufferStr, MaxDepthPathTestNeeded](FName ChildPath, int32 CurrentDepth) { PathBufferStr.Reset(); ChildPath.AppendString(PathBufferStr); if (ContentBrowserDataUtils::PathPassesAttributeFilter(PathBufferStr, CurrentDepth, InFilter.ItemAttributeFilter)) { CompiledInternalPathFilter.PackagePaths.Add(ChildPath); ++CurrentDepth; if (CurrentDepth < MaxDepthPathTestNeeded) { constexpr bool bIsRecursive = false; EnumeratePackagePaths(ChildPath , [&TestAndGatherChildPaths, CurrentDepth](FName ChildPath) { TestAndGatherChildPaths(ChildPath, CurrentDepth); return true; } , bIsRecursive); } else { constexpr bool bIsRecursive = true; EnumeratePackagePaths(ChildPath , [&CompiledInternalPathFilter](FName ChildPath) { CompiledInternalPathFilter.PackagePaths.Add(ChildPath); return true; } , bIsRecursive); } } }
756   Перебор — for (const FName InternalPath : Params.InternalPaths)
758     Вызывает PathBufferStr.Reset()
759     Вызывает InternalPath.AppendString(PathBufferStr)
760     Объявляет — FStringView Path(PathBufferStr);
761     Если (ContentBrowserDataUtils::PathPassesAttributeFilter(Path, 0, InFilter.ItemAttributeFilter))
763       Вызывает CompiledInternalPathFilter.PackagePaths.Add(InternalPath)
765       Если (InFilter.bRecursivePaths)
768         Объявляет — const int32 CurrentDepth = ContentBrowserDataUtils::CalculateFolderDepthOfPath(Path) - 1;
769         Если (CurrentDepth < MaxDepthPathTestNeeded)
771           Объявляет — constexpr bool bIsRecursive = false;
772           Вызывает EnumeratePackagePaths(InternalPath , [&TestAndGatherChildPaths, CurrentDepth](FName ChildPath) { TestAndGatherChildPaths(ChildPath, CurrentDepth); return true; } , bIsRecursive)
780         Иначе
782           Объявляет — constexpr bool bIsRecursive = true;
783           Вызывает EnumeratePackagePaths(InternalPath , [&CompiledInternalPathFilter](FName ChildPath) { CompiledInternalPathFilter.PackagePaths.Add(ChildPath); return true; } , bIsRecursive)
795   Если (Params.AssetFilterCache)
797     Вызывает Params.AssetFilterCache->CacheCompiledInternalPaths(InFilter, InPath, CompiledInternalPathFilter.PackagePaths)
801 Если (CompiledInclusiveFilter.PackagePaths.Num() > 0)
805   Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Intersect(CompiledInternalPathFilter.PackagePaths)
806   Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
808     Возвращает false
811 Иначе
814   Записывает в CompiledInclusiveFilter.PackagePaths значение MoveTemp(CompiledInternalPathFilter.PackagePaths)
819 Если (Params.ConvertToUnsupportedAssetDataFilter)
821   Если (Params.UnsupportedClassFilter)
823     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
825       Если (ClassPermissionList->HasFiltering())
827         Вызывает Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths.Append(CompiledInclusiveFilter.ClassPaths)
834 Если (Params.PathPermissionList && Params.PathPermissionList->HasAllowListEntries())
836   Объявляет — FARCompiledFilter CompiledPathFilterAllowList;
838   Объявляет — TArray<FString> AllowList = Params.PathPermissionList->GetAllowListEntries();
839   Вызывает CompiledPathFilterAllowList.PackagePaths.Reserve(AllowList.Num())
840   Перебор — for (const FString& AllowListEntry : AllowList)
842     Объявляет — FName PackageName{AllowListEntry};
843     Вызывает CompiledPathFilterAllowList.PackagePaths.Add(PackageName)
845     Объявляет — constexpr bool bIsRecursive = true;
846     Вызывает EnumeratePackagePaths(PackageName, [&CompiledPathFilterAllowList](FName ChildPath) { CompiledPathFilterAllowList.PackagePaths.Add(ChildPath); return true; } , bIsRecursive)
856   Если (CompiledInclusiveFilter.PackagePaths.Num() > 0)
860     Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Intersect(CompiledPathFilterAllowList.PackagePaths)
861     Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
863       Возвращает false
866   Иначе
869     Записывает в CompiledInclusiveFilter.PackagePaths значение MoveTemp(CompiledPathFilterAllowList.PackagePaths)
874 Если (Params.ClassPermissionList && Params.ClassPermissionList->HasAllowListEntries())
876   Объявляет — FARCompiledFilter CompiledClassFilterAllowList;
878   Объявляет — FARFilter AllowListClassFilter;
879   Объявляет — TArray<FString> AllowList = Params.ClassPermissionList->GetAllowListEntries();
880   Перебор — for (const FString& Path : AllowList)
882     Вызывает AllowListClassFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
884   Вызывает Params.AssetRegistry->CompileFilter(AllowListClassFilter, CompiledClassFilterAllowList)
887   Если (CompiledInclusiveFilter.ClassPaths.Num() > 0)
891     Записывает в CompiledInclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths.Intersect(CompiledClassFilterAllowList.ClassPaths)
892     Если (CompiledInclusiveFilter.ClassPaths.Num() == 0 && !Params.ConvertToUnsupportedAssetDataFilter)
894       Возвращает false
897   Иначе
900     Записывает в CompiledInclusiveFilter.ClassPaths значение MoveTemp(CompiledClassFilterAllowList.ClassPaths)
906 Объявляет — FARCompiledFilter CompiledExclusiveFilter;
910 Объявляет — FARFilter ExclusiveFilter;
911 Если (Params.ObjectFilter)
913   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExclusiveFilter.ObjectPaths.Append(Params.ObjectFilter->ObjectNamesToExclude);
915   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ExclusiveFilter.TagsAndValues.Append(Params.ObjectFilter->TagsAndValuesToExclude);
917   Обновляет ExclusiveFilter.bIncludeOnlyOnDiskAssets операцией |= с Params.ObjectFilter->bOnDiskObjectsOnly
919 Если (Params.PackageFilter)
921   Вызывает ExclusiveFilter.PackageNames.Append(Params.PackageFilter->PackageNamesToExclude)
922   Вызывает ExclusiveFilter.PackagePaths.Append(Params.PackageFilter->PackagePathsToExclude)
923   Если (Params.PackageFilter->bRecursivePackagePathsToExclude)
925     Перебор — for (const FName Path : Params.PackageFilter->PackagePathsToExclude)
927       Вызывает EnumeratePackagePaths(Path, [&ExclusiveFilter](FName ChildPath) { ExclusiveFilter.PackagePaths.Add(ChildPath); return true; } , Params.PackageFilter->bRecursivePackagePathsToExclude)
936 Если (Params.ClassFilter)
938   Вызывает ExclusiveFilter.ClassPaths.Append(Params.ClassFilter->ClassNamesToExclude)
939   Обновляет ExclusiveFilter.bRecursiveClasses операцией |= с Params.ClassFilter->bRecursiveClassNamesToExclude
942 Если (!Params.bIncludeRedirectors)
944   Вызывает ExclusiveFilter.ClassPaths.Add(FTopLevelAssetPath(UObjectRedirector::StaticClass()))
947 Вызывает Params.AssetRegistry->CompileFilter(ExclusiveFilter, CompiledExclusiveFilter)
951 Если (Params.PathPermissionList && Params.PathPermissionList->HasDenyListEntries())
953   Объявляет — TArray<FString> DenyListEntries = Params.PathPermissionList->GetDenyListEntries();
954   Вызывает CompiledExclusiveFilter.PackagePaths.Reserve(DenyListEntries.Num())
955   Перебор — for (const FString& PathString : DenyListEntries)
957     Объявляет — FName Path{PathString};
958     Вызывает CompiledExclusiveFilter.PackagePaths.Add(Path)
960     Объявляет — constexpr bool bIsRecursive = true;
961     Вызывает EnumeratePackagePaths(Path, [&CompiledExclusiveFilter](FName ChildPath) { CompiledExclusiveFilter.PackagePaths.Add(ChildPath); return true; } , bIsRecursive)
971 Если (Params.ClassPermissionList && Params.ClassPermissionList->HasDenyListEntries())
973   Объявляет — FARCompiledFilter CompiledClassFilter;
975   Объявляет — FARFilter ClassFilter;
976   Перебор — for (const FString& Path : Params.ClassPermissionList->GetDenyListEntries())
978     Вызывает ClassFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
980   Вызывает Params.AssetRegistry->CompileFilter(ClassFilter, CompiledClassFilter)
983   Вызывает CompiledExclusiveFilter.ClassPaths.Append(CompiledClassFilter.ClassPaths)
990 Если (CompiledInclusiveFilter.PackageNames.Num() > 0 && CompiledExclusiveFilter.PackageNames.Num() > 0)
992   Записывает в CompiledInclusiveFilter.PackageNames значение CompiledInclusiveFilter.PackageNames.Difference(CompiledExclusiveFilter.PackageNames)
993   Если (CompiledInclusiveFilter.PackageNames.Num() == 0)
995     Возвращает false
997   Вызывает CompiledExclusiveFilter.PackageNames.Reset()
999 Если (CompiledInclusiveFilter.PackagePaths.Num() > 0 && CompiledExclusiveFilter.PackagePaths.Num() > 0)
1001   Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Difference(CompiledExclusiveFilter.PackagePaths)
1002   Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1004     Возвращает false
1006   Вызывает CompiledExclusiveFilter.PackagePaths.Reset()
1008 Если (CompiledInclusiveFilter.SoftObjectPaths.Num() > 0 && CompiledExclusiveFilter.SoftObjectPaths.Num() > 0)
1010   Записывает в CompiledInclusiveFilter.SoftObjectPaths значение CompiledInclusiveFilter.SoftObjectPaths.Difference(CompiledExclusiveFilter.SoftObjectPaths)
1011   Если (CompiledInclusiveFilter.SoftObjectPaths.Num() == 0)
1013     Возвращает false
1015   Вызывает CompiledExclusiveFilter.SoftObjectPaths.Reset()
1017 Если (CompiledInclusiveFilter.ClassPaths.Num() > 0 && CompiledExclusiveFilter.ClassPaths.Num() > 0)
1019   Записывает в CompiledInclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths.Difference(CompiledExclusiveFilter.ClassPaths)
1020   Если (CompiledInclusiveFilter.ClassPaths.Num() == 0 && !!Params.ConvertToUnsupportedAssetDataFilter)
1022     Возвращает false
1024   Вызывает CompiledExclusiveFilter.ClassPaths.Reset()
1029 Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1033   Возвращает false
1037 Если (Params.bIncludeFolders && InFilter.bRecursivePaths)
1039   Записывает в Params.AssetDataFilter->CachedSubPaths значение CompiledInclusiveFilter.PackagePaths
1040   Перебор — for (const FName InternalPath : Params.InternalPaths)
1042     Вызывает Params.AssetDataFilter->CachedSubPaths.Remove(InternalPath)
1044   Вызывает Params.AssetDataFilter->CachedSubPaths.Sort(FNameLexicalLess())
1048 Записывает в Params.AssetDataFilter->bFilterExcludesAllAssets значение false
1049 Записывает в Params.AssetDataFilter->InclusiveFilter значение MoveTemp(CompiledInclusiveFilter)
1050 Записывает в Params.AssetDataFilter->ExclusiveFilter значение MoveTemp(CompiledExclusiveFilter)
1054 Если (Params.ConvertToUnsupportedAssetDataFilter)
1056   Если (Params.UnsupportedClassFilter)
1058     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
1060       Если (ClassPermissionList->HasFiltering())
1065         Объявляет — TSet<FTopLevelAssetPath> InclusiveClassPath = MoveTemp(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths);
1066         Объявляет — TSet<FTopLevelAssetPath> ExclusiveClassPath = MoveTemp(Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.ClassPaths);
1069         Объявляет — TSet<FTopLevelAssetPath> AssetDataInclusiveClassPath = MoveTemp(Params.AssetDataFilter->InclusiveFilter.ClassPaths);
1070         Объявляет — TSet<FTopLevelAssetPath> AssetDataExclusiveClassPath = MoveTemp(Params.AssetDataFilter->ExclusiveFilter.ClassPaths);
1072         Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter значение Params.AssetDataFilter->InclusiveFilter
1073         Записывает в Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter значение Params.AssetDataFilter->ExclusiveFilter
1076         Записывает в Params.AssetDataFilter->InclusiveFilter.ClassPaths значение MoveTemp(AssetDataInclusiveClassPath)
1077         Записывает в Params.AssetDataFilter->ExclusiveFilter.ClassPaths значение MoveTemp(AssetDataExclusiveClassPath)
1079         Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение MoveTemp(InclusiveClassPath)
1080         Записывает в Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.ClassPaths значение MoveTemp(ExclusiveClassPath)
1083         Объявляет — FPathPermissionList* FolderPermissionList = Params.UnsupportedClassFilter->FolderPermissionList.Get();
1087         Объявляет — FARCompiledFilter CompiledShowInclusiveFilter;
1090         Если (FolderPermissionList && FolderPermissionList->HasFiltering())
1092           Объявляет — FARFilter ShowInclusiveFilter;
1094           Записывает в ShowInclusiveFilter.bRecursivePaths значение true
1096           Объявляет — TArray<FString> AllowList = ClassPermissionList->GetAllowListEntries();
1097           Вызывает ShowInclusiveFilter.PackagePaths.Reserve(AllowList.Num())
1098           Перебор — for (const FString& Path : AllowList)
1100             Вызывает ShowInclusiveFilter.PackagePaths.Emplace(Path)
1103           Вызывает Params.AssetRegistry->CompileFilter(ShowInclusiveFilter, CompiledShowInclusiveFilter)
1106         Если (CompiledShowInclusiveFilter.IsEmpty())
1108           Если (Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.IsEmpty())
1110             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths
1112           Иначе
1114             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.Intersect(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths)
1117         Иначе
1119           Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledShowInclusiveFilter.PackagePaths.Intersect(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths)
1121           Если (Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.IsEmpty())
1123             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение MoveTemp(CompiledInclusiveFilter.PackagePaths)
1125           Иначе
1127             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.Intersect(CompiledInclusiveFilter.PackagePaths)
1134         Объявляет — FARCompiledFilter CompiledShowExclusiveFilter;
1137         Если (FolderPermissionList && FolderPermissionList->HasFiltering())
1139           Объявляет — FARFilter ShowExclusiveFilter;
1141           Записывает в ShowExclusiveFilter.bRecursivePaths значение true
1143           Объявляет — TArray<FString> DenyList = ClassPermissionList->GetDenyListEntries();
1144           Вызывает ShowExclusiveFilter.PackagePaths.Reserve(DenyList.Num())
1145           Перебор — for (const FString& Path : DenyList)
1147             Вызывает ShowExclusiveFilter.PackagePaths.Add(FName(Path))
1150           Вызывает Params.AssetRegistry->CompileFilter(ShowExclusiveFilter, CompiledShowExclusiveFilter)
1153         Вызывает CompiledShowExclusiveFilter.PackagePaths.Append(Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.PackagePaths)
1155         Если (Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths.IsEmpty())
1157           Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths значение MoveTemp(CompiledShowExclusiveFilter.PackagePaths)
1159         Иначе
1161           Вызывает Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths.Append(MoveTemp(CompiledShowExclusiveFilter.PackagePaths))
1167         Если (ClassPermissionList->HasAllowListEntries())
1169           Объявляет — FARCompiledFilter CompiledConvertIfFailInclusiveFilter;
1170           Объявляет — FARFilter ConvertIfFailInclusiveFilter;
1173           Объявляет — TArray<FString> AllowList = ClassPermissionList->GetAllowListEntries();
1174           Вызывает ConvertIfFailInclusiveFilter.ClassPaths.Reserve(AllowList.Num())
1175           Перебор — for (const FString& Path : AllowList)
1177             Вызывает ConvertIfFailInclusiveFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1180           Вызывает Params.AssetRegistry->CompileFilter(ConvertIfFailInclusiveFilter, CompiledConvertIfFailInclusiveFilter)
1183           Если (Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths.Num() > 0)
1187             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths значение Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths.Intersect(CompiledConvertIfFailInclusiveFilter.ClassPaths)
1189           Иначе
1192             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths значение MoveTemp(CompiledConvertIfFailInclusiveFilter.ClassPaths)
1197         Если (ClassPermissionList->HasDenyListEntries())
1199           Объявляет — FARCompiledFilter CompiledConvertIfFailExclusiveFilter;
1200           Объявляет — FARFilter ConvertIfFailExclusiveFilter;
1203           Объявляет — TArray<FString> DenyList = ClassPermissionList->GetDenyListEntries();
1204           Вызывает ConvertIfFailExclusiveFilter.ClassPaths.Reserve(DenyList.Num())
1205           Перебор — for (const FString& Path : DenyList)
1207             Вызывает ConvertIfFailExclusiveFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1211           Вызывает Params.AssetRegistry->CompileFilter(ConvertIfFailExclusiveFilter, CompiledConvertIfFailExclusiveFilter)
1213           Вызывает Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter.ClassPaths.Append(MoveTemp(CompiledConvertIfFailExclusiveFilter.ClassPaths))
1220 Возвращает true
```

<a id="sym-166554"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d10f02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 600 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d10f02(FName InPath, TFunctionRef<bool(FName)> Callback, bool bIsRecursive)
```

Лямбда AST · строки 600–607

```
599 Захват лямбды — [&Params]
601 Вызывает Params.AssetRegistry->EnumerateSubPaths(InPath , [&Callback](FName ChildPath) { return Callback(ChildPath); } , bIsRecursive)
```

<a id="sym-166555"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d10f02::__anon070563d11002

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 603 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d10f02::__anon070563d11002(FName ChildPath)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [&Callback]
604 Возвращает Callback(ChildPath)
```

<a id="sym-166556"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 634 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11102(FName ChildPath)
```

Лямбда AST · строки 634–637

```
633 Захват лямбды — [&InclusiveFilter]
635 Вызывает InclusiveFilter.PackagePaths.Add(ChildPath)
636 Возвращает true
```

<a id="sym-166557"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 722 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202(FName ChildPath, int32 CurrentDepth)
```

Лямбда AST · строки 722–753

```
721 Захват лямбды — [&InFilter, &CompiledInternalPathFilter, &TestAndGatherChildPaths, &EnumeratePackagePaths, &PathBufferStr, MaxDepthPathTestNeeded]
723 Вызывает PathBufferStr.Reset()
724 Вызывает ChildPath.AppendString(PathBufferStr)
725 Если (ContentBrowserDataUtils::PathPassesAttributeFilter(PathBufferStr, CurrentDepth, InFilter.ItemAttributeFilter))
727   Вызывает CompiledInternalPathFilter.PackagePaths.Add(ChildPath)
728   Операция — ++CurrentDepth
730   Если (CurrentDepth < MaxDepthPathTestNeeded)
732     Объявляет — constexpr bool bIsRecursive = false;
733     Вызывает EnumeratePackagePaths(ChildPath , [&TestAndGatherChildPaths, CurrentDepth](FName ChildPath) { TestAndGatherChildPaths(ChildPath, CurrentDepth); return true; } , bIsRecursive)
741   Иначе
743     Объявляет — constexpr bool bIsRecursive = true;
744     Вызывает EnumeratePackagePaths(ChildPath , [&CompiledInternalPathFilter](FName ChildPath) { CompiledInternalPathFilter.PackagePaths.Add(ChildPath); return true; } , bIsRecursive)
```

<a id="sym-166558"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202::__anon070563d11302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 735 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202::__anon070563d11302(FName ChildPath)
```

Лямбда AST · строки 735–738

```
734 Захват лямбды — [&TestAndGatherChildPaths, CurrentDepth]
736 Вызывает TestAndGatherChildPaths(ChildPath, CurrentDepth)
737 Возвращает true
```

<a id="sym-166559"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202::__anon070563d11402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 746 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11202::__anon070563d11402(FName ChildPath)
```

Лямбда AST · строки 746–749

```
745 Захват лямбды — [&CompiledInternalPathFilter]
747 Вызывает CompiledInternalPathFilter.PackagePaths.Add(ChildPath)
748 Возвращает true
```

<a id="sym-166560"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 774 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11502(FName ChildPath)
```

Лямбда AST · строки 774–777

```
773 Захват лямбды — [&TestAndGatherChildPaths, CurrentDepth]
775 Вызывает TestAndGatherChildPaths(ChildPath, CurrentDepth)
776 Возвращает true
```

<a id="sym-166561"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 785 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11602(FName ChildPath)
```

Лямбда AST · строки 785–788

```
784 Захват лямбды — [&CompiledInternalPathFilter]
786 Вызывает CompiledInternalPathFilter.PackagePaths.Add(ChildPath)
787 Возвращает true
```

<a id="sym-166562"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 847 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11702(FName ChildPath)
```

Лямбда AST · строки 847–850

```
846 Захват лямбды — [&CompiledPathFilterAllowList]
848 Вызывает CompiledPathFilterAllowList.PackagePaths.Add(ChildPath)
849 Возвращает true
```

<a id="sym-166563"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 928 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11802(FName ChildPath)
```

Лямбда AST · строки 928–931

```
927 Захват лямбды — [&ExclusiveFilter]
929 Вызывает ExclusiveFilter.PackagePaths.Add(ChildPath)
930 Возвращает true
```

<a id="sym-166564"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11902

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 962 · function

```
UContentBrowserAssetDataSource::CreateAssetFilter::__anon070563d11902(FName ChildPath)
```

Лямбда AST · строки 962–965

```
961 Захват лямбды — [&CompiledExclusiveFilter]
963 Вызывает CompiledExclusiveFilter.PackagePaths.Add(ChildPath)
964 Возвращает true
```

<a id="sym-166565"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1224 · function

```
bool UContentBrowserAssetDataSource::CreateAssetFilter(FAssetFilterInputParams & Params,FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FCompileARFilterFunc CreateCompiledFilter)
```

AST с фрагментами · строки 1224–1757

```
1226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::LegacyCreateAssetFilter)
1229 Если (!Params.bIncludeFiles)
1231   Возвращает false
1235 Если (Params.ClassPermissionList && Params.ClassPermissionList->IsDenyListAll() && !Params.UnsupportedClassFilter)
1237   Возвращает false
1241 Если (Params.PathPermissionList && !InFilter.bRecursivePaths)
1243   Цикл — for (auto It = Params.InternalPaths.CreateIterator(); It; ++It)
1245     Если (!Params.PathPermissionList->PassesStartsWithFilter(*It))
1247       Вызывает It.RemoveCurrent()
1251   Если (Params.InternalPaths.Num() == 0)
1253     Возвращает false
1258 Объявляет — FARCompiledFilter CompiledInclusiveFilter;
1262 Объявляет — FARFilter InclusiveFilter;
1263 Если (Params.ObjectFilter)
1265   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InclusiveFilter.ObjectPaths.Append(Params.ObjectFilter->ObjectNamesToInclude);
1267   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InclusiveFilter.TagsAndValues.Append(Params.ObjectFilter->TagsAndValuesToInclude);
1269   Обновляет InclusiveFilter.bIncludeOnlyOnDiskAssets операцией |= с Params.ObjectFilter->bOnDiskObjectsOnly
1271 Если (Params.PackageFilter)
1273   Вызывает InclusiveFilter.PackageNames.Append(Params.PackageFilter->PackageNamesToInclude)
1274   Вызывает InclusiveFilter.PackagePaths.Append(Params.PackageFilter->PackagePathsToInclude)
1275   Обновляет InclusiveFilter.bRecursivePaths операцией |= с Params.PackageFilter->bRecursivePackagePathsToInclude
1277 Если (Params.ClassFilter)
1279   Вызывает InclusiveFilter.ClassPaths.Append(Params.ClassFilter->ClassNamesToInclude)
1280   Обновляет InclusiveFilter.bRecursiveClasses операцией |= с Params.ClassFilter->bRecursiveClassNamesToInclude
1282 Если (Params.CollectionFilter)
1284   Объявляет — TArray<FSoftObjectPath> ObjectPathsForCollections;
1285   Если (GetObjectPathsForCollections(Params.CollectionFilter->Collections, Params.CollectionFilter->bIncludeChildCollections, nullptr, ObjectPathsForCollections) && ObjectPathsForCollections.Num() == 0)
1289     Возвращает false
1291   Вызывает InclusiveFilter.SoftObjectPaths.Append(MoveTemp(ObjectPathsForCollections))
1294 Ветка препроцессора — #if DO_ENSURE
1296   Объявляет — static const FName RootPath = "/";
1298   Перебор — for (const FName ItPath : Params.InternalPaths)
1300     Вызывает ensure(ItPath == RootPath || !FStringView(FNameBuilder(ItPath)).EndsWith(TEXT('/')))
1303   Перебор — for (const FName ItPath : InclusiveFilter.PackagePaths)
1305     Вызывает ensure(ItPath == RootPath || !FStringView(FNameBuilder(ItPath)).EndsWith(TEXT('/')))
1309 Вызывает CreateCompiledFilter(InclusiveFilter, CompiledInclusiveFilter)
1314 Если (Params.ConvertToUnsupportedAssetDataFilter)
1316   Если (Params.UnsupportedClassFilter)
1318     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
1320       Если (ClassPermissionList->HasFiltering())
1322         Если (Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.IsEmpty())
1324           Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths
1326         Иначе
1328           Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths.Intersect(CompiledInclusiveFilter.ClassPaths)
1338 Объявляет — FARCompiledFilter CompiledInternalPathFilter;
1340 Объявляет — FARFilter InternalPathFilter;
1341 Перебор — for (const FName InternalPath : Params.InternalPaths)
1343   Вызывает InternalPathFilter.PackagePaths.Add(InternalPath)
1345 Записывает в InternalPathFilter.bRecursivePaths значение InFilter.bRecursivePaths
1346 Вызывает CreateCompiledFilter(InternalPathFilter, CompiledInternalPathFilter)
1349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::CreateAssetFilter::RemovePaths)
1352 Цикл — for (auto It = CompiledInternalPathFilter.PackagePaths.CreateIterator(); It; ++It)
1354   Объявляет — FNameBuilder PathStr(*It);
1355   Объявляет — FStringView Path(PathStr);
1356   Если (!ContentBrowserDataUtils::PathPassesAttributeFilter(Path, 0, InFilter.ItemAttributeFilter))
1358     Вызывает It.RemoveCurrent()
1364 Если (CompiledInclusiveFilter.PackagePaths.Num() > 0)
1368   Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Intersect(CompiledInternalPathFilter.PackagePaths)
1369   Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1371     Возвращает false
1374 Иначе
1377   Записывает в CompiledInclusiveFilter.PackagePaths значение MoveTemp(CompiledInternalPathFilter.PackagePaths)
1382 Если (Params.ConvertToUnsupportedAssetDataFilter)
1384   Если (Params.UnsupportedClassFilter)
1386     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
1388       Если (ClassPermissionList->HasFiltering())
1390         Вызывает Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths.Append(CompiledInclusiveFilter.ClassPaths)
1397 Если (Params.PathPermissionList && Params.PathPermissionList->HasAllowListEntries())
1399   Объявляет — FARCompiledFilter CompiledPathFilterAllowList;
1401   Объявляет — FARFilter AllowListPathFilter;
1402   Объявляет — TArray<FString> AllowList = Params.PathPermissionList->GetAllowListEntries();
1403   Вызывает AllowListPathFilter.PackagePaths.Reserve(AllowList.Num())
1404   Перебор — for (const FString& Path : AllowList)
1406     Вызывает AllowListPathFilter.PackagePaths.Emplace(Path)
1408   Записывает в AllowListPathFilter.bRecursivePaths значение true
1409   Вызывает CreateCompiledFilter(AllowListPathFilter, CompiledPathFilterAllowList)
1412   Если (CompiledInclusiveFilter.PackagePaths.Num() > 0)
1416     Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Intersect(CompiledPathFilterAllowList.PackagePaths)
1417     Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1419       Возвращает false
1422   Иначе
1425     Записывает в CompiledInclusiveFilter.PackagePaths значение MoveTemp(CompiledPathFilterAllowList.PackagePaths)
1430 Если (Params.ClassPermissionList && Params.ClassPermissionList->HasAllowListEntries())
1432   Объявляет — FARCompiledFilter CompiledClassFilterAllowList;
1434   Объявляет — FARFilter AllowListClassFilter;
1435   Объявляет — TArray<FString> AllowList = Params.ClassPermissionList->GetAllowListEntries();
1436   Перебор — for (const FString& Path : AllowList)
1438     Вызывает AllowListClassFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1440   Вызывает Params.AssetRegistry->CompileFilter(AllowListClassFilter, CompiledClassFilterAllowList)
1443   Если (CompiledInclusiveFilter.ClassPaths.Num() > 0)
1447     Записывает в CompiledInclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths.Intersect(CompiledClassFilterAllowList.ClassPaths)
1448     Если (CompiledInclusiveFilter.ClassPaths.Num() == 0 && !Params.ConvertToUnsupportedAssetDataFilter)
1450       Возвращает false
1453   Иначе
1456     Записывает в CompiledInclusiveFilter.ClassPaths значение MoveTemp(CompiledClassFilterAllowList.ClassPaths)
1462 Объявляет — FARCompiledFilter CompiledExclusiveFilter;
1466 Объявляет — FARFilter ExclusiveFilter;
1467 Если (Params.ObjectFilter)
1469   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExclusiveFilter.ObjectPaths.Append(Params.ObjectFilter->ObjectNamesToExclude);
1471   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ExclusiveFilter.TagsAndValues.Append(Params.ObjectFilter->TagsAndValuesToExclude);
1473   Обновляет ExclusiveFilter.bIncludeOnlyOnDiskAssets операцией |= с Params.ObjectFilter->bOnDiskObjectsOnly
1475 Если (Params.PackageFilter)
1477   Вызывает ExclusiveFilter.PackageNames.Append(Params.PackageFilter->PackageNamesToExclude)
1478   Вызывает ExclusiveFilter.PackagePaths.Append(Params.PackageFilter->PackagePathsToExclude)
1479   Обновляет ExclusiveFilter.bRecursivePaths операцией |= с Params.PackageFilter->bRecursivePackagePathsToExclude
1481 Если (Params.ClassFilter)
1483   Вызывает ExclusiveFilter.ClassPaths.Append(Params.ClassFilter->ClassNamesToExclude)
1484   Обновляет ExclusiveFilter.bRecursiveClasses операцией |= с Params.ClassFilter->bRecursiveClassNamesToExclude
1486 Вызывает CreateCompiledFilter(ExclusiveFilter, CompiledExclusiveFilter)
1490 Если (Params.PathPermissionList && Params.PathPermissionList->HasDenyListEntries())
1492   Объявляет — FARCompiledFilter CompiledClassFilter;
1494   Объявляет — FARFilter ClassFilter;
1495   Перебор — for (const FString& Path : Params.PathPermissionList->GetDenyListEntries())
1497     Вызывает ClassFilter.PackagePaths.Add(FName(Path))
1499   Записывает в ClassFilter.bRecursivePaths значение true
1500   Вызывает CreateCompiledFilter(ClassFilter, CompiledClassFilter)
1503   Вызывает CompiledExclusiveFilter.PackagePaths.Append(CompiledClassFilter.PackagePaths)
1507 Если (Params.ClassPermissionList && Params.ClassPermissionList->HasDenyListEntries())
1509   Объявляет — FARCompiledFilter CompiledClassFilter;
1511   Объявляет — FARFilter ClassFilter;
1512   Перебор — for (const FString& Path : Params.ClassPermissionList->GetDenyListEntries())
1514     Вызывает ClassFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1516   Вызывает Params.AssetRegistry->CompileFilter(ClassFilter, CompiledClassFilter)
1519   Вызывает CompiledExclusiveFilter.ClassPaths.Append(CompiledClassFilter.ClassPaths)
1526 Если (CompiledInclusiveFilter.PackageNames.Num() > 0 && CompiledExclusiveFilter.PackageNames.Num() > 0)
1528   Записывает в CompiledInclusiveFilter.PackageNames значение CompiledInclusiveFilter.PackageNames.Difference(CompiledExclusiveFilter.PackageNames)
1529   Если (CompiledInclusiveFilter.PackageNames.Num() == 0)
1531     Возвращает false
1533   Вызывает CompiledExclusiveFilter.PackageNames.Reset()
1535 Если (CompiledInclusiveFilter.PackagePaths.Num() > 0 && CompiledExclusiveFilter.PackagePaths.Num() > 0)
1537   Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledInclusiveFilter.PackagePaths.Difference(CompiledExclusiveFilter.PackagePaths)
1538   Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1540     Возвращает false
1542   Вызывает CompiledExclusiveFilter.PackagePaths.Reset()
1544 Если (CompiledInclusiveFilter.SoftObjectPaths.Num() > 0 && CompiledExclusiveFilter.SoftObjectPaths.Num() > 0)
1546   Записывает в CompiledInclusiveFilter.SoftObjectPaths значение CompiledInclusiveFilter.SoftObjectPaths.Difference(CompiledExclusiveFilter.SoftObjectPaths)
1547   Если (CompiledInclusiveFilter.SoftObjectPaths.Num() == 0)
1549     Возвращает false
1551   Вызывает CompiledExclusiveFilter.SoftObjectPaths.Reset()
1553 Если (CompiledInclusiveFilter.ClassPaths.Num() > 0 && CompiledExclusiveFilter.ClassPaths.Num() > 0)
1555   Записывает в CompiledInclusiveFilter.ClassPaths значение CompiledInclusiveFilter.ClassPaths.Difference(CompiledExclusiveFilter.ClassPaths)
1556   Если (CompiledInclusiveFilter.ClassPaths.Num() == 0 && !!Params.ConvertToUnsupportedAssetDataFilter)
1558     Возвращает false
1560   Вызывает CompiledExclusiveFilter.ClassPaths.Reset()
1565 Если (CompiledInclusiveFilter.PackagePaths.Num() == 0)
1569   Возвращает false
1573 Если (Params.bIncludeFolders && InFilter.bRecursivePaths)
1575   Записывает в Params.AssetDataFilter->CachedSubPaths значение CompiledInclusiveFilter.PackagePaths
1576   Перебор — for (const FName InternalPath : Params.InternalPaths)
1578     Вызывает Params.AssetDataFilter->CachedSubPaths.Remove(InternalPath)
1580   Вызывает Params.AssetDataFilter->CachedSubPaths.Sort(FNameLexicalLess())
1584 Записывает в Params.AssetDataFilter->bFilterExcludesAllAssets значение false
1585 Записывает в Params.AssetDataFilter->InclusiveFilter значение MoveTemp(CompiledInclusiveFilter)
1586 Записывает в Params.AssetDataFilter->ExclusiveFilter значение MoveTemp(CompiledExclusiveFilter)
1590 Если (Params.ConvertToUnsupportedAssetDataFilter)
1592   Если (Params.UnsupportedClassFilter)
1594     Если (const FPathPermissionList* ClassPermissionList = Params.UnsupportedClassFilter->ClassPermissionList.Get())
1596       Если (ClassPermissionList->HasFiltering())
1601         Объявляет — TSet<FTopLevelAssetPath> InclusiveClassPath = MoveTemp(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths);
1602         Объявляет — TSet<FTopLevelAssetPath> ExclusiveClassPath = MoveTemp(Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.ClassPaths);
1605         Объявляет — TSet<FTopLevelAssetPath> AssetDataInclusiveClassPath = MoveTemp(Params.AssetDataFilter->InclusiveFilter.ClassPaths);
1606         Объявляет — TSet<FTopLevelAssetPath> AssetDataExclusiveClassPath = MoveTemp(Params.AssetDataFilter->ExclusiveFilter.ClassPaths);
1608         Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter значение Params.AssetDataFilter->InclusiveFilter
1609         Записывает в Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter значение Params.AssetDataFilter->ExclusiveFilter
1612         Записывает в Params.AssetDataFilter->InclusiveFilter.ClassPaths значение MoveTemp(AssetDataInclusiveClassPath)
1613         Записывает в Params.AssetDataFilter->ExclusiveFilter.ClassPaths значение MoveTemp(AssetDataExclusiveClassPath)
1615         Записывает в Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.ClassPaths значение MoveTemp(InclusiveClassPath)
1616         Записывает в Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.ClassPaths значение MoveTemp(ExclusiveClassPath)
1619         Объявляет — FPathPermissionList* FolderPermissionList = Params.UnsupportedClassFilter->FolderPermissionList.Get();
1623         Объявляет — FARCompiledFilter CompiledShowInclusiveFilter;
1626         Если (FolderPermissionList && FolderPermissionList->HasFiltering())
1628           Объявляет — FARFilter ShowInclusiveFilter;
1630           Записывает в ShowInclusiveFilter.bRecursivePaths значение true
1632           Объявляет — TArray<FString> AllowList = ClassPermissionList->GetAllowListEntries();
1633           Вызывает ShowInclusiveFilter.PackagePaths.Reserve(AllowList.Num())
1634           Перебор — for (const FString& Path : AllowList)
1636             Вызывает ShowInclusiveFilter.PackagePaths.Emplace(Path)
1639           Вызывает Params.AssetRegistry->CompileFilter(ShowInclusiveFilter, CompiledShowInclusiveFilter)
1642         Если (CompiledShowInclusiveFilter.IsEmpty())
1644           Если (Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.IsEmpty())
1646             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths
1648           Иначе
1650             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.Intersect(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths)
1653         Иначе
1655           Записывает в CompiledInclusiveFilter.PackagePaths значение CompiledShowInclusiveFilter.PackagePaths.Intersect(Params.ConvertToUnsupportedAssetDataFilter->InclusiveFilter.PackagePaths)
1657           Если (Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.IsEmpty())
1659             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение MoveTemp(CompiledInclusiveFilter.PackagePaths)
1661           Иначе
1663             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths значение Params.ConvertToUnsupportedAssetDataFilter->ShowInclusiveFilter.PackagePaths.Intersect(CompiledInclusiveFilter.PackagePaths)
1670         Объявляет — FARCompiledFilter CompiledShowExclusiveFilter;
1673         Если (FolderPermissionList && FolderPermissionList->HasFiltering())
1675           Объявляет — FARFilter ShowExclusiveFilter;
1677           Записывает в ShowExclusiveFilter.bRecursivePaths значение true
1679           Объявляет — TArray<FString> DenyList = ClassPermissionList->GetDenyListEntries();
1680           Вызывает ShowExclusiveFilter.PackagePaths.Reserve(DenyList.Num())
1681           Перебор — for (const FString& Path : DenyList)
1683             Вызывает ShowExclusiveFilter.PackagePaths.Add(FName(Path))
1686           Вызывает Params.AssetRegistry->CompileFilter(ShowExclusiveFilter, CompiledShowExclusiveFilter)
1689         Вызывает CompiledShowExclusiveFilter.PackagePaths.Append(Params.ConvertToUnsupportedAssetDataFilter->ExclusiveFilter.PackagePaths)
1691         Если (Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths.IsEmpty())
1693           Записывает в Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths значение MoveTemp(CompiledShowExclusiveFilter.PackagePaths)
1695         Иначе
1697           Вызывает Params.ConvertToUnsupportedAssetDataFilter->ShowExclusiveFilter.PackagePaths.Append(MoveTemp(CompiledShowExclusiveFilter.PackagePaths))
1703         Если (ClassPermissionList->HasAllowListEntries())
1705           Объявляет — FARCompiledFilter CompiledConvertIfFailInclusiveFilter;
1706           Объявляет — FARFilter ConvertIfFailInclusiveFilter;
1709           Объявляет — TArray<FString> AllowList = ClassPermissionList->GetAllowListEntries();
1710           Вызывает ConvertIfFailInclusiveFilter.ClassPaths.Reserve(AllowList.Num())
1711           Перебор — for (const FString& Path : AllowList)
1713             Вызывает ConvertIfFailInclusiveFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1716           Вызывает Params.AssetRegistry->CompileFilter(ConvertIfFailInclusiveFilter, CompiledConvertIfFailInclusiveFilter)
1719           Если (Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths.Num() > 0)
1723             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths значение Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths.Intersect(CompiledConvertIfFailInclusiveFilter.ClassPaths)
1725           Иначе
1728             Записывает в Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter.ClassPaths значение MoveTemp(CompiledConvertIfFailInclusiveFilter.ClassPaths)
1733         Если (ClassPermissionList->HasDenyListEntries())
1735           Объявляет — FARCompiledFilter CompiledConvertIfFailExclusiveFilter;
1736           Объявляет — FARFilter ConvertIfFailExclusiveFilter;
1739           Объявляет — TArray<FString> DenyList = ClassPermissionList->GetDenyListEntries();
1740           Вызывает ConvertIfFailExclusiveFilter.ClassPaths.Reserve(DenyList.Num())
1741           Перебор — for (const FString& Path : DenyList)
1743             Вызывает ConvertIfFailExclusiveFilter.ClassPaths.Add(FTopLevelAssetPath(Path))
1747           Вызывает Params.AssetRegistry->CompileFilter(ConvertIfFailExclusiveFilter, CompiledConvertIfFailExclusiveFilter)
1749           Вызывает Params.ConvertToUnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter.ClassPaths.Append(MoveTemp(CompiledConvertIfFailExclusiveFilter.ClassPaths))
1756 Возвращает true
```

<a id="sym-166566"></a>

## UContentBrowserAssetDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1760 · function

```
void UContentBrowserAssetDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

AST с фрагментами · строки 1760–1803

```
1762 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::CompileFilter)
1764 Объявляет — FAssetFilterInputParams Params;
1765 Если (PopulateAssetFilterInputParams(Params, this, AssetRegistry, InFilter, OutCompiledFilter, CollectionManager, &FilterCache))
1767   Объявляет — const bool bCreatedPathFilter = CreatePathFilter(Params, InPath, InFilter, OutCompiledFilter, [this](FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive) { AssetRegistry->EnumerateSubPaths(Path, Callback, bRecursive); });
1772   Если (bCreatedPathFilter)
1774     Объявляет — const bool bWasTemporaryCachingModeEnabled = AssetRegistry->GetTemporaryCachingMode();
1775     Вызывает AssetRegistry->SetTemporaryCachingMode(true)
1776     Операция — ON_SCOPE_EXIT { AssetRegistry->SetTemporaryCachingMode(bWasTemporaryCachingModeEnabled); }
1781     Объявляет — const bool bCreatedAssetFilter = CreateAssetFilter(Params, InPath, InFilter, OutCompiledFilter);
1783     Если (bCreatedAssetFilter)
1786       Если (const FContentBrowserDataLegacyFilter* LegacyFilter = InFilter.ExtraFilters.FindFilter<FContentBrowserDataLegacyFilter>())
1788         Если (LegacyFilter->OnGetCustomSourceAssets.IsBound())
1790           Объявляет — FARFilter CustomSourceAssetsFilter;
1791           Записывает в CustomSourceAssetsFilter.PackageNames значение Params.AssetDataFilter->InclusiveFilter.PackageNames.Array()
1792           Записывает в CustomSourceAssetsFilter.PackagePaths значение Params.AssetDataFilter->InclusiveFilter.PackagePaths.Array()
1793           Записывает в CustomSourceAssetsFilter.ClassPaths значение Params.AssetDataFilter->InclusiveFilter.ClassPaths.Array()
1794           Записывает в CustomSourceAssetsFilter.TagsAndValues значение Params.AssetDataFilter->InclusiveFilter.TagsAndValues
1795           Записывает в CustomSourceAssetsFilter.bIncludeOnlyOnDiskAssets значение Params.AssetDataFilter->InclusiveFilter.bIncludeOnlyOnDiskAssets
1797           Вызывает LegacyFilter->OnGetCustomSourceAssets.Execute(CustomSourceAssetsFilter, Params.AssetDataFilter->CustomSourceAssets)
```

<a id="sym-166567"></a>

## UContentBrowserAssetDataSource::CompileFilter::__anon070563d11a02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1768 · function

```
UContentBrowserAssetDataSource::CompileFilter::__anon070563d11a02(FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive)
```

Лямбда AST · строки 1768–1770

```
1767 Захват лямбды — [this]
1769 Вызывает AssetRegistry->EnumerateSubPaths(Path, Callback, bRecursive)
```

<a id="sym-166568"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1812 · prototype

```
ENUM_CLASS_FLAGS(EFolderFilterState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-166569"></a>

## PathPassesCompiledDataFilterRecursive

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1820 · function

```
bool PathPassesCompiledDataFilterRecursive(const FContentBrowserCompiledAssetDataFilter & InFilter,const FName InInternalPath,EFolderFilterState & InOutFilterState)
```

AST · строки 1820–1904

```
1824 Если (InFilter.ExcludedPackagePaths.Contains(InInternalPath))
1826   Возвращает false
1829 Объявляет — FNameBuilder PathStr(InInternalPath);
1830 Объявляет — FStringView Path(PathStr);
1831 Если (!ContentBrowserDataUtils::PathPassesAttributeFilter(Path, 0, InFilter.ItemAttributeFilter))
1833   Возвращает false
1836 Объявляет — auto UpdateFilterState = [&InOutFilterState](EPathPermissionPrefixResult Result, EFolderFilterState Flag) -> bool { switch (Result) { case EPathPermissionPrefixResult::Fail: case EPathPermissionPrefixResult::FailRecursive: return false; case EPathPermissionPrefixResult::PassRecursive: InOutFilterState |= Flag; return true; case EPathPermissionPrefixResult::Pass: default: return true; } };
1851 Если (!EnumHasAnyFlags(InOutFilterState, EFolderFilterState::SkipPathInclude))
1853   Если (InFilter.bRecursivePackagePathsToInclude)
1855     Объявляет — EPathPermissionPrefixResult IncludeResult = InFilter.PackagePathsToInclude.PassesStartsWithFilterRecursive(Path);
1857     Если (!UpdateFilterState(IncludeResult, EFolderFilterState::SkipPathInclude))
1859       Возвращает false
1862   Иначе
1864     Если (!InFilter.PackagePathsToInclude.PassesFilter(Path))
1866       Возвращает false
1872 Если (!EnumHasAnyFlags(InOutFilterState, EFolderFilterState::SkipPathExclude))
1874   Если (InFilter.bRecursivePackagePathsToExclude)
1876     Объявляет — EPathPermissionPrefixResult ExcludeResult = InFilter.PackagePathsToExclude.PassesStartsWithFilterRecursive(Path);
1878     Если (!UpdateFilterState(ExcludeResult, EFolderFilterState::SkipPathExclude))
1880       Возвращает false
1883   Иначе
1885     Если (!InFilter.PackagePathsToExclude.PassesFilter(Path))
1887       Возвращает false
1893 Если (!EnumHasAnyFlags(InOutFilterState, EFolderFilterState::SkipPermissionList))
1895   Объявляет — EPathPermissionPrefixResult PermissionResult = InFilter.PathPermissionList.PassesStartsWithFilterRecursive(Path, /*bAllowParentPaths*/ true);
1897   Если (!UpdateFilterState(PermissionResult, EFolderFilterState::SkipPermissionList))
1899     Возвращает false
1903 Возвращает true
```

<a id="sym-166570"></a>

## PathPassesCompiledDataFilterRecursive::__anon070563d11b02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1836 · function

```
bool PathPassesCompiledDataFilterRecursive::__anon070563d11b02(EPathPermissionPrefixResult Result, EFolderFilterState Flag)
```

Лямбда AST · строки 1836–1849

```
1836 Захват лямбды — [&InOutFilterState]
1837 Выбор ветви — switch (Result)
1839   Ветка EPathPermissionPrefixResult::Fail
1840   Ветка EPathPermissionPrefixResult::FailRecursive
1841     Возвращает false
1842   Ветка EPathPermissionPrefixResult::PassRecursive
1843     Обновляет InOutFilterState операцией |= с Flag
1844     Возвращает true
1845   Ветка EPathPermissionPrefixResult::Pass
1846   Ветка default
1847     Возвращает true
```

<a id="sym-166571"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1906 · function

```
void UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter(UContentBrowserDataSource * DataSource,const FContentBrowserCompiledAssetDataFilter * AssetDataFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink,FSubPathEnumerationFunc SubPathEnumeration,FCreateFolderItemFunc CreateFolderItem)
```

AST · строки 1906–2021

```
1910 Если (AssetDataFilter->bRunFolderQueryOnDemand)
1912   Объявляет — auto HandleInternalPath = [&DataSource, &InSink, &AssetDataFilter, &SubPathEnumeration, &CreateFolderItem]( const FName InInternalPath) { TArray<TPair<FName, EFolderFilterState>, TInlineAllocator<16>> PathsToScan; PathsToScan.Add({ InInternalPath, EFolderFilterState::None }); while (PathsToScan.Num() > 0) { TPair<FName, EFolderFilterState> PathToScan = PathsToScan.Pop(EAllowShrinking::No); EFolderFilterState ParentFilterState = PathToScan.Value; SubPathEnumeration( PathToScan.Key, [&DataSource, &InSink, &AssetDataFilter, &PathsToScan, &CreateFolderItem, ParentFilterState]( FName SubPath) -> bool { EFolderFilterState FilterState = ParentFilterState; if (PathPassesCompiledDataFilterRecursive(*AssetDataFilter, SubPath, FilterState)) { if (!InSink.ProduceItem(CreateFolderItem(SubPath))) { return false; } PathsToScan.Add({ SubPath, FilterState }); } return true; }, false); } };
1940   Объявляет — const FName StartingVirtualPath = *AssetDataFilter->VirtualPathToScanOnDemand;
1941   Объявляет — bool bStartingPathIsFullyVirtual = false;
1942   Вызывает DataSource->GetRootPathVirtualTree().PathExists(StartingVirtualPath, bStartingPathIsFullyVirtual)
1944   Если (bStartingPathIsFullyVirtual)
1946     Объявляет — IAssetRegistry::FPauseBackgroundProcessingScope PauseBackgroundProcessingScope;
1949     Объявляет — TSet<FName> VirtualPathsPassedFilter;
1950     Вызывает VirtualPathsPassedFilter.Reserve(DataSource->GetRootPathVirtualTree().NumPaths())
1951     Вызывает DataSource->GetRootPathVirtualTree().EnumerateSubPaths(StartingVirtualPath, [&DataSource, &AssetDataFilter, &VirtualPathsPassedFilter](FName VirtualSubPath, FName InternalPath) { if (!InternalPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*AssetDataFilter, InternalPath)) { // Propagate result to parents for (FName It = VirtualSubPath; !It.IsNone(); It = DataSource->GetRootPathVirtualTree().GetParentPath(It)) { bool bIsAlreadySet = false; VirtualPathsPassedFilter.Add(It, &bIsAlreadySet); if (bIsAlreadySet) { break; } } } return true; }, true)
1970     Объявляет — TArray<FName, TInlineAllocator<16>> PathsToScan;
1971     Вызывает PathsToScan.Add(StartingVirtualPath)
1972     Цикл с условием — while (PathsToScan.Num() > 0)
1974       Объявляет — const FName PathToScan = PathsToScan.Pop(EAllowShrinking::No);
1975       Вызывает DataSource->GetRootPathVirtualTree().EnumerateSubPaths(PathToScan, [&DataSource, &InSink, &AssetDataFilter, &VirtualPathsPassedFilter, &PathsToScan, &HandleInternalPath, &CreateFolderItem](FName VirtualSubPath, FName InternalPath) { if (VirtualPathsPassedFilter.Contains(VirtualSubPath)) { if (!InternalPath.IsNone()) { if (!InSink.ProduceItem(CreateFolderItem(InternalPath))) { return false; } HandleInternalPath(InternalPath); } else { if (!InSink.ProduceItem(DataSource->CreateVirtualFolderItem(VirtualSubPath))) { return false; } } PathsToScan.Add(VirtualSubPath); } return true; }, false)
2002   Иначе
2004     Объявляет — FName InternalPath;
2005     Если (DataSource->TryConvertVirtualPathToInternal(StartingVirtualPath, InternalPath))
2007       Вызывает HandleInternalPath(InternalPath)
2011 Иначе
2013   Перебор — for (const FName& SubPath : AssetDataFilter->CachedSubPaths)
2015     Если (!InSink.ProduceItem(CreateFolderItem(SubPath)))
2017       Завершает вызов без значения
```

<a id="sym-166572"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11c02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1913 · function

```
UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11c02( const FName InInternalPath)
```

Лямбда AST · строки 1913–1938

```
1912 Захват лямбды — [&DataSource, &InSink, &AssetDataFilter, &SubPathEnumeration, &CreateFolderItem]
1914 Объявляет — TArray<TPair<FName, EFolderFilterState>, TInlineAllocator<16>> PathsToScan;
1915 Вызывает PathsToScan.Add({ InInternalPath, EFolderFilterState::None })
1916 Цикл с условием — while (PathsToScan.Num() > 0)
1918   Объявляет — TPair<FName, EFolderFilterState> PathToScan = PathsToScan.Pop(EAllowShrinking::No);
1919   Объявляет — EFolderFilterState ParentFilterState = PathToScan.Value;
1920   Вызывает SubPathEnumeration( PathToScan.Key, [&DataSource, &InSink, &AssetDataFilter, &PathsToScan, &CreateFolderItem, ParentFilterState]( FName SubPath) -> bool { EFolderFilterState FilterState = ParentFilterState; if (PathPassesCompiledDataFilterRecursive(*AssetDataFilter, SubPath, FilterState)) { if (!InSink.ProduceItem(CreateFolderItem(SubPath))) { return false; } PathsToScan.Add({ SubPath, FilterState }); } return true; }, false)
```

<a id="sym-166573"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11c02::__anon070563d11d02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1923 · function

```
bool UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11c02::__anon070563d11d02( FName SubPath)
```

Лямбда AST · строки 1923–1935

```
1922 Захват лямбды — [&DataSource, &InSink, &AssetDataFilter, &PathsToScan, &CreateFolderItem, ParentFilterState]
1924 Объявляет — EFolderFilterState FilterState = ParentFilterState;
1925 Если (PathPassesCompiledDataFilterRecursive(*AssetDataFilter, SubPath, FilterState))
1927   Если (!InSink.ProduceItem(CreateFolderItem(SubPath)))
1929     Возвращает false
1932   Вызывает PathsToScan.Add({ SubPath, FilterState })
1934 Возвращает true
```

<a id="sym-166574"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11e02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1952 · function

```
UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11e02(FName VirtualSubPath, FName InternalPath)
```

Лямбда AST · строки 1952–1967

```
1951 Захват лямбды — [&DataSource, &AssetDataFilter, &VirtualPathsPassedFilter]
1953 Если (!InternalPath.IsNone() && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(*AssetDataFilter, InternalPath))
1956   Цикл — for (FName It = VirtualSubPath; !It.IsNone(); It = DataSource->GetRootPathVirtualTree().GetParentPath(It))
1958     Объявляет — bool bIsAlreadySet = false;
1959     Вызывает VirtualPathsPassedFilter.Add(It, &bIsAlreadySet)
1960     Если (bIsAlreadySet)
1962       Выходит из ближайшего цикла или switch — break;
1966 Возвращает true
```

<a id="sym-166575"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11f02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 1976 · function

```
UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter::__anon070563d11f02(FName VirtualSubPath, FName InternalPath)
```

Лямбда AST · строки 1976–1999

```
1975 Захват лямбды — [&DataSource, &InSink, &AssetDataFilter, &VirtualPathsPassedFilter, &PathsToScan, &HandleInternalPath, &CreateFolderItem]
1977 Если (VirtualPathsPassedFilter.Contains(VirtualSubPath))
1979   Если (!InternalPath.IsNone())
1981     Если (!InSink.ProduceItem(CreateFolderItem(InternalPath)))
1983       Возвращает false
1986     Вызывает HandleInternalPath(InternalPath)
1988   Иначе
1990     Если (!InSink.ProduceItem(DataSource->CreateVirtualFolderItem(VirtualSubPath)))
1992       Возвращает false
1996   Вызывает PathsToScan.Add(VirtualSubPath)
1998 Возвращает true
```

<a id="sym-166576"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2023 · function

```
void UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 2023–2026

```
2025 Вызывает EnumerateItemsMatchingFilter(InFilter, TGetOrEnumerateSink<FContentBrowserItemData>(MoveTemp(InCallback)))
```

<a id="sym-166577"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2029 · function

```
void UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

AST · строки 2029–2227

```
2031 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
2032 Если (!FilterList)
2034   Завершает вызов без значения
2037 Объявляет — const FContentBrowserCompiledAssetDataFilter* AssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledAssetDataFilter>();
2038 Если (!AssetDataFilter)
2040   Завершает вызов без значения
2043 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
2045   Объявляет — auto EnumerateSubPaths = [this](FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive) { AssetRegistry->EnumerateSubPaths(Path, Callback, bRecursive); };
2049   Объявляет — auto CreateFolderItem = [this](FName Path) -> FContentBrowserItemData { return CreateAssetFolderItem(Path); };
2053   Вызывает EnumerateFoldersMatchingFilter(this, AssetDataFilter, InSink, EnumerateSubPaths, CreateFolderItem)
2056 Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !AssetDataFilter->bFilterExcludesAllAssets)
2058   Перебор — for (const FAssetData& CustomSourceAsset : AssetDataFilter->CustomSourceAssets)
2060     Если (!InSink.ProduceItem(CreateAssetFileItem(CustomSourceAsset)))
2062       Завершает вызов без значения
2066   Если (const FContentBrowserCompiledUnsupportedAssetDataFilter* UnsupportedAssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledUnsupportedAssetDataFilter>())
2068     Объявляет — const TSharedPtr<FPathPermissionList>& ShowPrivateContentPermissionList = IContentBrowserSingleton::Get().GetShowPrivateContentPermissionList();
2069     Объявляет — const TSharedPtr<FPathPermissionList>& ShowEpicInternalContentPermissionList = IContentBrowserSingleton::Get().GetShowEpicInternalContentPermissionList();
2072     Вызывает AssetRegistry->EnumerateAssets(UnsupportedAssetDataFilter->InclusiveFilter, [this, &InSink, &AssetDataFilter, UnsupportedAssetDataFilter, &ShowPrivateContentPermissionList, &ShowEpicInternalContentPermissionList](const FAssetData& AssetData) { if (ContentBrowserAssetData::IsPrimaryAsset(AssetData) && AssetData.GetOptionalOuterPathName().IsNone()) { const bool bPassesExclusiveFilter = UnsupportedAssetDataFilter->ExclusiveFilter.IsEmpty() || !AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ExclusiveFilter); if (bPassesExclusiveFilter) { // Exclude private assets that do not pass ShowPrivateContentPermissionList if (AssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::Private) { if (!ShowPrivateContentPermissionList->PassesStartsWithFilter(FNameBuilder(AssetData.PackageName))) { return true; } } // Exclude Epic internal assets that do not pass ShowEpicInternalContentPermissionList or ShowPrivateContentPermissionList if (AssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::EpicInternal) { FNameBuilder PackageNameBuilder(AssetData.PackageName); if (!(ShowEpicInternalContentPermissionList->PassesStartsWithFilter(PackageNameBuilder) || ShowPrivateContentPermissionList->PassesStartsWithFilter(PackageNameBuilder))) { return true; } } // Should this asset be presented as unsupported if (!(AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter) && (UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter))) // Do we fail the supported filter? && (AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowInclusiveFilter) && (UnsupportedAssetDataFilter->ShowExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowExclusiveFilter)))) // Do we pass the show filter for the unsupported asset? { return InSink.ProduceItem(CreateUnsupportedAssetFileItem(AssetData)); } // Normal item test it against the class filter if ((AssetDataFilter->InclusiveFilter.ClassPaths.IsEmpty() || AssetDataFilter->InclusiveFilter.ClassPaths.Contains(AssetData.AssetClassPath)) && !AssetDataFilter->ExclusiveFilter.ClassPaths.Contains(AssetData.AssetClassPath)) { return InSink.ProduceItem(CreateAssetFileItem(AssetData)); } } } return true; })
2114     Завершает вызов без значения
2117   Объявляет — auto ProduceAssets = [&AssetDataFilter, &InSink, this](TArray<FAssetData>& Assets, const TSet<FName>& IgnorePackageNames) { InSink.ReserveMore(Assets.Num()); FAssetPropertyTagCache& TagCache = FAssetPropertyTagCache::Get(); for (const FAssetData& AssetData : Assets) { TagCache.TryCacheClass(AssetData.AssetClassPath); } for (FAssetData& AssetData : Assets) { if (IgnorePackageNames.Contains(AssetData.PackageName)) { AssetData = FAssetData{}; } } if (!AssetDataFilter->ExclusiveFilter.IsEmpty()) { for (FAssetData& AssetData : Assets) { if (AssetRegistry->IsAssetIncludedByFilter(AssetData, AssetDataFilter->ExclusiveFilter)) { AssetData = FAssetData{}; } } } // For batches above some arbitrary threshold, run conversion in parallel if (AssetDataSource::bAllowInternalParallelism && Assets.Num() > 1024 * 16) { TArray<FContentBrowserItemData> Converted; Converted.Reserve(Assets.Num()); Converted.AddUninitialized(Assets.Num()); ParallelFor(TEXT("ConvertAssetsToContentBrowserItems"), Assets.Num(), 1024 * 16, [&Assets, &Converted, this](int32 Index) { if (Assets[Index].IsValid() && ContentBrowserAssetData::IsPrimaryAsset(Assets[Index])) { new (&Converted[Index]) FContentBrowserItemData(CreateAssetFileItem(MoveTemp(Assets[Index]))); } else { new (&Converted[Index]) FContentBrowserItemData(); } }); for (FContentBrowserItemData& Item : Converted) { if (Item.IsValid()) { InSink.ProduceItem(MoveTemp(Item)); } } } else { for (FAssetData& AssetData : Assets) { if (AssetData.IsValid() && ContentBrowserAssetData::IsPrimaryAsset(AssetData)) { InSink.ProduceItem(CreateAssetFileItem(MoveTemp(AssetData))); } } } };
2181   Объявляет — UE::Tasks::TTask<TArray<FAssetData>> DiskTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [AssetRegistry=AssetRegistry, &AssetDataFilter]() { TArray<FAssetData> Assets; FARCompiledFilter OnDiskFilter = AssetDataFilter->InclusiveFilter; OnDiskFilter.bIncludeOnlyOnDiskAssets = true; AssetRegistry->GetAssets(OnDiskFilter, Assets); return MoveTemp(Assets); });
2189   Объявляет — TSet<FName> IgnorePackages;
2190   Если (AssetDataFilter->InclusiveFilter.PackageNames.Num() != 0 || !AssetDataSource::bOptimizeEnumerateInMemoryAssets)
2192     Объявляет — TArray<FAssetData> InMemoryAssets;
2193     Вызывает AssetRegistry->GetInMemoryAssets(AssetDataFilter->InclusiveFilter, InMemoryAssets)
2194     Вызывает ProduceAssets(InMemoryAssets, IgnorePackages)
2195     Вызывает Algo::Transform(InMemoryAssets, IgnorePackages, [](const FAssetData& AssetData) { return AssetData.PackageName; })
2197   Иначе
2199     Объявляет — TArray<FAssetData> InMemoryAssets;
2200     Объявляет — FARCompiledFilter InMemoryFilter = AssetDataFilter->InclusiveFilter;
2201     Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&InMemoryFilter](UObject* Object) { UPackage* Package = CastChecked<UPackage>(Object); if (Package->HasAnyFlags(RF_ClassDefaultObject)) { return; } if (Package->IsDirty() || Package->HasAnyPackageFlags(PKG_NewlyCreated)) { InMemoryFilter.PackageNames.Add(Package->GetFName()); } })
2214     Если (InMemoryFilter.PackageNames.Num() > 0)
2216       Вызывает AssetRegistry->GetInMemoryAssets(InMemoryFilter, InMemoryAssets)
2218       Вызывает ProduceAssets(InMemoryAssets, IgnorePackages)
2219       Вызывает Algo::Transform(InMemoryAssets, IgnorePackages, [](const FAssetData& AssetData) { return AssetData.PackageName; })
2223   Вызывает DiskTask.Wait()
2224   Объявляет — TArray<FAssetData> DiskAssets = MoveTemp(DiskTask.GetResult());
2225   Вызывает ProduceAssets(DiskAssets, IgnorePackages)
```

<a id="sym-166578"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12002

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2046 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12002(FName Path, TFunctionRef<bool(FName)> Callback, bool bRecursive)
```

Лямбда AST · строки 2046–2048

```
2045 Захват лямбды — [this]
2047 Вызывает AssetRegistry->EnumerateSubPaths(Path, Callback, bRecursive)
```

<a id="sym-166579"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2050 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12102(FName Path)
```

Лямбда AST · строки 2050–2052

```
2049 Захват лямбды — [this]
2051 Возвращает CreateAssetFolderItem(Path)
```

<a id="sym-166580"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2073 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12202(const FAssetData& AssetData)
```

Лямбда AST · строки 2073–2113

```
2072 Захват лямбды — [this, &InSink, &AssetDataFilter, UnsupportedAssetDataFilter, &ShowPrivateContentPermissionList, &ShowEpicInternalContentPermissionList]
2074 Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData) && AssetData.GetOptionalOuterPathName().IsNone())
2076   Объявляет — const bool bPassesExclusiveFilter = UnsupportedAssetDataFilter->ExclusiveFilter.IsEmpty() || !AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ExclusiveFilter);
2077   Если (bPassesExclusiveFilter)
2080     Если (AssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::Private)
2082       Если (!ShowPrivateContentPermissionList->PassesStartsWithFilter(FNameBuilder(AssetData.PackageName)))
2084         Возвращает true
2089     Если (AssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::EpicInternal)
2091       Объявляет — FNameBuilder PackageNameBuilder(AssetData.PackageName);
2092       Если (!(ShowEpicInternalContentPermissionList->PassesStartsWithFilter(PackageNameBuilder) || ShowPrivateContentPermissionList->PassesStartsWithFilter(PackageNameBuilder)))
2094         Возвращает true
2099     Если (!(AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter) && (UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter))) // Do we fail the supported filter? && (AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowInclusiveFilter) && (UnsupportedAssetDataFilter->ShowExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowExclusiveFilter))))
2102       Возвращает InSink.ProduceItem(CreateUnsupportedAssetFileItem(AssetData))
2106     Если ((AssetDataFilter->InclusiveFilter.ClassPaths.IsEmpty() || AssetDataFilter->InclusiveFilter.ClassPaths.Contains(AssetData.AssetClassPath)) && !AssetDataFilter->ExclusiveFilter.ClassPaths.Contains(AssetData.AssetClassPath))
2108       Возвращает InSink.ProduceItem(CreateAssetFileItem(AssetData))
2112 Возвращает true
```

<a id="sym-166581"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2117 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12302(TArray<FAssetData>& Assets, const TSet<FName>& IgnorePackageNames)
```

Лямбда AST · строки 2117–2179

```
2117 Захват лямбды — [&AssetDataFilter, &InSink, this]
2118 Вызывает InSink.ReserveMore(Assets.Num())
2120 Объявляет — FAssetPropertyTagCache& TagCache = FAssetPropertyTagCache::Get();
2121 Перебор — for (const FAssetData& AssetData : Assets)
2123   Вызывает TagCache.TryCacheClass(AssetData.AssetClassPath)
2126 Перебор — for (FAssetData& AssetData : Assets)
2128   Если (IgnorePackageNames.Contains(AssetData.PackageName))
2130     Записывает в AssetData значение FAssetData{}
2134 Если (!AssetDataFilter->ExclusiveFilter.IsEmpty())
2136   Перебор — for (FAssetData& AssetData : Assets)
2138     Если (AssetRegistry->IsAssetIncludedByFilter(AssetData, AssetDataFilter->ExclusiveFilter))
2140       Записывает в AssetData значение FAssetData{}
2146 Если (AssetDataSource::bAllowInternalParallelism && Assets.Num() > 1024 * 16)
2148   Объявляет — TArray<FContentBrowserItemData> Converted;
2149   Вызывает Converted.Reserve(Assets.Num())
2150   Вызывает Converted.AddUninitialized(Assets.Num())
2151   Вызывает ParallelFor(TEXT("ConvertAssetsToContentBrowserItems"), Assets.Num(), 1024 * 16, [&Assets, &Converted, this](int32 Index) { if (Assets[Index].IsValid() && ContentBrowserAssetData::IsPrimaryAsset(Assets[Index])) { new (&Converted[Index]) FContentBrowserItemData(CreateAssetFileItem(MoveTemp(Assets[Index]))); } else { new (&Converted[Index]) FContentBrowserItemData(); } })
2161   Перебор — for (FContentBrowserItemData& Item : Converted)
2163     Если (Item.IsValid())
2165       Вызывает InSink.ProduceItem(MoveTemp(Item))
2169 Иначе
2171   Перебор — for (FAssetData& AssetData : Assets)
2173     Если (AssetData.IsValid() && ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2175       Вызывает InSink.ProduceItem(CreateAssetFileItem(MoveTemp(AssetData)))
```

<a id="sym-166582"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12302::__anon070563d12402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2151 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12302::__anon070563d12402(int32 Index)
```

Лямбда AST · строки 2151–2160

```
2151 Захват лямбды — [&Assets, &Converted, this]
2152 Если (Assets[Index].IsValid() && ContentBrowserAssetData::IsPrimaryAsset(Assets[Index]))
2154   Операция — new (&Converted[Index]) FContentBrowserItemData(CreateAssetFileItem(MoveTemp(Assets[Index])))
2156 Иначе
2158   Операция — new (&Converted[Index]) FContentBrowserItemData()
```

<a id="sym-166583"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2181 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12502()
```

Лямбда AST · строки 2181–2187

```
2181 Захват лямбды — [AssetRegistry=AssetRegistry, &AssetDataFilter]
2182 Объявляет — TArray<FAssetData> Assets;
2183 Объявляет — FARCompiledFilter OnDiskFilter = AssetDataFilter->InclusiveFilter;
2184 Записывает в OnDiskFilter.bIncludeOnlyOnDiskAssets значение true
2185 Вызывает AssetRegistry->GetAssets(OnDiskFilter, Assets)
2186 Возвращает MoveTemp(Assets)
```

<a id="sym-166584"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2195 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12602(const FAssetData& AssetData)
```

Лямбда AST · строки 2195–2195

```
2195 Захват лямбды — []
2195 Возвращает AssetData.PackageName
```

<a id="sym-166585"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2202 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12702(UObject* Object)
```

Лямбда AST · строки 2202–2213

```
2201 Захват лямбды — [&InMemoryFilter]
2203 Объявляет — UPackage* Package = CastChecked<UPackage>(Object);
2204 Если (Package->HasAnyFlags(RF_ClassDefaultObject))
2206   Завершает вызов без значения
2209 Если (Package->IsDirty() || Package->HasAnyPackageFlags(PKG_NewlyCreated))
2211   Вызывает InMemoryFilter.PackageNames.Add(Package->GetFName())
```

<a id="sym-166586"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2219 · function

```
UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter::__anon070563d12802(const FAssetData& AssetData)
```

Лямбда AST · строки 2219–2219

```
2219 Захват лямбды — []
2219 Возвращает AssetData.PackageName
```

<a id="sym-166587"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2229 · function

```
void UContentBrowserAssetDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST с фрагментами · строки 2229–2260

```
2231 Объявляет — FName InternalPath;
2232 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
2234   Завершает вызов без значения
2237 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
2239   Если (AssetRegistry->PathExists(InternalPath))
2241     Вызывает InCallback(CreateAssetFolderItem(InternalPath))
2245 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
2247   Объявляет — FARFilter ARFilter;
2248   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ARFilter.ObjectPaths.Add(InternalPath);
2250   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AssetRegistry->EnumerateAssets(ARFilter, [this, &InCallback](const FAssetData& AssetData) { if (ContentBrowserAssetData::IsPrimaryAsset(AssetData)) { return InCallback(CreateAssetFileItem(AssetData)); } return true; });
```

<a id="sym-166588"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPath::__anon070563d12902

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2252 · function

```
UContentBrowserAssetDataSource::EnumerateItemsAtPath::__anon070563d12902(const FAssetData& AssetData)
```

Лямбда AST · строки 2252–2258

```
2251 Захват лямбды — [this, &InCallback]
2253 Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2255   Возвращает InCallback(CreateAssetFileItem(AssetData))
2257 Возвращает true
```

<a id="sym-166589"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2262 · function

```
bool UContentBrowserAssetDataSource::EnumerateItemsAtPaths(const TArrayView<FContentBrowserItemPath> InPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 2262–2312

```
2264 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
2266   Перебор — for (const FContentBrowserItemPath& InPath : InPaths)
2268     Если (InPath.HasInternalPath())
2270       Если (AssetRegistry->PathExists(InPath.GetInternalPathName()))
2272         Если (!InCallback(CreateAssetFolderItem(InPath.GetInternalPathName())))
2274           Возвращает false
2281 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !InPaths.IsEmpty())
2283   Объявляет — FARFilter ARFilter;
2286   Записывает в ARFilter.bIncludeOnlyOnDiskAssets значение true
2288   Перебор — for (const FContentBrowserItemPath& InPath : InPaths)
2290     Если (InPath.HasInternalPath())
2292       Вызывает ARFilter.PackageNames.Add(InPath.GetInternalPathName())
2296   Объявляет — auto FileFoundCallback = [this, &InCallback](const FAssetData& AssetData) { if (ContentBrowserAssetData::IsPrimaryAsset(AssetData)) { return InCallback(CreateAssetFileItem(AssetData)); } return true; };
2305   Если (!AssetRegistry->EnumerateAssets(ARFilter, FileFoundCallback))
2307     Возвращает false
2311 Возвращает true
```

<a id="sym-166590"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPaths::__anon070563d12a02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2297 · function

```
UContentBrowserAssetDataSource::EnumerateItemsAtPaths::__anon070563d12a02(const FAssetData& AssetData)
```

Лямбда AST · строки 2297–2303

```
2296 Захват лямбды — [this, &InCallback]
2298 Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2300   Возвращает InCallback(CreateAssetFileItem(AssetData))
2302 Возвращает true
```

<a id="sym-166591"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2314 · function

```
void UContentBrowserAssetDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

AST · строки 2314–2391

```
2316 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
2319   Если (ensure(AssetRegistry))
2321     Объявляет — FStringView Path = InPath;
2324     Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(Path))
2326       Вызывает Path.LeftChopInline(1)
2329     Объявляет — FName InternalFolderPath(Path, FNAME_Find);
2330     Если (!InternalFolderPath.IsNone() && AssetRegistry->PathExists(InternalFolderPath))
2332       Вызывает InCallback(CreateAssetFolderItem(InternalFolderPath))
2337 Если (EnumHasAnyFlags(InItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles))
2340   Если (ensure(AssetRegistry))
2342     Объявляет — FSoftObjectPath ObjectPath(FPackageName::ExportTextPathToObjectPath(InPath));
2343     Если (ObjectPath.IsValid())
2345       Объявляет — FAssetData AssetData = AssetRegistry->GetAssetByObjectPath(ObjectPath);
2346       Если (AssetData.IsValid())
2348         Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2350           Вызывает InCallback(CreateAssetFileItem(AssetData))
2353         Завершает вызов без значения
2359   Если (ensure(AssetRegistry))
2361     Объявляет — FName PackageName;
2362     Если (FPackageName::IsValidLongPackageName(InPath))
2364       Записывает в PackageName значение FName(InPath, FNAME_Find)
2366     Иначе
2368       Объявляет — FNameBuilder PackageNameBuilder;
2369       Если (FPackageName::TryConvertFilenameToLongPackageName(InPath, PackageNameBuilder))
2371         Записывает в PackageName значение FName(PackageNameBuilder, FNAME_Find)
2375     Если (!PackageName.IsNone())
2377       Объявляет — TArray<FAssetData> Assets;
2378       Если (AssetRegistry->GetAssetsByPackageName(PackageName, Assets))
2380         Перебор — for (const FAssetData& AssetData : Assets)
2382           Если (ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2384             Вызывает InCallback(CreateAssetFileItem(AssetData))
```

<a id="sym-166592"></a>

## UContentBrowserAssetDataSource::IsDiscoveringItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2393 · function

```
bool UContentBrowserAssetDataSource::IsDiscoveringItems(FText * OutStatus)
```

AST · строки 2393–2402

```
2395 Если (AssetRegistry->IsLoadingAssets())
2397   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutStatus, DiscoveryStatusText)
2398   Возвращает true
2401 Возвращает false
```

<a id="sym-166593"></a>

## UContentBrowserAssetDataSource::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2404 · function

```
bool UContentBrowserAssetDataSource::PrioritizeSearchPath(const FName InPath)
```

AST · строки 2404–2414

```
2406 Объявляет — FName InternalPath;
2407 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
2409   Возвращает false
2412 Вызывает AssetRegistry->PrioritizeSearchPath(InternalPath.ToString() / FString())
2413 Возвращает true
```

<a id="sym-166594"></a>

## UContentBrowserAssetDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2416 · function

```
bool UContentBrowserAssetDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter)
```

AST · строки 2416–2488

```
2418 Объявляет — const TSharedPtr<FPathPermissionList>& ShowPrivateContentPermissionList = IContentBrowserSingleton::Get().GetShowPrivateContentPermissionList();
2420 Объявляет — auto IsInternalFolderVisible = [this, &InContentsFilter, &ShowPrivateContentPermissionList](FName InternalFolderPath) { const EContentBrowserFolderAttributes FolderAttributes = GetAssetFolderAttributes(InternalFolderPath); if (EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::AlwaysVisible)) { return true; } // Hide folders that only contain cooked private content if (EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasAssets | EContentBrowserFolderAttributes::HasRedirectors)) { if (!EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasVisiblePublicContent)) { FNameBuilder InternalFolderPathBuilder(InternalFolderPath); if (!ShowPrivateContentPermissionList->PassesStartsWithFilter(InternalFolderPathBuilder)) { return false; } } } if (EnumHasAnyFlags(InContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeAssets) && EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasAssets)) { return true; } if (EnumHasAnyFlags(InContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeRedirectors) && EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasRedirectors)) { return true; } if (InContentsFilter.HideFolderIfEmptyFilter) { FNameBuilder InternalFolderPathBuilder(InternalFolderPath); return !HideFolderIfEmpty(*InContentsFilter.HideFolderIfEmptyFilter, InternalFolderPath, InternalFolderPathBuilder); } return false; };
2458 Объявляет — FName ConvertedPath;
2459 Объявляет — const EContentBrowserPathType ConvertedPathType = TryConvertVirtualPath(InPath, ConvertedPath);
2460 Если (ConvertedPathType == EContentBrowserPathType::Internal)
2462   Если (!IsKnownContentPath(ConvertedPath))
2464     Возвращает false
2466   Возвращает IsInternalFolderVisible(ConvertedPath)
2468 Иначе
2468   Если (ConvertedPathType == EContentBrowserPathType::Virtual)
2470     Объявляет — bool bAnyVisible = false;
2472     Вызывает RootPathVirtualTree.EnumerateSubPaths( ConvertedPath, [this, &bAnyVisible, &IsInternalFolderVisible](FName ChildVirtualPath, FName ChildInternalPath) -> bool { if (!ChildInternalPath.IsNone()) { bAnyVisible = IsInternalFolderVisible(ChildInternalPath); } return !bAnyVisible; }, true)
2482     Возвращает true
2484   Иначе
2486     Возвращает false
```

<a id="sym-166595"></a>

## UContentBrowserAssetDataSource::IsFolderVisible::__anon070563d12b02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2420 · function

```
UContentBrowserAssetDataSource::IsFolderVisible::__anon070563d12b02(FName InternalFolderPath)
```

Лямбда AST · строки 2420–2456

```
2420 Захват лямбды — [this, &InContentsFilter, &ShowPrivateContentPermissionList]
2421 Объявляет — const EContentBrowserFolderAttributes FolderAttributes = GetAssetFolderAttributes(InternalFolderPath);
2422 Если (EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::AlwaysVisible))
2424   Возвращает true
2428 Если (EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasAssets | EContentBrowserFolderAttributes::HasRedirectors))
2430   Если (!EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasVisiblePublicContent))
2432     Объявляет — FNameBuilder InternalFolderPathBuilder(InternalFolderPath);
2433     Если (!ShowPrivateContentPermissionList->PassesStartsWithFilter(InternalFolderPathBuilder))
2435       Возвращает false
2440 Если (EnumHasAnyFlags(InContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeAssets) && EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasAssets))
2443   Возвращает true
2445 Если (EnumHasAnyFlags(InContentsFilter.ItemCategoryFilter, EContentBrowserItemCategoryFilter::IncludeRedirectors) && EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasRedirectors))
2448   Возвращает true
2450 Если (InContentsFilter.HideFolderIfEmptyFilter)
2452   Объявляет — FNameBuilder InternalFolderPathBuilder(InternalFolderPath);
2453   Возвращает !HideFolderIfEmpty(*InContentsFilter.HideFolderIfEmptyFilter, InternalFolderPath, InternalFolderPathBuilder)
2455 Возвращает false
```

<a id="sym-166596"></a>

## UContentBrowserAssetDataSource::IsFolderVisible::__anon070563d12c02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2474 · function

```
bool UContentBrowserAssetDataSource::IsFolderVisible::__anon070563d12c02(FName ChildVirtualPath, FName ChildInternalPath)
```

Лямбда AST · строки 2474–2480

```
2474 Захват лямбды — [this, &bAnyVisible, &IsInternalFolderVisible]
2475 Если (!ChildInternalPath.IsNone())
2477   Записывает в bAnyVisible значение IsInternalFolderVisible(ChildInternalPath)
2479 Возвращает !bAnyVisible
```

<a id="sym-166597"></a>

## UContentBrowserAssetDataSource::CanCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2490 · function

```
bool UContentBrowserAssetDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

AST · строки 2490–2504

```
2492 Объявляет — FName InternalPath;
2493 Если (!TryConvertVirtualPathToInternal(InPath, InternalPath))
2495   Возвращает false
2498 Если (!IsKnownContentPath(InternalPath))
2500   Возвращает false
2503 Возвращает ContentBrowserAssetData::CanModifyPath(AssetTools, InternalPath, OutErrorMsg)
```

<a id="sym-166598"></a>

## UContentBrowserAssetDataSource::CreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2506 · function

```
bool UContentBrowserAssetDataSource::CreateFolder(const FName InPath,const TSharedPtr<IContentBrowserHideFolderIfEmptyFilter> & HideFolderIfEmptyFilter,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

AST · строки 2506–2542

```
2508 Объявляет — const FString ParentPath = FPackageName::GetLongPackagePath(InPath.ToString());
2509 Объявляет — FName InternalParentPath;
2510 Если (!TryConvertVirtualPathToInternal(*ParentPath, InternalParentPath))
2512   Возвращает false
2515 Объявляет — const FString FolderItemName = FPackageName::GetShortName(InPath);
2516 Объявляет — FString InternalPathString = InternalParentPath.ToString() + TEXT("/") + FolderItemName;
2518 Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Category_Asset | EContentBrowserItemFlags::Temporary_Creation, InPath, *FolderItemName, FText::AsCultureInvariant(FolderItemName), MakeShared<FContentBrowserAssetFolderItemDataPayload>(*InternalPathString), FName(InternalPathString) );
2528 Записывает в OutPendingItem значение FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateLambda([DataSource = TWeakObjectPtr<UContentBrowserAssetDataSource>(this), HideFolderIfEmptyFilter](const FContentBrowserItemData& InItem, const FString& InProposedName, FText* OutErrorMsg) { if (UContentBrowserAssetDataSource* DataSourcePtr = DataSource.Get()) { return DataSourcePtr->CanRenameItem(InItem, &InProposedName, HideFolderIfEmptyFilter.Get(), OutErrorMsg); } return false; }), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject(this, &UContentBrowserAssetDataSource::OnFinalizeCreateFolder) )
2541 Возвращает true
```

<a id="sym-166599"></a>

## UContentBrowserAssetDataSource::CreateFolder::__anon070563d12d02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2531 · function

```
UContentBrowserAssetDataSource::CreateFolder::__anon070563d12d02(const FContentBrowserItemData& InItem, const FString& InProposedName, FText* OutErrorMsg)
```

Лямбда AST · строки 2531–2537

```
2530 Захват лямбды — [DataSource = TWeakObjectPtr<UContentBrowserAssetDataSource>(this), HideFolderIfEmptyFilter]
2532 Если (UContentBrowserAssetDataSource* DataSourcePtr = DataSource.Get())
2534   Возвращает DataSourcePtr->CanRenameItem(InItem, &InProposedName, HideFolderIfEmptyFilter.Get(), OutErrorMsg)
2536 Возвращает false
```

<a id="sym-166600"></a>

## UContentBrowserAssetDataSource::DoesItemPassFolderFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2544 · function

```
bool UContentBrowserAssetDataSource::DoesItemPassFolderFilter(UContentBrowserDataSource * DataSource,const FContentBrowserItemData & InItem,const FContentBrowserCompiledAssetDataFilter & Filter)
```

AST · строки 2544–2599

```
2546 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = ContentBrowserAssetData::GetAssetFolderItemPayload(DataSource, InItem))
2548   Если (Filter.bRunFolderQueryOnDemand)
2550     Объявляет — bool bIsUnderSearchPath = false;
2551     Объявляет — const FString& PathToScan = Filter.VirtualPathToScanOnDemand;
2552     Если (PathToScan == TEXT("/"))
2554       Записывает в bIsUnderSearchPath значение true
2556     Иначе
2558       Объявляет — const FName VirtualPath = InItem.GetVirtualPath();
2559       Объявляет — FNameBuilder VirtualPathBuilder(VirtualPath);
2560       Объявляет — const FStringView VirtualPathView(VirtualPathBuilder);
2561       Если (VirtualPathView.StartsWith(PathToScan))
2563         Если ((VirtualPathView.Len() <= PathToScan.Len()) || (VirtualPathView[PathToScan.Len()] == TEXT('/')))
2565           Записывает в bIsUnderSearchPath значение true
2570     Объявляет — const bool bPassesCompiledFilter = bIsUnderSearchPath && UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(Filter, FolderPayload->GetInternalPath());
2572     Возвращает bIsUnderSearchPath && bPassesCompiledFilter
2574   Иначе
2576     Возвращает Filter.CachedSubPaths.Contains(FolderPayload->GetInternalPath())
2579 Иначе
2581   Объявляет — bool bPasses = false;
2582   Вызывает DataSource->GetRootPathVirtualTree().EnumerateSubPaths(InItem.GetVirtualPath(), [&bPasses, &Filter](FName VirtualSubPath, FName InternalPath) { if (!InternalPath.IsNone()) { if (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(Filter, InternalPath)) { bPasses = true; // Stop enumerate return false; } } return true; }, true)
2597   Возвращает bPasses
```

<a id="sym-166601"></a>

## UContentBrowserAssetDataSource::DoesItemPassFolderFilter::__anon070563d12e02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2583 · function

```
UContentBrowserAssetDataSource::DoesItemPassFolderFilter::__anon070563d12e02(FName VirtualSubPath, FName InternalPath)
```

Лямбда AST · строки 2583–2595

```
2582 Захват лямбды — [&bPasses, &Filter]
2584 Если (!InternalPath.IsNone())
2586   Если (UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(Filter, InternalPath))
2588     Записывает в bPasses значение true
2591     Возвращает false
2594 Возвращает true
```

<a id="sym-166602"></a>

## UContentBrowserAssetDataSource::DoesItemPassFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2601 · function

```
bool UContentBrowserAssetDataSource::DoesItemPassFilter(const FContentBrowserItemData & InItem,const FContentBrowserDataCompiledFilter & InFilter)
```

AST · строки 2601–2658

```
2603 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
2604 Если (!FilterList)
2606   Возвращает false
2609 Объявляет — const FContentBrowserCompiledAssetDataFilter* AssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledAssetDataFilter>();
2610 Если (!AssetDataFilter)
2612   Возвращает false
2615 Выбор ветви — switch (InItem.GetItemType())
2617   Ветка EContentBrowserItemFlags::Type_Folder
2618     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFolders))
2620       Возвращает DoesItemPassFolderFilter(this, InItem, *AssetDataFilter)
2622     Выходит из ближайшего цикла или switch — break;
2624   Ветка EContentBrowserItemFlags::Type_File
2625     Если (EnumHasAnyFlags(InFilter.ItemTypeFilter, EContentBrowserItemTypeFilter::IncludeFiles) && !AssetDataFilter->bFilterExcludesAllAssets)
2627       Объявляет — auto FilterWithAssetData = [this, AssetDataFilter](const FAssetData& InAssetData, const FARCompiledFilter& InclusiveFilter, const FARCompiledFilter& ExclusiveFilter) -> bool { // Must pass Inclusive AND !Exclusive, or be a CustomAsset return (AssetRegistry->IsAssetIncludedByFilter(InAssetData, InclusiveFilter) // InclusiveFilter && (ExclusiveFilter.IsEmpty() || !AssetRegistry->IsAssetIncludedByFilter(InAssetData, ExclusiveFilter))) // ExclusiveFilter || AssetDataFilter->CustomSourceAssets.Contains(InAssetData); // CustomAsset };
2635       Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InItem))
2637         Возвращает FilterWithAssetData(AssetPayload->GetAssetData(), AssetDataFilter->InclusiveFilter, AssetDataFilter->ExclusiveFilter)
2640       Если (TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UnsupportedAssetPayload = GetUnsupportedAssetFileItemPayload(InItem))
2642         Если (const FContentBrowserCompiledUnsupportedAssetDataFilter* UnsupportedAssetFilter = FilterList->FindFilter<FContentBrowserCompiledUnsupportedAssetDataFilter>())
2644           Если (const FAssetData* AssetData = UnsupportedAssetPayload->GetAssetDataIfAvailable())
2646             Возвращает FilterWithAssetData(*AssetData, UnsupportedAssetFilter->InclusiveFilter, UnsupportedAssetFilter->ExclusiveFilter)
2651     Выходит из ближайшего цикла или switch — break;
2653   Ветка default
2654     Выходит из ближайшего цикла или switch — break;
2657 Возвращает false
```

<a id="sym-166603"></a>

## UContentBrowserAssetDataSource::DoesItemPassFilter::__anon070563d12f02

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2628 · function

```
bool UContentBrowserAssetDataSource::DoesItemPassFilter::__anon070563d12f02(const FAssetData& InAssetData, const FARCompiledFilter& InclusiveFilter, const FARCompiledFilter& ExclusiveFilter)
```

Лямбда AST · строки 2628–2633

```
2627 Захват лямбды — [this, AssetDataFilter]
2630 Возвращает (AssetRegistry->IsAssetIncludedByFilter(InAssetData, InclusiveFilter) // InclusiveFilter && (ExclusiveFilter.IsEmpty() || !AssetRegistry->IsAssetIncludedByFilter(InAssetData, ExclusiveFilter))) // ExclusiveFilter || AssetDataFilter->CustomSourceAssets.Contains(InAssetData)
```

<a id="sym-166604"></a>

## UContentBrowserAssetDataSource::ConvertItemForFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2660 · function

```
bool UContentBrowserAssetDataSource::ConvertItemForFilter(FContentBrowserItemData & Item,const FContentBrowserDataCompiledFilter & InFilter)
```

AST · строки 2660–2717

```
2662 Объявляет — const FContentBrowserDataFilterList* FilterList = InFilter.CompiledFilters.Find(this);
2663 Если (!FilterList)
2665   Возвращает false
2668 Объявляет — const FContentBrowserCompiledUnsupportedAssetDataFilter* UnsupportedAssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledUnsupportedAssetDataFilter>();
2669 Если (!UnsupportedAssetDataFilter)
2671   Возвращает false
2674 Если (Item.GetOwnerDataSource() != this)
2676   Возвращает false
2679 Объявляет — const FContentBrowserCompiledAssetDataFilter* AssetDataFilter = FilterList->FindFilter<FContentBrowserCompiledAssetDataFilter>();
2681 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(Item))
2683   Объявляет — const FAssetData& AssetData = AssetPayload->GetAssetData();
2684   Если (AssetData.GetOptionalOuterPathName().IsNone() && ContentBrowserAssetData::IsPrimaryAsset(AssetData))
2686     Если (!AssetDataFilter || !AssetDataFilter->CustomSourceAssets.Contains(AssetData))
2688       Если (!(AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailInclusiveFilter) && (UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ConvertIfFailExclusiveFilter))) // Do we fail the supported filter? && (AssetRegistry->IsAssetIncludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowInclusiveFilter) && (UnsupportedAssetDataFilter->ShowExclusiveFilter.IsEmpty() || AssetRegistry->IsAssetExcludedByFilter(AssetData, UnsupportedAssetDataFilter->ShowExclusiveFilter))))
2691         Объявляет — const EAssetAccessSpecifier AssetAccessSpecifier = AssetData.GetAssetAccessSpecifier();
2692         Если (AssetAccessSpecifier == EAssetAccessSpecifier::Private)
2695           Если (!IContentBrowserSingleton::Get().GetShowPrivateContentPermissionList()->PassesStartsWithFilter(FNameBuilder(AssetData.PackageName)))
2697             Возвращает false
2700         Иначе
2700           Если (AssetAccessSpecifier == EAssetAccessSpecifier::EpicInternal)
2703             Если (!IContentBrowserSingleton::Get().GetShowEpicInternalContentPermissionList()->PassesStartsWithFilter(FNameBuilder(AssetData.PackageName)))
2705               Возвращает false
2709         Записывает в Item значение CreateUnsupportedAssetFileItem(AssetData)
2710         Возвращает true
2716 Возвращает false
```

<a id="sym-166605"></a>

## UContentBrowserAssetDataSource::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2719 · function

```
bool UContentBrowserAssetDataSource::GetItemAttribute(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

Возвращает результат ContentBrowserAssetData::GetItemAttribute с аргументами ContentBrowserModule, this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2719–2722

```
2721 Возвращает ContentBrowserAssetData::GetItemAttribute(ContentBrowserModule, this, InItem, InIncludeMetaData, InAttributeKey, OutAttributeValue)
```

<a id="sym-166606"></a>

## UContentBrowserAssetDataSource::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2724 · function

```
bool UContentBrowserAssetDataSource::GetItemAttributes(const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

Возвращает результат ContentBrowserAssetData::GetItemAttributes с аргументами this, InItem, InIncludeMetaData, OutAttributeValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2724–2727

```
2726 Возвращает ContentBrowserAssetData::GetItemAttributes(this, InItem, InIncludeMetaData, OutAttributeValues)
```

<a id="sym-166607"></a>

## UContentBrowserAssetDataSource::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2729 · function

```
bool UContentBrowserAssetDataSource::GetItemPhysicalPath(const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

Возвращает результат ContentBrowserAssetData::GetItemPhysicalPath с аргументами this, InItem, OutDiskPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2729–2732

```
2731 Возвращает ContentBrowserAssetData::GetItemPhysicalPath(this, InItem, OutDiskPath)
```

<a id="sym-166608"></a>

## UContentBrowserAssetDataSource::GetItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2734 · function

```
bool UContentBrowserAssetDataSource::GetItemAssetAccessSpecifier(const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

Возвращает результат ContentBrowserAssetData::GetAssetAccessSpecifier с аргументами this, InItem, OutAssetAccessSpecifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2734–2737

```
2736 Возвращает ContentBrowserAssetData::GetAssetAccessSpecifier(this, InItem, OutAssetAccessSpecifier)
```

<a id="sym-166609"></a>

## UContentBrowserAssetDataSource::CanModifyItemAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2739 · function

```
bool UContentBrowserAssetDataSource::CanModifyItemAssetAccessSpecifier(const FContentBrowserItemData & InItem)
```

Возвращает результат ContentBrowserAssetData::CanModifyAssetAccessSpecifier с аргументами AssetTools, this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2739–2742

```
2741 Возвращает ContentBrowserAssetData::CanModifyAssetAccessSpecifier(AssetTools, this, InItem)
```

<a id="sym-166610"></a>

## UContentBrowserAssetDataSource::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2744 · function

```
bool UContentBrowserAssetDataSource::IsItemDirty(const FContentBrowserItemData & InItem)
```

Возвращает результат ContentBrowserAssetData::IsItemDirty с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2744–2747

```
2746 Возвращает ContentBrowserAssetData::IsItemDirty(this, InItem)
```

<a id="sym-166611"></a>

## UContentBrowserAssetDataSource::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2749 · function

```
bool UContentBrowserAssetDataSource::CanEditItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanEditItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2749–2752

```
2751 Возвращает ContentBrowserAssetData::CanEditItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166612"></a>

## UContentBrowserAssetDataSource::EditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2754 · function

```
bool UContentBrowserAssetDataSource::EditItem(const FContentBrowserItemData & InItem)
```

AST · строки 2754–2757

```
2756 Возвращает ContentBrowserAssetData::EditItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166613"></a>

## UContentBrowserAssetDataSource::BulkEditItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2759 · function

```
bool UContentBrowserAssetDataSource::BulkEditItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::EditItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2759–2762

```
2761 Возвращает ContentBrowserAssetData::EditItems(AssetTools, this, InItems)
```

<a id="sym-166614"></a>

## UContentBrowserAssetDataSource::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2764 · function

```
bool UContentBrowserAssetDataSource::CanViewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanViewItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2764–2767

```
2766 Возвращает ContentBrowserAssetData::CanViewItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166615"></a>

## UContentBrowserAssetDataSource::ViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2769 · function

```
bool UContentBrowserAssetDataSource::ViewItem(const FContentBrowserItemData & InItem)
```

AST · строки 2769–2772

```
2771 Возвращает ContentBrowserAssetData::ViewItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166616"></a>

## UContentBrowserAssetDataSource::BulkViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2774 · function

```
bool UContentBrowserAssetDataSource::BulkViewItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::ViewItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2774–2777

```
2776 Возвращает ContentBrowserAssetData::ViewItems(AssetTools, this, InItems)
```

<a id="sym-166617"></a>

## UContentBrowserAssetDataSource::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2779 · function

```
bool UContentBrowserAssetDataSource::CanPreviewItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanPreviewItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2779–2782

```
2781 Возвращает ContentBrowserAssetData::CanPreviewItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166618"></a>

## UContentBrowserAssetDataSource::PreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2784 · function

```
bool UContentBrowserAssetDataSource::PreviewItem(const FContentBrowserItemData & InItem)
```

AST · строки 2784–2787

```
2786 Возвращает ContentBrowserAssetData::PreviewItems(AssetTools, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166619"></a>

## UContentBrowserAssetDataSource::BulkPreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2789 · function

```
bool UContentBrowserAssetDataSource::BulkPreviewItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::PreviewItems с аргументами AssetTools, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2789–2792

```
2791 Возвращает ContentBrowserAssetData::PreviewItems(AssetTools, this, InItems)
```

<a id="sym-166620"></a>

## UContentBrowserAssetDataSource::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2794 · function

```
bool UContentBrowserAssetDataSource::CanDuplicateItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanDuplicateItem с аргументами AssetTools, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2794–2797

```
2796 Возвращает ContentBrowserAssetData::CanDuplicateItem(AssetTools, this, InItem, OutErrorMsg)
```

<a id="sym-166621"></a>

## UContentBrowserAssetDataSource::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2799 · function

```
bool UContentBrowserAssetDataSource::DuplicateItem(const FContentBrowserItemData & InItem,FContentBrowserItemDataTemporaryContext & OutPendingItem)
```

AST с фрагментами · строки 2799–2832

```
2801 Объявляет — UObject* SourceAsset = nullptr;
2802 Объявляет — FAssetData NewAssetData;
2803 Если (ContentBrowserAssetData::DuplicateItem(AssetTools, this, InItem, SourceAsset, NewAssetData))
2805   Объявляет — FName VirtualizedPath;
2806   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName InternalPath = NewAssetData.ObjectPath;
2808   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath);
2811   Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset | EContentBrowserItemFlags::Temporary_Duplication, VirtualizedPath, NewAssetData.AssetName, FText::AsCultureInvariant(NewAssetData.AssetName.ToString()), MakeShared<FContentBrowserAssetFileItemDataPayload_Duplication>(MoveTemp(NewAssetData), SourceAsset), { InternalPath });
2821   Записывает в OutPendingItem значение FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnValidateItemName), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnFinalizeDuplicateAsset))
2828   Возвращает true
2831 Возвращает false
```

<a id="sym-166622"></a>

## UContentBrowserAssetDataSource::BulkDuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2834 · function

```
bool UContentBrowserAssetDataSource::BulkDuplicateItems(TArrayView<const FContentBrowserItemData> InItems,TArray<FContentBrowserItemData> & OutNewItems)
```

AST · строки 2834–2848

```
2836 Объявляет — TArray<FAssetData> NewAssets;
2837 Если (ContentBrowserAssetData::DuplicateItems(AssetTools, this, InItems, NewAssets))
2839   Перебор — for (const FAssetData& NewAsset : NewAssets)
2841     Вызывает OutNewItems.Emplace(CreateAssetFileItem(NewAsset))
2844   Возвращает true
2847 Возвращает false
```

<a id="sym-166623"></a>

## UContentBrowserAssetDataSource::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2850 · function

```
bool UContentBrowserAssetDataSource::CanSaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanSaveItem с аргументами AssetTools, this, InItem, InSaveFlags, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2850–2853

```
2852 Возвращает ContentBrowserAssetData::CanSaveItem(AssetTools, this, InItem, InSaveFlags, OutErrorMsg)
```

<a id="sym-166624"></a>

## UContentBrowserAssetDataSource::SaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2855 · function

```
bool UContentBrowserAssetDataSource::SaveItem(const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags)
```

AST · строки 2855–2858

```
2857 Возвращает ContentBrowserAssetData::SaveItems(AssetTools, this, MakeArrayView(&InItem, 1), InSaveFlags)
```

<a id="sym-166625"></a>

## UContentBrowserAssetDataSource::BulkSaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2860 · function

```
bool UContentBrowserAssetDataSource::BulkSaveItems(TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

Возвращает результат ContentBrowserAssetData::SaveItems с аргументами AssetTools, this, InItems, InSaveFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2860–2863

```
2862 Возвращает ContentBrowserAssetData::SaveItems(AssetTools, this, InItems, InSaveFlags)
```

<a id="sym-166626"></a>

## UContentBrowserAssetDataSource::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2865 · function

```
bool UContentBrowserAssetDataSource::CanDeleteItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanDeleteItem с аргументами AssetTools, AssetRegistry, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2865–2868

```
2867 Возвращает ContentBrowserAssetData::CanDeleteItem(AssetTools, AssetRegistry, this, InItem, OutErrorMsg)
```

<a id="sym-166627"></a>

## UContentBrowserAssetDataSource::DeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2870 · function

```
bool UContentBrowserAssetDataSource::DeleteItem(const FContentBrowserItemData & InItem)
```

AST · строки 2870–2873

```
2872 Возвращает ContentBrowserAssetData::DeleteItems(ContentBrowserModule, AssetTools, AssetRegistry, this, MakeArrayView(&InItem, 1))
```

<a id="sym-166628"></a>

## UContentBrowserAssetDataSource::BulkDeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2875 · function

```
bool UContentBrowserAssetDataSource::BulkDeleteItems(TArrayView<const FContentBrowserItemData> InItems)
```

Возвращает результат ContentBrowserAssetData::DeleteItems с аргументами ContentBrowserModule, AssetTools, AssetRegistry, this, InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2875–2878

```
2877 Возвращает ContentBrowserAssetData::DeleteItems(ContentBrowserModule, AssetTools, AssetRegistry, this, InItems)
```

<a id="sym-166629"></a>

## UContentBrowserAssetDataSource::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2880 · function

```
bool UContentBrowserAssetDataSource::CanPrivatizeItem(const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

Возвращает результат ContentBrowserAssetData::CanPrivatizeItem с аргументами AssetTools, AssetRegistry, this, InItem, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2880–2883

```
2882 Возвращает ContentBrowserAssetData::CanPrivatizeItem(AssetTools, AssetRegistry, this, InItem, OutErrorMsg)
```

<a id="sym-166630"></a>

## UContentBrowserAssetDataSource::PrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2885 · function

```
bool UContentBrowserAssetDataSource::PrivatizeItem(const FContentBrowserItemData & InItem,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

AST · строки 2885–2888

```
2887 Возвращает ContentBrowserAssetData::PrivatizeItems(AssetTools, AssetRegistry, this, MakeArrayView(&InItem, 1), InAssetAccessSpecifier)
```

<a id="sym-166631"></a>

## UContentBrowserAssetDataSource::BulkPrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2890 · function

```
bool UContentBrowserAssetDataSource::BulkPrivatizeItems(TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier)
```

Возвращает результат ContentBrowserAssetData::PrivatizeItems с аргументами AssetTools, AssetRegistry, this, InItems, InAssetAccessSpecifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2890–2893

```
2892 Возвращает ContentBrowserAssetData::PrivatizeItems(AssetTools, AssetRegistry, this, InItems, InAssetAccessSpecifier)
```

<a id="sym-166632"></a>

## UContentBrowserAssetDataSource::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2895 · function

```
bool UContentBrowserAssetDataSource::CanRenameItem(const FContentBrowserItemData & InItem,const FString * InNewName,const IContentBrowserHideFolderIfEmptyFilter * HideFolderIfEmptyFilter,FText * OutErrorMsg)
```

AST · строки 2895–2920

```
2897 Объявляет — bool bCheckUniqueName = true;
2899 Если (InNewName != nullptr && HideFolderIfEmptyFilter != nullptr)
2901   Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItem))
2903     Объявляет — FString NewInternalPathString = FPaths::GetPath(FolderPayload->GetInternalPath().ToString()) / *InNewName;
2904     Если (NewInternalPathString.Len() < NAME_SIZE)
2906       Объявляет — FName NewInternalPath(NewInternalPathString);
2908       Объявляет — const EContentBrowserFolderAttributes FolderAttributes = GetAssetFolderAttributes(NewInternalPath);
2909       Если (!EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::AlwaysVisible | EContentBrowserFolderAttributes::HasAssets | EContentBrowserFolderAttributes::HasRedirectors) && HideFolderIfEmpty(*HideFolderIfEmptyFilter, NewInternalPath, NewInternalPathString))
2913         Записывает в bCheckUniqueName значение false
2919 Возвращает ContentBrowserAssetData::CanRenameItem(AssetTools, this, InItem, bCheckUniqueName, InNewName, OutErrorMsg)
```

<a id="sym-166633"></a>

## UContentBrowserAssetDataSource::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2922 · function

```
bool UContentBrowserAssetDataSource::RenameItem(const FContentBrowserItemData & InItem,const FString & InNewName,FContentBrowserItemData & OutNewItem)
```

AST · строки 2922–2957

```
2924 Если (ContentBrowserAssetData::RenameItem(AssetTools, AssetRegistry, this, InItem, InNewName))
2926   Выбор ветви — switch (InItem.GetItemType())
2928     Ветка EContentBrowserItemFlags::Type_Folder
2929       Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItem))
2931         Объявляет — const FString NewFolderPath = FPaths::GetPath(FolderPayload->GetInternalPath().ToString()) / InNewName;
2932         Вызывает AssetViewUtils::OnAlwaysShowPath().Broadcast(NewFolderPath)
2933         Записывает в OutNewItem значение CreateAssetFolderItem(FName(NewFolderPath))
2935       Выходит из ближайшего цикла или switch — break;
2937     Ветка EContentBrowserItemFlags::Type_File
2938       Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InItem))
2942         Если (UObject* Asset = AssetPayload->GetAsset())
2944           Записывает в OutNewItem значение CreateAssetFileItem(FAssetData(Asset))
2947       Выходит из ближайшего цикла или switch — break;
2949     Ветка default
2950       Выходит из ближайшего цикла или switch — break;
2953   Возвращает true
2956 Возвращает false
```

<a id="sym-166634"></a>

## UContentBrowserAssetDataSource::CanCopyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2959 · function

```
bool UContentBrowserAssetDataSource::CanCopyItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

AST · строки 2959–2996

```
2961 Если (!InItem.IsSupported())
2963   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_AssetIsNotSupported", "Asset {0} is not supported and it can't be copied"), InItem.GetDisplayName()))
2964   Возвращает false
2968 Объявляет — FName InternalDestPath;
2969 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
2971   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsUnknown", "Folder '{0}' is outside the mount roots of this data source"), FText::FromName(InDestPath)))
2972   Возвращает false
2976 Если (!IsKnownContentPath(InternalDestPath))
2978   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotContent", "Folder '{0}' is not a known content path"), FText::FromName(InDestPath)))
2979   Возвращает false
2983 Если (!ContentBrowserAssetData::CanModifyPath(AssetTools, InternalDestPath, OutErrorMsg))
2985   Возвращает false
2989 Объявляет — const FName VirtualPath = InItem.GetVirtualPath();
2990 Если (InDestPath == VirtualPath)
2992   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("CopyError_ItemInsideItself", "Can't copy folder inside itself"))
2993   Возвращает false
2995 Возвращает true
```

<a id="sym-166635"></a>

## UContentBrowserAssetDataSource::CopyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 2998 · function

```
bool UContentBrowserAssetDataSource::CopyItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

AST · строки 2998–3018

```
3000 Если (!InItem.IsSupported())
3002   Возвращает false
3006 Объявляет — FName InternalDestPath;
3007 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
3009   Возвращает false
3012 Если (!IsKnownContentPath(InternalDestPath))
3014   Возвращает false
3017 Возвращает ContentBrowserAssetData::CopyItems(AssetTools, this, MakeArrayView(&InItem, 1), InternalDestPath)
```

<a id="sym-166636"></a>

## UContentBrowserAssetDataSource::BulkCopyItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3020 · function

```
bool UContentBrowserAssetDataSource::BulkCopyItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 3020–3034

```
3022 Объявляет — FName InternalDestPath;
3023 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
3025   Возвращает false
3028 Если (!IsKnownContentPath(InternalDestPath))
3030   Возвращает false
3033 Возвращает ContentBrowserAssetData::CopyItems(AssetTools, this, InItems, InternalDestPath)
```

<a id="sym-166637"></a>

## UContentBrowserAssetDataSource::CanMoveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3036 · function

```
bool UContentBrowserAssetDataSource::CanMoveItem(const FContentBrowserItemData & InItem,const FName InDestPath,FText * OutErrorMsg)
```

AST · строки 3036–3089

```
3039 Объявляет — FName InternalDestPath;
3040 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
3042   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsUnknown", "Folder '{0}' is outside the mount roots of this data source"), FText::FromName(InDestPath)))
3043   Возвращает false
3047 Если (!IsKnownContentPath(InternalDestPath))
3049   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, FText::Format(LOCTEXT("Error_FolderIsNotContent", "Folder '{0}' is not a known content path"), FText::FromName(InDestPath)))
3050   Возвращает false
3054 Если (!ContentBrowserAssetData::CanModifyPath(AssetTools, InternalDestPath, OutErrorMsg))
3056   Возвращает false
3060 Если (!ContentBrowserAssetData::CanModifyItem(AssetTools, this, InItem, OutErrorMsg))
3062   Возвращает false
3066 Объявляет — FName VirtualPath = InItem.GetVirtualPath();
3067 Если (InDestPath == VirtualPath)
3069   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("MoveError_ItemInsideItself", "Can't move Item inside itself"))
3070   Возвращает false
3074 Объявляет — FString VirtualPathAsString = VirtualPath.ToString();
3075 Объявляет — int32 LastSlashIndex = INDEX_NONE;
3076 Вызывает VirtualPathAsString.FindLastChar('/', LastSlashIndex)
3077 Если (LastSlashIndex != INDEX_NONE)
3079   Записывает в VirtualPathAsString значение VirtualPathAsString.Left(VirtualPathAsString.Len() - (VirtualPathAsString.Len() - LastSlashIndex))
3082 Если (InDestPath == FName(VirtualPathAsString))
3084   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("MoveError_ItemInsideSamePath", "Can't move Item inside the same location"))
3085   Возвращает false
3088 Возвращает true
```

<a id="sym-166638"></a>

## UContentBrowserAssetDataSource::MoveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3091 · function

```
bool UContentBrowserAssetDataSource::MoveItem(const FContentBrowserItemData & InItem,const FName InDestPath)
```

AST · строки 3091–3105

```
3093 Объявляет — FName InternalDestPath;
3094 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
3096   Возвращает false
3099 Если (!IsKnownContentPath(InternalDestPath))
3101   Возвращает false
3104 Возвращает ContentBrowserAssetData::MoveItems(AssetTools, this, MakeArrayView(&InItem, 1), InternalDestPath)
```

<a id="sym-166639"></a>

## UContentBrowserAssetDataSource::BulkMoveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3107 · function

```
bool UContentBrowserAssetDataSource::BulkMoveItems(TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

AST · строки 3107–3121

```
3109 Объявляет — FName InternalDestPath;
3110 Если (!TryConvertVirtualPathToInternal(InDestPath, InternalDestPath))
3112   Возвращает false
3115 Если (!IsKnownContentPath(InternalDestPath))
3117   Возвращает false
3120 Возвращает ContentBrowserAssetData::MoveItems(AssetTools, this, InItems, InternalDestPath)
```

<a id="sym-166640"></a>

## UContentBrowserAssetDataSource::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3123 · function

```
bool UContentBrowserAssetDataSource::AppendItemReference(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserAssetData::AppendItemReference с аргументами AssetRegistry, this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3123–3126

```
3125 Возвращает ContentBrowserAssetData::AppendItemReference(AssetRegistry, this, InItem, InOutStr)
```

<a id="sym-166641"></a>

## UContentBrowserAssetDataSource::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3128 · function

```
bool UContentBrowserAssetDataSource::AppendItemObjectPath(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserAssetData::AppendItemObjectPath с аргументами AssetRegistry, this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3128–3131

```
3130 Возвращает ContentBrowserAssetData::AppendItemObjectPath(AssetRegistry, this, InItem, InOutStr)
```

<a id="sym-166642"></a>

## UContentBrowserAssetDataSource::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3133 · function

```
bool UContentBrowserAssetDataSource::AppendItemPackageName(const FContentBrowserItemData & InItem,FString & InOutStr)
```

Возвращает результат ContentBrowserAssetData::AppendItemPackageName с аргументами AssetRegistry, this, InItem, InOutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3133–3136

```
3135 Возвращает ContentBrowserAssetData::AppendItemPackageName(AssetRegistry, this, InItem, InOutStr)
```

<a id="sym-166643"></a>

## UContentBrowserAssetDataSource::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3138 · function

```
bool UContentBrowserAssetDataSource::UpdateThumbnail(const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

Возвращает результат ContentBrowserAssetData::UpdateItemThumbnail с аргументами this, InItem, InThumbnail. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3138–3141

```
3140 Возвращает ContentBrowserAssetData::UpdateItemThumbnail(this, InItem, InThumbnail)
```

<a id="sym-166644"></a>

## UContentBrowserAssetDataSource::CanHandleDragDropEvent

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3143 · function

```
bool UContentBrowserAssetDataSource::CanHandleDragDropEvent(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent) const
```

AST · строки 3143–3177

```
3145 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItem))
3147   Если (TSharedPtr<FExternalDragOperation> ExternalDragDropOp = InDragDropEvent.GetOperationAs<FExternalDragOperation>())
3149     Объявляет — TOptional<EMouseCursor::Type> NewDragCursor;
3150     Если (!ExternalDragDropOp->HasFiles() || !ContentBrowserAssetData::CanModifyPath(AssetTools, FolderPayload->GetInternalPath(), nullptr))
3152       Записывает в NewDragCursor значение EMouseCursor::SlashedCircle
3154     Иначе
3154       Если (ExternalDragDropOp->HasFiles())
3156         Объявляет — bool bSupportOneFile = false;
3157         Перебор — for (const FString& File : ExternalDragDropOp->GetFiles())
3159           Объявляет — FStringView Extension = FPathViews::GetExtension(File);
3160           Если (Extension.IsEmpty() || AssetTools->IsImportExtensionAllowed(Extension))
3162             Записывает в bSupportOneFile значение true
3165         Если (!bSupportOneFile)
3167           Записывает в NewDragCursor значение EMouseCursor::SlashedCircle
3170     Вызывает ExternalDragDropOp->SetCursorOverride(NewDragCursor)
3172     Возвращает true
3176 Возвращает false
```

<a id="sym-166645"></a>

## UContentBrowserAssetDataSource::HandleDragEnterItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3179 · function

```
bool UContentBrowserAssetDataSource::HandleDragEnterItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Возвращает результат CanHandleDragDropEvent с аргументами InItem, InDragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3179–3182

```
3181 Возвращает CanHandleDragDropEvent(InItem, InDragDropEvent)
```

<a id="sym-166646"></a>

## UContentBrowserAssetDataSource::HandleDragOverItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3184 · function

```
bool UContentBrowserAssetDataSource::HandleDragOverItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Возвращает результат CanHandleDragDropEvent с аргументами InItem, InDragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3184–3187

```
3186 Возвращает CanHandleDragDropEvent(InItem, InDragDropEvent)
```

<a id="sym-166647"></a>

## UContentBrowserAssetDataSource::HandleDragLeaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3189 · function

```
bool UContentBrowserAssetDataSource::HandleDragLeaveItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

Возвращает результат CanHandleDragDropEvent с аргументами InItem, InDragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3189–3192

```
3191 Возвращает CanHandleDragDropEvent(InItem, InDragDropEvent)
```

<a id="sym-166648"></a>

## UContentBrowserAssetDataSource::HandleDragDropOnItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3194 · function

```
bool UContentBrowserAssetDataSource::HandleDragDropOnItem(const FContentBrowserItemData & InItem,const FDragDropEvent & InDragDropEvent)
```

AST · строки 3194–3218

```
3196 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItem))
3198   Если (TSharedPtr<FExternalDragOperation> ExternalDragDropOp = InDragDropEvent.GetOperationAs<FExternalDragOperation>())
3200     Объявляет — FText ErrorMsg;
3201     Объявляет — FString UnsupportedFiles;
3202     Если (ExternalDragDropOp->HasFiles() && ContentBrowserAssetData::CanModifyPath(AssetTools, FolderPayload->GetInternalPath(), &ErrorMsg))
3204       Объявляет — TArray<FString> ImportFiles = ExternalDragDropOp->GetFiles();
3206       Если (!ImportFiles.IsEmpty())
3209         Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->ImportNextTick(ImportFiles, FolderPayload->GetInternalPath().ToString())
3213     Возвращает true
3217 Возвращает false
```

<a id="sym-166649"></a>

## UContentBrowserAssetDataSource::TryGetCollectionId

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3220 · function

```
bool UContentBrowserAssetDataSource::TryGetCollectionId(const FContentBrowserItemData & InItem,FSoftObjectPath & OutCollectionId)
```

AST · строки 3220–3228

```
3222 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InItem))
3224   Записывает в OutCollectionId значение AssetPayload->GetAssetData().GetSoftObjectPath()
3225   Возвращает true
3227 Возвращает false
```

<a id="sym-166650"></a>

## UContentBrowserAssetDataSource::Legacy_TryGetPackagePath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3230 · function

```
bool UContentBrowserAssetDataSource::Legacy_TryGetPackagePath(const FContentBrowserItemData & InItem,FName & OutPackagePath)
```

AST · строки 3230–3238

```
3232 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItem))
3234   Записывает в OutPackagePath значение FolderPayload->GetInternalPath()
3235   Возвращает true
3237 Возвращает false
```

<a id="sym-166651"></a>

## UContentBrowserAssetDataSource::Legacy_TryGetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3240 · function

```
bool UContentBrowserAssetDataSource::Legacy_TryGetAssetData(const FContentBrowserItemData & InItem,FAssetData & OutAssetData)
```

AST · строки 3240–3248

```
3242 Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(InItem))
3244   Записывает в OutAssetData значение AssetPayload->GetAssetData()
3245   Возвращает true
3247 Возвращает false
```

<a id="sym-166652"></a>

## UContentBrowserAssetDataSource::Legacy_TryConvertPackagePathToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3250 · function

```
bool UContentBrowserAssetDataSource::Legacy_TryConvertPackagePathToVirtualPath(const FName InPackagePath,FName & OutPath)
```

AST · строки 3250–3254

```
3252 Возвращает IsKnownContentPath(InPackagePath) // Ignore unknown content paths && TryConvertInternalPathToVirtual(InPackagePath, OutPath)
```

<a id="sym-166653"></a>

## UContentBrowserAssetDataSource::Legacy_TryConvertAssetDataToVirtualPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3256 · function

```
bool UContentBrowserAssetDataSource::Legacy_TryConvertAssetDataToVirtualPath(const FAssetData & InAssetData,const bool InUseFolderPaths,FName & OutPath)
```

AST с фрагментами · строки 3256–3263

```
3258 Возвращает InAssetData.AssetClassPath != FTopLevelAssetPath(TEXT("/Script/CoreUObject"), TEXT("Class")) // Ignore legacy class items && ContentBrowserAssetData::IsPrimaryAsset(InAssetData)
3260 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS && TryConvertInternalPathToVirtual(InUseFolderPaths ? InAssetData.PackagePath : InAssetData.ObjectPath, OutPath)
3262 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-166654"></a>

## UContentBrowserAssetDataSource::RemoveUnusedCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3265 · function

```
void UContentBrowserAssetDataSource::RemoveUnusedCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

Передаёт управление FilterCache.RemoveUnusedCachedData с аргументами IDOwner, InVirtualPathsInUse, DataFilter. Сам вызов записан как отдельная инструкция.

AST · строки 3265–3268

```
3267 Вызывает FilterCache.RemoveUnusedCachedData(IDOwner, InVirtualPathsInUse, DataFilter)
```

<a id="sym-166655"></a>

## UContentBrowserAssetDataSource::ClearCachedFilterData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3270 · function

```
void UContentBrowserAssetDataSource::ClearCachedFilterData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

Передаёт управление FilterCache.ClearCachedData с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

AST · строки 3270–3273

```
3272 Вызывает FilterCache.ClearCachedData(IDOwner)
```

<a id="sym-166656"></a>

## UContentBrowserAssetDataSource::IsKnownContentPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3275 · function

```
bool UContentBrowserAssetDataSource::IsKnownContentPath(const FName InPackagePath) const
```

AST · строки 3275–3309

```
3277 Объявляет — FNameBuilder PackagePathStr(InPackagePath);
3278 Объявляет — const FStringView PackagePathStrView = PackagePathStr;
3280 Объявляет — const FCharacterNode* CurrentNode = &RootContentPathsTrie;
3282 Перебор — for (const TCHAR& Character : PackagePathStrView)
3284   Объявляет — const TPair<FCharacterNodePtr, int32>* NextNodePair = CurrentNode->NextNodes.Find(TChar<TCHAR>::ToLower(Character));
3286   Если (!NextNodePair)
3289     Возвращает false
3292   Объявляет — const FCharacterNode* NextNode = NextNodePair->Key.Get();
3295   Если (NextNode->bIsEndOfAMountPoint)
3298     Возвращает true
3301   Записывает в CurrentNode значение NextNode
3308 Возвращает CurrentNode->NextNodes.Contains(TEXT('/'))
```

<a id="sym-166657"></a>

## UContentBrowserAssetDataSource::GetObjectPathsForCollections

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3311 · function

```
bool UContentBrowserAssetDataSource::GetObjectPathsForCollections(TArrayView<const FCollectionRef> InCollections,const bool bIncludeChildCollections,FCollectionEnumerationFunc * GetCollectionObjectPathsFunc,TArray<FSoftObjectPath> & OutObjectPaths)
```

AST · строки 3311–3339

```
3313 Если (InCollections.Num() > 0)
3315   Объявляет — const ECollectionRecursionFlags::Flags CollectionRecursionMode = bIncludeChildCollections ? ECollectionRecursionFlags::SelfAndChildren : ECollectionRecursionFlags::Self;
3317   Перебор — for (const FCollectionRef& Collection : InCollections)
3319     Если (Collection.Container)
3321       Если (GetCollectionObjectPathsFunc != nullptr)
3323         Вызывает (*GetCollectionObjectPathsFunc)(Collection, CollectionRecursionMode, [&OutObjectPaths](const FSoftObjectPath& ObjectPath) { OutObjectPaths.Add(ObjectPath); })
3328       Иначе
3330         Вызывает Collection.Container->GetObjectsInCollection(Collection.Name, Collection.Type, OutObjectPaths, CollectionRecursionMode)
3335   Возвращает true
3338 Возвращает false
```

<a id="sym-166658"></a>

## UContentBrowserAssetDataSource::GetObjectPathsForCollections::__anon070563d13002

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3324 · function

```
UContentBrowserAssetDataSource::GetObjectPathsForCollections::__anon070563d13002(const FSoftObjectPath& ObjectPath)
```

Лямбда AST · строки 3324–3326

```
3323 Захват лямбды — [&OutObjectPaths]
3325 Вызывает OutObjectPaths.Add(ObjectPath)
```

<a id="sym-166659"></a>

## UContentBrowserAssetDataSource::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3341 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::CreateAssetFolderItem(const FName InInternalFolderPath)
```

AST · строки 3341–3354

```
3343 Объявляет — FName VirtualizedPath;
3344 Вызывает TryConvertInternalPathToVirtual(InInternalFolderPath, VirtualizedPath)
3346 Объявляет — const EContentBrowserFolderAttributes FolderAttributes = GetAssetFolderAttributes(InInternalFolderPath);
3347 Объявляет — const bool bIsCookedPath = EnumHasAnyFlags( FolderAttributes, EContentBrowserFolderAttributes::HasAssets | EContentBrowserFolderAttributes::HasRedirectors) && !EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::HasSourceContent);
3351 Объявляет — const bool bIsPlugin = EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::IsInPlugin);
3352 Возвращает ContentBrowserAssetData::CreateAssetFolderItem( this, VirtualizedPath, InInternalFolderPath, bIsCookedPath, bIsPlugin)
```

<a id="sym-166660"></a>

## UContentBrowserAssetDataSource::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3356 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::CreateAssetFileItem(const FAssetData & InAssetData)
```

AST с фрагментами · строки 3356–3367

```
3358 Объявляет — FName VirtualizedPath;
3359 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName InternalPath = InAssetData.ObjectPath;
3361 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath);
3364 Объявляет — const EContentBrowserFolderAttributes FolderAttributes = GetAssetFolderAttributes(InAssetData.PackagePath);
3365 Объявляет — const bool bIsPlugin = EnumHasAnyFlags(FolderAttributes, EContentBrowserFolderAttributes::IsInPlugin);
3366 Возвращает ContentBrowserAssetData::CreateAssetFileItem(this, VirtualizedPath, InternalPath, InAssetData, bIsPlugin)
```

<a id="sym-166661"></a>

## UContentBrowserAssetDataSource::CreateUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3369 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::CreateUnsupportedAssetFileItem(const FAssetData & InAssetData)
```

AST с фрагментами · строки 3369–3378

```
3371 Объявляет — FName VirtualizedPath;
3372 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName InternalPath = InAssetData.ObjectPath;
3374 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath);
3377 Возвращает ContentBrowserAssetData::CreateUnsupportedAssetFileItem(this, VirtualizedPath, InternalPath, InAssetData)
```

<a id="sym-166662"></a>

## UContentBrowserAssetDataSource::GetAssetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3380 · function

```
TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> UContentBrowserAssetDataSource::GetAssetFolderItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserAssetData::GetAssetFolderItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3380–3384

```
3383 Возвращает ContentBrowserAssetData::GetAssetFolderItemPayload(this, InItem)
```

<a id="sym-166663"></a>

## UContentBrowserAssetDataSource::GetAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3386 · function

```
TSharedPtr<const FContentBrowserAssetFileItemDataPayload> UContentBrowserAssetDataSource::GetAssetFileItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserAssetData::GetAssetFileItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3386–3389

```
3388 Возвращает ContentBrowserAssetData::GetAssetFileItemPayload(this, InItem)
```

<a id="sym-166664"></a>

## UContentBrowserAssetDataSource::GetUnsupportedAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3391 · function

```
TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> UContentBrowserAssetDataSource::GetUnsupportedAssetFileItemPayload(const FContentBrowserItemData & InItem) const
```

Возвращает результат ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload с аргументами this, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3391–3394

```
3393 Возвращает ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload(this, InItem)
```

<a id="sym-166665"></a>

## UContentBrowserAssetDataSource::OnAssetRegistryFileLoadProgress

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3396 · function

```
void UContentBrowserAssetDataSource::OnAssetRegistryFileLoadProgress(const IAssetRegistry::FFileLoadProgressUpdateData & InProgressUpdateData)
```

AST · строки 3396–3427

```
3398 Если (InProgressUpdateData.bIsDiscoveringAssetFiles)
3400   Записывает в DiscoveryStatusText значение FText::Format(LOCTEXT("DiscoveringAssetFiles", "Discovering Asset Files: {0} files found."), InProgressUpdateData.NumTotalAssets)
3402 Иначе
3404   Объявляет — float ProgressFraction = 0.0f;
3405   Если (InProgressUpdateData.NumTotalAssets > 0)
3407     Записывает в ProgressFraction значение InProgressUpdateData.NumAssetsProcessedByAssetRegistry / (float)InProgressUpdateData.NumTotalAssets
3410   Если (InProgressUpdateData.NumAssetsPendingDataLoad > 0)
3412     Записывает в DiscoveryStatusText значение FText::Format(LOCTEXT("DiscoveringAssetData", "Discovering Asset Data ({0}): {1} assets remaining."), FText::AsPercent(ProgressFraction), InProgressUpdateData.NumAssetsPendingDataLoad)
3414   Иначе
3416     Объявляет — const int32 NumAssetsLeftToProcess = InProgressUpdateData.NumTotalAssets - InProgressUpdateData.NumAssetsProcessedByAssetRegistry;
3417     Если (NumAssetsLeftToProcess == 0)
3419       Записывает в DiscoveryStatusText значение FText()
3421     Иначе
3423       Записывает в DiscoveryStatusText значение FText::Format(LOCTEXT("ProcessingAssetData", "Processing Asset Data ({0}): {1} assets remaining."), FText::AsPercent(ProgressFraction), NumAssetsLeftToProcess)
```

<a id="sym-166666"></a>

## UContentBrowserAssetDataSource::OnAssetsAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3429 · function

```
void UContentBrowserAssetDataSource::OnAssetsAdded(TConstArrayView<FAssetData> InAssets)
```

AST с фрагментами · строки 3429–3477

```
3431 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetAdded)
3432 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3434 Объявляет — FAssetPropertyTagCache& Cache = FAssetPropertyTagCache::Get();
3436 Операция — struct FUpdate { int32 Index; FContentBrowserItemDataUpdate ItemDataUpdate; }
3441 Объявляет — UE::TConsumeAllMpmcQueue<FUpdate> Updates;
3444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetAdded_TryCacheClass)
3447 Перебор — for (const FAssetData& InAssetData : InAssets)
3449   Если (InAssetData.GetOptionalOuterPathName().IsNone())
3451     Вызывает Cache.TryCacheClass(InAssetData.AssetClassPath)
3456 Вызывает ParallelFor(InAssets.Num(), [this, &Cache, &InAssets, &Updates](int32 Index) { const FAssetData& InAssetData = InAssets[Index]; UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetsAdded: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath())); if (ContentBrowserAssetData::IsPrimaryAsset(InAssetData)) { Updates.ProduceItem(Index, FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFileItem(InAssetData))); } } )
3468 Вызывает Updates.ConsumeAllLifo( [this, &InAssets](FUpdate&& Update) { // The owner folder of this asset is no longer considered empty OnPathPopulated(InAssets[Update.Index]); QueueItemDataUpdate(MoveTemp(Update.ItemDataUpdate)); } )
```

<a id="sym-166667"></a>

## UContentBrowserAssetDataSource::OnAssetsAdded::__anon070563d13102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3458 · function

```
UContentBrowserAssetDataSource::OnAssetsAdded::__anon070563d13102(int32 Index)
```

Лямбда AST · строки 3458–3465

```
3457 Захват лямбды — [this, &Cache, &InAssets, &Updates]
3459 Объявляет — const FAssetData& InAssetData = InAssets[Index];
3460 Вызывает UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetsAdded: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath()))
3461 Если (ContentBrowserAssetData::IsPrimaryAsset(InAssetData))
3463   Вызывает Updates.ProduceItem(Index, FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFileItem(InAssetData)))
```

<a id="sym-166668"></a>

## UContentBrowserAssetDataSource::OnAssetsAdded::__anon070563d13202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3470 · function

```
UContentBrowserAssetDataSource::OnAssetsAdded::__anon070563d13202(FUpdate&& Update)
```

Лямбда AST · строки 3470–3475

```
3469 Захват лямбды — [this, &InAssets]
3472 Вызывает OnPathPopulated(InAssets[Update.Index])
3474 Вызывает QueueItemDataUpdate(MoveTemp(Update.ItemDataUpdate))
```

<a id="sym-166669"></a>

## UContentBrowserAssetDataSource::OnAssetRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3479 · function

```
void UContentBrowserAssetDataSource::OnAssetRemoved(const FAssetData & InAssetData)
```

AST с фрагментами · строки 3479–3488

```
3481 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetRemoved)
3482 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3483 Если (ContentBrowserAssetData::IsPrimaryAsset(InAssetData))
3485   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetRemoved: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath()))
3486   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateAssetFileItem(InAssetData)))
```

<a id="sym-166670"></a>

## UContentBrowserAssetDataSource::OnAssetRenamed

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3490 · function

```
void UContentBrowserAssetDataSource::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST с фрагментами · строки 3490–3506

```
3492 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetRenamed)
3493 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3494 Если (ContentBrowserAssetData::IsPrimaryAsset(InAssetData))
3496   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetRenamed: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath()))
3499   Вызывает OnPathPopulated(InAssetData)
3501   Объявляет — FName VirtualizedPath;
3502   Вызывает TryConvertInternalPathToVirtual(*InOldObjectPath, VirtualizedPath)
3504   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemMovedUpdate(CreateAssetFileItem(InAssetData), VirtualizedPath))
```

<a id="sym-166671"></a>

## UContentBrowserAssetDataSource::OnAssetUpdated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3508 · function

```
void UContentBrowserAssetDataSource::OnAssetUpdated(const FAssetData & InAssetData)
```

AST с фрагментами · строки 3508–3519

```
3510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetUpdated)
3511 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3512 Если (ContentBrowserAssetData::IsPrimaryAsset(InAssetData))
3514   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetUpdated: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath()))
3516   Вызывает FAssetPropertyTagCache::Get().TryCacheClass(InAssetData.AssetClassPath)
3517   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFileItem(InAssetData)))
```

<a id="sym-166672"></a>

## UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3521 · function

```
void UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk(const FAssetData & InAssetData)
```

AST · строки 3521–3532

```
3523 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnAssetUpdatedOnDisk)
3525 Если (ContentBrowserAssetData::IsPrimaryAsset(InAssetData))
3527   Вызывает UE_LOGF(LogContentBrowserAssetDataSource, VeryVerbose, "OnAssetUpdatedOnDisk: %ls", *WriteToString<256>(InAssetData.GetSoftObjectPath()))
3529   Вызывает FAssetPropertyTagCache::Get().TryCacheClass(InAssetData.AssetClassPath)
3530   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFileItem(InAssetData)))
```

<a id="sym-166673"></a>

## UContentBrowserAssetDataSource::OnObjectPropertyChanged

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3534 · function

```
void UContentBrowserAssetDataSource::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST с фрагментами · строки 3534–3544

```
3536 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnObjectPropertyChanged)
3537 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3538 Если (InObject && InObject->IsAsset() && ContentBrowserAssetData::IsPrimaryAsset(InObject))
3540   Объявляет — FAssetData AssetData(InObject);
3541   Вызывает FAssetPropertyTagCache::Get().TryCacheClass(AssetData.AssetClassPath)
3542   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFileItem(AssetData)))
```

<a id="sym-166674"></a>

## UContentBrowserAssetDataSource::OnObjectPreSave

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3546 · function

```
void UContentBrowserAssetDataSource::OnObjectPreSave(UObject * InObject,FObjectPreSaveContext InObjectPreSaveContext)
```

AST с фрагментами · строки 3546–3556

```
3548 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnObjectPreSave)
3549 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3550 Если (InObject && InObject->IsAsset() && ContentBrowserAssetData::IsPrimaryAsset(InObject))
3552   Объявляет — FAssetData AssetData(InObject);
3553   Вызывает FAssetPropertyTagCache::Get().TryCacheClass(AssetData.AssetClassPath)
3554   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFileItem(AssetData)))
```

<a id="sym-166675"></a>

## UContentBrowserAssetDataSource::OnPathsAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3558 · function

```
void UContentBrowserAssetDataSource::OnPathsAdded(TConstArrayView<FStringView> Paths)
```

AST с фрагментами · строки 3558–3592

```
3560 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnPathsAdded)
3561 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3562 Вызывает RecentlyPopulatedAssetFolders.Empty()
3563 Перебор — for (FStringView InPath : Paths)
3566   Если (!ContentBrowserDataUtils::PathPassesAttributeFilter(InPath, 0, EContentBrowserItemAttributeFilter::IncludeAll))
3568     Переходит к следующей итерации — continue;
3571   Объявляет — FName PathName(InPath);
3572   Объявляет — const bool bIsPlugin = AssetViewUtils::IsPluginFolder(InPath);
3573   Если (bIsPlugin)
3575     Вызывает OnPathPopulated(InPath, EContentBrowserFolderAttributes::IsInPlugin)
3578   Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemAddedUpdate(CreateAssetFolderItem(PathName)))
3581   Объявляет — const int32 CurrentDepth = ContentBrowserDataUtils::CalculateFolderDepthOfPath(InPath) - 1;
3582   Объявляет — int32 Index;
3583   Если (InPath.FindLastChar(TEXT('/'), Index))
3585     Объявляет — uint32 PathNameHash = GetTypeHash(PathName);
3586     Объявляет — FName ParentPath(InPath.Left(Index));
3587     Объявляет — uint32 ParentPathHash = GetTypeHash(ParentPath);
3588     Вызывает OnAssetPathAddedDelegate.Broadcast(PathName, InPath, PathNameHash, ParentPath, ParentPathHash, CurrentDepth)
3591 Вызывает RecentlyPopulatedAssetFolders.Empty()
```

<a id="sym-166676"></a>

## UContentBrowserAssetDataSource::OnPathsRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3594 · function

```
void UContentBrowserAssetDataSource::OnPathsRemoved(TConstArrayView<FStringView> Paths)
```

AST с фрагментами · строки 3594–3618

```
3596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UContentBrowserAssetDataSource::OnPathsRemoved)
3597 Вызывает LLM_SCOPE_BYNAME(TEXT("UContentBrowserAssetDataSource"))
3598 Перебор — for (FStringView InPath : Paths)
3601   Объявляет — FName PathName(InPath);
3602   Вызывает RecentlyPopulatedAssetFolders.Remove(PathName)
3603   Вызывает AssetFolderToAttributes.Remove(PathName)
3605   Объявляет — const FStringView MountPointWithLeadingSlash = FPathViews::GetMountPointNameFromPath(InPath, nullptr, false);
3606   Если (FPackageName::MountPointExists(MountPointWithLeadingSlash))
3608     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemRemovedUpdate(CreateAssetFolderItem(PathName)))
3610   Иначе
3613     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemUnmountedUpdate(CreateAssetFolderItem(PathName)))
3616   Вызывает OnAssetPathRemovedDelegate.Broadcast(PathName, GetTypeHash(PathName))
```

<a id="sym-166677"></a>

## UContentBrowserAssetDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3620 · function

```
void UContentBrowserAssetDataSource::OnPathPopulated(const FAssetData & InAssetData)
```

AST · строки 3620–3639

```
3622 Объявляет — EContentBrowserFolderAttributes FolderAttributes = InAssetData.IsRedirector() ? EContentBrowserFolderAttributes::HasRedirectors : EContentBrowserFolderAttributes::HasAssets;
3624 Обновляет FolderAttributes операцией |= с (InAssetData.PackageFlags & PKG_Cooked ? EContentBrowserFolderAttributes::None : EContentBrowserFolderAttributes::HasSourceContent)
3626 Если (InAssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::EpicInternal)
3628   Если (IContentBrowserSingleton::Get().GetShowEpicInternalContentPermissionList()->PassesStartsWithFilter(FNameBuilder(InAssetData.PackageName)))
3630     Обновляет FolderAttributes операцией |= с EContentBrowserFolderAttributes::HasVisiblePublicContent
3633 Иначе
3633   Если (InAssetData.GetAssetAccessSpecifier() == EAssetAccessSpecifier::Public)
3635     Обновляет FolderAttributes операцией |= с EContentBrowserFolderAttributes::HasVisiblePublicContent
3638 Вызывает OnPathPopulated(FNameBuilder(InAssetData.PackagePath), FolderAttributes)
```

<a id="sym-166678"></a>

## UContentBrowserAssetDataSource::OnPathPopulated

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3641 · function

```
void UContentBrowserAssetDataSource::OnPathPopulated(const FStringView InPath,const EContentBrowserFolderAttributes InAttributesToSet)
```

AST · строки 3641–3680

```
3644 Если (InPath.Len() > 1)
3647   Объявляет — FStringView Path = InPath;
3648   Если (Path[Path.Len() - 1] == TEXT('/'))
3650     Записывает в Path значение Path.Left(Path.Len() - 1)
3653   Объявляет — FName PathName(Path);
3657   Если (const EContentBrowserFolderAttributes* RecentlyAddedFolderAttributesPtr = RecentlyPopulatedAssetFolders.Find(PathName); RecentlyAddedFolderAttributesPtr && EnumHasAllFlags(*RecentlyAddedFolderAttributesPtr, InAttributesToSet))
3660     Завершает вызов без значения
3664   Если (int32 LastSlashIndex = INDEX_NONE; Path.FindLastChar(TEXT('/'), LastSlashIndex) && LastSlashIndex > 0)
3667     Вызывает OnPathPopulated(Path.Left(LastSlashIndex), InAttributesToSet)
3671   Если (SetAssetFolderAttributes(PathName, InAttributesToSet))
3674     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFolderItem(PathName)))
3678   Обновляет RecentlyPopulatedAssetFolders.FindOrAdd(PathName) операцией |= с InAttributesToSet
```

<a id="sym-166679"></a>

## UContentBrowserAssetDataSource::OnAlwaysShowPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3682 · function

```
void UContentBrowserAssetDataSource::OnAlwaysShowPath(const FString & InPath)
```

AST · строки 3682–3709

```
3685 Если (InPath.Len() > 1)
3688   Объявляет — FString Path = InPath;
3689   Если (Path[Path.Len() - 1] == TEXT('/'))
3691     Вызывает Path.LeftInline(Path.Len() - 1)
3695   Если (int32 LastSlashIndex = INDEX_NONE; Path.FindLastChar(TEXT('/'), LastSlashIndex) && LastSlashIndex > 0)
3698     Вызывает OnAlwaysShowPath(Path.Left(LastSlashIndex))
3702   Объявляет — FName PathName(Path);
3703   Если (SetAssetFolderAttributes(PathName, EContentBrowserFolderAttributes::AlwaysVisible))
3706     Вызывает QueueItemDataUpdate(FContentBrowserItemDataUpdate::MakeItemModifiedUpdate(CreateAssetFolderItem(PathName)))
```

<a id="sym-166680"></a>

## UContentBrowserAssetDataSource::BuildRootPathVirtualTree

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3711 · function

```
void UContentBrowserAssetDataSource::BuildRootPathVirtualTree()
```

AST · строки 3711–3719

```
3713 Вызывает Super::BuildRootPathVirtualTree()
3715 Перебор — for (const FString& RootContentPath : RootContentPaths)
3717   Вызывает RootPathAdded(RootContentPath)
```

<a id="sym-166681"></a>

## UContentBrowserAssetDataSource::OnContentPathMounted

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3721 · function

```
void UContentBrowserAssetDataSource::OnContentPathMounted(const FString & InAssetPath,const FString & InFileSystemPath)
```

AST · строки 3721–3730

```
3723 Вызывает RootContentPaths.Add(InAssetPath)
3724 Вызывает AddRootContentPathToStateMachine(InAssetPath)
3726 Вызывает RootPathAdded(InAssetPath)
3729 Вызывает OnAlwaysShowPath(InAssetPath)
```

<a id="sym-166682"></a>

## UContentBrowserAssetDataSource::OnContentPathDismounted

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3732 · function

```
void UContentBrowserAssetDataSource::OnContentPathDismounted(const FString & InAssetPath,const FString & InFileSystemPath)
```

AST · строки 3732–3738

```
3734 Вызывает RootPathRemoved(InAssetPath)
3736 Вызывает RemoveRootContentPathFromStateMachine(InAssetPath)
3737 Вызывает RootContentPaths.Remove(InAssetPath)
```

<a id="sym-166683"></a>

## UContentBrowserAssetDataSource::GetAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3740 · function

```
EContentBrowserFolderAttributes UContentBrowserAssetDataSource::GetAssetFolderAttributes(const FName InPath) const
```

AST · строки 3740–3746

```
3742 Объявляет — const EContentBrowserFolderAttributes* FolderAttributesPtr = AssetFolderToAttributes.Find(InPath);
3743 Возвращает FolderAttributesPtr ? *FolderAttributesPtr : EContentBrowserFolderAttributes::None
```

<a id="sym-166684"></a>

## UContentBrowserAssetDataSource::SetAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3748 · function

```
bool UContentBrowserAssetDataSource::SetAssetFolderAttributes(const FName InPath,const EContentBrowserFolderAttributes InAttributesToSet)
```

AST · строки 3748–3767

```
3750 Если (InAttributesToSet != EContentBrowserFolderAttributes::None)
3752   Объявляет — EContentBrowserFolderAttributes& FolderAttributes = AssetFolderToAttributes.FindOrAdd(InPath);
3754   Объявляет — const EContentBrowserFolderAttributes PreviousAttributes = FolderAttributes;
3755   Вызывает EnumAddFlags(FolderAttributes, InAttributesToSet)
3757   Объявляет — const bool bHasChanged = FolderAttributes != PreviousAttributes;
3758   Если (bHasChanged)
3760     Объявляет — const EContentBrowserFolderAttributes NewAttributes = InAttributesToSet & ~(PreviousAttributes);
3761     Вызывает UE_LOGF(LogContentBrowserAssetDataSource, Verbose, "Updated folder attributes: %ls %ls", *WriteToString<256>(InPath), *WriteToString<256>(NewAttributes))
3763   Возвращает bHasChanged
3766 Возвращает false
```

<a id="sym-166685"></a>

## UContentBrowserAssetDataSource::ClearAssetFolderAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3769 · function

```
bool UContentBrowserAssetDataSource::ClearAssetFolderAttributes(const FName InPath,const EContentBrowserFolderAttributes InAttributesToClear)
```

AST · строки 3769–3788

```
3771 Если (InAttributesToClear != EContentBrowserFolderAttributes::None)
3773   Если (EContentBrowserFolderAttributes* FolderAttributesPtr = AssetFolderToAttributes.Find(InPath))
3775     Объявляет — const EContentBrowserFolderAttributes PreviousAttributes = *FolderAttributesPtr;
3776     Вызывает EnumRemoveFlags(*FolderAttributesPtr, InAttributesToClear)
3778     Объявляет — const bool bHasChanged = *FolderAttributesPtr != PreviousAttributes;
3779     Если (*FolderAttributesPtr == EContentBrowserFolderAttributes::None)
3781       Вызывает AssetFolderToAttributes.Remove(InPath)
3783     Возвращает bHasChanged
3787 Возвращает false
```

<a id="sym-166686"></a>

## UContentBrowserAssetDataSource::HideFolderIfEmpty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3790 · function

```
bool UContentBrowserAssetDataSource::HideFolderIfEmpty(const IContentBrowserHideFolderIfEmptyFilter & HideFolderIfEmptyFilter,FName Path,FStringView PathString) const
```

AST · строки 3790–3810

```
3792 Если (!HideFolderIfEmptyFilter.HideFolderIfEmpty(Path, PathString))
3794   Возвращает false
3798 Объявляет — bool bAnySubPathVisible = false;
3799 Вызывает AssetRegistry->EnumerateSubPaths(Path, [&HideFolderIfEmptyFilter, &bAnySubPathVisible](FName ChildPath) { FNameBuilder ChildPathBuilder(ChildPath); if (!HideFolderIfEmptyFilter.HideFolderIfEmpty(ChildPath, ChildPathBuilder)) { bAnySubPathVisible = true; return false; } return true; }, true)
3809 Возвращает !bAnySubPathVisible
```

<a id="sym-166687"></a>

## UContentBrowserAssetDataSource::HideFolderIfEmpty::__anon070563d13302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3800 · function

```
UContentBrowserAssetDataSource::HideFolderIfEmpty::__anon070563d13302(FName ChildPath)
```

Лямбда AST · строки 3800–3808

```
3799 Захват лямбды — [&HideFolderIfEmptyFilter, &bAnySubPathVisible]
3801 Объявляет — FNameBuilder ChildPathBuilder(ChildPath);
3802 Если (!HideFolderIfEmptyFilter.HideFolderIfEmpty(ChildPath, ChildPathBuilder))
3804   Записывает в bAnySubPathVisible значение true
3805   Возвращает false
3807 Возвращает true
```

<a id="sym-166688"></a>

## UContentBrowserAssetDataSource::PopulateAddNewContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3812 · function

```
void UContentBrowserAssetDataSource::PopulateAddNewContextMenu(UToolMenu * InMenu)
```

AST · строки 3812–3846

```
3814 Объявляет — const UContentBrowserDataMenuContext_AddNewMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_AddNewMenu>();
3815 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_AddNewMenu was missing!"))
3818 Объявляет — TArray<FName> SelectedAssetPaths;
3819 Перебор — for (const FName& SelectedPath : ContextObject->SelectedPaths)
3821   Объявляет — FName InternalPath;
3822   Если (TryConvertVirtualPathToInternal(SelectedPath, InternalPath) && IsKnownContentPath(InternalPath))
3824     Вызывает SelectedAssetPaths.Add(InternalPath)
3829 Объявляет — FNewAssetContextMenu::FOnNewAssetRequested OnNewAssetRequested;
3830 Объявляет — FNewAssetContextMenu::FOnImportAssetRequested OnImportAssetRequested;
3831 Если (SelectedAssetPaths.Num() > 0)
3833   Записывает в OnImportAssetRequested значение FNewAssetContextMenu::FOnImportAssetRequested::CreateUObject(this, &UContentBrowserAssetDataSource::OnImportAsset)
3834   Если (ContextObject->OnBeginItemCreation.IsBound())
3836     Записывает в OnNewAssetRequested значение FNewAssetContextMenu::FOnNewAssetRequested::CreateUObject(this, &UContentBrowserAssetDataSource::OnNewAssetRequested, ContextObject->OnBeginItemCreation)
3840 Вызывает FNewAssetContextMenu::MakeContextMenu( InMenu, SelectedAssetPaths, OnImportAssetRequested, OnNewAssetRequested )
```

<a id="sym-166689"></a>

## UContentBrowserAssetDataSource::PopulateContentBrowserToolBar

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3848 · function

```
void UContentBrowserAssetDataSource::PopulateContentBrowserToolBar(UToolMenu * InMenu)
```

AST · строки 3848–3909

```
3850 Объявляет — const UContentBrowserToolbarMenuContext* ContextObject = InMenu->FindContext<UContentBrowserToolbarMenuContext>();
3851 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserToolbarMenuContext was missing!"))
3853 Объявляет — TSharedPtr<SWidget> ImportButton = nullptr;
3855 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
3857   Вызывает SAssignNew(ImportButton, SActionButton) .ToolTipText(LOCTEXT("ImportTooltip", "Import assets from files to the currently selected folder")) .OnClicked_UObject(this, &UContentBrowserAssetDataSource::OnImportClicked, ContextObject) .IsEnabled_UObject(this, &UContentBrowserAssetDataSource::IsImportEnabled, ContextObject) .Icon(FAppStyle::Get().GetBrush("Icons.Import")) .Text(LOCTEXT("Import", "Import"))
3864 Иначе
3866   Операция — SAssignNew(ImportButton, SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ImportTooltip", "Import assets from files to the currently selected folder")) .ContentPadding(2) .OnClicked_UObject(this, &UContentBrowserAssetDataSource::OnImportClicked, ContextObject) .IsEnabled_UObject(this, &UContentBrowserAssetDataSource::IsImportEnabled, ContextObject) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Import")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("Import", "Import")) ] ]
3895 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("New");
3897 Вызывает Section.AddSeparator(NAME_None)
3899 Объявляет — FToolMenuEntry& ImportEntry = Section.AddEntry( FToolMenuEntry::InitWidget( "Import", ImportButton.ToSharedRef(), FText::GetEmpty(), true, false ));
3908 Записывает в ImportEntry.InsertPosition.Position значение EToolMenuInsertType::Last
```

<a id="sym-166690"></a>

## UContentBrowserAssetDataSource::PopulateAssetFolderContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3911 · function

```
void UContentBrowserAssetDataSource::PopulateAssetFolderContextMenu(UToolMenu * InMenu)
```

Возвращает результат ContentBrowserAssetData::PopulateAssetFolderContextMenu с аргументами this, InMenu, *AssetFolderContextMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3911–3914

```
3913 Возвращает ContentBrowserAssetData::PopulateAssetFolderContextMenu(this, InMenu, *AssetFolderContextMenu)
```

<a id="sym-166691"></a>

## UContentBrowserAssetDataSource::PopulateAssetFileContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3916 · function

```
void UContentBrowserAssetDataSource::PopulateAssetFileContextMenu(UToolMenu * InMenu)
```

Возвращает результат ContentBrowserAssetData::PopulateAssetFileContextMenu с аргументами this, InMenu, *AssetFileContextMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3916–3919

```
3918 Возвращает ContentBrowserAssetData::PopulateAssetFileContextMenu(this, InMenu, *AssetFileContextMenu)
```

<a id="sym-166692"></a>

## UContentBrowserAssetDataSource::PopulateDragDropContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3921 · function

```
void UContentBrowserAssetDataSource::PopulateDragDropContextMenu(UToolMenu * InMenu)
```

AST · строки 3921–3971

```
3923 Объявляет — const UContentBrowserDataMenuContext_DragDropMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_DragDropMenu>();
3924 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_DragDropMenu was missing!"))
3926 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("MoveCopy");
3927 Если (ContextObject->bCanCopy)
3930   Объявляет — FName DropAssetPath;
3932   Перебор — for (const FContentBrowserItemData& DropTargetItemData : ContextObject->DropTargetItem.GetInternalItems())
3934     Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(DropTargetItemData))
3936       Записывает в DropAssetPath значение FolderPayload->GetInternalPath()
3937       Выходит из ближайшего цикла или switch — break;
3943   Объявляет — TArray<FName> AdvancedCopyInputs;
3944   Перебор — for (const FContentBrowserItem& DraggedItem : ContextObject->DraggedItems)
3946     Перебор — for (const FContentBrowserItemData& DraggedItemData : DraggedItem.GetInternalItems())
3948       Если (TSharedPtr<const FContentBrowserAssetFileItemDataPayload> AssetPayload = GetAssetFileItemPayload(DraggedItemData))
3950         Вызывает AdvancedCopyInputs.Add(AssetPayload->GetAssetData().PackageName)
3953       Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(DraggedItemData))
3955         Вызывает AdvancedCopyInputs.Add(FolderPayload->GetInternalPath())
3960   Если (!DropAssetPath.IsNone() && AdvancedCopyInputs.Num() > 0)
3962     Вызывает Section.AddMenuEntry( "DragDropAdvancedCopy", LOCTEXT("DragDropAdvancedCopy", "Advanced Copy Here"), LOCTEXT("DragDropAdvancedCopyTooltip", "Copy the dragged items and any specified dependencies to this folder, afterwards fixing up any dependencies on copied files to the new files."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, AdvancedCopyInputs, DestinationPath = DropAssetPath.ToString()]() { OnAdvancedCopyRequested(AdvancedCopyInputs, DestinationPath); })) )
```

<a id="sym-166693"></a>

## UContentBrowserAssetDataSource::PopulateDragDropContextMenu::__anon070563d13402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3967 · function

```
UContentBrowserAssetDataSource::PopulateDragDropContextMenu::__anon070563d13402()
```

Лямбда AST · строки 3967–3967

```
3967 Захват лямбды — [this, AdvancedCopyInputs, DestinationPath = DropAssetPath.ToString()]
3967 Вызывает OnAdvancedCopyRequested(AdvancedCopyInputs, DestinationPath)
```

<a id="sym-166694"></a>

## UContentBrowserAssetDataSource::OnAdvancedCopyRequested

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3973 · function

```
void UContentBrowserAssetDataSource::OnAdvancedCopyRequested(const TArray<FName> & InAdvancedCopyInputs,const FString & InDestinationPath)
```

AST · строки 3973–3976

```
3975 Вызывает AssetTools->BeginAdvancedCopyPackages(InAdvancedCopyInputs, InDestinationPath / FString())
```

<a id="sym-166695"></a>

## UContentBrowserAssetDataSource::OnImportAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3978 · function

```
void UContentBrowserAssetDataSource::OnImportAsset(const FName InPath)
```

AST · строки 3978–3984

```
3980 Если (ensure(!InPath.IsNone()))
3982   Вызывает AssetTools->ImportAssetsWithDialogAsync(InPath.ToString())
```

<a id="sym-166696"></a>

## UContentBrowserAssetDataSource::OnNewAssetRequested

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 3986 · function

```
void UContentBrowserAssetDataSource::OnNewAssetRequested(const FName InPath,TWeakObjectPtr<UClass> InFactoryClass,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

AST · строки 3986–4013

```
3988 Объявляет — UClass* FactoryClass = InFactoryClass.Get();
3989 Если (ensure(!InPath.IsNone()) && ensure(FactoryClass) && ensure(InOnBeginItemCreation.IsBound()))
3991   Объявляет — UFactory* NewFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClass);
3994   Объявляет — FGCObjectScopeGuard FactoryGCGuard(NewFactory);
3996   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, InPath.ToString())
3998   Вызывает FEditorDelegates::OnConfigureNewAssetProperties.Broadcast(NewFactory)
3999   Если (NewFactory->ConfigureProperties())
4001     Вызывает FEditorDelegates::OnNewAssetCreated.Broadcast(NewFactory)
4003     Объявляет — const TOptional<FString> DefaultAssetName = AssetTools->GetDefaultAssetNameForClass(NewFactory->GetSupportedClass(), NewFactory);
4004     Объявляет — const FString BaseAssetName = DefaultAssetName.Get(NewFactory->GetDefaultNewAssetName());
4006     Объявляет — FString UniqueAssetName;
4007     Объявляет — FString PackageNameToUse;
4008     Вызывает AssetTools->CreateUniqueAssetName(InPath.ToString() / BaseAssetName, FString(), PackageNameToUse, UniqueAssetName)
4010     Вызывает OnBeginCreateAsset(*UniqueAssetName, InPath, NewFactory->GetSupportedClass(), NewFactory, InOnBeginItemCreation)
```

<a id="sym-166697"></a>

## UContentBrowserAssetDataSource::OnBeginCreateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4015 · function

```
void UContentBrowserAssetDataSource::OnBeginCreateAsset(const FName InDefaultAssetName,const FName InPackagePath,UClass * InAssetClass,UFactory * InFactory,UContentBrowserDataMenuContext_AddNewMenu::FOnBeginItemCreation InOnBeginItemCreation)
```

AST с фрагментами · строки 4015–4102

```
4017 Если (!ensure(InOnBeginItemCreation.IsBound()))
4019   Завершает вызов без значения
4022 Если (!ensure(InAssetClass || InFactory))
4024   Завершает вызов без значения
4027 Если (InAssetClass && InFactory && !ensure(InAssetClass->IsChildOf(InFactory->GetSupportedClass())))
4029   Завершает вызов без значения
4032 Объявляет — UClass* ClassToUse = InAssetClass ? InAssetClass : (InFactory ? InFactory->GetSupportedClass() : nullptr);
4033 Если (!ensure(ClassToUse))
4035   Завершает вызов без значения
4038 Вызывает FAssetPropertyTagCache::Get().TryCacheClass(FTopLevelAssetPath(ClassToUse))
4040 Объявляет — FContentBrowserItemPath AssetPathToUse = ContentBrowserModule->Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(InPackagePath, EContentBrowserPathType::Internal));
4043 Объявляет — auto CreateContentBrowserItemWithCreationPayload = [this, InDefaultAssetName, InPackagePath, InAssetClass, InFactory, ClassToUse, InOnBeginItemCreation]() { FAssetData NewAssetData(*(InPackagePath.ToString() / InDefaultAssetName.ToString()), InPackagePath, InDefaultAssetName, ClassToUse->GetClassPathName()); FName VirtualizedPath; PRAGMA_DISABLE_DEPRECATION_WARNINGS FName InternalPath = NewAssetData.ObjectPath; PRAGMA_ENABLE_DEPRECATION_WARNINGS TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath); FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset | EContentBrowserItemFlags::Temporary_Creation, VirtualizedPath, NewAssetData.AssetName, FText::AsCultureInvariant(NewAssetData.AssetName.ToString()), MakeShared<FContentBrowserAssetFileItemDataPayload_Creation>(MoveTemp(NewAssetData), InAssetClass, InFactory), { InternalPath }); InOnBeginItemCreation.Execute(FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnValidateItemName), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnFinalizeCreateAsset))); };
4071 Объявляет — const bool bUseAsyncCreate = InFactory && EnumHasAnyFlags(InFactory->GetSupportedWorkflows(), EFactoryCreateWorkflow::Asynchronous);
4072 Объявляет — const bool bShowDialogToPickPath = !AssetPathToUse.HasInternalPath() || (AssetPathToUse.GetInternalPathName() != InPackagePath);
4073 Если (bShowDialogToPickPath)
4075   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
4076   Объявляет — const FString InitialInternalPath = AssetPathToUse.HasInternalPath() ? AssetPathToUse.GetInternalPathString() : TEXT("/Game");
4078   Если (bUseAsyncCreate)
4080     Вызывает AssetToolsModule.Get().CreateAssetWithDialogAsync(InDefaultAssetName.ToString(), InitialInternalPath, ClassToUse, InFactory, FAssetCreateComplete(), FAssetCreateCancelled(), NAME_None)
4082   Иначе
4084     Вызывает AssetToolsModule.Get().CreateAssetWithDialog(InDefaultAssetName.ToString(), InitialInternalPath, ClassToUse, InFactory, NAME_None, /*bCallConfigureProperties*/ false)
4087 Иначе
4087   Если (bUseAsyncCreate)
4089     Объявляет — FOnFactoryConfigurePropertiesAsyncComplete OnConfigurePropertiesComplete = FOnFactoryConfigurePropertiesAsyncComplete::CreateLambda([CreateContentBrowserItemWithCreationPayload](UFactory* Factory) { CreateContentBrowserItemWithCreationPayload(); });
4096     Вызывает InFactory->ConfigurePropertiesAsync(OnConfigurePropertiesComplete, FOnFactoryConfigurePropertiesAsyncCancelled())
4098   Иначе
4100     Вызывает CreateContentBrowserItemWithCreationPayload()
```

<a id="sym-166698"></a>

## UContentBrowserAssetDataSource::OnBeginCreateAsset::__anon070563d13502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4044 · function

```
UContentBrowserAssetDataSource::OnBeginCreateAsset::__anon070563d13502()
```

Лямбда AST с фрагментами · строки 4044–4069

```
4043 Захват лямбды — [this, InDefaultAssetName, InPackagePath, InAssetClass, InFactory, ClassToUse, InOnBeginItemCreation]
4045 Объявляет — FAssetData NewAssetData(*(InPackagePath.ToString() / InDefaultAssetName.ToString()), InPackagePath, InDefaultAssetName, ClassToUse->GetClassPathName());
4047 Объявляет — FName VirtualizedPath;
4048 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName InternalPath = NewAssetData.ObjectPath;
4050 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TryConvertInternalPathToVirtual(InternalPath, VirtualizedPath);
4053 Объявляет — FContentBrowserItemData NewItemData( this, EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Category_Asset | EContentBrowserItemFlags::Temporary_Creation, VirtualizedPath, NewAssetData.AssetName, FText::AsCultureInvariant(NewAssetData.AssetName.ToString()), MakeShared<FContentBrowserAssetFileItemDataPayload_Creation>(MoveTemp(NewAssetData), InAssetClass, InFactory), { InternalPath });
4063 Вызывает InOnBeginItemCreation.Execute(FContentBrowserItemDataTemporaryContext( MoveTemp(NewItemData), FContentBrowserItemDataTemporaryContext::FOnValidateItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnValidateItemName), FContentBrowserItemDataTemporaryContext::FOnFinalizeItem::CreateUObject( this, &UContentBrowserAssetDataSource::OnFinalizeCreateAsset)))
```

<a id="sym-166699"></a>

## UContentBrowserAssetDataSource::OnBeginCreateAsset::__anon070563d13602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4090 · function

```
UContentBrowserAssetDataSource::OnBeginCreateAsset::__anon070563d13602(UFactory* Factory)
```

Лямбда AST · строки 4090–4092

```
4089 Захват лямбды — [CreateContentBrowserItemWithCreationPayload]
4091 Вызывает CreateContentBrowserItemWithCreationPayload()
```

<a id="sym-166700"></a>

## UContentBrowserAssetDataSource::OnValidateItemName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4104 · function

```
bool UContentBrowserAssetDataSource::OnValidateItemName(const FContentBrowserItemData & InItem,const FString & InProposedName,FText * OutErrorMsg)
```

Возвращает результат CanRenameItem с аргументами InItem, &InProposedName, nullptr, OutErrorMsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4104–4107

```
4106 Возвращает CanRenameItem(InItem, &InProposedName, nullptr, OutErrorMsg)
```

<a id="sym-166701"></a>

## UContentBrowserAssetDataSource::OnImportClicked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4109 · function

```
FReply UContentBrowserAssetDataSource::OnImportClicked(const UContentBrowserToolbarMenuContext * ContextObject)
```

AST · строки 4109–4119

```
4112 Объявляет — FName InternalPath;
4113 Если (TryConvertVirtualPathToInternal(ContextObject->GetCurrentPath(), InternalPath) && IsKnownContentPath(InternalPath))
4115   Вызывает OnImportAsset(InternalPath)
4118 Возвращает FReply::Handled()
```

<a id="sym-166702"></a>

## UContentBrowserAssetDataSource::IsImportEnabled

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4121 · function

```
bool UContentBrowserAssetDataSource::IsImportEnabled(const UContentBrowserToolbarMenuContext * ContextObject) const
```

Возвращает результат ContextObject->CanWriteToCurrentPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4121–4124

```
4123 Возвращает ContextObject->CanWriteToCurrentPath()
```

<a id="sym-166703"></a>

## UContentBrowserAssetDataSource::OnFinalizeCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4126 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeCreateFolder(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 4126–4147

```
4128 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeCreateFolder was bound to an instance from the wrong data source!"))
4129 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_Folder | EContentBrowserItemFlags::Temporary_Creation), TEXT("OnFinalizeCreateFolder called for an instance with the incorrect type flags!"))
4132 Если (TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> FolderPayload = GetAssetFolderItemPayload(InItemData))
4134   Объявляет — const FString FolderPath = FPaths::GetPath(FolderPayload->GetInternalPath().ToString()) / InProposedName;
4136   Объявляет — FString NewPathOnDisk;
4137   Если (FPackageName::TryConvertLongPackageNameToFilename(FolderPath, NewPathOnDisk) && IFileManager::Get().MakeDirectory(*NewPathOnDisk, true))
4139     Вызывает AssetRegistry->AddPath(FolderPath)
4140     Вызывает AssetViewUtils::OnAlwaysShowPath().Broadcast(FolderPath)
4141     Возвращает CreateAssetFolderItem(*FolderPath)
4145 Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateFolder", "Failed to create folder"))
4146 Возвращает FContentBrowserItemData()
```

<a id="sym-166704"></a>

## UContentBrowserAssetDataSource::OnFinalizeCreateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4149 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeCreateAsset(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 4149–4175

```
4151 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeCreateAsset was bound to an instance from the wrong data source!"))
4152 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Temporary_Creation), TEXT("OnFinalizeCreateAsset called for an instance with the incorrect type flags!"))
4155 Объявляет — UObject* Asset = nullptr;
4157 Объявляет — TSharedPtr<const FContentBrowserAssetFileItemDataPayload_Creation> CreationContext = StaticCastSharedPtr<const FContentBrowserAssetFileItemDataPayload_Creation>(InItemData.GetPayload());
4159 Объявляет — UClass* AssetClass = CreationContext->GetAssetClass();
4160 Объявляет — UFactory* Factory = CreationContext->GetFactory();
4162 Если (AssetClass || Factory)
4164   Записывает в Asset значение AssetTools->CreateAsset(InProposedName, CreationContext->GetAssetData().PackagePath.ToString(), AssetClass, Factory, FName("ContentBrowserNewAsset"))
4168 Если (!Asset)
4170   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateAsset", "Failed to create asset"))
4171   Возвращает FContentBrowserItemData()
4174 Возвращает CreateAssetFileItem(FAssetData(Asset))
```

<a id="sym-166705"></a>

## UContentBrowserAssetDataSource::OnFinalizeDuplicateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4177 · function

```
FContentBrowserItemData UContentBrowserAssetDataSource::OnFinalizeDuplicateAsset(const FContentBrowserItemData & InItemData,const FString & InProposedName,FText * OutErrorMsg)
```

AST · строки 4177–4200

```
4179 Вызывает checkf(InItemData.GetOwnerDataSource() == this, TEXT("OnFinalizeDuplicateAsset was bound to an instance from the wrong data source!"))
4180 Вызывает checkf(EnumHasAllFlags(InItemData.GetItemFlags(), EContentBrowserItemFlags::Type_File | EContentBrowserItemFlags::Temporary_Duplication), TEXT("OnFinalizeDuplicateAsset called for an instance with the incorrect type flags!"))
4183 Объявляет — UObject* Asset = nullptr;
4185 Объявляет — TSharedPtr<const FContentBrowserAssetFileItemDataPayload_Duplication> DuplicationContext = StaticCastSharedPtr<const FContentBrowserAssetFileItemDataPayload_Duplication>(InItemData.GetPayload());
4187 Если (UObject* SourceObject = DuplicationContext->GetSourceObject())
4189   Записывает в Asset значение AssetTools->DuplicateAsset(InProposedName, DuplicationContext->GetAssetData().PackagePath.ToString(), SourceObject)
4193 Если (!Asset)
4195   Вызывает ContentBrowserAssetData::SetOptionalErrorMessage(OutErrorMsg, LOCTEXT("Error_FailedToCreateAsset", "Failed to create asset"))
4196   Возвращает FContentBrowserItemData()
4199 Возвращает CreateAssetFileItem(FAssetData(Asset))
```

<a id="sym-166706"></a>

## UContentBrowserAssetDataSource::AddRootContentPathToStateMachine

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4202 · function

```
void UContentBrowserAssetDataSource::AddRootContentPathToStateMachine(const FString & InAssetPath)
```

AST · строки 4202–4214

```
4204 Объявляет — FCharacterNode* CurrentNode = &RootContentPathsTrie;
4206 Перебор — for (const TCHAR& Character : InAssetPath)
4208   Объявляет — TPair<FCharacterNodePtr,int32>& NextNode = CurrentNode->NextNodes.FindOrAdd(TChar<TCHAR>::ToLower(Character));
4209   Операция — ++NextNode.Value
4210   Записывает в CurrentNode значение NextNode.Key.Get()
4213 Записывает в CurrentNode->bIsEndOfAMountPoint значение true
```

<a id="sym-166707"></a>

## UContentBrowserAssetDataSource::RemoveRootContentPathFromStateMachine

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4216 · function

```
void UContentBrowserAssetDataSource::RemoveRootContentPathFromStateMachine(const FString & InAssetPath)
```

AST · строки 4216–4242

```
4218 Объявляет — FCharacterNode* CurrentNode = &RootContentPathsTrie;
4220 Перебор — for (const TCHAR& Character : InAssetPath)
4222   Объявляет — const TCHAR LoweredCharacter = TChar<TCHAR>::ToLower(Character);
4223   Объявляет — uint32 Hash = GetTypeHash(LoweredCharacter);
4224   Объявляет — TPair<FCharacterNodePtr,int32>* NextNode = CurrentNode->NextNodes.FindByHash(Hash,LoweredCharacter);
4226   Если (!NextNode)
4228     Завершает вызов без значения
4231   Операция — --NextNode->Value
4232   Если (NextNode->Value == 0)
4234     Вызывает CurrentNode->NextNodes.RemoveByHash(Hash,LoweredCharacter)
4235     Завершает вызов без значения
4238   Записывает в CurrentNode значение NextNode->Key.Get()
4241 Записывает в CurrentNode->bIsEndOfAMountPoint значение false
```

<a id="sym-166708"></a>

## UContentBrowserAssetDataSource::OnExtendContentBrowserCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4244 · function

```
void UContentBrowserAssetDataSource::OnExtendContentBrowserCommands(TSharedRef<FUICommandList> InCommandList,FOnContentBrowserGetSelection InGetSelectionDelegate)
```

AST · строки 4244–4280

```
4246 Объявляет — const FContentBrowserAssetDataSourceCommands& AssetDataSourceCommands = FContentBrowserAssetDataSourceCommands::Get();
4248 Объявляет — using namespace UE::Editor::ContentBrowserAssetDataSource;
4250 Вызывает InCommandList->MapAction( AssetDataSourceCommands.CaptureThumbnail, FExecuteAction::CreateWeakLambda(this, [InGetSelectionDelegate]() { TArray<FAssetData> SelectedAssets; TArray<FString> SelectedFolders; InGetSelectionDelegate.ExecuteIfBound(SelectedAssets, SelectedFolders); const int32 Result = CaptureThumbnail(SelectedAssets); // Notify user FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get(); FNotificationInfo Info( FText::FormatOrdered( LOCTEXT("CaptureThumbnailNotification", "Capturing thumbnail(s) for {0} asset(s)"), FText::AsNumber(Result) ) ); Info.ExpireDuration = 4.f; NotificationManager.AddNotification(Info); } ), FCanExecuteAction::CreateWeakLambda(this, [InGetSelectionDelegate]()->bool { TArray<FAssetData> SelectedAssets; TArray<FString> SelectedFolders; InGetSelectionDelegate.ExecuteIfBound(SelectedAssets, SelectedFolders); return CanCaptureThumbnail(SelectedAssets); } ) )
```

<a id="sym-166709"></a>

## UContentBrowserAssetDataSource::OnExtendContentBrowserCommands::__anon070563d13702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4253 · function

```
UContentBrowserAssetDataSource::OnExtendContentBrowserCommands::__anon070563d13702()
```

Лямбда AST · строки 4253–4269

```
4252 Захват лямбды — [InGetSelectionDelegate]
4254 Объявляет — TArray<FAssetData> SelectedAssets;
4255 Объявляет — TArray<FString> SelectedFolders;
4256 Вызывает InGetSelectionDelegate.ExecuteIfBound(SelectedAssets, SelectedFolders)
4257 Объявляет — const int32 Result = CaptureThumbnail(SelectedAssets);
4260 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
4261 Объявляет — FNotificationInfo Info( FText::FormatOrdered( LOCTEXT("CaptureThumbnailNotification", "Capturing thumbnail(s) for {0} asset(s)"), FText::AsNumber(Result) ) );
4267 Записывает в Info.ExpireDuration значение 4.f
4268 Вызывает NotificationManager.AddNotification(Info)
```

<a id="sym-166710"></a>

## UContentBrowserAssetDataSource::OnExtendContentBrowserCommands::__anon070563d13802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4272 · function

```
bool UContentBrowserAssetDataSource::OnExtendContentBrowserCommands::__anon070563d13802()
```

Лямбда AST · строки 4272–4277

```
4271 Захват лямбды — [InGetSelectionDelegate]
4273 Объявляет — TArray<FAssetData> SelectedAssets;
4274 Объявляет — TArray<FString> SelectedFolders;
4275 Вызывает InGetSelectionDelegate.ExecuteIfBound(SelectedAssets, SelectedFolders)
4276 Возвращает CanCaptureThumbnail(SelectedAssets)
```

<a id="sym-166711"></a>

## UContentBrowserAssetDataSource::PathPassesCompiledDataFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4282 · function

```
bool UContentBrowserAssetDataSource::PathPassesCompiledDataFilter(const FContentBrowserCompiledAssetDataFilter & InFilter,const FName InInternalPath)
```

AST · строки 4282–4301

```
4284 Если (InFilter.ExcludedPackagePaths.Contains(InInternalPath))
4286   Возвращает false
4289 Объявляет — FNameBuilder PathStr(InInternalPath);
4290 Объявляет — FStringView Path(PathStr);
4292 Объявляет — auto PathPassesFilter = [Path](const FPathPermissionList& InPathFilter, const bool InRecursive) { return !InPathFilter.HasFiltering() || (InRecursive ? InPathFilter.PassesStartsWithFilter(Path, /*bAllowParentPaths*/true) : InPathFilter.PassesFilter(Path)); };
4297 Возвращает PathPassesFilter(InFilter.PackagePathsToInclude, InFilter.bRecursivePackagePathsToInclude) && PathPassesFilter(InFilter.PackagePathsToExclude, InFilter.bRecursivePackagePathsToExclude) && PathPassesFilter(InFilter.PathPermissionList, /*bRecursive*/ true) // PassesPathFilter && ContentBrowserDataUtils::PathPassesAttributeFilter(Path, 0, InFilter.ItemAttributeFilter)
```

<a id="sym-166712"></a>

## UContentBrowserAssetDataSource::PathPassesCompiledDataFilter::__anon070563d13902

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4293 · function

```
UContentBrowserAssetDataSource::PathPassesCompiledDataFilter::__anon070563d13902(const FPathPermissionList& InPathFilter, const bool InRecursive)
```

Лямбда AST · строки 4293–4295

```
4292 Захват лямбды — [Path]
4294 Возвращает !InPathFilter.HasFiltering() || (InRecursive ? InPathFilter.PassesStartsWithFilter(Path, /*bAllowParentPaths*/true) : InPathFilter.PassesFilter(Path))
```

<a id="sym-166713"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4303 · function

```
UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache()
```

Границы Ctags · строки 4303–4307

```
4305 Вызывает UContentBrowserAssetDataSource::OnAssetPathAddedDelegate.AddRaw(this, &UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathAdded)
4306 Вызывает UContentBrowserAssetDataSource::OnAssetPathRemovedDelegate.AddRaw(this, &UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathRemoved)
```

<a id="sym-166714"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::~FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4309 · function

```
UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::~FAssetDataSourceFilterCache()
```

Границы Ctags · строки 4309–4313

```
4311 Вызывает UContentBrowserAssetDataSource::OnAssetPathAddedDelegate.RemoveAll(this)
4312 Вызывает UContentBrowserAssetDataSource::OnAssetPathRemovedDelegate.RemoveAll(this)
```

<a id="sym-166715"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::GetCachedCompiledInternalPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4315 · function

```
bool UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::GetCachedCompiledInternalPaths(const FContentBrowserDataFilter & InFilter,FName InVirtualPath,TSet<FName> & OutCompiledInternalPath) const
```

Границы Ctags · строки 4315–4331

```
4318 Если (InFilter.CacheID && InFilter.bRecursivePaths)
4320   Если (const FCachedDataPerID* CachedCompiledPathsForID = CachedCompiledInternalPaths.Find(InFilter.CacheID))
4322     Если (const TSet<FName>* CompiledPaths = CachedCompiledPathsForID->InternalPaths.Find(InVirtualPath))
4324       Записывает в OutCompiledInternalPath значение *CompiledPaths
4325       Возвращает true
4330 Возвращает false
```

<a id="sym-166716"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::CacheCompiledInternalPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4333 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::CacheCompiledInternalPaths(const FContentBrowserDataFilter & InFilter,FName InVirtualPath,const TSet<FName> & CompiledInternalPaths)
```

Границы Ctags · строки 4333–4342

```
4336 Если (InFilter.CacheID && InFilter.bRecursivePaths)
4338   Объявляет — FCachedDataPerID& CachedCompiledPathsForID = CachedCompiledInternalPaths.FindOrAdd(InFilter.CacheID);
4339   Вызывает CachedCompiledPathsForID.InternalPaths.Add(InVirtualPath, CompiledInternalPaths)
4340   Записывает в CachedCompiledPathsForID.ItemAttributeFilter значение InFilter.ItemAttributeFilter
```

<a id="sym-166717"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::RemoveUnusedCachedData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4344 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::RemoveUnusedCachedData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

Передаёт управление ClearCachedData с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4344–4348

```
4347 Вызывает ClearCachedData(IDOwner)
```

<a id="sym-166718"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::ClearCachedData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4350 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::ClearCachedData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

Передаёт управление CachedCompiledInternalPaths.Remove с аргументами IDOwner. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4350–4353

```
4352 Вызывает CachedCompiledInternalPaths.Remove(IDOwner)
```

<a id="sym-166719"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::Reset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4355 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::Reset()
```

Передаёт управление CachedCompiledInternalPaths.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4355–4358

```
4357 Вызывает CachedCompiledInternalPaths.Reset()
```

<a id="sym-166720"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4360 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathAdded(FName Path,FStringView PathString,uint32 PathHash,FName ParentPath,uint32 ParentPathHash,int32 PathDepth)
```

Границы Ctags · строки 4360–4375

```
4362 Перебор — for (TPair<FContentBrowserDataFilterCacheID, FCachedDataPerID>& CachedCompiledInternalPath : CachedCompiledInternalPaths)
4364   Если (ContentBrowserDataUtils::PathPassesAttributeFilter(PathString, PathDepth, CachedCompiledInternalPath.Value.ItemAttributeFilter))
4366     Перебор — for (TPair<FName, TSet<FName>>& CachedPaths : CachedCompiledInternalPath.Value.InternalPaths)
4368       Если (CachedPaths.Value.ContainsByHash(ParentPathHash, ParentPath))
4370         Вызывает CachedPaths.Value.AddByHash(PathHash, Path)
```

<a id="sym-166721"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSource.cpp, строка 4377 · function

```
void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathRemoved(FName Path,uint32 PathHash)
```

Границы Ctags · строки 4377–4386

```
4379 Перебор — for (TPair<FContentBrowserDataFilterCacheID, FCachedDataPerID>& CachedCompiledInternalPath : CachedCompiledInternalPaths)
4381   Перебор — for (TPair<FName, TSet<FName>>& CachedPaths : CachedCompiledInternalPath.Value.InternalPaths)
4383     Вызывает CachedPaths.Value.RemoveByHash(PathHash, Path)
```

<a id="sym-166722"></a>

## FContentBrowserAssetDataSourceCommands::FContentBrowserAssetDataSourceCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceCommands.cpp, строка 7 · function

```
FContentBrowserAssetDataSourceCommands::FContentBrowserAssetDataSourceCommands()
```

AST · строки 7–14

```
8 Инициализирует — : TCommands<FContentBrowserAssetDataSourceCommands>( TEXT("ContentBrowserAssetDataSource"), LOCTEXT("ContentBrowserAssetDataSource", "Content Browser Asset Data Source"), NAME_None, FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-166723"></a>

## FContentBrowserAssetDataSourceCommands::RegisterCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceCommands.cpp, строка 16 · function

```
void FContentBrowserAssetDataSourceCommands::RegisterCommands()
```

AST · строки 16–25

```
18 Вызывает UI_COMMAND( CaptureThumbnail, "Capture Thumbnail", "Captures a custom thumbnail from the active viewport for the selected asset(s)", EUserInterfaceActionType::Button, FInputChord(EKeys::T, EModifierKey::Control | EModifierKey::Shift) )
```

<a id="sym-166724"></a>

## FContentBrowserAssetDataSourceCommands::FContentBrowserAssetDataSourceCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceCommands.h, строка 11 · prototype

```
FContentBrowserAssetDataSourceCommands::FContentBrowserAssetDataSourceCommands()
```

[Разбор связанной реализации](symbols-0167.md#sym-166722)

<a id="sym-166725"></a>

## FContentBrowserAssetDataSourceCommands::RegisterCommands

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceCommands.h, строка 14 · prototype

```
void FContentBrowserAssetDataSourceCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0167.md#sym-166723)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-166726"></a>

## FContentBrowserAssetDataSourceModule::StartupModule

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceModule.cpp, строка 11 · function

```
void FContentBrowserAssetDataSourceModule::StartupModule()
```

AST · строки 11–20

```
13 Если (GIsEditor && !IsRunningCommandlet())
15   Вызывает AssetDataSource.Reset(NewObject<UContentBrowserAssetDataSource>(GetTransientPackage(), "AssetData"))
16   Вызывает AssetDataSource->Initialize()
18   Вызывает FContentBrowserAssetDataSourceCommands::Register()
```

<a id="sym-166727"></a>

## FContentBrowserAssetDataSourceModule::ShutdownModule

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceModule.cpp, строка 22 · function

```
void FContentBrowserAssetDataSourceModule::ShutdownModule()
```

AST · строки 22–29

```
24 Если (GIsEditor && !IsRunningCommandlet())
26   Вызывает AssetDataSource.Reset()
27   Вызывает FContentBrowserAssetDataSourceCommands::Unregister()
```

<a id="sym-166728"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FContentBrowserAssetDataSourceModule,ContentBrowserAssetDataSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-166729"></a>

## UE::Editor::ContentBrowserAssetDataSource::CaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceUtils.cpp, строка 11 · function

```
int32 UE::Editor::ContentBrowserAssetDataSource::CaptureThumbnail(const TArray<FAssetData> & InAssets)
```

Границы Ctags · строки 11–49

```
13 Если (InAssets.IsEmpty())
15   Возвращает 0
18 Если (!GCurrentLevelEditingViewportClient)
20   Возвращает 0
23 Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
24 Если (!Viewport)
26   Возвращает 0
31 Объявляет — FLevelEditorViewportClient* CachedViewportClient = GCurrentLevelEditingViewportClient;
34 Записывает в GCurrentLevelEditingViewportClient значение nullptr
35 Вызывает Viewport->Draw()
37 Вызывает AssetViewUtils::CaptureThumbnailFromViewport(Viewport, InAssets)
40 Если (!GCurrentLevelEditingViewportClient)
42   Записывает в GCurrentLevelEditingViewportClient значение CachedViewportClient
45 Вызывает Viewport->Draw()
48 Возвращает InAssets.Num()
```

<a id="sym-166730"></a>

## UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceUtils.cpp, строка 51 · function

```
bool UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail(const TArray<FAssetData> & InAssets)
```

Границы Ctags · строки 51–69

```
53 Если (GCurrentLevelEditingViewportClient == nullptr)
55   Возвращает false
58 Объявляет — FAssetToolsModule* AssetToolsModule = FModuleManager::LoadModulePtr<FAssetToolsModule>("AssetTools");
59 Если (!AssetToolsModule)
61   Возвращает false
64 Возвращает InAssets.ContainsByPredicate([AssetToolsModule](const FAssetData& InAsset) { return AssetToolsModule->Get().AssetUsesGenericThumbnail(InAsset); } )
```

<a id="sym-166731"></a>

## UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail::__anon5bc56c220102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserAssetDataSourceUtils.cpp, строка 65 · function

```
UE::Editor::ContentBrowserAssetDataSource::CanCaptureThumbnail::__anon5bc56c220102(const FAssetData& InAsset)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [AssetToolsModule]
66 Возвращает AssetToolsModule->Get().AssetUsesGenericThumbnail(InAsset)
```

<a id="sym-166732"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserUtils.h, строка 12 · function

```
bool UE::Editor::ContentBrowser::IsNewStyleEnabled()
```

AST · строки 12–25

```
14 Объявляет — static bool bIsNewStyleEnabled = false;
15 Вызывает UE_CALL_ONCE([&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); bIsNewStyleEnabled = CVar->GetBool(); } })
24 Возвращает bIsNewStyleEnabled
```

<a id="sym-166733"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon88ae8cfc0102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/ContentBrowserUtils.h, строка 16 · function

```
UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon88ae8cfc0102()
```

Лямбда AST · строки 16–22

```
15 Захват лямбды — [&]
17 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
19   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
20   Записывает в bIsNewStyleEnabled значение CVar->GetBool()
```

<a id="sym-166734"></a>

## FFactoryItem::FFactoryItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 31 · function

```
FFactoryItem::FFactoryItem(UFactory & InFactory,const FText & InDisplayName)
```

AST · строки 31–35

```
32 Инициализирует — : Factory(InFactory) , DisplayName(InDisplayName)
34 Пустое тело функции.
```

<a id="sym-166735"></a>

## FCategoryChildren::FCategoryChildren

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 48 · function

```
FCategoryChildren::FCategoryChildren(FName InSubCategoryName,TSharedPtr<FCategorySubMenuItem> InSubMenuItem)
```

AST · строки 48–51

```
49 Инициализирует — : SubCategoryName(InSubCategoryName) , SubMenuItem(InSubMenuItem)
51 Пустое тело функции.
```

<a id="sym-166736"></a>

## FFactoryInfo::FFactoryInfo

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 59 · function

```
FFactoryInfo::FFactoryInfo(const FFactoryItem & InFactory)
```

AST · строки 59–62

```
60 Инициализирует — : Factory(InFactory) , SubSectionName(FText::GetEmpty())
62 Пустое тело функции.
```

<a id="sym-166737"></a>

## FFactoryInfo::FFactoryInfo

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 64 · function

```
FFactoryInfo::FFactoryInfo(const FFactoryItem & InFactory,const FText & InSubSectionName)
```

AST · строки 64–67

```
65 Инициализирует — : Factory(InFactory) , SubSectionName(InSubSectionName)
67 Пустое тело функции.
```

<a id="sym-166738"></a>

## FCategorySubMenuItem::GenerateChildrenSubMenuItemArray

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 81 · function

```
void FCategorySubMenuItem::GenerateChildrenSubMenuItemArray(TArray<TSharedPtr<FCategorySubMenuItem>> & OutSubMenuItems)
```

AST · строки 81–90

```
83 Перебор — for (const FCategoryChildren& Child : Children)
85   Если (Child.SubMenuItem.IsValid())
87     Вызывает OutSubMenuItems.Add(Child.SubMenuItem)
```

<a id="sym-166739"></a>

## FCategorySubMenuItem::SortSubMenus

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 92 · function

```
void FCategorySubMenuItem::SortSubMenus(const FText & InMainCategory,FCategorySubMenuItem * SubMenu=nullptr)
```

AST · строки 92–128

```
94 Если (!SubMenu)
96   Записывает в SubMenu значение this
100 Вызывает SubMenu->Factories.Sort([InMainCategory](const FFactoryInfo& A, const FFactoryInfo& B) -> bool { if (A.SubSectionName.CompareTo(B.SubSectionName) == 0) { return A.Factory.DisplayName.CompareToCaseIgnored(B.Factory.DisplayName) < 0; } if (B.SubSectionName.CompareToCaseIgnored(InMainCategory) == 0) { return false; } if (A.SubSectionName.CompareToCaseIgnored(InMainCategory) == 0) { return true; } return A.SubSectionName.CompareTo(B.SubSectionName) < 0; })
120 Перебор — for (FCategoryChildren& Child : SubMenu->Children)
122   Если (Child.SubMenuItem.IsValid())
124     Объявляет — FCategorySubMenuItem* MenuData = Child.SubMenuItem.Get();
125     Вызывает SortSubMenus(InMainCategory, MenuData)
```

<a id="sym-166740"></a>

## FCategorySubMenuItem::SortSubMenus::__anon486ab12b0102

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 101 · function

```
bool FCategorySubMenuItem::SortSubMenus::__anon486ab12b0102(const FFactoryInfo& A, const FFactoryInfo& B)
```

Лямбда AST · строки 101–118

```
100 Захват лямбды — [InMainCategory]
102 Если (A.SubSectionName.CompareTo(B.SubSectionName) == 0)
104   Возвращает A.Factory.DisplayName.CompareToCaseIgnored(B.Factory.DisplayName) < 0
107 Если (B.SubSectionName.CompareToCaseIgnored(InMainCategory) == 0)
109   Возвращает false
112 Если (A.SubSectionName.CompareToCaseIgnored(InMainCategory) == 0)
114   Возвращает true
117 Возвращает A.SubSectionName.CompareTo(B.SubSectionName) < 0
```

<a id="sym-166741"></a>

## GetNewAssetFactories

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 132 · function

```
const TArray<UFactory * > GetNewAssetFactories()
```

AST · строки 132–140

```
134 Вызывает QUICK_SCOPE_CYCLE_COUNTER(GetNewAssetFactories)
136 Объявляет — static const FName NAME_AssetTools = "AssetTools";
137 Объявляет — const IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(NAME_AssetTools).Get();
139 Возвращает AssetTools.GetNewAssetFactories()
```

<a id="sym-166742"></a>

## FindFactoriesInCategory

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 149 · function

```
TArray<FFactoryItem> FindFactoriesInCategory(const TArray<UFactory * > & Factories,EAssetTypeCategories::Type AssetTypeCategory,bool FindFirstOnly)
```

AST · строки 149–172

```
151 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FindFactoriesInCategory)
153 Объявляет — TArray<FFactoryItem> FactoriesInThisCategory;
155 Перебор — for (UFactory* Factory : Factories)
157   Вызывает QUICK_SCOPE_CYCLE_COUNTER(GetMenuCategories)
159   Объявляет — const uint32 FactoryCategories = Factory->GetMenuCategories();
160   Если (FactoryCategories & AssetTypeCategory)
162     Вызывает FactoriesInThisCategory.Emplace(*Factory, Factory->GetDisplayName())
164     Если (FindFirstOnly)
166       Возвращает FactoriesInThisCategory
171 Возвращает FactoriesInThisCategory
```

<a id="sym-166743"></a>

## FindFactoriesInCategory

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 180 · function

```
TArray<FFactoryItem> FindFactoriesInCategory(EAssetTypeCategories::Type AssetTypeCategory,bool FindFirstOnly)
```

AST · строки 180–183

```
182 Возвращает FindFactoriesInCategory(GetNewAssetFactories(), AssetTypeCategory, FindFirstOnly)
```

<a id="sym-166744"></a>

## SFactoryMenuEntry::SLATE_BEGIN_ARGS

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 189 · function

```
SFactoryMenuEntry::SLATE_BEGIN_ARGS(SFactoryMenuEntry)
```

AST · строки 189–192

```
190 Инициализирует — : _IconContainerSize(32, 32) , _IconSize(28, 28)
192 Пустое тело функции.
```

<a id="sym-166745"></a>

## SFactoryMenuEntry::SLATE_ARGUMENT

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 193 · function

```
SFactoryMenuEntry::SLATE_ARGUMENT(FVector2D,IconContainerSize)
```

Границы Ctags · строки 193–264

```
205 Объявляет — const TSharedPtr<SWidget> IconContainer = SNew(SAssetMenuIcon, Factory->GetSupportedClass(), UE::Editor::ContentBrowser::IsNewStyleEnabled() ? Factory->GetNewAssetIconOverride() : Factory->GetNewAssetThumbnailOverride()) .IconContainerSize(InArgs._IconContainerSize) .IconSize(InArgs._IconSize);
212 Объявляет — static const FMargin IconSlotPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(2, 0, 3, 0) // Consistent with SMenuEntryBlock::BuildMenuEntryWidget, but accounts for icon size that is larger than the default : FMargin(0, 0, 0, 1);
216 Объявляет — static const FMargin LabelSlotPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(4, 0, 6, 0) // Consistent with SMenuEntryBlock::BuildMenuEntryWidget : FMargin(4, 0, 4, 0);
221 Объявляет — static constexpr float VerticalEntryPadding = 4.0f;
224 Объявляет — static constexpr float DefaultMenuIconSize = 14.0f;
227 Объявляет — static const float VerticalPaddingAdjustment = ((InArgs._IconContainerSize.Y - DefaultMenuIconSize) / 2.0f) - VerticalEntryPadding;
229 Объявляет — static const FMargin ChildSlotPadding = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(0, -VerticalPaddingAdjustment, 0, -VerticalPaddingAdjustment) // Offset to align with regular menu entries : FMargin(0);
233 Операция — ChildSlot .Padding(ChildSlotPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(IconSlotPadding) .VAlign(VAlign_Center) .AutoWidth() [ IconContainer.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(LabelSlotPadding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FMargin(0) : FMargin(0, 0, 0, 1)) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("LevelViewportContextMenu.AssetLabel.Text.Font")) .Text(Factory->GetDisplayName()) ] ] ]
263 Вызывает SetToolTip(IDocumentation::Get()->CreateToolTip(Factory->GetToolTip(), nullptr, Factory->GetToolTipDocumentationPage(), Factory->GetToolTipDocumentationExcerpt()))
```

<a id="sym-166746"></a>

## FNewAssetContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 267 · function

```
void FNewAssetContextMenu::MakeContextMenu(UToolMenu * Menu,const TArray<FName> & InSelectedAssetPaths,const FOnImportAssetRequested & InOnImportAssetRequested,const FOnNewAssetRequested & InOnNewAssetRequested)
```

AST · строки 267–422

```
274 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ContentBrowser_MakeNewAssetContextMenu)
276 Если (InSelectedAssetPaths.Num() == 0)
278   Завершает вызов без значения
281 Объявляет — static const FName NAME_AssetTools = "AssetTools";
282 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(NAME_AssetTools);
286 Объявляет — TArray<FString> SelectedAssetPathStrs;
287 Перебор — for (const FName& SelectedPath : InSelectedAssetPaths)
289   Вызывает SelectedAssetPathStrs.Add(SelectedPath.ToString())
292 Если (!AssetToolsModule.Get().AllPassWritableFolderFilter(SelectedAssetPathStrs))
294   Завершает вызов без значения
298 Объявляет — const FCanExecuteAction CanExecuteAssetActionsDelegate = FCanExecuteAction::CreateLambda([NumSelectedAssetPaths = InSelectedAssetPaths.Num()]() { // We can execute asset actions when we only have a single asset path selected return NumSelectedAssetPaths == 1; });
304 Объявляет — const FName FirstSelectedPath = (InSelectedAssetPaths.Num() > 0) ? InSelectedAssetPaths[0] : FName();
307 Если (InOnImportAssetRequested.IsBound() && !FirstSelectedPath.IsNone())
309   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ContentBrowser_ImportSection)
312   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("ContentBrowserGetContent");
313   Записывает в Section.AddMenuEntry( "ImportAsset", LOCTEXT("ImportAsset", "Import to Current Folder"), LOCTEXT("ImportAssetTooltip_NewAsset", "Imports an asset from file to this folder."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import"), FUIAction( FExecuteAction::CreateStatic(&FNewAssetContextMenu::ExecuteImportAsset, InOnImportAssetRequested, FirstSelectedPath), CanExecuteAssetActionsDelegate ) ).InsertPosition значение FToolMenuInsert(NAME_None, EToolMenuInsertType::First)
327 Если (InOnNewAssetRequested.IsBound())
330   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
332     Объявляет — FToolMenuSection& Section = Menu->AddSection("ContentBrowserNewAsset", LOCTEXT("CreateAssetsMenuHeading", "Create"));
337   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ContentBrowser_BasicSection)
339   Объявляет — const FText CreateBasicAssetSectionLabel = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FText::GetEmpty() : LOCTEXT("CreateBasicAssetsMenuHeading", "Create Basic Asset");
344   Объявляет — FToolMenuSection& Section = Menu->AddSection("ContentBrowserNewBasicAsset", CreateBasicAssetSectionLabel);
346   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
349     Вызывает Section.AddSeparator(NAME_None)
352   Вызывает CreateNewAssetMenuCategory( Menu, "ContentBrowserNewBasicAsset", EAssetTypeCategories::Basic, FirstSelectedPath, InOnNewAssetRequested, CanExecuteAssetActionsDelegate )
366   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ContentBrowser_AdvancedSection)
368   Объявляет — const FText CreateAdvancedAssetSectionLabel = UE::Editor::ContentBrowser::IsNewStyleEnabled() ? FText::GetEmpty() : LOCTEXT("CreateAdvancedAssetsMenuHeading", "Create Advanced Asset");
373   Объявляет — FToolMenuSection& Section = Menu->AddSection("ContentBrowserNewAdvancedAsset", CreateAdvancedAssetSectionLabel);
375   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
378     Вызывает Section.AddSeparator(NAME_None)
381   Объявляет — TArray<FAdvancedAssetCategory> AdvancedAssetCategories;
382   Вызывает AssetToolsModule.Get().GetAllAdvancedAssetCategories(AdvancedAssetCategories)
383   Вызывает AdvancedAssetCategories.Sort([](const FAdvancedAssetCategory& A, const FAdvancedAssetCategory& B) { return (A.CategoryName.CompareToCaseIgnored(B.CategoryName) < 0); })
387   Объявляет — const IAssetTools& AssetTools = AssetToolsModule.Get();
388   Объявляет — const TArray<UFactory*> NewAssetFactories = AssetTools.GetNewAssetFactories();
391   Перебор — for (const FAdvancedAssetCategory& AdvancedAssetCategory : AdvancedAssetCategories)
393     Объявляет — const bool FindFirstOnly = true;
394     Объявляет — TArray<FFactoryItem> Factories = FindFactoriesInCategory(NewAssetFactories, AdvancedAssetCategory.CategoryType, FindFirstOnly);
395     Если (Factories.Num() > 0)
397       Объявляет — FToolMenuEntry& SubMenuEntry = Section.AddSubMenu( NAME_None, AdvancedAssetCategory.CategoryName, FText::GetEmpty(), FNewToolMenuDelegate::CreateStatic( &FNewAssetContextMenu::CreateNewAssetMenuCategory, FName("Section"), AdvancedAssetCategory.CategoryType, FirstSelectedPath, InOnNewAssetRequested, FCanExecuteAction() // We handle this at this level, rather than at the sub-menu item level ), FUIAction( FExecuteAction(), CanExecuteAssetActionsDelegate ), EUserInterfaceActionType::Button );
417       Записывает в SubMenuEntry.SubMenuData.Style.StyleName значение "ContentBrowser.AddNewMenu"
```

<a id="sym-166747"></a>

## FNewAssetContextMenu::MakeContextMenu::__anon486ab12b0202

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 299 · function

```
FNewAssetContextMenu::MakeContextMenu::__anon486ab12b0202()
```

Лямбда AST · строки 299–302

```
298 Захват лямбды — [NumSelectedAssetPaths = InSelectedAssetPaths.Num()]
301 Возвращает NumSelectedAssetPaths == 1
```

<a id="sym-166748"></a>

## FNewAssetContextMenu::MakeContextMenu::__anon486ab12b0302

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 383 · function

```
FNewAssetContextMenu::MakeContextMenu::__anon486ab12b0302(const FAdvancedAssetCategory& A, const FAdvancedAssetCategory& B)
```

Лямбда AST · строки 383–385

```
383 Захват лямбды — []
384 Возвращает (A.CategoryName.CompareToCaseIgnored(B.CategoryName) < 0)
```

<a id="sym-166749"></a>

## FNewAssetContextMenu::CreateNewAssetMenuCategory

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 424 · function

```
void FNewAssetContextMenu::CreateNewAssetMenuCategory(UToolMenu * Menu,FName SectionName,EAssetTypeCategories::Type AssetTypeCategory,FName InPath,FOnNewAssetRequested InOnNewAssetRequested,FCanExecuteAction InCanExecuteAction)
```

AST · строки 424–588

```
427 Объявляет — const bool FindFirstOnly = false;
428 Объявляет — TArray<FFactoryItem> FactoriesInThisCategory = FindFactoriesInCategory(AssetTypeCategory, FindFirstOnly);
429 Если (FactoriesInThisCategory.Num() == 0)
431   Завершает вызов без значения
434 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
435 Объявляет — TArray<FAdvancedAssetCategory> CategoryNames;
436 Вызывает AssetToolsModule.Get().GetAllAdvancedAssetCategories(CategoryNames)
437 Объявляет — FAdvancedAssetCategory* Category = CategoryNames.FindByPredicate([AssetTypeCategory](const FAdvancedAssetCategory& InAdvancedCategory) { return InAdvancedCategory.CategoryType == AssetTypeCategory; });
442 Объявляет — FName CategoryName = Category ? FName(Category->CategoryName.BuildSourceString()) : FName(TEXT("Misc"));
444 Объявляет — TSharedPtr<FCategorySubMenuItem> ParentMenuData = MakeShared<FCategorySubMenuItem>();
445 Перебор — for (FFactoryItem& Item : FactoriesInThisCategory)
447   Объявляет — FCategorySubMenuItem* SubMenu = ParentMenuData.Get();
449   Если (AssetTypeCategory == EAssetTypeCategories::Basic)
451     Вызывает SubMenu->Factories.Add(FFactoryInfo(Item))
452     Переходит к следующей итерации — continue;
455   Объявляет — TArray<FAssetCategoryPath> CategoryPaths = Item.Factory.GetAssetMenuPathsForCategory(CategoryName);
458   Если (CategoryPaths.IsEmpty())
461     Объявляет — const TArray<FText> SubCategories = Item.Factory.GetMenuCategorySubMenus();
462     Если (!SubCategories.IsEmpty())
464       Перебор — for (const FText& SubCategory : SubCategories)
466         Вызывает CategoryPaths.Add(FAssetCategoryPath(FText::FromName(CategoryName), SubCategory))
469     Иначе
471       Вызывает CategoryPaths.Add(FAssetCategoryPath(FText::FromName(CategoryName)))
476   Объявляет — TArray<FText> SubCategoriesSection;
478   Перебор — for (const FAssetCategoryPath& CategoryPath : CategoryPaths)
480     Объявляет — TArray<FCategoryPath> OutSubCategories;
481     Вызывает CategoryPath.GetSubCategoriesInfo(OutSubCategories)
483     Вызывает SubCategoriesSection.Empty()
484     Записывает в SubMenu значение ParentMenuData.Get()
487     Если (OutSubCategories.IsEmpty())
489       Вызывает OutSubCategories.Add(FCategoryPath(LOCTEXT("BasicSectionName", "Basic"), ECategoryMenuType::Section))
492     Перебор — for (FCategoryPath SubCategory : OutSubCategories)
495       Если (SubMenu != ParentMenuData.Get() && SubMenu->CategoryMenuType == ECategoryMenuType::Menu)
497         Вызывает SubCategoriesSection.Empty()
500       Объявляет — const FString SourceString = SubCategory.GetSubMenuName().BuildSourceString();
501       Объявляет — const FName SourceName = FName(SourceString);
502       Объявляет — const FText SubCategorySectionName = SubCategory.GetSubMenuName();
503       Если (!SubCategorySectionName.IsEmpty())
505         Вызывает SubCategoriesSection.Add(SubCategorySectionName)
508       Объявляет — FCategoryChildren* SubMenuData = SubMenu->Children.FindByPredicate( [SourceName, CategoryType = SubCategory.GetCategoryMenuType()] (const FCategoryChildren& InCategoryChild) { // Get the entry that match the name and type return InCategoryChild.SubCategoryName == SourceName && InCategoryChild.SubMenuItem.IsValid() && InCategoryChild.SubMenuItem->CategoryMenuType == CategoryType; });
518       Если (SubMenuData)
520         Записывает в SubMenu значение SubMenuData->SubMenuItem.Get()
522       Иначе
524         Объявляет — TSharedPtr<FCategorySubMenuItem> NewSubMenu = MakeShared<FCategorySubMenuItem>();
525         Записывает в NewSubMenu->Name значение SubCategory.GetSubMenuName()
526         Записывает в NewSubMenu->CategoryMenuType значение SubCategory.GetCategoryMenuType()
527         Вызывает SubMenu->Children.Add(FCategoryChildren(SourceName, NewSubMenu))
528         Записывает в SubMenu значение NewSubMenu.Get()
533     Если (SubCategoriesSection.IsEmpty())
535       Вызывает SubMenu->Factories.Add(FFactoryInfo(Item, FText::FromName(CategoryName)))
537     Иначе
539       Перебор — for (const FText& SubCategorySection : SubCategoriesSection)
541         Вызывает SubMenu->Factories.Add(FFactoryInfo(Item, SubCategorySection))
546 Вызывает ParentMenuData->SortSubMenus(FText::FromName(CategoryName))
549 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
550 Перебор — for (const FContentBrowserModule::FWizard& Wizard : ContentBrowserModule.GetWizards())
552   Если (Wizard.CategoryPath.CategoryType == AssetTypeCategory)
554     Объявляет — FCategorySubMenuItem* SubMenu = ParentMenuData.Get();
556     Объявляет — const FString SourceString = Wizard.CategoryPath.CategoryName.BuildSourceString();
557     Объявляет — const FName SourceName = FName(SourceString);
558     Объявляет — FCategoryChildren* SubMenuData = SubMenu->Children.FindByPredicate([SourceName] (const FCategoryChildren& InCategoryChild) { // Get the entry that match the name and type return InCategoryChild.SubCategoryName == SourceName && InCategoryChild.SubMenuItem.IsValid() && // Wizard do not currently support the menu type or sub section name so consider them all in the menu category which was the default before InCategoryChild.SubMenuItem->CategoryMenuType == ECategoryMenuType::Menu; });
567     Если (SubMenuData && SubMenuData->SubMenuItem.IsValid())
569       Записывает в SubMenu значение SubMenuData->SubMenuItem.Get()
571     Иначе
573       Объявляет — TSharedPtr<FCategorySubMenuItem> NewSubMenu = MakeShared<FCategorySubMenuItem>();
574       Записывает в NewSubMenu->Name значение Wizard.CategoryPath.CategoryName
575       Вызывает SubMenu->Children.Add(FCategoryChildren(SourceName, NewSubMenu))
576       Записывает в SubMenu значение NewSubMenu.Get()
579     Объявляет — FWizardItem& WizardItem = SubMenu->Wizards.AddDefaulted_GetRef();
580     Записывает в WizardItem.DisplayName значение Wizard.DisplayName
581     Записывает в WizardItem.Description значение Wizard.Description
582     Записывает в WizardItem.Icon значение Wizard.Icon
583     Записывает в WizardItem.OnClicked значение Wizard.OnOpen
587 Вызывает CreateNewAssetMenus(Menu, SectionName, ParentMenuData, InPath, InOnNewAssetRequested, InCanExecuteAction)
```

<a id="sym-166750"></a>

## FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0402

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 438 · function

```
FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0402(const FAdvancedAssetCategory& InAdvancedCategory)
```

Лямбда AST · строки 438–440

```
437 Захват лямбды — [AssetTypeCategory]
439 Возвращает InAdvancedCategory.CategoryType == AssetTypeCategory
```

<a id="sym-166751"></a>

## FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0502

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 511 · function

```
FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0502(const FCategoryChildren& InCategoryChild)
```

Лямбда AST · строки 511–516

```
509 Захват лямбды — [SourceName, CategoryType = SubCategory.GetCategoryMenuType()]
513 Возвращает InCategoryChild.SubCategoryName == SourceName && InCategoryChild.SubMenuItem.IsValid() && InCategoryChild.SubMenuItem->CategoryMenuType == CategoryType
```

<a id="sym-166752"></a>

## FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0602

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 559 · function

```
FNewAssetContextMenu::CreateNewAssetMenuCategory::__anon486ab12b0602(const FCategoryChildren& InCategoryChild)
```

Лямбда AST · строки 559–565

```
558 Захват лямбды — [SourceName]
561 Возвращает InCategoryChild.SubCategoryName == SourceName && InCategoryChild.SubMenuItem.IsValid() && // Wizard do not currently support the menu type or sub section name so consider them all in the menu category which was the default before InCategoryChild.SubMenuItem->CategoryMenuType == ECategoryMenuType::Menu
```

<a id="sym-166753"></a>

## FNewAssetContextMenu::CreateNewAssetMenus

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 590 · function

```
void FNewAssetContextMenu::CreateNewAssetMenus(UToolMenu * Menu,FName SectionName,TSharedPtr<FCategorySubMenuItem> SubMenuData,FName InPath,FOnNewAssetRequested InOnNewAssetRequested,FCanExecuteAction InCanExecuteAction)
```

AST · строки 590–755

```
592 Вызывает QUICK_SCOPE_CYCLE_COUNTER(CreateNewAssetMenus)
594 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(SectionName);
596 Перебор — for (const FWizardItem& WizardItem : SubMenuData->Wizards)
598   Вызывает Section.AddMenuEntry( NAME_None, WizardItem.DisplayName, WizardItem.Description, WizardItem.Icon, FUIAction(FExecuteAction::CreateLambda([WizardItem]() { WizardItem.OnClicked.ExecuteIfBound(); })))
609 Если (!SubMenuData->Wizards.IsEmpty())
611   Вызывает Section.AddSeparator(NAME_None)
614 Перебор — for (const FFactoryInfo& FactoryInfo : SubMenuData->Factories)
616   Объявляет — FToolMenuSection* SectionToUse = &Section;
618   Если (!FactoryInfo.SubSectionName.IsEmpty())
620     Объявляет — const FName EntrySectionName = FName(FactoryInfo.SubSectionName.BuildSourceString());
621     Записывает в SectionToUse значение &Menu->FindOrAddSection(EntrySectionName, FactoryInfo.SubSectionName)
623     Записывает в SectionToUse->Label значение FactoryInfo.SubSectionName
626   Объявляет — const FFactoryItem& FactoryItem = FactoryInfo.Factory;
628   Объявляет — TWeakObjectPtr<UClass> WeakFactoryClass = FactoryItem.Factory.GetClass();
630   Объявляет — FName AssetTypeName;
632   Если (UClass* SupportedClass = FactoryItem.Factory.GetSupportedClass())
634     Записывает в AssetTypeName значение SupportedClass->GetFName()
637   Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
639     Объявляет — static constexpr uint32 IconContainerSize = 24;
640     Объявляет — static constexpr uint32 IconSize = 16;
642     Объявляет — FToolMenuEntry& Entry = SectionToUse->AddEntry( FToolMenuEntry::InitMenuEntry( NAME_None, FUIAction( FExecuteAction::CreateStatic(&FNewAssetContextMenu::ExecuteNewAsset, InOnNewAssetRequested, InPath, WeakFactoryClass), InCanExecuteAction ), SNew(SFactoryMenuEntry, &FactoryItem.Factory) .IconContainerSize(FVector2D(IconContainerSize, IconContainerSize)) .IconSize(FVector2D(IconSize, IconSize)) .AddMetaData<FTagMetaData>(FTagMetaData(AssetTypeName))) );
655     Записывает в Entry.SubMenuData.Style.StyleName значение "ContentBrowser.AddNewMenu"
657   Иначе
659     Вызывает SectionToUse->AddEntry( FToolMenuEntry::InitMenuEntry( NAME_None, FUIAction( FExecuteAction::CreateStatic(&FNewAssetContextMenu::ExecuteNewAsset, InOnNewAssetRequested, InPath, WeakFactoryClass), InCanExecuteAction ), SNew(SFactoryMenuEntry, &FactoryItem.Factory) .AddMetaData<FTagMetaData>(FTagMetaData(AssetTypeName))) )
672 Если (SubMenuData->Children.Num() == 0)
674   Завершает вызов без значения
677 Объявляет — TArray<TSharedPtr<FCategorySubMenuItem>> SortedMenus;
678 Вызывает SubMenuData->GenerateChildrenSubMenuItemArray(SortedMenus)
679 Объявляет — FText BasicSection = LOCTEXT("BasicSection", "Basic");
680 Вызывает SortedMenus.Sort([BasicSection](const TSharedPtr<FCategorySubMenuItem>& A, const TSharedPtr<FCategorySubMenuItem>& B) -> bool { // Basic section should always be on top if (B->Name.CompareToCaseIgnored(BasicSection) == 0) { return false; } // Basic section should always be on top if (A->Name.CompareToCaseIgnored(BasicSection) == 0) { return true; } // SubMenus should go after sections if (A->CategoryMenuType != B->CategoryMenuType) { return A->CategoryMenuType == ECategoryMenuType::Section; } return A->Name.CompareToCaseIgnored(B->Name) < 0; })
703 Объявляет — bool bWasSeparatorAdded = false;
704 Перебор — for (TSharedPtr<FCategorySubMenuItem>& ChildMenuData : SortedMenus)
706   Вызывает check(ChildMenuData.IsValid())
708   Если (ChildMenuData->CategoryMenuType == ECategoryMenuType::Section)
710     Объявляет — const FName SeparatorName = FName(ChildMenuData->Name.BuildSourceString());
711     Вызывает CreateNewAssetMenus( Menu, SeparatorName, ChildMenuData, InPath, InOnNewAssetRequested, InCanExecuteAction )
720   Иначе
722     Объявляет — FToolMenuSection& NewSubMenuSection = Menu->FindOrAddSection(FName(TEXT("SubMenuSection")), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
723     Объявляет — FName SubMenuName = FName(ChildMenuData->Name.BuildSourceString());
724     Если (!bWasSeparatorAdded)
726       Записывает в bWasSeparatorAdded значение true
727       Вызывает NewSubMenuSection.AddSeparator(NAME_None)
730     Объявляет — FToolMenuEntry& Entry = NewSubMenuSection.AddSubMenu( SubMenuName, ChildMenuData->Name, FText::GetEmpty(), FNewToolMenuDelegate::CreateStatic( &FNewAssetContextMenu::CreateNewAssetMenus, SubMenuName, ChildMenuData, InPath, InOnNewAssetRequested, InCanExecuteAction ), FUIAction( FExecuteAction(), InCanExecuteAction ), EUserInterfaceActionType::Button );
749     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
751       Записывает в Entry.SubMenuData.Style.StyleName значение "ContentBrowser.AddNewMenu"
```

<a id="sym-166754"></a>

## FNewAssetContextMenu::CreateNewAssetMenus::__anon486ab12b0702

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 604 · function

```
FNewAssetContextMenu::CreateNewAssetMenus::__anon486ab12b0702()
```

Лямбда AST · строки 604–606

```
603 Захват лямбды — [WizardItem]
605 Вызывает WizardItem.OnClicked.ExecuteIfBound()
```

<a id="sym-166755"></a>

## FNewAssetContextMenu::CreateNewAssetMenus::__anon486ab12b0802

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 681 · function

```
bool FNewAssetContextMenu::CreateNewAssetMenus::__anon486ab12b0802(const TSharedPtr<FCategorySubMenuItem>& A, const TSharedPtr<FCategorySubMenuItem>& B)
```

Лямбда AST · строки 681–701

```
680 Захват лямбды — [BasicSection]
683 Если (B->Name.CompareToCaseIgnored(BasicSection) == 0)
685   Возвращает false
689 Если (A->Name.CompareToCaseIgnored(BasicSection) == 0)
691   Возвращает true
695 Если (A->CategoryMenuType != B->CategoryMenuType)
697   Возвращает A->CategoryMenuType == ECategoryMenuType::Section
700 Возвращает A->Name.CompareToCaseIgnored(B->Name) < 0
```

<a id="sym-166756"></a>

## FNewAssetContextMenu::ExecuteImportAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 757 · function

```
void FNewAssetContextMenu::ExecuteImportAsset(FOnImportAssetRequested InOnInportAssetRequested,FName InPath)
```

Передаёт управление InOnInportAssetRequested.ExecuteIfBound с аргументами InPath. Сам вызов записан как отдельная инструкция.

AST · строки 757–760

```
759 Вызывает InOnInportAssetRequested.ExecuteIfBound(InPath)
```

<a id="sym-166757"></a>

## FNewAssetContextMenu::ExecuteNewAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Private/NewAssetContextMenu.cpp, строка 762 · function

```
void FNewAssetContextMenu::ExecuteNewAsset(FOnNewAssetRequested InOnNewAssetRequested,FName InPath,TWeakObjectPtr<UClass> FactoryClass)
```

AST · строки 762–768

```
764 Если (ensure(FactoryClass.IsValid()) && ensure(!InPath.IsNone()))
766   Вызывает InOnNewAssetRequested.ExecuteIfBound(InPath, FactoryClass)
```

<a id="sym-166758"></a>

## FAssetFileContextMenu::DECLARE_DELEGATE_OneParam

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 18 · prototype

```
FAssetFileContextMenu::DECLARE_DELEGATE_OneParam(FOnShowAssetsInPathsView,const TArray<FAssetData> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowAssetsInPathsView,const TArray<FAssetData> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-166759"></a>

## FAssetFileContextMenu::DECLARE_DELEGATE

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 19 · prototype

```
FAssetFileContextMenu::DECLARE_DELEGATE(FOnRefreshView)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-166760"></a>

## FAssetFileContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 22 · prototype

```
UE_API void FAssetFileContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FAssetData> & InSelectedAssets,const FOnShowAssetsInPathsView & InOnShowAssetsInPathsView)
```

[Разбор связанной реализации](symbols-0167.md#sym-166288)

Комментарий исходника

```
Makes the context menu widget
```

<a id="sym-166761"></a>

## FAssetFileContextMenu::GetSelectedAssetsByClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 43 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedAssetsByClass(TMap<UClass *,TArray<FAssetData>> & OutSelectedAssetsByClass) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166317)

Комментарий исходника

```
Helper to load selected assets and sort them by UClass
```

<a id="sym-166762"></a>

## FAssetFileContextMenu::GetSelectedAssetSourceFilePaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 46 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedAssetSourceFilePaths(TArray<FString> & OutFilePaths,TArray<FString> & OutUniqueSourceFileLabels,int32 & OutValidSelectedAssetCount) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166318)

Комментарий исходника

```
Helper to collect resolved filepaths for all selected assets
```

<a id="sym-166763"></a>

## FAssetFileContextMenu::AreImportedAssetActionsVisible

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 49 · prototype

```
UE_API bool FAssetFileContextMenu::AreImportedAssetActionsVisible() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166309)

Комментарий исходника

```
Handler to check to see if a imported asset actions should be visible in the menu
```

<a id="sym-166764"></a>

## FAssetFileContextMenu::CanExecuteImportedAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 52 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteImportedAssetActions(const TArray<FString> ResolvedFilePaths) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166310)

Комментарий исходника

```
Handler to check to see if imported asset actions are allowed
```

<a id="sym-166765"></a>

## FAssetFileContextMenu::CanExecuteReimportAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 55 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteReimportAssetActions(const TArray<FString> ResolvedFilePaths) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166311)

Комментарий исходника

```
Handler to check to see if reimport asset actions are allowed
```

<a id="sym-166766"></a>

## FAssetFileContextMenu::ExecuteReimport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 58 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteReimport(int32 SourceFileIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0167.md#sym-166312)

Комментарий исходника

```
Handler for Reimport
```

<a id="sym-166767"></a>

## FAssetFileContextMenu::ExecuteReimportWithNewFile

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 60 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteReimportWithNewFile(int32 SourceFileIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0167.md#sym-166313)

<a id="sym-166768"></a>

## FAssetFileContextMenu::ExecuteFindSourceInExplorer

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 63 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteFindSourceInExplorer(const TArray<FString> ResolvedFilePaths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166315)

Комментарий исходника

```
Handler for FindInExplorer
```

<a id="sym-166769"></a>

## FAssetFileContextMenu::ExecuteOpenInExternalEditor

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 66 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteOpenInExternalEditor(const TArray<FString> ResolvedFilePaths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166316)

Комментарий исходника

```
Handler for OpenInExternalEditor
```

<a id="sym-166770"></a>

## FAssetFileContextMenu::CanExecuteLoad

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 69 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteLoad() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166334)

Комментарий исходника

```
Handler to check to see if a load command is allowed
```

<a id="sym-166771"></a>

## FAssetFileContextMenu::ExecuteLoad

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 72 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteLoad()
```

[Разбор связанной реализации](symbols-0167.md#sym-166335)

Комментарий исходника

```
Handler for Load
```

<a id="sym-166772"></a>

## FAssetFileContextMenu::CanExecuteReload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 75 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteReload() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166336)

Комментарий исходника

```
Handler to check to see if a reload command is allowed
```

<a id="sym-166773"></a>

## FAssetFileContextMenu::ExecuteReload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 78 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteReload()
```

[Разбор связанной реализации](symbols-0167.md#sym-166339)

Комментарий исходника

```
Handler for Reload
```

<a id="sym-166774"></a>

## FAssetFileContextMenu::CanExecuteReloadUncooked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 81 · prototype

```
bool FAssetFileContextMenu::CanExecuteReloadUncooked() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166340)

Комментарий исходника

```
Handler to check to see if a reload uncooked command is allowed
```

<a id="sym-166775"></a>

## FAssetFileContextMenu::ExecuteReloadUncooked

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 84 · prototype

```
void FAssetFileContextMenu::ExecuteReloadUncooked()
```

[Разбор связанной реализации](symbols-0167.md#sym-166341)

Комментарий исходника

```
Handler for Reload Uncooked
```

<a id="sym-166776"></a>

## FAssetFileContextMenu::CanModifyPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 87 · prototype

```
UE_API bool FAssetFileContextMenu::CanModifyPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166332)

Комментарий исходника

```
Is allowed to modify files or folders under this path
```

<a id="sym-166777"></a>

## FAssetFileContextMenu::AddMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 90 · prototype

```
UE_API void FAssetFileContextMenu::AddMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166289)

Комментарий исходника

```
Adds options to menu
```

<a id="sym-166778"></a>

## FAssetFileContextMenu::AddImportedAssetMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 93 · prototype

```
UE_API bool FAssetFileContextMenu::AddImportedAssetMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166290)

Комментарий исходника

```
Adds asset type-specific menu options to a menu builder. Returns true if any options were added.
```

<a id="sym-166779"></a>

## FAssetFileContextMenu::AddCommonMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 96 · prototype

```
UE_API bool FAssetFileContextMenu::AddCommonMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166292)

Комментарий исходника

```
Adds common menu options to a menu builder. Returns true if any options were added.
```

<a id="sym-166780"></a>

## FAssetFileContextMenu::MakeAssetActionsSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 99 · prototype

```
UE_API void FAssetFileContextMenu::MakeAssetActionsSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166293)

Комментарий исходника

```
Adds Asset Actions sub-menu to a menu builder.
```

<a id="sym-166781"></a>

## FAssetFileContextMenu::CanExecuteAssetActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 102 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteAssetActions() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166298)

Комментарий исходника

```
Handler to check to see if "Asset Actions" are allowed
```

<a id="sym-166782"></a>

## FAssetFileContextMenu::MakeAssetLocalizationSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 105 · prototype

```
UE_API void FAssetFileContextMenu::MakeAssetLocalizationSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166299)

Комментарий исходника

```
Adds Asset Localization sub-menu to a menu builder.
```

<a id="sym-166783"></a>

## FAssetFileContextMenu::MakeCreateLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 108 · prototype

```
UE_API void FAssetFileContextMenu::MakeCreateLocalizedAssetSubMenu(UToolMenu * Menu,TSet<FSoftObjectPath> InSelectedSourceAssets,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

[Разбор связанной реализации](symbols-0167.md#sym-166302)

Комментарий исходника

```
Adds the Create Localized Asset sub-menu to a menu builder.
```

<a id="sym-166784"></a>

## FAssetFileContextMenu::MakeShowLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 111 · prototype

```
UE_API void FAssetFileContextMenu::MakeShowLocalizedAssetSubMenu(UToolMenu * Menu,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

[Разбор связанной реализации](symbols-0167.md#sym-166303)

Комментарий исходника

```
Adds the Show Localized Assets sub-menu to a menu builder.
```

<a id="sym-166785"></a>

## FAssetFileContextMenu::MakeEditLocalizedAssetSubMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 114 · prototype

```
UE_API void FAssetFileContextMenu::MakeEditLocalizedAssetSubMenu(UToolMenu * Menu,TArray<FLocalizedAssetsState> InLocalizedAssetsState)
```

[Разбор связанной реализации](symbols-0167.md#sym-166304)

Комментарий исходника

```
Adds the Edit Localized Assets sub-menu to a menu builder.
```

<a id="sym-166786"></a>

## FAssetFileContextMenu::ExecuteCreateLocalizedAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 117 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteCreateLocalizedAsset(TSet<FSoftObjectPath> InSelectedSourceAssets,FLocalizedAssetsState InLocalizedAssetsStateForCulture)
```

[Разбор связанной реализации](symbols-0167.md#sym-166305)

Комментарий исходника

```
Create new localized assets for the given culture
```

<a id="sym-166787"></a>

## FAssetFileContextMenu::ExecuteFindInAssetTree

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 120 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteFindInAssetTree(TArray<FSoftObjectPath> InAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166306)

Комментарий исходника

```
Find the given assets in the Content Browser
```

<a id="sym-166788"></a>

## FAssetFileContextMenu::ExecuteOpenEditorsForAssets

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 123 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteOpenEditorsForAssets(TArray<FSoftObjectPath> InAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166307)

Комментарий исходника

```
Open the given assets in their respective editors
```

<a id="sym-166789"></a>

## FAssetFileContextMenu::AddDocumentationMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 126 · prototype

```
UE_API bool FAssetFileContextMenu::AddDocumentationMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166308)

Комментарий исходника

```
Adds asset documentation menu options to a menu builder. Returns true if any options were added.
```

<a id="sym-166790"></a>

## FAssetFileContextMenu::MakeChunkIDListMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 129 · prototype

```
UE_API void FAssetFileContextMenu::MakeChunkIDListMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166365)

Комментарий исходника

```
Creates a sub-menu of Chunk IDs that are are assigned to all selected assets
```

<a id="sym-166791"></a>

## FAssetFileContextMenu::ExecuteCreateBlueprintUsing

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 132 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteCreateBlueprintUsing()
```

[Разбор связанной реализации](symbols-0167.md#sym-166320)

Комментарий исходника

```
Handler for when create using asset is selected
```

<a id="sym-166792"></a>

## FAssetFileContextMenu::ExecuteFindAssetInWorld

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 135 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteFindAssetInWorld()
```

[Разбор связанной реализации](symbols-0167.md#sym-166327)

Комментарий исходника

```
Handler for when "Find in World" is selected
```

<a id="sym-166793"></a>

## FAssetFileContextMenu::ExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 138 · prototype

```
UE_API void FAssetFileContextMenu::ExecutePropertyMatrix()
```

[Разбор связанной реализации](symbols-0167.md#sym-166328)

Комментарий исходника

```
Handler for when "Property Matrix..." is selected
```

<a id="sym-166794"></a>

## FAssetFileContextMenu::ExecuteShowAssetMetaData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 141 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteShowAssetMetaData()
```

[Разбор связанной реализации](symbols-0167.md#sym-166329)

Комментарий исходника

```
Handler for when "Show MetaData" is selected
```

<a id="sym-166795"></a>

## FAssetFileContextMenu::ExecuteCopyAssetRegistryTags

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 144 · prototype

```
void FAssetFileContextMenu::ExecuteCopyAssetRegistryTags()
```

[Разбор связанной реализации](symbols-0167.md#sym-166330)

Комментарий исходника

```
Handler for when "Copy Asset Registry Tags" is selected
```

<a id="sym-166796"></a>

## FAssetFileContextMenu::ExecuteDiffSelected

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 147 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteDiffSelected() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166333)

Комментарий исходника

```
Handler for when "Diff Selected" is selected
```

<a id="sym-166797"></a>

## FAssetFileContextMenu::ExecuteConsolidate

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 150 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteConsolidate()
```

[Разбор связанной реализации](symbols-0167.md#sym-166342)

Комментарий исходника

```
Handler for Consolidate
```

<a id="sym-166798"></a>

## FAssetFileContextMenu::ExecuteCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 154 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteCaptureThumbnail()
```

[Разбор связанной реализации](symbols-0167.md#sym-166343)

Комментарий исходника

```
Handler for Capture Thumbnail
```

<a id="sym-166799"></a>

## FAssetFileContextMenu::ExecuteClearThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 157 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteClearThumbnail()
```

[Разбор связанной реализации](symbols-0167.md#sym-166344)

Комментарий исходника

```
Handler for Clear Thumbnail
```

<a id="sym-166800"></a>

## FAssetFileContextMenu::ExecuteMigrateAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 160 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteMigrateAsset()
```

[Разбор связанной реализации](symbols-0167.md#sym-166345)

Комментарий исходника

```
Handler for when "Migrate Asset" is selected
```

<a id="sym-166801"></a>

## FAssetFileContextMenu::ExecuteGoToCodeForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 163 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteGoToCodeForAsset(UClass * SelectedClass)
```

[Разбор связанной реализации](symbols-0167.md#sym-166346)

Комментарий исходника

```
Handler for GoToAssetCode
```

<a id="sym-166802"></a>

## FAssetFileContextMenu::ExecuteGoToDocsForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 166 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteGoToDocsForAsset(UClass * SelectedClass)
```

[Разбор связанной реализации](symbols-0167.md#sym-166347)

Комментарий исходника

```
Handler for GoToAssetDocs
```

<a id="sym-166803"></a>

## FAssetFileContextMenu::ExecuteGoToDocsForAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 169 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteGoToDocsForAsset(UClass * SelectedClass,const FString ExcerptSection)
```

[Разбор связанной реализации](symbols-0167.md#sym-166348)

Комментарий исходника

```
Handler for GoToAssetDocs
```

<a id="sym-166804"></a>

## FAssetFileContextMenu::ExecuteResetLocalizationId

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 173 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteResetLocalizationId()
```

[Разбор связанной реализации](symbols-0167.md#sym-166349)

Комментарий исходника

```
Handler for resetting the localization ID of the current selection
```

<a id="sym-166805"></a>

## FAssetFileContextMenu::ExecuteShowLocalizationCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 177 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteShowLocalizationCache(const FAssetData InAsset,const FString InPackageFilename)
```

[Разбор связанной реализации](symbols-0167.md#sym-166350)

Комментарий исходника

```
Handler for showing the cached list of localized texts stored in the package header
```

<a id="sym-166806"></a>

## FAssetFileContextMenu::ExecuteExport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 180 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteExport()
```

[Разбор связанной реализации](symbols-0167.md#sym-166352)

Комментарий исходника

```
Handler for Export
```

<a id="sym-166807"></a>

## FAssetFileContextMenu::ExecuteBulkExport

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 183 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteBulkExport()
```

[Разбор связанной реализации](symbols-0167.md#sym-166353)

Комментарий исходника

```
Handler for Bulk Export
```

<a id="sym-166808"></a>

## FAssetFileContextMenu::ExecuteAssignChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 186 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteAssignChunkID()
```

[Разбор связанной реализации](symbols-0167.md#sym-166366)

Комментарий исходника

```
Handler to assign ChunkID to a selection of assets
```

<a id="sym-166809"></a>

## FAssetFileContextMenu::ExecuteRemoveAllChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 189 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteRemoveAllChunkID()
```

[Разбор связанной реализации](symbols-0167.md#sym-166367)

Комментарий исходника

```
Handler to remove all ChunkID assignments from a selection of assets
```

<a id="sym-166810"></a>

## FAssetFileContextMenu::ExecuteRemoveChunkID

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 192 · prototype

```
UE_API void FAssetFileContextMenu::ExecuteRemoveChunkID(int32 ChunkID)
```

[Разбор связанной реализации](symbols-0167.md#sym-166372)

Комментарий исходника

```
Handler to remove a single ChunkID assignment from a selection of assets
```

<a id="sym-166811"></a>

## FAssetFileContextMenu::ExportSelectedAssetsToText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 195 · prototype

```
UE_API void FAssetFileContextMenu::ExportSelectedAssetsToText()
```

[Разбор связанной реализации](symbols-0167.md#sym-166294)

Комментарий исходника

```
Handler to export the selected asset(s) to experimental text format
```

<a id="sym-166812"></a>

## FAssetFileContextMenu::ViewSelectedAssetAsText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 198 · prototype

```
UE_API void FAssetFileContextMenu::ViewSelectedAssetAsText()
```

[Разбор связанной реализации](symbols-0167.md#sym-166295)

Комментарий исходника

```
Handler to export the selected asset(s) to experimental text format
```

<a id="sym-166813"></a>

## FAssetFileContextMenu::CanViewSelectedAssetAsText

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 199 · prototype

```
UE_API bool FAssetFileContextMenu::CanViewSelectedAssetAsText() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166296)

<a id="sym-166814"></a>

## FAssetFileContextMenu::DoTextFormatRoundtrip

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 202 · prototype

```
UE_API void FAssetFileContextMenu::DoTextFormatRoundtrip()
```

[Разбор связанной реализации](symbols-0167.md#sym-166297)

Комментарий исходника

```
Run the rountrip test on this asset
```

<a id="sym-166815"></a>

## FAssetFileContextMenu::CanExecuteCreateBlueprintUsing

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 205 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteCreateBlueprintUsing() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166354)

Комментарий исходника

```
Handler to check if we can create blueprint using selected asset
```

<a id="sym-166816"></a>

## FAssetFileContextMenu::CanExecuteFindAssetInWorld

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 208 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteFindAssetInWorld() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166355)

Комментарий исходника

```
Handler to check to see if a find in world command is allowed
```

<a id="sym-166817"></a>

## FAssetFileContextMenu::CanExecuteProperties

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 211 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteProperties() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166356)

Комментарий исходника

```
Handler to check to see if a properties command is allowed
```

<a id="sym-166818"></a>

## FAssetFileContextMenu::CanExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 214 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecutePropertyMatrix(FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166357)

Комментарий исходника

```
Handler to check to see if a property matrix command is allowed
```

<a id="sym-166819"></a>

## FAssetFileContextMenu::CanExecutePropertyMatrix

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 215 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecutePropertyMatrix() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166358)

<a id="sym-166820"></a>

## FAssetFileContextMenu::CanExecuteCaptureThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 219 · prototype

```
UE_API bool FAssetFileContextMenu::CanExecuteCaptureThumbnail() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166360)

Комментарий исходника

```
Handler to check to see if "Capture Thumbnail" can be executed
```

<a id="sym-166821"></a>

## FAssetFileContextMenu::CanClearCustomThumbnails

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 222 · prototype

```
UE_API bool FAssetFileContextMenu::CanClearCustomThumbnails() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166361)

Комментарий исходника

```
Handler to check to see if "Clear Thumbnail" should be visible
```

<a id="sym-166822"></a>

## FAssetFileContextMenu::CacheCanExecuteVars

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 225 · prototype

```
UE_API void FAssetFileContextMenu::CacheCanExecuteVars()
```

[Разбор связанной реализации](symbols-0167.md#sym-166362)

Комментарий исходника

```
Initializes some variable used to in "CanExecute" checks that won't change at runtime or are too expensive to check every frame.
```

<a id="sym-166823"></a>

## FAssetFileContextMenu::GetSelectedPackageNames

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 228 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166363)

Комментарий исходника

```
Helper function to gather the package names of all selected assets
```

<a id="sym-166824"></a>

## FAssetFileContextMenu::GetSelectedPackages

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 231 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166364)

Комментарий исходника

```
Helper function to gather the packages containing all selected assets
```

<a id="sym-166825"></a>

## FAssetFileContextMenu::OnChunkIDAssignChanged

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 234 · prototype

```
UE_API void FAssetFileContextMenu::OnChunkIDAssignChanged(int32 ChunkID)
```

[Разбор связанной реализации](symbols-0167.md#sym-166369)

Комментарий исходника

```
Update internal state logic
```

<a id="sym-166826"></a>

## FAssetFileContextMenu::GetChunkIDSelection

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 237 · prototype

```
UE_API TOptional<int32> FAssetFileContextMenu::GetChunkIDSelection() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166368)

Комментарий исходника

```
Gets the current value of the ChunkID entry box
```

<a id="sym-166827"></a>

## FAssetFileContextMenu::OnChunkIDAssignCommit

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 240 · prototype

```
UE_API FReply FAssetFileContextMenu::OnChunkIDAssignCommit(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-0167.md#sym-166370)

Комментарий исходника

```
Handles when the Assign chunkID dialog OK button is clicked
```

<a id="sym-166828"></a>

## FAssetFileContextMenu::OnChunkIDAssignCancel

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 243 · prototype

```
UE_API FReply FAssetFileContextMenu::OnChunkIDAssignCancel(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-0167.md#sym-166371)

Комментарий исходника

```
Handles when the Assign chunkID dialog Cancel button is clicked
```

<a id="sym-166829"></a>

## FAssetFileContextMenu::GetExecutePropertyMatrixTooltip

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 246 · prototype

```
UE_API FText FAssetFileContextMenu::GetExecutePropertyMatrixTooltip() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166359)

Комментарий исходника

```
Generates tooltip for the Property Matrix menu option
```

<a id="sym-166830"></a>

## FAssetFileContextMenu::GetSelectedAssets

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 249 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedAssets(TArray<UObject * > & Assets,bool SkipRedirectors) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166321)

Комментарий исходника

```
Generates a list of selected assets in the content browser
```

<a id="sym-166831"></a>

## FAssetFileContextMenu::GetSelectedAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFileContextMenu.h, строка 252 · prototype

```
UE_API void FAssetFileContextMenu::GetSelectedAssetData(TArray<FAssetData> & AssetDataList,bool SkipRedirectors) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166323)

Комментарий исходника

```
Generates a list of selected assets in the content browser, and returns the asset data so you do not have to load them
```

<a id="sym-166832"></a>

## FAssetFolderContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 15 · prototype

```
UE_API void FAssetFolderContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166373)

<a id="sym-166833"></a>

## FAssetFolderContextMenu::MakeContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 26 · prototype

```
UE_API void FAssetFolderContextMenu::MakeContextMenu(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths,const TArray<FString> & InSelectedPackages)
```

[Разбор связанной реализации](symbols-0167.md#sym-166374)

Комментарий исходника

```
Makes the context menu widget
@param InMenu The menu in which the entries will be added
@param InSelectedPackagePaths The path of the selected folders
@param InSelectedPackages The package names of the selected asset item. Empty if the selection is only some folder items.
```

<a id="sym-166834"></a>

## FAssetFolderContextMenu::AddMenuOptions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 34 · prototype

```
UE_API void FAssetFolderContextMenu::AddMenuOptions(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166375)

Комментарий исходника

```
Makes the asset tree context menu widget
```

<a id="sym-166835"></a>

## FAssetFolderContextMenu::ExecuteMigrateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 37 · prototype

```
UE_API void FAssetFolderContextMenu::ExecuteMigrateFolder()
```

[Разбор связанной реализации](symbols-0167.md#sym-166376)

Комментарий исходника

```
Handler for when "Migrate Folder" is selected
```

<a id="sym-166836"></a>

## FAssetFolderContextMenu::ExecuteFixUpRedirectorsInFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 40 · prototype

```
UE_API void FAssetFolderContextMenu::ExecuteFixUpRedirectorsInFolder()
```

[Разбор связанной реализации](symbols-0167.md#sym-166377)

Комментарий исходника

```
Handler for when "Fix up Redirectors in Folder" is selected
```

<a id="sym-166837"></a>

## FAssetFolderContextMenu::GetFirstSelectedPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetFolderContextMenu.h, строка 43 · prototype

```
UE_API FString FAssetFolderContextMenu::GetFirstSelectedPath() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166378)

Комментарий исходника

```
Gets the first selected path, if it exists
```

<a id="sym-166838"></a>

## FAssetPropertyTagCache::FClassPropertyTagCache::GetCacheForTag

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 41 · function

```
const FPropertyTagCache * FAssetPropertyTagCache::FClassPropertyTagCache::GetCacheForTag(const FName InTagName) const
```

Возвращает результат TagNameToCachedDataMap.Find с аргументами InTagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TagNameToCachedDataMap.Find(InTagName)
```

<a id="sym-166839"></a>

## FAssetPropertyTagCache::FClassPropertyTagCache::GetTagNameFromAlias

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 47 · function

```
FName FAssetPropertyTagCache::FClassPropertyTagCache::GetTagNameFromAlias(const FName InTagName) const
```

Возвращает результат DisplayNameToTagNameMap.FindRef с аргументами InTagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает DisplayNameToTagNameMap.FindRef(InTagName)
```

<a id="sym-166840"></a>

## FAssetPropertyTagCache::Get

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 61 · prototype

```
UE_API FAssetPropertyTagCache & FAssetPropertyTagCache::Get()
```

[Разбор связанной реализации](symbols-0167.md#sym-166379)

Комментарий исходника

```
Get the singleton instance
```

<a id="sym-166841"></a>

## FAssetPropertyTagCache::TryCacheClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 64 · prototype

```
UE_API void FAssetPropertyTagCache::TryCacheClass(FTopLevelAssetPath InClassName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166383)

Комментарий исходника

```
Try and populate the cache for the given class if it is loaded
```

<a id="sym-166842"></a>

## FAssetPropertyTagCache::CachePendingClasses

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 67 · prototype

```
UE_API void FAssetPropertyTagCache::CachePendingClasses()
```

[Разбор связанной реализации](symbols-0167.md#sym-166382)

Комментарий исходника

```
Try and populate the cache with classes which were not reigstered when TryCacheClass was called.
```

<a id="sym-166843"></a>

## FAssetPropertyTagCache::GetCacheForClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 70 · prototype

```
UE_API const FClassPropertyTagCache & FAssetPropertyTagCache::GetCacheForClass(FTopLevelAssetPath InClassName)
```

Комментарий исходника

```
Get (or populate) the cache for the given asset class
```

<a id="sym-166844"></a>

## FAssetPropertyTagCache::FindCacheForClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/AssetPropertyTagCache.h, строка 73 · prototype

```
UE_API const FClassPropertyTagCache * FAssetPropertyTagCache::FindCacheForClass(FTopLevelAssetPath InClassName)
```

Комментарий исходника

```
Get the cache for the given asset class if it has been created
```

<a id="sym-166845"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentBrowserAssetDataSource,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-166846"></a>

## ContentBrowserAssetData::CreateAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 27 · prototype

```
FContentBrowserItemData ContentBrowserAssetData::CreateAssetFolderItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalFolderPath,const bool bIsCookedPath=false,const bool bIsPlugin=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166386)

<a id="sym-166847"></a>

## ContentBrowserAssetData::CreateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 34 · prototype

```
FContentBrowserItemData ContentBrowserAssetData::CreateAssetFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FAssetData & InAssetData,const bool bIsPlugin=false)
```

[Разбор связанной реализации](symbols-0167.md#sym-166387)

<a id="sym-166848"></a>

## ContentBrowserAssetData::CreateUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 41 · prototype

```
FContentBrowserItemData ContentBrowserAssetData::CreateUnsupportedAssetFileItem(UContentBrowserDataSource * InOwnerDataSource,const FName InVirtualPath,const FName InInternalPath,const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166388)

<a id="sym-166849"></a>

## ContentBrowserAssetData::GetAssetFolderItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 47 · prototype

```
TSharedPtr<const FContentBrowserAssetFolderItemDataPayload> ContentBrowserAssetData::GetAssetFolderItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166389)

<a id="sym-166850"></a>

## ContentBrowserAssetData::GetAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 49 · prototype

```
TSharedPtr<const FContentBrowserAssetFileItemDataPayload> ContentBrowserAssetData::GetAssetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166390)

<a id="sym-166851"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 51 · prototype

```
TSharedPtr<const FContentBrowserUnsupportedAssetFileItemDataPayload> ContentBrowserAssetData::GetUnsupportedAssetFileItemPayload(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166391)

<a id="sym-166852"></a>

## ContentBrowserAssetData::EnumerateAssetFolderItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 53 · prototype

```
void ContentBrowserAssetData::EnumerateAssetFolderItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166392)

<a id="sym-166853"></a>

## ContentBrowserAssetData::EnumerateAssetFileItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 55 · prototype

```
void ContentBrowserAssetData::EnumerateAssetFileItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166393)

<a id="sym-166854"></a>

## ContentBrowserAssetData::EnumerateAssetItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 57 · prototype

```
void ContentBrowserAssetData::EnumerateAssetItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166394)

<a id="sym-166855"></a>

## ContentBrowserAssetData::EnumerateAssetItemPayloads

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 59 · prototype

```
void ContentBrowserAssetData::EnumerateAssetItemPayloads(const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFolderItemDataPayload> &)> InFolderPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserAssetFileItemDataPayload> &)> InAssetPayloadCallback,TFunctionRef<bool (const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload> &)> InUnsupportedAssetPayloadCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166396)

<a id="sym-166856"></a>

## ContentBrowserAssetData::IsPrimaryAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 61 · prototype

```
bool ContentBrowserAssetData::IsPrimaryAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166397)

<a id="sym-166857"></a>

## ContentBrowserAssetData::IsPrimaryAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 63 · prototype

```
bool ContentBrowserAssetData::IsPrimaryAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0167.md#sym-166398)

<a id="sym-166858"></a>

## ContentBrowserAssetData::SetOptionalErrorMessage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 65 · prototype

```
void ContentBrowserAssetData::SetOptionalErrorMessage(FText * OutErrorMsg,FText InErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166399)

<a id="sym-166859"></a>

## ContentBrowserAssetData::CanModifyPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 67 · prototype

```
bool ContentBrowserAssetData::CanModifyPath(IAssetTools * InAssetTools,const FName InFolderPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166400)

<a id="sym-166860"></a>

## ContentBrowserAssetData::CanModifyItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 69 · prototype

```
bool ContentBrowserAssetData::CanModifyItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166401)

<a id="sym-166861"></a>

## ContentBrowserAssetData::CanModifyAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 71 · prototype

```
bool ContentBrowserAssetData::CanModifyAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166402)

<a id="sym-166862"></a>

## ContentBrowserAssetData::CanModifyAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 73 · prototype

```
bool ContentBrowserAssetData::CanModifyAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166403)

<a id="sym-166863"></a>

## ContentBrowserAssetData::CanEditItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 75 · prototype

```
bool ContentBrowserAssetData::CanEditItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166404)

<a id="sym-166864"></a>

## ContentBrowserAssetData::CanEditAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 77 · prototype

```
bool ContentBrowserAssetData::CanEditAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166405)

<a id="sym-166865"></a>

## ContentBrowserAssetData::EditItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 79 · prototype

```
bool ContentBrowserAssetData::EditItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166413)

<a id="sym-166866"></a>

## ContentBrowserAssetData::EditAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 81 · prototype

```
bool ContentBrowserAssetData::EditAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166414)

<a id="sym-166867"></a>

## ContentBrowserAssetData::CanViewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 83 · prototype

```
bool ContentBrowserAssetData::CanViewItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166406)

<a id="sym-166868"></a>

## ContentBrowserAssetData::CanViewAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 85 · prototype

```
bool ContentBrowserAssetData::CanViewAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166407)

<a id="sym-166869"></a>

## ContentBrowserAssetData::ViewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 87 · prototype

```
bool ContentBrowserAssetData::ViewItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166415)

<a id="sym-166870"></a>

## ContentBrowserAssetData::ViewAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 89 · prototype

```
bool ContentBrowserAssetData::ViewAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166416)

<a id="sym-166871"></a>

## ContentBrowserAssetData::CanPreviewItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 91 · prototype

```
bool ContentBrowserAssetData::CanPreviewItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166408)

<a id="sym-166872"></a>

## ContentBrowserAssetData::CanPreviewAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 93 · prototype

```
bool ContentBrowserAssetData::CanPreviewAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166409)

<a id="sym-166873"></a>

## ContentBrowserAssetData::PreviewItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 95 · prototype

```
bool ContentBrowserAssetData::PreviewItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166417)

<a id="sym-166874"></a>

## ContentBrowserAssetData::PreviewAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 97 · prototype

```
bool ContentBrowserAssetData::PreviewAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166418)

<a id="sym-166875"></a>

## ContentBrowserAssetData::CanDuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 99 · prototype

```
bool ContentBrowserAssetData::CanDuplicateItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166419)

<a id="sym-166876"></a>

## ContentBrowserAssetData::CanDuplicateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 101 · prototype

```
bool ContentBrowserAssetData::CanDuplicateAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166420)

<a id="sym-166877"></a>

## ContentBrowserAssetData::DuplicateItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 103 · prototype

```
bool ContentBrowserAssetData::DuplicateItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,UObject * & OutSourceAsset,FAssetData & OutNewAsset)
```

[Разбор связанной реализации](symbols-0167.md#sym-166421)

<a id="sym-166878"></a>

## ContentBrowserAssetData::DuplicateAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 105 · prototype

```
bool ContentBrowserAssetData::DuplicateAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,UObject * & OutSourceAsset,FAssetData & OutNewAsset)
```

[Разбор связанной реализации](symbols-0167.md#sym-166422)

<a id="sym-166879"></a>

## ContentBrowserAssetData::DuplicateItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 107 · prototype

```
bool ContentBrowserAssetData::DuplicateItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,TArray<FAssetData> & OutNewAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166423)

<a id="sym-166880"></a>

## ContentBrowserAssetData::DuplicateAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 109 · prototype

```
bool ContentBrowserAssetData::DuplicateAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,TArray<FAssetData> & OutNewAssets)
```

[Разбор связанной реализации](symbols-0167.md#sym-166425)

<a id="sym-166881"></a>

## ContentBrowserAssetData::CanSaveItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 111 · prototype

```
bool ContentBrowserAssetData::CanSaveItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166426)

<a id="sym-166882"></a>

## ContentBrowserAssetData::CanSaveAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 113 · prototype

```
bool ContentBrowserAssetData::CanSaveAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const EContentBrowserItemSaveFlags InSaveFlags,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166427)

<a id="sym-166883"></a>

## ContentBrowserAssetData::SaveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 115 · prototype

```
bool ContentBrowserAssetData::SaveItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166428)

<a id="sym-166884"></a>

## ContentBrowserAssetData::SaveAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 117 · prototype

```
bool ContentBrowserAssetData::SaveAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const EContentBrowserItemSaveFlags InSaveFlags)
```

[Разбор связанной реализации](symbols-0167.md#sym-166430)

<a id="sym-166885"></a>

## ContentBrowserAssetData::CanDeleteItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 119 · prototype

```
bool ContentBrowserAssetData::CanDeleteItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166432)

<a id="sym-166886"></a>

## ContentBrowserAssetData::CanDeleteAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 121 · prototype

```
bool ContentBrowserAssetData::CanDeleteAssetFolderItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166433)

<a id="sym-166887"></a>

## ContentBrowserAssetData::CanDeleteAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 123 · prototype

```
bool ContentBrowserAssetData::CanDeleteAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166435)

<a id="sym-166888"></a>

## ContentBrowserAssetData::CanDeleteUnsupportedAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 125 · prototype

```
bool ContentBrowserAssetData::CanDeleteUnsupportedAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166436)

<a id="sym-166889"></a>

## ContentBrowserAssetData::DeleteItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 127 · prototype

```
bool ContentBrowserAssetData::DeleteItems(FContentBrowserModule * InContentBrowserModule,IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems)
```

[Разбор связанной реализации](symbols-0167.md#sym-166439)

<a id="sym-166890"></a>

## ContentBrowserAssetData::DeleteAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 129 · prototype

```
bool ContentBrowserAssetData::DeleteAssetFolderItems(FContentBrowserModule * InContentBrowserModule,TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166446)

<a id="sym-166891"></a>

## ContentBrowserAssetData::DeleteAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 131 · prototype

```
bool ContentBrowserAssetData::DeleteAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166448)

<a id="sym-166892"></a>

## ContentBrowserAssetData::DeleteUnsupportedAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 133 · prototype

```
bool ContentBrowserAssetData::DeleteUnsupportedAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserUnsupportedAssetFileItemDataPayload>> InUnsupportedAssetPayloads)
```

[Разбор связанной реализации](symbols-0167.md#sym-166449)

<a id="sym-166893"></a>

## ContentBrowserAssetData::CanPrivatizeItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 135 · prototype

```
bool ContentBrowserAssetData::CanPrivatizeItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166437)

<a id="sym-166894"></a>

## ContentBrowserAssetData::CanPrivatizeAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 137 · prototype

```
bool ContentBrowserAssetData::CanPrivatizeAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166438)

<a id="sym-166895"></a>

## ContentBrowserAssetData::PrivatizeItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 139 · prototype

```
bool ContentBrowserAssetData::PrivatizeItems(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const EAssetAccessSpecifier InAssetAccessSpecifier=EAssetAccessSpecifier::Private)
```

[Разбор связанной реализации](symbols-0167.md#sym-166443)

<a id="sym-166896"></a>

## ContentBrowserAssetData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 141 · prototype

```
bool ContentBrowserAssetData::CanRenameItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166450)

<a id="sym-166897"></a>

## ContentBrowserAssetData::CanRenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 142 · prototype

```
bool ContentBrowserAssetData::CanRenameItem(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166451)

<a id="sym-166898"></a>

## ContentBrowserAssetData::CanRenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 144 · prototype

```
bool ContentBrowserAssetData::CanRenameAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166452)

<a id="sym-166899"></a>

## ContentBrowserAssetData::CanRenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 145 · prototype

```
bool ContentBrowserAssetData::CanRenameAssetFolderItem(IAssetTools * InAssetTools,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const bool bCheckUniqueName,const FString * InNewName,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166453)

<a id="sym-166900"></a>

## ContentBrowserAssetData::CanRenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 147 · prototype

```
bool ContentBrowserAssetData::CanRenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const FString * InNewName,const bool InIsTempoarary,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166454)

<a id="sym-166901"></a>

## ContentBrowserAssetData::CanRenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 148 · prototype

```
bool ContentBrowserAssetData::CanRenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool bCheckUniqueName,const FString * InNewName,const bool InIsTempoarary,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166455)

<a id="sym-166902"></a>

## ContentBrowserAssetData::RenameItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 150 · prototype

```
bool ContentBrowserAssetData::RenameItem(IAssetTools * InAssetTools,IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166456)

<a id="sym-166903"></a>

## ContentBrowserAssetData::RenameAssetFolderItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 152 · prototype

```
bool ContentBrowserAssetData::RenameAssetFolderItem(IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166457)

<a id="sym-166904"></a>

## ContentBrowserAssetData::RenameAssetFileItem

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 154 · prototype

```
bool ContentBrowserAssetData::RenameAssetFileItem(IAssetTools * InAssetTools,const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0167.md#sym-166458)

<a id="sym-166905"></a>

## ContentBrowserAssetData::CopyItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 156 · prototype

```
bool ContentBrowserAssetData::CopyItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166459)

<a id="sym-166906"></a>

## ContentBrowserAssetData::CopyAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 158 · prototype

```
bool ContentBrowserAssetData::CopyAssetFolderItems(TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166462)

<a id="sym-166907"></a>

## ContentBrowserAssetData::CopyAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 160 · prototype

```
bool ContentBrowserAssetData::CopyAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166463)

<a id="sym-166908"></a>

## ContentBrowserAssetData::MoveItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 162 · prototype

```
bool ContentBrowserAssetData::MoveItems(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,TArrayView<const FContentBrowserItemData> InItems,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166464)

<a id="sym-166909"></a>

## ContentBrowserAssetData::MoveAssetFolderItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 164 · prototype

```
bool ContentBrowserAssetData::MoveAssetFolderItems(TArrayView<const TSharedRef<const FContentBrowserAssetFolderItemDataPayload>> InFolderPayloads,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166467)

<a id="sym-166910"></a>

## ContentBrowserAssetData::MoveAssetFileItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 166 · prototype

```
bool ContentBrowserAssetData::MoveAssetFileItems(TArrayView<const TSharedRef<const FContentBrowserAssetFileItemDataPayload>> InAssetPayloads,const FName InDestPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166468)

<a id="sym-166911"></a>

## ContentBrowserAssetData::IsItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 168 · prototype

```
bool ContentBrowserAssetData::IsItemDirty(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166469)

<a id="sym-166912"></a>

## ContentBrowserAssetData::IsAssetFileItemDirty

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 170 · prototype

```
bool ContentBrowserAssetData::IsAssetFileItemDirty(const FContentBrowserAssetFileItemDataPayload & InAssetPayload)
```

[Разбор связанной реализации](symbols-0167.md#sym-166470)

<a id="sym-166913"></a>

## ContentBrowserAssetData::UpdateItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 172 · prototype

```
bool ContentBrowserAssetData::UpdateItemThumbnail(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0167.md#sym-166471)

<a id="sym-166914"></a>

## ContentBrowserAssetData::UpdateAssetFileItemThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 174 · prototype

```
bool ContentBrowserAssetData::UpdateAssetFileItemThumbnail(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FAssetThumbnail & InThumbnail)
```

[Разбор связанной реализации](symbols-0167.md#sym-166472)

<a id="sym-166915"></a>

## ContentBrowserAssetData::AppendItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 176 · prototype

```
bool ContentBrowserAssetData::AppendItemReference(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166473)

<a id="sym-166916"></a>

## ContentBrowserAssetData::AppendItemObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 178 · prototype

```
bool ContentBrowserAssetData::AppendItemObjectPath(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166474)

<a id="sym-166917"></a>

## ContentBrowserAssetData::AppendItemPackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 180 · prototype

```
bool ContentBrowserAssetData::AppendItemPackageName(IAssetRegistry * InAssetRegistry,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166475)

<a id="sym-166918"></a>

## ContentBrowserAssetData::AppendAssetFolderItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 182 · prototype

```
bool ContentBrowserAssetData::AppendAssetFolderItemReference(IAssetRegistry * InAssetRegistry,const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166479)

<a id="sym-166919"></a>

## ContentBrowserAssetData::AppendAssetFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 184 · prototype

```
bool ContentBrowserAssetData::AppendAssetFileItemReference(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166481)

<a id="sym-166920"></a>

## ContentBrowserAssetData::AppendAssetFileObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 186 · prototype

```
bool ContentBrowserAssetData::AppendAssetFileObjectPath(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166482)

<a id="sym-166921"></a>

## ContentBrowserAssetData::AppendAssetFilePackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 188 · prototype

```
bool ContentBrowserAssetData::AppendAssetFilePackageName(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166483)

<a id="sym-166922"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFileItemReference

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 190 · prototype

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFileItemReference(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166484)

<a id="sym-166923"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFileObjectPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 192 · prototype

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFileObjectPath(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166485)

<a id="sym-166924"></a>

## ContentBrowserAssetData::AppendUnsupportedAssetFilePackageName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 194 · prototype

```
bool ContentBrowserAssetData::AppendUnsupportedAssetFilePackageName(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & InOutStr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166486)

<a id="sym-166925"></a>

## ContentBrowserAssetData::GetItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 196 · prototype

```
bool ContentBrowserAssetData::GetItemPhysicalPath(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166487)

<a id="sym-166926"></a>

## ContentBrowserAssetData::GetAssetFolderItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 198 · prototype

```
bool ContentBrowserAssetData::GetAssetFolderItemPhysicalPath(const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166488)

<a id="sym-166927"></a>

## ContentBrowserAssetData::GetAssetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 200 · prototype

```
bool ContentBrowserAssetData::GetAssetFileItemPhysicalPath(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166489)

<a id="sym-166928"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemPhysicalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 202 · prototype

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemPhysicalPath(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,FString & OutDiskPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166490)

<a id="sym-166929"></a>

## ContentBrowserAssetData::GetItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 204 · prototype

```
bool ContentBrowserAssetData::GetItemAttribute(FContentBrowserModule * InContentBrowserModule,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166495)

<a id="sym-166930"></a>

## ContentBrowserAssetData::GetAssetFolderItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 206 · prototype

```
bool ContentBrowserAssetData::GetAssetFolderItemAttribute(const FContentBrowserAssetFolderItemDataPayload & InFolderPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166497)

<a id="sym-166931"></a>

## ContentBrowserAssetData::GetAssetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 208 · prototype

```
bool ContentBrowserAssetData::GetAssetFileItemAttribute(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166498)

<a id="sym-166932"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 210 · prototype

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemAttribute(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166499)

<a id="sym-166933"></a>

## ContentBrowserAssetData::GetAssetDataAttribute

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 212 · prototype

```
bool ContentBrowserAssetData::GetAssetDataAttribute(const FAssetData & InAssetData,const bool InIncludeMetaData,const FName InAttributeKey,FContentBrowserItemDataAttributeValue & OutAttributeValue)
```

[Разбор связанной реализации](symbols-0167.md#sym-166500)

<a id="sym-166934"></a>

## ContentBrowserAssetData::GetItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 214 · prototype

```
bool ContentBrowserAssetData::GetItemAttributes(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166501)

<a id="sym-166935"></a>

## ContentBrowserAssetData::GetAssetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 216 · prototype

```
bool ContentBrowserAssetData::GetAssetFileItemAttributes(const FContentBrowserAssetFileItemDataPayload & InAssetPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166502)

<a id="sym-166936"></a>

## ContentBrowserAssetData::GetUnsupportedAssetFileItemAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 218 · prototype

```
bool ContentBrowserAssetData::GetUnsupportedAssetFileItemAttributes(const FContentBrowserUnsupportedAssetFileItemDataPayload & InUnsupportedAssetPayload,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166503)

<a id="sym-166937"></a>

## ContentBrowserAssetData::GetAssetDataAttributes

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 220 · prototype

```
bool ContentBrowserAssetData::GetAssetDataAttributes(const FAssetData & InAssetData,const bool InIncludeMetaData,FContentBrowserItemDataAttributeValues & OutAttributeValues)
```

[Разбор связанной реализации](symbols-0167.md#sym-166504)

<a id="sym-166938"></a>

## ContentBrowserAssetData::GetAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 222 · prototype

```
bool ContentBrowserAssetData::GetAssetAccessSpecifier(const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem,EAssetAccessSpecifier & OutAssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-0167.md#sym-166505)

<a id="sym-166939"></a>

## ContentBrowserAssetData::CanModifyAssetAccessSpecifier

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 224 · prototype

```
bool ContentBrowserAssetData::CanModifyAssetAccessSpecifier(IAssetTools * InAssetTools,const UContentBrowserDataSource * InOwnerDataSource,const FContentBrowserItemData & InItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166506)

<a id="sym-166940"></a>

## ContentBrowserAssetData::PopulateAssetFolderContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 226 · prototype

```
void ContentBrowserAssetData::PopulateAssetFolderContextMenu(UContentBrowserDataSource * InOwnerDataSource,UToolMenu * InMenu,FAssetFolderContextMenu & InAssetFolderContextMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166507)

<a id="sym-166941"></a>

## ContentBrowserAssetData::PopulateAssetFileContextMenu

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataCore.h, строка 228 · prototype

```
void ContentBrowserAssetData::PopulateAssetFileContextMenu(UContentBrowserDataSource * InOwnerDataSource,UToolMenu * InMenu,FAssetFileContextMenu & InAssetFileContextMenu)
```

[Разбор связанной реализации](symbols-0167.md#sym-166508)

<a id="sym-166942"></a>

## FContentBrowserAssetFolderItemDataPayload::FContentBrowserAssetFolderItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 19 · function

```
FContentBrowserAssetFolderItemDataPayload::FContentBrowserAssetFolderItemDataPayload(const FName InInternalPath)
```

AST · строки 19–22

```
20 Инициализирует — : InternalPath(InInternalPath)
21 Пустое тело функции.
```

<a id="sym-166943"></a>

## FContentBrowserAssetFolderItemDataPayload::GetInternalPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 24 · function

```
FName FContentBrowserAssetFolderItemDataPayload::GetInternalPath() const
```

AST · строки 24–27

```
26 Возвращает InternalPath
```

<a id="sym-166944"></a>

## FContentBrowserAssetFolderItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 29 · prototype

```
UE_API const FString & FContentBrowserAssetFolderItemDataPayload::GetFilename() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166511)

<a id="sym-166945"></a>

## FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 41 · prototype

```
UE_API FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload(FAssetData && InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166512)

<a id="sym-166946"></a>

## FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 42 · prototype

```
UE_API FContentBrowserAssetFileItemDataPayload::FContentBrowserAssetFileItemDataPayload(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166513)

<a id="sym-166947"></a>

## FContentBrowserAssetFileItemDataPayload::GetAssetData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 44 · function

```
const FAssetData & FContentBrowserAssetFileItemDataPayload::GetAssetData() const
```

Границы Ctags · строки 44–47

```
46 Возвращает AssetData
```

<a id="sym-166948"></a>

## FContentBrowserAssetFileItemDataPayload::GetPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 49 · prototype

```
UE_API UPackage * FContentBrowserAssetFileItemDataPayload::GetPackage(const bool bTryRecacheIfNull=false) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166514)

<a id="sym-166949"></a>

## FContentBrowserAssetFileItemDataPayload::LoadPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 52 · prototype

```
UE_API UPackage * FContentBrowserAssetFileItemDataPayload::LoadPackage(TSet<FName> LoadTags={}) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166515)

Комментарий исходника

```
LoadTags(optional) allows passing specific tags to the linker when loading the asset package (@see ULevel::LoadAllExternalObjectsTag for an example usage)
```

<a id="sym-166950"></a>

## FContentBrowserAssetFileItemDataPayload::GetAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 54 · prototype

```
UE_API UObject * FContentBrowserAssetFileItemDataPayload::GetAsset(const bool bTryRecacheIfNull=false) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166516)

<a id="sym-166951"></a>

## FContentBrowserAssetFileItemDataPayload::LoadAsset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 57 · prototype

```
UE_API UObject * FContentBrowserAssetFileItemDataPayload::LoadAsset(TSet<FName> LoadTags={}) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166517)

Комментарий исходника

```
LoadTags (optional) allows passing specific tags to the linker when loading the asset (@see ULevel::LoadAllExternalObjectsTag for an example usage)
```

<a id="sym-166952"></a>

## FContentBrowserAssetFileItemDataPayload::GetAssetTypeActions

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 59 · prototype

```
UE_API TSharedPtr<IAssetTypeActions> FContentBrowserAssetFileItemDataPayload::GetAssetTypeActions() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166518)

<a id="sym-166953"></a>

## FContentBrowserAssetFileItemDataPayload::GetAssetDefinition

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 61 · prototype

```
UE_API const UAssetDefinition * FContentBrowserAssetFileItemDataPayload::GetAssetDefinition() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166519)

<a id="sym-166954"></a>

## FContentBrowserAssetFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 63 · prototype

```
UE_API const FString & FContentBrowserAssetFileItemDataPayload::GetFilename() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166520)

<a id="sym-166955"></a>

## FContentBrowserAssetFileItemDataPayload::UpdateThumbnail

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 65 · prototype

```
UE_API void FContentBrowserAssetFileItemDataPayload::UpdateThumbnail(FAssetThumbnail & InThumbnail) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166522)

<a id="sym-166956"></a>

## FContentBrowserAssetFileItemDataPayload::FlushCaches

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 85 · prototype

```
UE_API void FContentBrowserAssetFileItemDataPayload::FlushCaches() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166523)

<a id="sym-166957"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::FContentBrowserAssetFileItemDataPayload_Creation

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 91 · prototype

```
UE_API FContentBrowserAssetFileItemDataPayload_Creation::FContentBrowserAssetFileItemDataPayload_Creation(FAssetData && InAssetData,UClass * InAssetClass,UFactory * InFactory)
```

[Разбор связанной реализации](symbols-0167.md#sym-166524)

<a id="sym-166958"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::AddReferencedObjects

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 94 · function

```
void FContentBrowserAssetFileItemDataPayload_Creation::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 94–98

```
96 Вызывает Collector.AddReferencedObject(AssetClass)
97 Вызывает Collector.AddReferencedObject(Factory)
```

<a id="sym-166959"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::GetReferencerName

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 99 · function

```
FString FContentBrowserAssetFileItemDataPayload_Creation::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContentBrowserAssetFileItemDataPayload_Creation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает TEXT("FContentBrowserAssetFileItemDataPayload_Creation")
```

<a id="sym-166960"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::GetAssetClass

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 104 · function

```
UClass * FContentBrowserAssetFileItemDataPayload_Creation::GetAssetClass() const
```

AST · строки 104–107

```
106 Возвращает AssetClass
```

<a id="sym-166961"></a>

## FContentBrowserAssetFileItemDataPayload_Creation::GetFactory

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 109 · function

```
UFactory * FContentBrowserAssetFileItemDataPayload_Creation::GetFactory() const
```

AST · строки 109–112

```
111 Возвращает Factory
```

<a id="sym-166962"></a>

## FContentBrowserAssetFileItemDataPayload_Duplication::FContentBrowserAssetFileItemDataPayload_Duplication

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 125 · prototype

```
UE_API FContentBrowserAssetFileItemDataPayload_Duplication::FContentBrowserAssetFileItemDataPayload_Duplication(FAssetData && InAssetData,TWeakObjectPtr<UObject> InSourceObject)
```

[Разбор связанной реализации](symbols-0167.md#sym-166525)

<a id="sym-166963"></a>

## FContentBrowserAssetFileItemDataPayload_Duplication::GetSourceObject

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 127 · function

```
UObject * FContentBrowserAssetFileItemDataPayload_Duplication::GetSourceObject() const
```

Возвращает результат SourceObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает SourceObject.Get()
```

<a id="sym-166964"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 141 · prototype

```
UE_API FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload(FAssetData && InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166526)

Комментарий исходника

```
Unsupported asset file but it does have an asset data
```

<a id="sym-166965"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 142 · prototype

```
UE_API FContentBrowserUnsupportedAssetFileItemDataPayload::FContentBrowserUnsupportedAssetFileItemDataPayload(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0167.md#sym-166527)

<a id="sym-166966"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetAssetDataIfAvailable

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 144 · prototype

```
UE_API const FAssetData * FContentBrowserUnsupportedAssetFileItemDataPayload::GetAssetDataIfAvailable() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166528)

<a id="sym-166967"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 146 · prototype

```
UE_API const FString & FContentBrowserUnsupportedAssetFileItemDataPayload::GetFilename() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166529)

<a id="sym-166968"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::GetPackage

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 148 · prototype

```
UE_API UPackage * FContentBrowserUnsupportedAssetFileItemDataPayload::GetPackage() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166531)

<a id="sym-166969"></a>

## FContentBrowserUnsupportedAssetFileItemDataPayload::FlushCaches

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataPayload.h, строка 151 · prototype

```
UE_API void FContentBrowserUnsupportedAssetFileItemDataPayload::FlushCaches() const
```

[Разбор связанной реализации](symbols-0167.md#sym-166532)

<a id="sym-166970"></a>

## UContentBrowserAssetDataSource::Initialize

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 92 · prototype

```
UE_API void UContentBrowserAssetDataSource::Initialize(const bool InAutoRegister=true)
```

[Разбор связанной реализации](symbols-0167.md#sym-166535)

<a id="sym-166971"></a>

## UContentBrowserAssetDataSource::Shutdown

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 94 · prototype

```
UE_API void UContentBrowserAssetDataSource::Shutdown()
```

[Разбор связанной реализации](symbols-0167.md#sym-166545)

<a id="sym-166972"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 102 · prototype

```
UE_API UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache()
```

[Разбор связанной реализации](symbols-0167.md#sym-166713)

<a id="sym-166973"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::~FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 103 · prototype

```
UE_API UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::~FAssetDataSourceFilterCache()
```

[Разбор связанной реализации](symbols-0167.md#sym-166714)

<a id="sym-166974"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 105 · prototype

```
UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache(const FAssetDataSourceFilterCache &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-166975"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 106 · prototype

```
UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::FAssetDataSourceFilterCache(FAssetDataSourceFilterCache &&)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-166976"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::operator =

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 108 · prototype

```
FAssetDataSourceFilterCache & UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::operator =(const FAssetDataSourceFilterCache &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-166977"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::operator =

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 109 · prototype

```
FAssetDataSourceFilterCache & UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::operator =(FAssetDataSourceFilterCache &&)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-166978"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::RemoveUnusedCachedData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 111 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::RemoveUnusedCachedData(const FContentBrowserDataFilterCacheIDOwner & IDOwner,TArrayView<const FName> InVirtualPathsInUse,const FContentBrowserDataFilter & DataFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166717)

<a id="sym-166979"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::ClearCachedData

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 112 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::ClearCachedData(const FContentBrowserDataFilterCacheIDOwner & IDOwner)
```

[Разбор связанной реализации](symbols-0167.md#sym-166718)

<a id="sym-166980"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::Reset

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 113 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::Reset()
```

[Разбор связанной реализации](symbols-0167.md#sym-166719)

<a id="sym-166981"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::GetCachedCompiledInternalPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 118 · prototype

```
UE_API bool UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::GetCachedCompiledInternalPaths(const FContentBrowserDataFilter & InFilter,FName InVirtualPath,TSet<FName> & OutCompiledInternalPath) const
```

[Разбор связанной реализации](symbols-0167.md#sym-166715)

<a id="sym-166982"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::CacheCompiledInternalPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 119 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::CacheCompiledInternalPaths(const FContentBrowserDataFilter & InFilter,FName InVirtualPath,const TSet<FName> & CompiledInternalPaths)
```

[Разбор связанной реализации](symbols-0167.md#sym-166716)

<a id="sym-166983"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathAdded

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 121 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathAdded(FName Path,FStringView PathString,uint32 PathHash,FName ParentPath,uint32 ParentPathHash,int32 PathDepth)
```

[Разбор связанной реализации](symbols-0167.md#sym-166720)

<a id="sym-166984"></a>

## UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathRemoved

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 122 · prototype

```
UE_API void UContentBrowserAssetDataSource::FAssetDataSourceFilterCache::OnPathRemoved(FName Path,uint32 PathHash)
```

[Разбор связанной реализации](symbols-0167.md#sym-166721)

<a id="sym-166985"></a>

## UContentBrowserAssetDataSource::PopulateAssetFilterInputParams

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 188 · prototype

```
UE_API bool UContentBrowserAssetDataSource::PopulateAssetFilterInputParams(FAssetFilterInputParams & Params,UContentBrowserDataSource * DataSource,IAssetRegistry * InAssetRegistry,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,ICollectionManager * CollectionManager=nullptr,FAssetDataSourceFilterCache * InFilterCache=nullptr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166547)

Комментарий исходника

```
Call in CompileFilter() to populate an FAssetFilterInputParams for use in CreatePathFilter and CreateAssetFilter.

@param Params The FAssetFilterInputParams struct to populate with data
@param DataSource The DataSource that CompileFilter() is being called on
@param InAssetRegistry A pointer to the Asset Registry to save time having to find it
@param InFilter The input filter supplied to CompileFilter()
@param OutCompiledFilter The output filer supplied to CompileFilter()
@param CollectionManager If set, this will be used to filter objects when a collection filter is requested. If not set, and a collection filter is requested, the function will return false.

@return false if it's not possible to display folders or assets, otherwise true
```

<a id="sym-166986"></a>

## UContentBrowserAssetDataSource::CreatePathFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 201 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CreatePathFilter(FAssetFilterInputParams & Params,FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FSubPathEnumerationFunc SubPathEnumeration)
```

[Разбор связанной реализации](symbols-0167.md#sym-166548)

Комментарий исходника

```
Call in CompileFilter() after PopulateAssetFilterInputParams() to fill OutCompiledFilter with an FContentBrowserCompiledAssetDataFilter capable of filtering folders

@param Params The params generated from PopulateAssetFilterInputParams()
@param InPath The input path supplied to CompileFilter()
@param InFilter The input filter supplied to CompileFilter()
@param OutCompiledFilter The output filer supplied to CompileFilter()
@param SubPathEnumeration A function that calls its input function on all subpaths of the given input path, optionally recursive

@return false if it's not possible to display any folders, otherwise true
```

<a id="sym-166987"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 214 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CreateAssetFilter(FAssetFilterInputParams & Params,FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FSubPathEnumerationFunc * GetSubPackagePathsFunc=nullptr,FCollectionEnumerationFunc * GetCollectionObjectPathsFunc=nullptr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166553)

Комментарий исходника

```
Call in CompileFilter() after CreatePathFilter() to fill OutCompiledFilter with an FContentBrowserCompiledAssetDataFilter capable of filtering assets

@param Params The params generated from PopulateAssetFilterInputParams()
@param InPath The input path supplied to CompileFilter()
@param InFilter The input filter supplied to CompileFilter()
@param OutCompiledFilter The output filer supplied to CompileFilter()
@param FGetSubPathsFunc A optional function to override how the package paths are expended.

@return false if it's not possible to display any assets, otherwise true
```

<a id="sym-166988"></a>

## UContentBrowserAssetDataSource::CreateAssetFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 217 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CreateAssetFilter(FAssetFilterInputParams & Params,FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter,FCompileARFilterFunc CreateCompiledFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166565)

<a id="sym-166989"></a>

## UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 231 · prototype

```
UE_API void UContentBrowserAssetDataSource::EnumerateFoldersMatchingFilter(UContentBrowserDataSource * DataSource,const FContentBrowserCompiledAssetDataFilter * AssetDataFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink,FSubPathEnumerationFunc SubPathEnumeration,FCreateFolderItemFunc CreateFolderItem)
```

[Разбор связанной реализации](symbols-0167.md#sym-166571)

Комментарий исходника

```
Call in EnumerateItemsMatchingFilter() to generate a list of folders that match the compiled filter.
It is the caller's responsibility to verify EContentBrowserItemTypeFilter::IncludeFolders is set before enumerating.

@param DataSource The DataSource that EnumerateItemsMatchingFilter is being called on
@param AssetDataFilter The filter to use when deciding whether a path is a valid folder
@param InCallback The callback function supplied by EnumerateItemsMatchingFilter()
@param SubPathEnumeration A function that calls its input function on all subpaths of the given input path, optionally recursive
@param CreateFolderItem A function that generates an FContentBrowserItemData folder for the given input path

@return
```

<a id="sym-166990"></a>

## UContentBrowserAssetDataSource::DoesItemPassFolderFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 243 · prototype

```
UE_API bool UContentBrowserAssetDataSource::DoesItemPassFolderFilter(UContentBrowserDataSource * DataSource,const FContentBrowserItemData & InItem,const FContentBrowserCompiledAssetDataFilter & Filter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166600)

Комментарий исходника

```
Call in DoesItemPassFilter() to check if a folder passes the compiled asset data filter.
It is the caller's responsibility to verify EContentBrowserItemTypeFilter::IncludeFolders is set before enumerating.

@param DataSource The DataSource that DoesItemPassFilter() is being called on
@param InItem The folder item to test against the filter supplied by DoesItemPassFilter()
@param Filter The compiled filter to test with supplied by DoesItemPassFilter()

@return true if the folder passes the filter
```

<a id="sym-166991"></a>

## UContentBrowserAssetDataSource::CompileFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 245 · prototype

```
UE_API void UContentBrowserAssetDataSource::CompileFilter(const FName InPath,const FContentBrowserDataFilter & InFilter,FContentBrowserDataCompiledFilter & OutCompiledFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166566)

<a id="sym-166992"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 247 · prototype

```
UE_API void UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166576)

<a id="sym-166993"></a>

## UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 248 · prototype

```
UE_API void UContentBrowserAssetDataSource::EnumerateItemsMatchingFilter(const FContentBrowserDataCompiledFilter & InFilter,const TGetOrEnumerateSink<FContentBrowserItemData> & InSink)
```

[Разбор связанной реализации](symbols-0167.md#sym-166577)

<a id="sym-166994"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 250 · prototype

```
UE_API void UContentBrowserAssetDataSource::EnumerateItemsAtPath(const FName InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166587)

<a id="sym-166995"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtPaths

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 252 · prototype

```
UE_API bool UContentBrowserAssetDataSource::EnumerateItemsAtPaths(const TArrayView<FContentBrowserItemPath> InPaths,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166589)

<a id="sym-166996"></a>

## UContentBrowserAssetDataSource::EnumerateItemsAtUserProvidedPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 254 · prototype

```
UE_API void UContentBrowserAssetDataSource::EnumerateItemsAtUserProvidedPath(const FStringView InPath,const EContentBrowserItemTypeFilter InItemTypeFilter,TFunctionRef<bool (FContentBrowserItemData &&)> InCallback)
```

[Разбор связанной реализации](symbols-0167.md#sym-166591)

<a id="sym-166997"></a>

## UContentBrowserAssetDataSource::IsDiscoveringItems

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 256 · prototype

```
UE_API bool UContentBrowserAssetDataSource::IsDiscoveringItems(FText * OutStatus=nullptr)
```

[Разбор связанной реализации](symbols-0167.md#sym-166592)

<a id="sym-166998"></a>

## UContentBrowserAssetDataSource::PrioritizeSearchPath

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 258 · prototype

```
UE_API bool UContentBrowserAssetDataSource::PrioritizeSearchPath(const FName InPath)
```

[Разбор связанной реализации](symbols-0167.md#sym-166593)

<a id="sym-166999"></a>

## UContentBrowserAssetDataSource::IsFolderVisible

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 260 · prototype

```
UE_API bool UContentBrowserAssetDataSource::IsFolderVisible(const FName InPath,const EContentBrowserIsFolderVisibleFlags InFlags,const FContentBrowserFolderContentsFilter & InContentsFilter)
```

[Разбор связанной реализации](symbols-0167.md#sym-166594)

<a id="sym-167000"></a>

## UContentBrowserAssetDataSource::CanCreateFolder

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/Public/ContentBrowserAssetDataSource.h, строка 262 · prototype

```
UE_API bool UContentBrowserAssetDataSource::CanCreateFolder(const FName InPath,FText * OutErrorMsg)
```

[Разбор связанной реализации](symbols-0167.md#sym-166597)

