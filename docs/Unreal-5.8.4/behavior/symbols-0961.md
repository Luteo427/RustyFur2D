# Записи 960001–961000

[По модулям](README.md) · [Предыдущий том](symbols-0960.md) · [Следующий том](symbols-0962.md)

<a id="sym-960001"></a>

## SOutputLog::~SOutputLog

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1468 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SOutputLog::~SOutputLog()
```

AST · строки 1468–1483

```
1470 Если (GLog != nullptr)
1472   Вызывает GLog->RemoveOutputDevice(this)
1475 Ветка препроцессора — #if WITH_EDITOR
1476   Если (UObjectInitialized() && !GExitPurge)
1478     Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
1479     Вызывает Settings->OnSettingChanged().Remove(SettingsWatchHandle)
```

<a id="sym-960002"></a>

## SOutputLog::Tick

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1485 · function

```
void SOutputLog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1485–1494

```
1487 Если (MessagesTextMarshaller->SubmitPendingMessages())
1490   Вызывает RequestForceScroll(true)
1493 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-960003"></a>

## SOutputLog::CreateLogMessages

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1501 · function

```
bool SOutputLog::CreateLogMessages(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category,TArray<TSharedPtr<FOutputLogMessage>> & OutMessages)
```

AST · строки 1501–1584

```
1503 Если (Verbosity == ELogVerbosity::SetColor)
1506   Возвращает false
1508 Иначе
1512   Объявляет — FName Style;
1513   Если (Category == NAME_Cmd)
1515     Записывает в Style значение NAME_StyleLogCommand
1517   Иначе
1517     Если (Verbosity == ELogVerbosity::Error || FCString::Stristr(V, TEXT("Error:")) != nullptr)
1519       Записывает в Style значение NAME_StyleLogError
1521     Иначе
1521       Если (Verbosity == ELogVerbosity::Warning || FCString::Stristr(V, TEXT("Warning:")) != nullptr)
1523         Записывает в Style значение NAME_StyleLogWarning
1525       Иначе
1527         Записывает в Style значение NAME_StyleLogNormal
1531   Объявляет — static ELogTimes::Type LogTimestampMode = ELogTimes::None;
1532   Если (UObjectInitialized() && !GExitPurge)
1535     Записывает в LogTimestampMode значение GetDefault<UOutputLogSettings>()->LogTimestampMode
1538   Объявляет — const int32 OldNumMessages = OutMessages.Num();
1541   Объявляет — TArray<FTextRange> LineRanges;
1542   Объявляет — FString CurrentLogDump = V;
1543   Вызывает FTextRange::CalculateLineRangesFromString(CurrentLogDump, LineRanges)
1545   Объявляет — bool bIsFirstLineInMessage = true;
1546   Перебор — for (const FTextRange& LineRange : LineRanges)
1548     Если (!LineRange.IsEmpty())
1550       Объявляет — FString Line = CurrentLogDump.Mid(LineRange.BeginIndex, LineRange.Len());
1551       Записывает в Line значение Line.ConvertTabsToSpaces(4)
1554       Объявляет — static const int32 HardWrapLen = 600;
1555       Цикл — for (int32 CurrentStartIndex = 0; CurrentStartIndex < Line.Len();)
1557         Объявляет — int32 HardWrapLineLen = 0;
1558         Если (bIsFirstLineInMessage)
1560           Объявляет — int32 CategoryStartIndex;
1561           Объявляет — const FString MessagePrefix = FOutputDeviceHelper::FormatLogLine(Verbosity, Category, nullptr, LogTimestampMode, -1.0, /*out*/ &CategoryStartIndex);
1563           Записывает в HardWrapLineLen значение FMath::Min(HardWrapLen - MessagePrefix.Len(), Line.Len() - CurrentStartIndex)
1564           Объявляет — const FString HardWrapLine = Line.Mid(CurrentStartIndex, HardWrapLineLen);
1566           Вызывает OutMessages.Add(MakeShared<FOutputLogMessage>(MakeShared<FString>(MessagePrefix + HardWrapLine), Verbosity, Category, Style, CategoryStartIndex))
1568         Иначе
1570           Записывает в HardWrapLineLen значение FMath::Min(HardWrapLen, Line.Len() - CurrentStartIndex)
1571           Объявляет — FString HardWrapLine = Line.Mid(CurrentStartIndex, HardWrapLineLen);
1573           Вызывает OutMessages.Add(MakeShared<FOutputLogMessage>(MakeShared<FString>(MoveTemp(HardWrapLine)), Verbosity, Category, Style, INDEX_NONE))
1576         Записывает в bIsFirstLineInMessage значение false
1577         Обновляет CurrentStartIndex операцией += с HardWrapLineLen
1582   Возвращает OldNumMessages != OutMessages.Num()
```

<a id="sym-960004"></a>

## SOutputLog::Serialize

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1586 · function

```
void SOutputLog::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 1586–1592

```
1588 Если (!bEnableLoggingLimit || MessagesTextMarshaller->GetNumCachedMessages() < LoggingLineLimit)
1590   Вызывает MessagesTextMarshaller->AppendPendingMessage(V, Verbosity, Category)
```

<a id="sym-960005"></a>

## SOutputLog::MakeLogLimitMenuItem

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1594 · function

```
TSharedRef<SWidget> SOutputLog::MakeLogLimitMenuItem()
```

AST · строки 1594–1626

```
1596 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LimitLog", "Logging Limit")) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .Justification(ETextJustify::Right) .MinDesiredValueWidth(100) .MaxSliderValue(100000) .OnValueChanged_Lambda([this](int32 NewValue){ if (NewValue > 100) { LoggingLineLimit = NewValue; } }) .Value_Lambda([this](){ return LoggingLineLimit; }) ]
```

<a id="sym-960006"></a>

## SOutputLog::MakeLogLimitMenuItem::__anon9e30401d0f02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1618 · function

```
SOutputLog::MakeLogLimitMenuItem::__anon9e30401d0f02(int32 NewValue)
```

Лямбда AST · строки 1618–1623

```
1618 Захват лямбды — [this]
1619 Если (NewValue > 100)
1621   Записывает в LoggingLineLimit значение NewValue
```

<a id="sym-960007"></a>

## SOutputLog::MakeLogLimitMenuItem::__anon9e30401d1002

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1624 · function

```
SOutputLog::MakeLogLimitMenuItem::__anon9e30401d1002()
```

Лямбда AST · строки 1624–1624

```
1624 Захват лямбды — [this]
1624 Возвращает LoggingLineLimit
```

<a id="sym-960008"></a>

## SOutputLog::ExtendTextBoxMenu

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1628 · function

```
void SOutputLog::ExtendTextBoxMenu(FMenuBuilder & Builder)
```

AST · строки 1628–1703

```
1630 Объявляет — FUIAction ClearOutputLogAction( FExecuteAction::CreateRaw( this, &SOutputLog::OnClearLog ), FCanExecuteAction::CreateSP( this, &SOutputLog::CanClearLog ) );
1635 Вызывает Builder.AddMenuEntry( NSLOCTEXT("OutputLog", "ClearLogLabel", "Clear Log"), NSLOCTEXT("OutputLog", "ClearLogTooltip", "Clears all log messages"), FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "OutputLog.ClearLog"), ClearOutputLogAction )
1642 Вызывает Builder.AddMenuEntry( NSLOCTEXT("OutputLog", "ShowLogInExplorerLabel", "Show Log File in Explorer"), NSLOCTEXT("OutputLog", "ShowLogInExplorerTooltip", "Opens the folder containing the current Output Log file in Explorer"), FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "OutputLog.OpenSourceLocation"), FUIAction(FExecuteAction::CreateRaw(this, &SOutputLog::OpenLogFileInExplorer)) )
1649 Вызывает Builder.AddMenuEntry( FUIAction( FExecuteAction::CreateLambda([this](){ bEnableLoggingLimit = !bEnableLoggingLimit; }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this] { return bEnableLoggingLimit; }), FIsActionButtonVisible::CreateLambda([this] { return bShouldShowLoggingLimitMenu; }) ), MakeLogLimitMenuItem(), NAME_None, LOCTEXT("LimitLogToolTip", "Limits Logging to specified number of lines."), EUserInterfaceActionType::ToggleButton)
1661 Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
1662 Объявляет — const FVector2D RelativeCursorPos = MessagesTextBox->GetTickSpaceGeometry().AbsoluteToLocal(CursorPos);
1663 Объявляет — const FTextLocation CursorTextLocation = MessagesTextMarshaller->GetTextLocationAt(RelativeCursorPos);
1665 Если (CursorTextLocation.IsValid())
1667   Объявляет — const FName CategoryName = MessagesTextMarshaller->GetCategoryForLocation(CursorTextLocation);
1669   Если (!CategoryName.IsNone())
1671     Вызывает Builder.BeginSection(NAME_None, FText::Format(LOCTEXT("CategoryActionsSectionHeading", "Category {0}"), FText::FromName(CategoryName)))
1673     Если (CategoryName == MessagesTextMarshaller->GetCategoryToHighlight())
1675       Объявляет — FUIAction StopHighlightingCategoryAction( FExecuteAction::CreateRaw(this, &SOutputLog::OnHighlightCategory, FName()) );
1679       Вызывает Builder.AddMenuEntry( LOCTEXT("StopHighlightCategoryAction", "Remove category highlights"), LOCTEXT("StopHighlightCategoryActionTooltip", "Stop highlighting all messages for this category"), FSlateIcon(), StopHighlightingCategoryAction )
1686     Иначе
1688       Объявляет — FUIAction HighlightCategoryAction( FExecuteAction::CreateRaw(this, &SOutputLog::OnHighlightCategory, CategoryName) );
1692       Вызывает Builder.AddMenuEntry( FText::Format(LOCTEXT("HighlightCategoryAction", "Highlight category {0}"), FText::FromName(CategoryName)), LOCTEXT("HighlightCategoryActionTooltip", "Highlights all messages for this category"), FSlateIcon(), HighlightCategoryAction )
1700     Вызывает Builder.EndSection()
```

<a id="sym-960009"></a>

## SOutputLog::ExtendTextBoxMenu::__anon9e30401d1102

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1651 · function

```
SOutputLog::ExtendTextBoxMenu::__anon9e30401d1102()
```

Лямбда AST · строки 1651–1651

```
1651 Захват лямбды — [this]
1651 Записывает в bEnableLoggingLimit значение !bEnableLoggingLimit
```

<a id="sym-960010"></a>

## SOutputLog::ExtendTextBoxMenu::__anon9e30401d1202

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1652 · function

```
SOutputLog::ExtendTextBoxMenu::__anon9e30401d1202
```

Лямбда AST · строки 1652–1652

```
1652 Захват лямбды — []
1652 Возвращает true
```

<a id="sym-960011"></a>

## SOutputLog::ExtendTextBoxMenu::__anon9e30401d1302

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1653 · function

```
SOutputLog::ExtendTextBoxMenu::__anon9e30401d1302
```

Лямбда AST · строки 1653–1653

```
1653 Захват лямбды — [this]
1653 Возвращает bEnableLoggingLimit
```

<a id="sym-960012"></a>

## SOutputLog::ExtendTextBoxMenu::__anon9e30401d1402

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1654 · function

```
SOutputLog::ExtendTextBoxMenu::__anon9e30401d1402
```

Лямбда AST · строки 1654–1654

```
1654 Захват лямбды — [this]
1654 Возвращает bShouldShowLoggingLimitMenu
```

<a id="sym-960013"></a>

## SOutputLog::OnClearLog

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1705 · function

```
void SOutputLog::OnClearLog()
```

AST · строки 1705–1715

```
1708 Вызывает MessagesTextBox->GoTo(FTextLocation(0))
1710 Вызывает MessagesTextMarshaller->ClearMessages()
1711 Вызывает MessagesTextBox->Refresh()
1712 Записывает в bIsUserScrolled значение false
1714 Объявляет — [[maybe_unused]] bool bOnClearLogDelegateExecuted = OnClearLogDelegate.ExecuteIfBound();
```

<a id="sym-960014"></a>

## SOutputLog::OnHighlightCategory

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1717 · function

```
void SOutputLog::OnHighlightCategory(FName NewCategoryToHighlight)
```

AST · строки 1717–1722

```
1719 Вызывает MessagesTextMarshaller->SetCategoryToHighlight(NewCategoryToHighlight)
1721 Вызывает RefreshAllPreservingLocation()
```

<a id="sym-960015"></a>

## SOutputLog::HandleSettingChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1724 · function

```
void SOutputLog::HandleSettingChanged(FName ChangedSettingName)
```

Передаёт управление RefreshAllPreservingLocation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1724–1727

```
1726 Вызывает RefreshAllPreservingLocation()
```

<a id="sym-960016"></a>

## SOutputLog::RefreshAllPreservingLocation

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1729 · function

```
void SOutputLog::RefreshAllPreservingLocation()
```

AST · строки 1729–1742

```
1731 Объявляет — const FTextLocation LastCursorTextLocation = MessagesTextBox->GetCursorLocation();
1733 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
1734 Вызывает MessagesTextMarshaller->MakeDirty()
1735 Вызывает MessagesTextBox->Refresh()
1741 Вызывает MessagesTextBox->GoTo(LastCursorTextLocation)
```

<a id="sym-960017"></a>

## SOutputLog::OnUserScrolled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1744 · function

```
void SOutputLog::OnUserScrolled(float ScrollOffset)
```

AST · строки 1744–1747

```
1746 Записывает в bIsUserScrolled значение ScrollOffset < 1.0 && !FMath::IsNearlyEqual(ScrollOffset, 1.0f)
```

<a id="sym-960018"></a>

## SOutputLog::CanClearLog

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1749 · function

```
bool SOutputLog::CanClearLog() const
```

AST · строки 1749–1752

```
1751 Возвращает MessagesTextMarshaller->GetNumMessages() > 0
```

<a id="sym-960019"></a>

## SOutputLog::FocusConsoleCommandBox

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1754 · function

```
void SOutputLog::FocusConsoleCommandBox()
```

AST · строки 1754–1757

```
1756 Вызывает FSlateApplication::Get().SetKeyboardFocus(ConsoleInputBox->GetEditableTextBox(), EFocusCause::SetDirectly)
```

<a id="sym-960020"></a>

## SOutputLog::OnConsoleCommandExecuted

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1759 · function

```
void SOutputLog::OnConsoleCommandExecuted()
```

AST · строки 1759–1764

```
1762 Вызывает MessagesTextMarshaller->SubmitPendingMessages()
1763 Вызывает RequestForceScroll()
```

<a id="sym-960021"></a>

## SOutputLog::RequestForceScroll

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1766 · function

```
void SOutputLog::RequestForceScroll(bool bIfUserHasNotScrolledUp)
```

AST · строки 1766–1774

```
1768 Если (MessagesTextMarshaller->GetNumFilteredMessages() > 0 && (!bIfUserHasNotScrolledUp || !bIsUserScrolled))
1771   Вызывает MessagesTextBox->ScrollTo(ETextLocation::EndOfDocument)
1772   Записывает в bIsUserScrolled значение false
```

<a id="sym-960022"></a>

## SOutputLog::Refresh

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1776 · function

```
void SOutputLog::Refresh()
```

AST · строки 1776–1789

```
1778 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
1779   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(SOutputLog::Refresh, SlateChannel)
1783 Вызывает MessagesTextMarshaller->CountMessages()
1785 Вызывает MessagesTextBox->GoTo(FTextLocation(0))
1786 Вызывает MessagesTextMarshaller->MakeDirty()
1787 Вызывает MessagesTextBox->Refresh()
1788 Вызывает RequestForceScroll()
```

<a id="sym-960023"></a>

## SOutputLog::IsWordWrapEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1791 · function

```
bool SOutputLog::IsWordWrapEnabled() const
```

AST · строки 1791–1795

```
1793 Объявляет — const UOutputLogSettings* Settings = GetDefault<UOutputLogSettings>();
1794 Возвращает Settings ? Settings->bEnableOutputLogWordWrap : false
```

<a id="sym-960024"></a>

## SOutputLog::SetWordWrapEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1797 · function

```
void SOutputLog::SetWordWrapEnabled(ECheckBoxState InValue)
```

AST · строки 1797–1808

```
1799 Объявляет — const bool bWordWrapEnabled = (InValue == ECheckBoxState::Checked);
1800 Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
1801 Если (Settings)
1803   Записывает в Settings->bEnableOutputLogWordWrap значение bWordWrapEnabled
1804   Вызывает Settings->SaveConfig()
1807 Вызывает RequestForceScroll(true)
```

<a id="sym-960025"></a>

## SOutputLog::GetSelectedTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1810 · function

```
ELogTimes::Type SOutputLog::GetSelectedTimestampMode()
```

AST · строки 1810–1814

```
1812 Объявляет — const UOutputLogSettings* Settings = GetDefault<UOutputLogSettings>();
1813 Возвращает Settings->LogTimestampMode
```

<a id="sym-960026"></a>

## SOutputLog::IsSelectedTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1816 · function

```
bool SOutputLog::IsSelectedTimestampMode(ELogTimes::Type NewType)
```

AST · строки 1816–1819

```
1818 Возвращает GetSelectedTimestampMode() == NewType
```

<a id="sym-960027"></a>

## SOutputLog::AddTimestampMenuSection

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1821 · function

```
void SOutputLog::AddTimestampMenuSection(FMenuBuilder & Menu)
```

AST · строки 1821–1854

```
1824 Вызывает Menu.BeginSection("LoggingTimestampSection")
1826 Объявляет — const UEnum* Enum = StaticEnum<ELogTimes::Type>();
1828 Цикл — for (int CurrentTimeStampType = 0; CurrentTimeStampType < Enum->NumEnums() - 1; CurrentTimeStampType++)
1831   Объявляет — ELogTimes::Type TimeStampType = static_cast<ELogTimes::Type>(CurrentTimeStampType);
1832   Объявляет — FText Tooltip;
1834   Ветка препроцессора — #if WITH_EDITOR
1835     Записывает в Tooltip значение Enum->GetToolTipTextByIndex(CurrentTimeStampType)
1838   Вызывает Menu.AddMenuEntry(Enum->GetDisplayNameTextByIndex(CurrentTimeStampType), Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TimeStampType] { SetTimestampMode(TimeStampType); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([this, TimeStampType] { return IsSelectedTimestampMode(TimeStampType); }) ), NAME_None, EUserInterfaceActionType::RadioButton)
1853 Вызывает Menu.EndSection()
```

<a id="sym-960028"></a>

## SOutputLog::AddTimestampMenuSection::__anon9e30401d1502

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1842 · function

```
SOutputLog::AddTimestampMenuSection::__anon9e30401d1502
```

Лямбда AST · строки 1842–1844

```
1842 Захват лямбды — [this, TimeStampType]
1843 Вызывает SetTimestampMode(TimeStampType)
```

<a id="sym-960029"></a>

## SOutputLog::AddTimestampMenuSection::__anon9e30401d1602

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1845 · function

```
SOutputLog::AddTimestampMenuSection::__anon9e30401d1602
```

Лямбда AST · строки 1845–1845

```
1845 Захват лямбды — []
1845 Возвращает true
```

<a id="sym-960030"></a>

## SOutputLog::AddTimestampMenuSection::__anon9e30401d1702

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1846 · function

```
SOutputLog::AddTimestampMenuSection::__anon9e30401d1702
```

Лямбда AST · строки 1846–1846

```
1846 Захват лямбды — [this, TimeStampType]
1846 Возвращает IsSelectedTimestampMode(TimeStampType)
```

<a id="sym-960031"></a>

## SOutputLog::SetTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1856 · function

```
void SOutputLog::SetTimestampMode(ELogTimes::Type InValue)
```

AST · строки 1856–1865

```
1858 Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
1859 Если (Settings)
1861   Записывает в Settings->LogTimestampMode значение InValue
1862   Вызывает Settings->SaveConfig()
1864 Вызывает RequestForceScroll(true)
```

<a id="sym-960032"></a>

## SOutputLog::IsClearOnPIEEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1868 · function

```
bool SOutputLog::IsClearOnPIEEnabled() const
```

AST · строки 1868–1872

```
1870 Объявляет — const UOutputLogSettings* Settings = GetDefault<UOutputLogSettings>();
1871 Возвращает Settings ? Settings->bEnableOutputLogClearOnPIE : false
```

<a id="sym-960033"></a>

## SOutputLog::SetClearOnPIE

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1874 · function

```
void SOutputLog::SetClearOnPIE(ECheckBoxState InValue)
```

AST · строки 1874–1883

```
1876 Объявляет — const bool bClearOnPIEEnabled = (InValue == ECheckBoxState::Checked);
1877 Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
1878 Если (Settings)
1880   Записывает в Settings->bEnableOutputLogClearOnPIE значение bClearOnPIEEnabled
1881   Вызывает Settings->SaveConfig()
```

<a id="sym-960034"></a>

## SOutputLog::BuildInitialLogCategoryFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1886 · function

```
void SOutputLog::BuildInitialLogCategoryFilter(const FArguments & InArgs)
```

AST · строки 1886–1909

```
1888 Записывает в Filter.AllowLogCategoryCallback значение InArgs._AllowInitialLogCategory
1890 Если (InArgs._Messages && InArgs._AllowInitialLogCategory.IsBound())
1892   Объявляет — bool bCategoryAlreadyInSet;
1893   Объявляет — TSet<FName> CategoryNames;
1894   Перебор — for (const TSharedPtr<FOutputLogMessage>& Message : *InArgs._Messages)
1896     Вызывает CategoryNames.Add(Message->Category, &bCategoryAlreadyInSet)
1897     Если (!bCategoryAlreadyInSet)
1899       Объявляет — const bool bIsDeselectedByDefault = !InArgs._AllowInitialLogCategory.Execute(Message->Category);
1900       Вызывает Filter.AddAvailableLogCategory(Message->Category, bIsDeselectedByDefault ? false : TOptional<bool>())
1905 Цикл — for (auto DefaultCategorySelectionIt = InArgs._DefaultCategorySelection.CreateConstIterator(); DefaultCategorySelectionIt; ++DefaultCategorySelectionIt)
1907   Вызывает Filter.SetLogCategoryEnabled(DefaultCategorySelectionIt->Key, DefaultCategorySelectionIt->Value)
```

<a id="sym-960035"></a>

## SOutputLog::OnFilterTextChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1911 · function

```
void SOutputLog::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1911–1933

```
1913 Если (Filter.GetFilterText().ToString().Equals(InFilterText.ToString(), ESearchCase::CaseSensitive))
1916   Завершает вызов без значения
1920 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
1923 Вызывает Filter.SetFilterText(InFilterText)
1926 Вызывает FilterTextBox->SetError(Filter.GetSyntaxErrors())
1929 Вызывает Refresh()
1932 Вызывает MessagesTextBox->BeginSearch(InFilterText)
```

<a id="sym-960036"></a>

## SOutputLog::OnFilterTextCommitted

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1935 · function

```
void SOutputLog::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

Передаёт управление OnFilterTextChanged с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 1935–1938

```
1937 Вызывает OnFilterTextChanged(InFilterText)
```

<a id="sym-960037"></a>

## SOutputLog::MakeAddFilterMenu

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 1940 · function

```
TSharedRef<SWidget> SOutputLog::MakeAddFilterMenu()
```

AST · строки 1940–2067

```
1942 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
1944 Вызывает MenuBuilder.BeginSection("OutputLogVerbosityEntries", LOCTEXT("OutputLogVerbosityHeading", "Verbosity"))
1946 Объявляет — const FText AllLabel = LOCTEXT("AllLabel", "All");
1947 Объявляет — const FText EnabledLabel = LOCTEXT("EnabledLabel", "Filtered");
1948 Объявляет — const FText NoneLabel = LOCTEXT("NoneLabel", "None");
1950 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) .Padding(12, 0, 4, 0) [ SNew(STextBlock) .Text(LOCTEXT("Messages", "Messages")) .TextStyle(FAppStyle::Get(), "Menu.Label") .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 12, 2) [ SNew(SSegmentedControl<ELogLevelFilter>) .Value(this, &SOutputLog::GetMessagesFilter) .OnValueChanged(this, &SOutputLog::OnMessagesFilterChanged) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::None) .Text(NoneLabel) .ToolTip(LOCTEXT("NoMessagesTooltip", "No messages will be shown.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::Enabled) .Text(EnabledLabel) .ToolTip(LOCTEXT("EnabledMessagesTooltip", "Show messages from the enabled categories.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::All) .Text(AllLabel) .ToolTip(LOCTEXT("AllMessagesTooltip", "Show all messages, ignoring whether or not the category is enabled.")) ], FText::GetEmpty(), true )
1983 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) .Padding(12, 0, 4, 0) [ SNew(STextBlock) .Text(LOCTEXT("Warnings", "Warnings")) .TextStyle(FAppStyle::Get(), "Menu.Label") .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 12, 2) [ SNew(SSegmentedControl<ELogLevelFilter>) .Value(this, &SOutputLog::GetWarningsFilter) .OnValueChanged(this, &SOutputLog::OnWarningsFilterChanged) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::None) .Text(NoneLabel) .ToolTip(LOCTEXT("NoWarningsTooltip", "No warnings will be shown.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::Enabled) .Text(EnabledLabel) .ToolTip(LOCTEXT("EnabledWarningsTooltip", "Show warnings from the enabled categories.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::All) .Text(AllLabel) .ToolTip(LOCTEXT("AllWarningsTooltip", "Show all warnings, ignoring whether or not the category is enabled.")) ], FText::GetEmpty(), true )
2016 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) .Padding(12, 0, 4, 0) [ SNew(STextBlock) .Text(LOCTEXT("Errors", "Errors")) .TextStyle(FAppStyle::Get(), "Menu.Label") .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 12, 2) [ SNew(SSegmentedControl<ELogLevelFilter>) .Value(this, &SOutputLog::GetErrorsFilter) .OnValueChanged(this, &SOutputLog::OnErrorsFilterChanged) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::None) .Text(NoneLabel) .ToolTip(LOCTEXT("NoErrorsTooltip", "No errors will be shown.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::Enabled) .Text(EnabledLabel) .ToolTip(LOCTEXT("EnabledErrorsTooltip", "Show errors from the enabled categories.")) + SSegmentedControl<ELogLevelFilter>::Slot(ELogLevelFilter::All) .Text(AllLabel) .ToolTip(LOCTEXT("AllErrorsTooltip", "Show all errors, ignoring whether or not the category is enabled.")) ], FText::GetEmpty(), true )
2049 Вызывает MenuBuilder.EndSection()
2051 Вызывает MenuBuilder.BeginSection("OutputLogBetterFilter", LOCTEXT("OutputLogFilterCategories", "Categories"))
2053 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllFilterCategories", "Category Filters"), LOCTEXT("AllFilterCategoriesTooltip", "Select the log categories that are displayed."), FNewMenuDelegate::CreateSP(this, &SOutputLog::MakeSelectCategoriesSubMenu), FUIAction(FExecuteAction::CreateSP(this, &SOutputLog::CategoriesShowAll_Execute), FCanExecuteAction::CreateLambda([] { return true; }), FGetActionCheckState::CreateSP(this, &SOutputLog::CategoriesShowAll_IsChecked)), NAME_None, EUserInterfaceActionType::ToggleButton )
2064 Вызывает MenuBuilder.EndSection()
2066 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-960038"></a>

## SOutputLog::MakeAddFilterMenu::__anon9e30401d1802

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2058 · function

```
SOutputLog::MakeAddFilterMenu::__anon9e30401d1802
```

Лямбда AST · строки 2058–2058

```
2058 Захват лямбды — []
2058 Возвращает true
```

<a id="sym-960039"></a>

## SOutputLog::MakeSelectCategoriesSubMenu

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2069 · function

```
void SOutputLog::MakeSelectCategoriesSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 2069–2090

```
2071 Вызывает MenuBuilder.BeginSection("OutputLogCategoriesEntries")
2073 Перебор — for (const FOutputLogCategorySettings& Category : Filter.GetCategoryFilters())
2075   Объявляет — FString NameString = Category.Name.ToString();
2077   Вызывает MenuBuilder.AddMenuEntry( FText::AsCultureInvariant(NameString), FText::Format(LOCTEXT("Category_Tooltip", "Filter the Output Log to show category: {0}"), FText::AsCultureInvariant(NameString)), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SOutputLog::CategoriesSingle_Execute, Category.Name), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateSP(this, &SOutputLog::CategoriesSingle_IsChecked, Category.Name)), NAME_None, EUserInterfaceActionType::ToggleButton )
2089 Вызывает MenuBuilder.EndSection()
```

<a id="sym-960040"></a>

## SOutputLog::MakeSelectCategoriesSubMenu::__anon9e30401d1902

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2082 · function

```
SOutputLog::MakeSelectCategoriesSubMenu::__anon9e30401d1902
```

Лямбда AST · строки 2082–2082

```
2082 Захват лямбды — []
2082 Возвращает true
```

<a id="sym-960041"></a>

## SOutputLog::GetMessagesFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2092 · function

```
ELogLevelFilter SOutputLog::GetMessagesFilter() const
```

AST · строки 2092–2095

```
2094 Возвращает Filter.MessagesFilter
```

<a id="sym-960042"></a>

## SOutputLog::OnMessagesFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2097 · function

```
void SOutputLog::OnMessagesFilterChanged(ELogLevelFilter NewFilter)
```

AST · строки 2097–2102

```
2099 Записывает в Filter.MessagesFilter значение NewFilter
2100 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2101 Вызывает Refresh()
```

<a id="sym-960043"></a>

## SOutputLog::GetWarningsFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2104 · function

```
ELogLevelFilter SOutputLog::GetWarningsFilter() const
```

AST · строки 2104–2107

```
2106 Возвращает Filter.WarningsFilter
```

<a id="sym-960044"></a>

## SOutputLog::OnWarningsFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2109 · function

```
void SOutputLog::OnWarningsFilterChanged(ELogLevelFilter NewFilter)
```

AST · строки 2109–2114

```
2111 Записывает в Filter.WarningsFilter значение NewFilter
2112 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2113 Вызывает Refresh()
```

<a id="sym-960045"></a>

## SOutputLog::GetErrorsFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2116 · function

```
ELogLevelFilter SOutputLog::GetErrorsFilter() const
```

AST · строки 2116–2119

```
2118 Возвращает Filter.ErrorsFilter
```

<a id="sym-960046"></a>

## SOutputLog::OnErrorsFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2121 · function

```
void SOutputLog::OnErrorsFilterChanged(ELogLevelFilter NewFilter)
```

AST · строки 2121–2126

```
2123 Записывает в Filter.ErrorsFilter значение NewFilter
2124 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2125 Вызывает Refresh()
```

<a id="sym-960047"></a>

## SOutputLog::CategoriesShowAll_IsChecked

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2128 · function

```
ECheckBoxState SOutputLog::CategoriesShowAll_IsChecked() const
```

Возвращает результат Filter.AreAllCategoriesSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2128–2131

```
2130 Возвращает Filter.AreAllCategoriesSelected()
```

<a id="sym-960048"></a>

## SOutputLog::CategoriesSingle_IsChecked

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2133 · function

```
bool SOutputLog::CategoriesSingle_IsChecked(FName InName) const
```

Возвращает результат Filter.IsLogCategoryEnabled с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2133–2136

```
2135 Возвращает Filter.IsLogCategoryEnabled(InName)
```

<a id="sym-960049"></a>

## SOutputLog::CategoriesShowAll_Execute

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2138 · function

```
void SOutputLog::CategoriesShowAll_Execute()
```

AST · строки 2138–2149

```
2140 Объявляет — const ECheckBoxState CurrentState = Filter.AreAllCategoriesSelected();
2141 Объявляет — const bool NextState = CurrentState != ECheckBoxState::Checked;
2143 Вызывает Filter.SetAllCategoriesEnabled(NextState)
2146 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2148 Вызывает Refresh()
```

<a id="sym-960050"></a>

## SOutputLog::CategoriesSingle_Execute

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2151 · function

```
void SOutputLog::CategoriesSingle_Execute(FName InName)
```

AST · строки 2151–2159

```
2153 Вызывает Filter.ToggleLogCategory(InName)
2156 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2158 Вызывает Refresh()
```

<a id="sym-960051"></a>

## SOutputLog::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2161 · function

```
void SOutputLog::UpdateOutputLogFilter(const FOutputLogFilter & InFilter)
```

AST · строки 2161–2166

```
2163 Записывает в Filter значение InFilter
2164 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2165 Вызывает Refresh()
```

<a id="sym-960052"></a>

## SOutputLog::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2168 · function

```
void SOutputLog::UpdateOutputLogFilter(const FOutputLogFilterSettings & InSettings)
```

AST · строки 2168–2174

```
2170 Вызывает Filter.ApplySettings(InSettings)
2172 Вызывает MessagesTextMarshaller->MarkMessagesCacheAsDirty()
2173 Вызывает Refresh()
```

<a id="sym-960053"></a>

## __anon9e30401d1a11::GetWidgetFromContext

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2179 · function

```
TSharedPtr<SOutputLog> __anon9e30401d1a11::GetWidgetFromContext(const TContext & InContext)
```

AST · строки 2179–2190

```
2181 Объявляет — UOutputLogMenuContext* Context = InContext.template FindContext<UOutputLogMenuContext>();
2182 Если (!ensure(Context))
2184   Возвращает nullptr
2187 Объявляет — TSharedPtr<SOutputLog> Widget = Context->GetOutputLog();
2188 Вызывает ensure(Widget)
2189 Возвращает Widget
```

<a id="sym-960054"></a>

## SOutputLog::RegisterSettingsMenu

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2194 · function

```
void SOutputLog::RegisterSettingsMenu()
```

AST · строки 2194–2222

```
2201 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2202 Если (!ensure(ToolMenus))
2204   Завершает вызов без значения
2207 Если (ensure(!ToolMenus->IsMenuRegistered(SettingsMenuName)))
2209   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(SettingsMenuName);
2211   Объявляет — FToolMenuSection& Section = Menu->AddSection(NAME_None);
2213   Вызывает RegisterSettingsMenu_WordWrap(Section)
2214   Вызывает RegisterSettingsMenu_TimestampMode(Section)
2215   Вызывает RegisterSettingsMenu_ClearOnPIE(Section)
2217   Вызывает Section.AddSeparator(SettingsSeparatorName)
2219   Вызывает RegisterSettingsMenu_BrowseLogs(Section)
2220   Вызывает RegisterSettingsMenu_OpenLogExternal(Section)
```

<a id="sym-960055"></a>

## SOutputLog::RegisterSettingsMenu_WordWrap

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2225 · function

```
void SOutputLog::RegisterSettingsMenu_WordWrap(FToolMenuSection & InSection)
```

AST · строки 2225–2253

```
2227 Объявляет — FToolUIAction WordWrapAction;
2228 Записывает в WordWrapAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { This->SetWordWrapEnabled(This->IsWordWrapEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked); } })
2235 Записывает в WordWrapAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext& InContext) -> ECheckBoxState { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { return This->IsWordWrapEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; })
2245 Вызывает InSection.AddMenuEntry( SettingsWordWrapEntryName, LOCTEXT("WordWrapEnabledOption", "Enable Word Wrapping"), LOCTEXT("WordWrapEnabledOptionToolTip", "Enable word wrapping in the Output Log."), FSlateIcon(), WordWrapAction, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-960056"></a>

## SOutputLog::RegisterSettingsMenu_WordWrap::__anon9e30401d1b02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2229 · function

```
SOutputLog::RegisterSettingsMenu_WordWrap::__anon9e30401d1b02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2229–2234

```
2228 Захват лямбды — []
2230 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2232   Вызывает This->SetWordWrapEnabled(This->IsWordWrapEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked)
```

<a id="sym-960057"></a>

## SOutputLog::RegisterSettingsMenu_WordWrap::__anon9e30401d1c02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2236 · function

```
ECheckBoxState SOutputLog::RegisterSettingsMenu_WordWrap::__anon9e30401d1c02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2236–2243

```
2235 Захват лямбды — []
2237 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2239   Возвращает This->IsWordWrapEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2242 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-960058"></a>

## SOutputLog::RegisterSettingsMenu_TimestampMode

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2256 · function

```
void SOutputLog::RegisterSettingsMenu_TimestampMode(FToolMenuSection & InSection)
```

AST · строки 2256–2281

```
2258 Вызывает InSection.AddDynamicEntry(SettingsTimestampsSubMenuName, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { FText TimestampModeTooltip; #if WITH_EDITORONLY_DATA TimestampModeTooltip = UOutputLogSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UOutputLogSettings, LogTimestampMode))->GetToolTipText(); #endif // WITH_EDITORONLY_DATA if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InSection); ensure(This)) { InSection.AddSubMenu( SettingsTimestampsSubMenuName, TAttribute<FText>::CreateLambda([This]() { const UEnum* Enum = StaticEnum<ELogTimes::Type>(); return FText::Format(LOCTEXT("TimestampsSubmenu", "Timestamp Mode: {0}"), Enum->GetDisplayNameTextByIndex(This->GetSelectedTimestampMode())); }), TimestampModeTooltip, FNewMenuDelegate::CreateSP(This.ToSharedRef(), &SOutputLog::AddTimestampMenuSection) ); } }))
```

<a id="sym-960059"></a>

## SOutputLog::RegisterSettingsMenu_TimestampMode::__anon9e30401d1d02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2259 · function

```
SOutputLog::RegisterSettingsMenu_TimestampMode::__anon9e30401d1d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 2259–2280

```
2258 Захват лямбды — []
2260 Объявляет — FText TimestampModeTooltip;
2261 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2262   Записывает в TimestampModeTooltip значение UOutputLogSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UOutputLogSettings, LogTimestampMode))->GetToolTipText()
2266 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InSection); ensure(This))
2268   Вызывает InSection.AddSubMenu( SettingsTimestampsSubMenuName, TAttribute<FText>::CreateLambda([This]() { const UEnum* Enum = StaticEnum<ELogTimes::Type>(); return FText::Format(LOCTEXT("TimestampsSubmenu", "Timestamp Mode: {0}"), Enum->GetDisplayNameTextByIndex(This->GetSelectedTimestampMode())); }), TimestampModeTooltip, FNewMenuDelegate::CreateSP(This.ToSharedRef(), &SOutputLog::AddTimestampMenuSection) )
```

<a id="sym-960060"></a>

## SOutputLog::RegisterSettingsMenu_TimestampMode::__anon9e30401d1d02::__anon9e30401d1e02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2271 · function

```
SOutputLog::RegisterSettingsMenu_TimestampMode::__anon9e30401d1d02::__anon9e30401d1e02()
```

Лямбда AST · строки 2271–2275

```
2270 Захват лямбды — [This]
2272 Объявляет — const UEnum* Enum = StaticEnum<ELogTimes::Type>();
2273 Возвращает FText::Format(LOCTEXT("TimestampsSubmenu", "Timestamp Mode: {0}"), Enum->GetDisplayNameTextByIndex(This->GetSelectedTimestampMode()))
```

<a id="sym-960061"></a>

## SOutputLog::RegisterSettingsMenu_ClearOnPIE

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2284 · function

```
void SOutputLog::RegisterSettingsMenu_ClearOnPIE(FToolMenuSection & InSection)
```

AST · строки 2284–2314

```
2286 Ветка препроцессора — #if WITH_EDITOR
2287   Объявляет — FToolUIAction ClearOnPIEAction;
2288   Записывает в ClearOnPIEAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { This->SetClearOnPIE(This->IsClearOnPIEEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked); } })
2295   Записывает в ClearOnPIEAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext& InContext) -> ECheckBoxState { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { return This->IsClearOnPIEEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; })
2305   Вызывает InSection.AddMenuEntry( SettingsClearOnPIEEntryName, LOCTEXT("ClearOnPIE", "Clear on PIE"), LOCTEXT("ClearOnPIEToolTip", "Enable clearing of the Output Log on PIE startup."), FSlateIcon(), ClearOnPIEAction, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-960062"></a>

## SOutputLog::RegisterSettingsMenu_ClearOnPIE::__anon9e30401d1f02

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2289 · function

```
SOutputLog::RegisterSettingsMenu_ClearOnPIE::__anon9e30401d1f02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2289–2294

```
2288 Захват лямбды — []
2290 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2292   Вызывает This->SetClearOnPIE(This->IsClearOnPIEEnabled() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked)
```

<a id="sym-960063"></a>

## SOutputLog::RegisterSettingsMenu_ClearOnPIE::__anon9e30401d2002

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2296 · function

```
ECheckBoxState SOutputLog::RegisterSettingsMenu_ClearOnPIE::__anon9e30401d2002(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2296–2303

```
2295 Захват лямбды — []
2297 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2299   Возвращает This->IsClearOnPIEEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2302 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-960064"></a>

## SOutputLog::RegisterSettingsMenu_BrowseLogs

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2317 · function

```
void SOutputLog::RegisterSettingsMenu_BrowseLogs(FToolMenuSection & InSection)
```

AST · строки 2317–2332

```
2319 Вызывает InSection.AddMenuEntry( SettingsBrowseLogDirectoryEntryName, LOCTEXT("FindSourceFile", "Open Source Location"), LOCTEXT("FindSourceFileTooltip", "Opens the folder containing the source of the Output Log."), FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "OutputLog.OpenSourceLocation"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { This->OpenLogFileInExplorer(); } }) )
```

<a id="sym-960065"></a>

## SOutputLog::RegisterSettingsMenu_BrowseLogs::__anon9e30401d2102

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2325 · function

```
SOutputLog::RegisterSettingsMenu_BrowseLogs::__anon9e30401d2102(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2325–2330

```
2324 Захват лямбды — []
2326 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2328   Вызывает This->OpenLogFileInExplorer()
```

<a id="sym-960066"></a>

## SOutputLog::RegisterSettingsMenu_OpenLogExternal

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2335 · function

```
void SOutputLog::RegisterSettingsMenu_OpenLogExternal(FToolMenuSection & InSection)
```

AST · строки 2335–2350

```
2337 Вызывает InSection.AddMenuEntry( SettingsOpenLogExternalEntryName, LOCTEXT("OpenInExternalEditor", "Open In External Editor"), LOCTEXT("OpenInExternalEditorTooltip", "Opens the Output Log in the default external editor."), FSlateIcon(FOutputLogStyle::Get().GetStyleSetName(), "OutputLog.OpenInExternalEditor"), FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { if (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This)) { This->OpenLogFileInExternalEditor(); } }) )
```

<a id="sym-960067"></a>

## SOutputLog::RegisterSettingsMenu_OpenLogExternal::__anon9e30401d2202

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2343 · function

```
SOutputLog::RegisterSettingsMenu_OpenLogExternal::__anon9e30401d2202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 2343–2348

```
2342 Захват лямбды — []
2344 Если (TSharedPtr<SOutputLog> This = GetWidgetFromContext(InContext); ensure(This))
2346   Вызывает This->OpenLogFileInExternalEditor()
```

<a id="sym-960068"></a>

## SOutputLog::GetSettingsMenuProfileForFlags

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2352 · function

```
FName SOutputLog::GetSettingsMenuProfileForFlags(EOutputLogSettingsMenuFlags InFlags)
```

AST · строки 2352–2400

```
2354 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2355 Если (!ensure(ToolMenus) || InFlags == EOutputLogSettingsMenuFlags::None)
2357   Возвращает NAME_None
2360 Объявляет — const FName MenuProfileName = *FString::Printf(TEXT("OutputLogSettings_Flags%i"), static_cast<int32>(InFlags));
2361 Объявляет — FToolMenuProfile* FlagsProfile = ToolMenus->FindRuntimeMenuProfile(SettingsMenuName, MenuProfileName);
2362 Если (!FlagsProfile)
2364   Записывает в FlagsProfile значение ToolMenus->AddRuntimeMenuProfile(SettingsMenuName, MenuProfileName)
2366   Объявляет — const bool bSupportWordWrapping = !EnumHasAnyFlags(InFlags, EOutputLogSettingsMenuFlags::SkipEnableWordWrapping);
2367   Объявляет — const bool bSupportClearOnPie = !EnumHasAnyFlags(InFlags, EOutputLogSettingsMenuFlags::SkipClearOnPie);
2368   Объявляет — const bool bSupportBrowseLocation = !EnumHasAnyFlags(InFlags, EOutputLogSettingsMenuFlags::SkipOpenSourceButton);
2369   Объявляет — const bool bSupportExternalEditor = !EnumHasAnyFlags(InFlags, EOutputLogSettingsMenuFlags::SkipOpenInExternalEditorButton);
2371   Объявляет — const bool bNeedsSeparator = (bSupportWordWrapping || bSupportClearOnPie) && (bSupportBrowseLocation || bSupportExternalEditor);
2373   Если (!bSupportWordWrapping)
2375     Записывает в FlagsProfile->AddEntry(SettingsWordWrapEntryName)->Visibility значение ECustomizedToolMenuVisibility::Hidden
2378   Если (!bSupportClearOnPie)
2380     Записывает в FlagsProfile->AddEntry(SettingsClearOnPIEEntryName)->Visibility значение ECustomizedToolMenuVisibility::Hidden
2383   Если (!bNeedsSeparator)
2385     Записывает в FlagsProfile->AddEntry(SettingsSeparatorName)->Visibility значение ECustomizedToolMenuVisibility::Hidden
2388   Если (!bSupportBrowseLocation)
2390     Записывает в FlagsProfile->AddEntry(SettingsBrowseLogDirectoryEntryName)->Visibility значение ECustomizedToolMenuVisibility::Hidden
2393   Если (!bSupportExternalEditor)
2395     Записывает в FlagsProfile->AddEntry(SettingsOpenLogExternalEntryName)->Visibility значение ECustomizedToolMenuVisibility::Hidden
2399 Возвращает MenuProfileName
```

<a id="sym-960069"></a>

## SOutputLog::GetSettingsMenuContent

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2402 · function

```
TSharedRef<SWidget> SOutputLog::GetSettingsMenuContent(FName InMenuProfileName)
```

AST · строки 2402–2424

```
2404 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2405 Если (!ensure(ToolMenus))
2407   Возвращает SNullWidget::NullWidget
2410 Объявляет — FToolMenuContext MenuContext;
2412 Объявляет — UOutputLogMenuContext* OutputLogContext = NewObject<UOutputLogMenuContext>();
2413 Вызывает OutputLogContext->Init(SharedThis(this))
2414 Вызывает MenuContext.AddObject(OutputLogContext)
2416 Если (InMenuProfileName != NAME_None)
2418   Объявляет — UToolMenuProfileContext* ProfileContext = NewObject<UToolMenuProfileContext>();
2419   Вызывает ProfileContext->ActiveProfiles.Add(InMenuProfileName)
2420   Вызывает MenuContext.AddObject(ProfileContext)
2423 Возвращает ToolMenus->GenerateWidget(SettingsMenuName, MenuContext)
```

<a id="sym-960070"></a>

## SOutputLog::CreateDrawerDockButton

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2426 · function

```
TSharedRef<SWidget> SOutputLog::CreateDrawerDockButton()
```

AST · строки 2426–2471

```
2428 Если (bShouldCreateDrawerDockButton)
2430   Возвращает SNew(SButton) .ButtonStyle(FOutputLogStyle::Get(), "SimpleButton") .ToolTipText_Lambda( []() { return !FOutputLogModule::Get().GetOutputLogTab().IsValid() ? LOCTEXT("DockInLayout_Tooltip", "Docks this output log in the current layout.\nThe drawer will still be usable as a temporary log.") : LOCTEXT("FocusOnDocked_Tooltip", "Close the drawer and focus on the currently docked output log."); }) .ContentPadding(FMargin(1, 0)) .OnClicked(this, &SOutputLog::OnDockInLayoutClicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FOutputLogStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text_Lambda( []() { return !FOutputLogModule::Get().GetOutputLogTab().IsValid() ? LOCTEXT("DockInLayout", "Dock in Layout") : LOCTEXT("FocusOnDocked", "Focus On Docked"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
2470 Возвращает SNullWidget::NullWidget
```

<a id="sym-960071"></a>

## SOutputLog::CreateDrawerDockButton::__anon9e30401d2302

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2435 · function

```
SOutputLog::CreateDrawerDockButton::__anon9e30401d2302()
```

Лямбда AST · строки 2435–2439

```
2434 Захват лямбды — []
2436 Возвращает !FOutputLogModule::Get().GetOutputLogTab().IsValid() ? LOCTEXT("DockInLayout_Tooltip", "Docks this output log in the current layout.\nThe drawer will still be usable as a temporary log.") : LOCTEXT("FocusOnDocked_Tooltip", "Close the drawer and focus on the currently docked output log.")
```

<a id="sym-960072"></a>

## SOutputLog::CreateDrawerDockButton::__anon9e30401d2402

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2460 · function

```
SOutputLog::CreateDrawerDockButton::__anon9e30401d2402()
```

Лямбда AST · строки 2460–2464

```
2459 Захват лямбды — []
2461 Возвращает !FOutputLogModule::Get().GetOutputLogTab().IsValid() ? LOCTEXT("DockInLayout", "Dock in Layout") : LOCTEXT("FocusOnDocked", "Focus On Docked")
```

<a id="sym-960073"></a>

## SOutputLog::OpenLogFileInExplorer

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2473 · function

```
void SOutputLog::OpenLogFileInExplorer()
```

AST · строки 2473–2482

```
2475 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir());
2476 Если (!Path.Len() || !IFileManager::Get().DirectoryExists(*Path))
2478   Завершает вызов без значения
2481 Вызывает FPlatformProcess::ExploreFolder(*FPaths::GetPath(Path))
```

<a id="sym-960074"></a>

## SOutputLog::OpenLogFileInExternalEditor

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2484 · function

```
void SOutputLog::OpenLogFileInExternalEditor()
```

AST · строки 2484–2493

```
2486 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(FGenericPlatformOutputDevices::GetAbsoluteLogFilename());
2487 Если (!Path.Len() || IFileManager::Get().FileSize(*Path) == INDEX_NONE)
2489   Завершает вызов без значения
2492 Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*Path, NULL, ELaunchVerb::Open)
```

<a id="sym-960075"></a>

## SOutputLog::OnDockInLayoutClicked

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2495 · function

```
FReply SOutputLog::OnDockInLayoutClicked()
```

AST · строки 2495–2521

```
2497 Объявляет — TSharedPtr<SDockTab> DockedTab;
2500 Объявляет — UOutputLogSettings* Settings = GetMutableDefault<UOutputLogSettings>();
2501 Вызывает Filter.ExportSettings(Settings->OutputLogTabFilter)
2502 Вызывает Settings->SaveConfig()
2504 Объявляет — static const FName OutputLogTabName = FName("OutputLog");
2505 Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
2507   Если (TSharedPtr<FTabManager> TabManager = ActiveTab->GetTabManagerPtr())
2509     Записывает в DockedTab значение TabManager->TryInvokeTab(OutputLogTabName)
2513 Если (!DockedTab)
2515   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(OutputLogTabName)
2518 Вызывает OnCloseConsole.ExecuteIfBound()
2520 Возвращает FReply::Handled()
```

<a id="sym-960076"></a>

## FOutputLogFilter::AreAllCategoriesSelected

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2523 · function

```
ECheckBoxState FOutputLogFilter::AreAllCategoriesSelected() const
```

AST · строки 2523–2548

```
2525 Объявляет — int32 NumCategoriesEnabled = 0;
2526 Перебор — for (const TPair<FName, FOutputLogCategorySettings>& Pair : Categories)
2528   Объявляет — const FOutputLogCategorySettings& Category = Pair.Value;
2529   Если (Category.bEnabled)
2531     Операция — ++NumCategoriesEnabled
2533   Иначе
2533     Если (NumCategoriesEnabled > 0)
2535       Возвращает ECheckBoxState::Undetermined
2539 Если (NumCategoriesEnabled == Categories.Num())
2541   Возвращает ECheckBoxState::Checked
2543 Если (NumCategoriesEnabled == 0)
2545   Возвращает ECheckBoxState::Unchecked
2547 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-960077"></a>

## FOutputLogFilter::ApplySettings

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2550 · function

```
void FOutputLogFilter::ApplySettings(const FOutputLogFilterSettings & InSettings)
```

AST · строки 2550–2575

```
2552 Записывает в MessagesFilter значение InSettings.MessagesFilter
2553 Записывает в WarningsFilter значение InSettings.WarningsFilter
2554 Записывает в ErrorsFilter значение InSettings.ErrorsFilter
2556 Записывает в bSelectNewCategories значение InSettings.bSelectNewCategories
2558 Вызывает SetFilterText(InSettings.FilterText)
2560 Если (InSettings.Categories.Num() == 0)
2563   Вызывает SetAllCategoriesEnabled(true)
2565 Иначе
2569   Вызывает SetAllCategoriesEnabled(false)
2570   Перебор — for (const FOutputLogCategorySettings& Category : InSettings.Categories)
2572     Вызывает SetLogCategoryEnabled(Category.Name, Category.bEnabled)
```

<a id="sym-960078"></a>

## FOutputLogFilter::ExportSettings

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2577 · function

```
void FOutputLogFilter::ExportSettings(FOutputLogFilterSettings & OutSettings) const
```

AST · строки 2577–2593

```
2579 Записывает в OutSettings.MessagesFilter значение MessagesFilter
2580 Записывает в OutSettings.WarningsFilter значение WarningsFilter
2581 Записывает в OutSettings.ErrorsFilter значение ErrorsFilter
2583 Записывает в OutSettings.bSelectNewCategories значение bSelectNewCategories
2585 Если (AreAllCategoriesSelected() == ECheckBoxState::Checked)
2587   Вызывает OutSettings.Categories.Empty()
2589 Иначе
2591   Записывает в OutSettings.Categories значение GetCategoryFilters()
```

<a id="sym-960079"></a>

## FOutputLogFilter::IsMessageAllowed

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2595 · function

```
bool FOutputLogFilter::IsMessageAllowed(const TSharedPtr<FOutputLogMessage> & Message) const
```

AST · строки 2595–2617

```
2598 Объявляет — const ELogLevelFilter LevelFilter = GetMessageLevelFilter(Message);
2599 Если (LevelFilter == ELogLevelFilter::None)
2601   Возвращает false
2605 Если (!IgnoreFilterVerbosities.Contains(Message->Verbosity) && LevelFilter == ELogLevelFilter::Enabled && !IsLogCategoryEnabled(Message->Category))
2607   Возвращает false
2611 Если (!TextFilterExpressionEvaluator.TestTextFilter(FLogFilter_TextFilterExpressionContextOutputLog(*Message)))
2613   Возвращает false
2616 Возвращает true
```

<a id="sym-960080"></a>

## FOutputLogFilter::GetMessageLevelFilter

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2619 · function

```
ELogLevelFilter FOutputLogFilter::GetMessageLevelFilter(const TSharedPtr<FOutputLogMessage> & Message) const
```

AST · строки 2619–2630

```
2621 Выбор ветви — switch (Message->Verbosity)
2623   Ветка ELogVerbosity::Error
2624     Возвращает ErrorsFilter
2625   Ветка ELogVerbosity::Warning
2626     Возвращает WarningsFilter
2627   Ветка default
2628     Возвращает MessagesFilter
```

<a id="sym-960081"></a>

## FOutputLogFilter::GetCategoryFilters

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2632 · function

```
TArray<FOutputLogCategorySettings> FOutputLogFilter::GetCategoryFilters() const
```

AST · строки 2632–2646

```
2634 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
2635   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(FOutputLogFilter::GetCategoryFilters, SlateChannel)
2638 Если (bCategoriesNeedSorting)
2640   Вызывает const_cast<FOutputLogFilter*>(this)->Categories.KeyStableSort(FNameLexicalLess())
2641   Записывает в bCategoriesNeedSorting значение false
2643 Объявляет — TArray<FOutputLogCategorySettings> CategoryFilters;
2644 Вызывает Categories.GenerateValueArray(CategoryFilters)
2645 Возвращает CategoryFilters
```

<a id="sym-960082"></a>

## FOutputLogFilter::AddAvailableLogCategory

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2648 · function

```
void FOutputLogFilter::AddAvailableLogCategory(const FName & LogCategory,const TOptional<bool> & InitiallySelected)
```

AST · строки 2648–2659

```
2650 Ветка препроцессора — #if UE_SLATE_TRACE_ENABLED
2651   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_ON_CHANNEL(FOutputLogFilter::AddAvailableLogCategory, SlateChannel)
2654 Если (!Categories.Contains(LogCategory))
2656   Вызывает Categories.Add(LogCategory, { LogCategory, InitiallySelected.Get(bSelectNewCategories) })
2657   Записывает в bCategoriesNeedSorting значение true
```

<a id="sym-960083"></a>

## FOutputLogFilter::IsLogCategoryAvailable

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2661 · function

```
bool FOutputLogFilter::IsLogCategoryAvailable(const FName & LogCategory) const
```

AST · строки 2661–2664

```
2663 Возвращает Categories.Find(LogCategory) != nullptr
```

<a id="sym-960084"></a>

## FOutputLogFilter::SetLogCategoryEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2666 · function

```
void FOutputLogFilter::SetLogCategoryEnabled(const FName & LogCategory,bool bEnabled)
```

AST · строки 2666–2676

```
2668 Если (FOutputLogCategorySettings* CategoryFilter = Categories.Find(LogCategory))
2670   Записывает в CategoryFilter->bEnabled значение bEnabled
2672 Иначе
2674   Вызывает AddAvailableLogCategory(LogCategory, bEnabled)
```

<a id="sym-960085"></a>

## FOutputLogFilter::SetAllCategoriesEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2678 · function

```
void FOutputLogFilter::SetAllCategoriesEnabled(bool bEnabled)
```

AST · строки 2678–2685

```
2680 Перебор — for (TPair<FName, FOutputLogCategorySettings>& Pair : Categories)
2682   Объявляет — FOutputLogCategorySettings& Category = Pair.Value;
2683   Записывает в Category.bEnabled значение bEnabled
```

<a id="sym-960086"></a>

## FOutputLogFilter::ToggleLogCategory

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2687 · function

```
void FOutputLogFilter::ToggleLogCategory(const FName & LogCategory)
```

AST · строки 2687–2697

```
2689 Если (FOutputLogCategorySettings* CategoryFilter = Categories.Find(LogCategory))
2691   Записывает в CategoryFilter->bEnabled значение !CategoryFilter->bEnabled
2693 Иначе
2695   Вызывает AddAvailableLogCategory(LogCategory, true)
```

<a id="sym-960087"></a>

## FOutputLogFilter::IsLogCategoryEnabled

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2699 · function

```
bool FOutputLogFilter::IsLogCategoryEnabled(const FName & LogCategory) const
```

AST · строки 2699–2706

```
2701 Если (const FOutputLogCategorySettings* CategoryFilter = Categories.Find(LogCategory))
2703   Возвращает CategoryFilter->bEnabled
2705 Возвращает false
```

<a id="sym-960088"></a>

## FOutputLogFilter::ClearSelectedLogCategories

Source/Developer/OutputLog/Private/SOutputLog.cpp, строка 2708 · function

```
void FOutputLogFilter::ClearSelectedLogCategories()
```

Передаёт управление SetAllCategoriesEnabled с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2708–2711

```
2710 Вызывает SetAllCategoriesEnabled(false)
```

<a id="sym-960089"></a>

## FOutputLogMessage::FOutputLogMessage

Source/Developer/OutputLog/Private/SOutputLog.h, строка 41 · function

```
FOutputLogMessage::FOutputLogMessage(const TSharedRef<FString> & NewMessage,ELogVerbosity::Type NewVerbosity,FName NewCategory,FName NewStyle,int32 InCategoryStartIndex)
```

AST · строки 41–48

```
42 Инициализирует — : Message(NewMessage) , Verbosity(NewVerbosity) , CategoryStartIndex((int8)InCategoryStartIndex) , Category(NewCategory) , Style(NewStyle)
47 Пустое тело функции.
```

<a id="sym-960090"></a>

## SConsoleInputBox::DECLARE_DELEGATE_OneParam

Source/Developer/OutputLog/Private/SOutputLog.h, строка 61 · function

```
SConsoleInputBox::DECLARE_DELEGATE_OneParam(FExecuteConsoleCommand,const FString &)
```

Границы Ctags · строки 61–65

```
65 Пустое тело функции.
```

<a id="sym-960091"></a>

## SConsoleInputBox::SLATE_ARGUMENT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 68 · prototype

```
SConsoleInputBox::SLATE_ARGUMENT(EMenuPlacement,SuggestionListPlacement)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Where to place the suggestion list
```

<a id="sym-960092"></a>

## SConsoleInputBox::Construct

Source/Developer/OutputLog/Private/SOutputLog.h, строка 94 · prototype

```
void SConsoleInputBox::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs	Declaration used by the SNew() macro to construct this widget
```

<a id="sym-960093"></a>

## SConsoleInputBox::GetEditableTextBox

Source/Developer/OutputLog/Private/SOutputLog.h, строка 97 · function

```
TSharedRef<SMultiLineEditableTextBox> SConsoleInputBox::GetEditableTextBox()
```

Возвращает результат InputText.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает InputText.ToSharedRef()
```

<a id="sym-960094"></a>

## SConsoleInputBox::Tick

Source/Developer/OutputLog/Private/SOutputLog.h, строка 103 · prototype

```
void SConsoleInputBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
SWidget interface
```

<a id="sym-960095"></a>

## SConsoleInputBox::SupportsKeyboardFocus

Source/Developer/OutputLog/Private/SOutputLog.h, строка 107 · function

```
bool SConsoleInputBox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-960096"></a>

## SConsoleInputBox::OnPreviewKeyDown

Source/Developer/OutputLog/Private/SOutputLog.h, строка 110 · prototype

```
FReply SConsoleInputBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0960.md#sym-959955)

Комментарий исходника

```
e.g. Tab or Key_Up
```

<a id="sym-960097"></a>

## SConsoleInputBox::OnFocusLost

Source/Developer/OutputLog/Private/SOutputLog.h, строка 112 · prototype

```
void SConsoleInputBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0960.md#sym-959958)

<a id="sym-960098"></a>

## SConsoleInputBox::OnTextCommitted

Source/Developer/OutputLog/Private/SOutputLog.h, строка 115 · prototype

```
void SConsoleInputBox::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0960.md#sym-959954)

Комментарий исходника

```
Handles entering in a command
```

<a id="sym-960099"></a>

## SConsoleInputBox::OnTextChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 117 · prototype

```
void SConsoleInputBox::OnTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0960.md#sym-959951)

<a id="sym-960100"></a>

## SConsoleInputBox::GetSelectionListMaxWidth

Source/Developer/OutputLog/Private/SOutputLog.h, строка 120 · prototype

```
FOptionalSize SConsoleInputBox::GetSelectionListMaxWidth() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959949)

Комментарий исходника

```
Get the maximum width of the selection list
```

<a id="sym-960101"></a>

## SConsoleInputBox::MakeSuggestionListItemWidget

Source/Developer/OutputLog/Private/SOutputLog.h, строка 123 · prototype

```
TSharedRef<ITableRow> SConsoleInputBox::MakeSuggestionListItemWidget(TSharedPtr<FConsoleSuggestion> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0960.md#sym-959950)

Комментарий исходника

```
Makes the widget for the suggestions messages in the list view
```

<a id="sym-960102"></a>

## SConsoleInputBox::SuggestionSelectionChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 125 · prototype

```
void SConsoleInputBox::SuggestionSelectionChanged(TSharedPtr<FConsoleSuggestion> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0960.md#sym-959947)

<a id="sym-960103"></a>

## SConsoleInputBox::GenerateSuggestions

Source/Developer/OutputLog/Private/SOutputLog.h, строка 128 · prototype

```
TArray<FConsoleSuggestion> SConsoleInputBox::GenerateSuggestions() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959956)

Комментарий исходника

```
Genearates suggestions for the console
```

<a id="sym-960104"></a>

## SConsoleInputBox::SetSuggestions

Source/Developer/OutputLog/Private/SOutputLog.h, строка 130 · prototype

```
void SConsoleInputBox::SetSuggestions(TArray<FConsoleSuggestion> & Elements,FText Highlight)
```

[Разбор связанной реализации](symbols-0960.md#sym-959957)

<a id="sym-960105"></a>

## SConsoleInputBox::MarkActiveSuggestion

Source/Developer/OutputLog/Private/SOutputLog.h, строка 132 · prototype

```
void SConsoleInputBox::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-0960.md#sym-959959)

<a id="sym-960106"></a>

## SConsoleInputBox::ClearSuggestions

Source/Developer/OutputLog/Private/SOutputLog.h, строка 134 · prototype

```
void SConsoleInputBox::ClearSuggestions()
```

[Разбор связанной реализации](symbols-0960.md#sym-959960)

<a id="sym-960107"></a>

## SConsoleInputBox::OnCommandExecutorRegistered

Source/Developer/OutputLog/Private/SOutputLog.h, строка 136 · prototype

```
void SConsoleInputBox::OnCommandExecutorRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0960.md#sym-959961)

<a id="sym-960108"></a>

## SConsoleInputBox::OnCommandExecutorUnregistered

Source/Developer/OutputLog/Private/SOutputLog.h, строка 138 · prototype

```
void SConsoleInputBox::OnCommandExecutorUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0960.md#sym-959962)

<a id="sym-960109"></a>

## SConsoleInputBox::SyncActiveCommandExecutor

Source/Developer/OutputLog/Private/SOutputLog.h, строка 140 · prototype

```
void SConsoleInputBox::SyncActiveCommandExecutor()
```

[Разбор связанной реализации](symbols-0960.md#sym-959963)

<a id="sym-960110"></a>

## SConsoleInputBox::SetActiveCommandExecutor

Source/Developer/OutputLog/Private/SOutputLog.h, строка 142 · prototype

```
void SConsoleInputBox::SetActiveCommandExecutor(const FName InExecName)
```

[Разбор связанной реализации](symbols-0960.md#sym-959965)

<a id="sym-960111"></a>

## SConsoleInputBox::MakeNextCommandExecutorActive

Source/Developer/OutputLog/Private/SOutputLog.h, строка 144 · prototype

```
void SConsoleInputBox::MakeNextCommandExecutorActive()
```

[Разбор связанной реализации](symbols-0960.md#sym-959971)

<a id="sym-960112"></a>

## SConsoleInputBox::GetActiveCommandExecutorDisplayName

Source/Developer/OutputLog/Private/SOutputLog.h, строка 146 · prototype

```
FText SConsoleInputBox::GetActiveCommandExecutorDisplayName() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959966)

<a id="sym-960113"></a>

## SConsoleInputBox::GetActiveCommandExecutorHintText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 148 · prototype

```
FText SConsoleInputBox::GetActiveCommandExecutorHintText() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959967)

<a id="sym-960114"></a>

## SConsoleInputBox::GetActiveCommandExecutorAllowMultiLine

Source/Developer/OutputLog/Private/SOutputLog.h, строка 150 · prototype

```
bool SConsoleInputBox::GetActiveCommandExecutorAllowMultiLine() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959968)

<a id="sym-960115"></a>

## SConsoleInputBox::GetInputHelpText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 152 · prototype

```
FText SConsoleInputBox::GetInputHelpText() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959969)

<a id="sym-960116"></a>

## SConsoleInputBox::IsCommandExecutorMenuEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 154 · prototype

```
bool SConsoleInputBox::IsCommandExecutorMenuEnabled() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959970)

<a id="sym-960117"></a>

## SConsoleInputBox::GetCommandExecutorMenuContent

Source/Developer/OutputLog/Private/SOutputLog.h, строка 156 · prototype

```
TSharedRef<SWidget> SConsoleInputBox::GetCommandExecutorMenuContent()
```

[Разбор связанной реализации](symbols-0960.md#sym-959973)

<a id="sym-960118"></a>

## SConsoleInputBox::OnKeyDownHandler

Source/Developer/OutputLog/Private/SOutputLog.h, строка 158 · prototype

```
FReply SConsoleInputBox::OnKeyDownHandler(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0960.md#sym-959978)

<a id="sym-960119"></a>

## SConsoleInputBox::OnKeyCharHandler

Source/Developer/OutputLog/Private/SOutputLog.h, строка 160 · prototype

```
FReply SConsoleInputBox::OnKeyCharHandler(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-0960.md#sym-959979)

<a id="sym-960120"></a>

## SConsoleInputBox::FSuggestions::FSuggestions

Source/Developer/OutputLog/Private/SOutputLog.h, строка 166 · function

```
SConsoleInputBox::FSuggestions::FSuggestions()
```

AST · строки 166–169

```
167 Инициализирует — : SelectedSuggestion(INDEX_NONE)
168 Пустое тело функции.
```

<a id="sym-960121"></a>

## SConsoleInputBox::FSuggestions::Reset

Source/Developer/OutputLog/Private/SOutputLog.h, строка 171 · function

```
void SConsoleInputBox::FSuggestions::Reset()
```

AST · строки 171–176

```
173 Записывает в SelectedSuggestion значение INDEX_NONE
174 Вызывает SuggestionsList.Reset()
175 Записывает в SuggestionsHighlight значение FText::GetEmpty()
```

<a id="sym-960122"></a>

## SConsoleInputBox::FSuggestions::HasSuggestions

Source/Developer/OutputLog/Private/SOutputLog.h, строка 178 · function

```
bool SConsoleInputBox::FSuggestions::HasSuggestions() const
```

AST · строки 178–181

```
180 Возвращает SuggestionsList.Num() > 0
```

<a id="sym-960123"></a>

## SConsoleInputBox::FSuggestions::HasSelectedSuggestion

Source/Developer/OutputLog/Private/SOutputLog.h, строка 183 · function

```
bool SConsoleInputBox::FSuggestions::HasSelectedSuggestion() const
```

Возвращает результат SuggestionsList.IsValidIndex с аргументами SelectedSuggestion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion)
```

<a id="sym-960124"></a>

## SConsoleInputBox::FSuggestions::StepSelectedSuggestion

Source/Developer/OutputLog/Private/SOutputLog.h, строка 188 · function

```
void SConsoleInputBox::FSuggestions::StepSelectedSuggestion(const int32 Step)
```

AST · строки 188–199

```
190 Обновляет SelectedSuggestion операцией += с Step
191 Если (SelectedSuggestion < 0)
193   Записывает в SelectedSuggestion значение SuggestionsList.Num() - 1
195 Иначе
195   Если (SelectedSuggestion >= SuggestionsList.Num())
197     Записывает в SelectedSuggestion значение 0
```

<a id="sym-960125"></a>

## SConsoleInputBox::FSuggestions::GetSelectedSuggestion

Source/Developer/OutputLog/Private/SOutputLog.h, строка 201 · function

```
TSharedPtr<FConsoleSuggestion> SConsoleInputBox::FSuggestions::GetSelectedSuggestion() const
```

AST · строки 201–204

```
203 Возвращает SuggestionsList.IsValidIndex(SelectedSuggestion) ? SuggestionsList[SelectedSuggestion] : nullptr
```

<a id="sym-960126"></a>

## FOutputLogFilter::FOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 279 · function

```
FOutputLogFilter::FOutputLogFilter()
```

AST · строки 279–281

```
279 Инициализирует — : TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString)
280 Пустое тело функции.
```

<a id="sym-960127"></a>

## FOutputLogFilter::AreAllCategoriesSelected

Source/Developer/OutputLog/Private/SOutputLog.h, строка 283 · prototype

```
ECheckBoxState FOutputLogFilter::AreAllCategoriesSelected() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960076)

<a id="sym-960128"></a>

## FOutputLogFilter::ApplySettings

Source/Developer/OutputLog/Private/SOutputLog.h, строка 285 · prototype

```
void FOutputLogFilter::ApplySettings(const FOutputLogFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0961.md#sym-960077)

<a id="sym-960129"></a>

## FOutputLogFilter::ExportSettings

Source/Developer/OutputLog/Private/SOutputLog.h, строка 286 · prototype

```
void FOutputLogFilter::ExportSettings(FOutputLogFilterSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960078)

<a id="sym-960130"></a>

## FOutputLogFilter::IsMessageAllowed

Source/Developer/OutputLog/Private/SOutputLog.h, строка 289 · prototype

```
bool FOutputLogFilter::IsMessageAllowed(const TSharedPtr<FOutputLogMessage> & Message) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960079)

Комментарий исходника

```
Checks the given message against set filters
```

<a id="sym-960131"></a>

## FOutputLogFilter::SetFilterText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 292 · function

```
void FOutputLogFilter::SetFilterText(const FText & InFilterText)
```

Передаёт управление TextFilterExpressionEvaluator.SetFilterText с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 292–292

```
292 Вызывает TextFilterExpressionEvaluator.SetFilterText(InFilterText)
```

<a id="sym-960132"></a>

## FOutputLogFilter::GetFilterText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 295 · function

```
FText FOutputLogFilter::GetFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-960133"></a>

## FOutputLogFilter::GetSyntaxErrors

Source/Developer/OutputLog/Private/SOutputLog.h, строка 298 · function

```
FText FOutputLogFilter::GetSyntaxErrors() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-960134"></a>

## FOutputLogFilter::GetCategoryFilters

Source/Developer/OutputLog/Private/SOutputLog.h, строка 301 · prototype

```
TArray<FOutputLogCategorySettings> FOutputLogFilter::GetCategoryFilters() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960081)

Комментарий исходника

```
Returns the list of category settings sorted by Name. Ends up sorting the Categories Map if needed
```

<a id="sym-960135"></a>

## FOutputLogFilter::GetCategories

Source/Developer/OutputLog/Private/SOutputLog.h, строка 304 · function

```
const TMap<FName,FOutputLogCategorySettings> & FOutputLogFilter::GetCategories() const
```

Границы Ctags · строки 304–307

```
306 Возвращает Categories
```

<a id="sym-960136"></a>

## FOutputLogFilter::AddAvailableLogCategory

Source/Developer/OutputLog/Private/SOutputLog.h, строка 310 · prototype

```
void FOutputLogFilter::AddAvailableLogCategory(const FName & LogCategory,const TOptional<bool> & InitiallySelected=TOptional<bool> ())
```

[Разбор связанной реализации](symbols-0961.md#sym-960082)

Комментарий исходника

```
Adds a Log Category to the list of available categories, if it isn't already present
```

<a id="sym-960137"></a>

## FOutputLogFilter::IsLogCategoryAvailable

Source/Developer/OutputLog/Private/SOutputLog.h, строка 313 · prototype

```
bool FOutputLogFilter::IsLogCategoryAvailable(const FName & LogCategory) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960083)

Комментарий исходника

```
Returns true if the specified log category is in the list of available categories
```

<a id="sym-960138"></a>

## FOutputLogFilter::IsLogCategoryEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 316 · prototype

```
bool FOutputLogFilter::IsLogCategoryEnabled(const FName & LogCategory) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960087)

Комментарий исходника

```
Returns true if the specified log category is enabled
```

<a id="sym-960139"></a>

## FOutputLogFilter::SetLogCategoryEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 319 · prototype

```
void FOutputLogFilter::SetLogCategoryEnabled(const FName & LogCategory,bool bEnabled)
```

[Разбор связанной реализации](symbols-0961.md#sym-960084)

Комментарий исходника

```
Enables or disables a log category if it is not already in that state.
```

<a id="sym-960140"></a>

## FOutputLogFilter::SetAllCategoriesEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 321 · prototype

```
void FOutputLogFilter::SetAllCategoriesEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0961.md#sym-960085)

<a id="sym-960141"></a>

## FOutputLogFilter::ToggleLogCategory

Source/Developer/OutputLog/Private/SOutputLog.h, строка 324 · prototype

```
void FOutputLogFilter::ToggleLogCategory(const FName & LogCategory)
```

[Разбор связанной реализации](symbols-0961.md#sym-960086)

Комментарий исходника

```
Enables or disables a Log Category in the filter
```

<a id="sym-960142"></a>

## FOutputLogFilter::ClearSelectedLogCategories

Source/Developer/OutputLog/Private/SOutputLog.h, строка 327 · prototype

```
void FOutputLogFilter::ClearSelectedLogCategories()
```

[Разбор связанной реализации](symbols-0961.md#sym-960088)

Комментарий исходника

```
Empties the list of selected log categories
```

<a id="sym-960143"></a>

## FOutputLogFilter::GetMessageLevelFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 330 · prototype

```
ELogLevelFilter FOutputLogFilter::GetMessageLevelFilter(const TSharedPtr<FOutputLogMessage> & Message) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960080)

<a id="sym-960144"></a>

## SOutputLog::SLATE_BEGIN_ARGS

Source/Developer/OutputLog/Private/SOutputLog.h, строка 350 · function

```
SOutputLog::SLATE_BEGIN_ARGS(SOutputLog)
```

AST · строки 350–350

```
350 Пустое тело функции.
```

<a id="sym-960145"></a>

## SOutputLog::SLATE_EVENT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 352 · prototype

```
SOutputLog::SLATE_EVENT(FSimpleDelegate,OnCloseConsole)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-960146"></a>

## SOutputLog::SLATE_ARGUMENT_DEFAULT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 360 · prototype

```
SOutputLog::SLATE_ARGUMENT_DEFAULT(const FOutputLogFilter *,InitialLogFilter)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
The default Filter to apply to the OutputLog
```

<a id="sym-960147"></a>

## SOutputLog::SLATE_ARGUMENT_DEFAULT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 363 · prototype

```
SOutputLog::SLATE_ARGUMENT_DEFAULT(const FOutputLogFilterSettings *,InitialLogFilterSettings)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
The default FilterSettings to apply to the OutputLog
```

<a id="sym-960148"></a>

## SOutputLog::SLATE_ARGUMENT_DEFAULT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 366 · prototype

```
SOutputLog::SLATE_ARGUMENT_DEFAULT(EOutputLogSettingsMenuFlags,SettingsMenuFlags)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-960149"></a>

## SOutputLog::SLATE_ARGUMENT_DEFAULT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 369 · prototype

```
SOutputLog::SLATE_ARGUMENT_DEFAULT(bool,EnableLoggingLimitMenu)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Should this output log enable support for limiting the number of logged lines.
```

<a id="sym-960150"></a>

## SOutputLog::SLATE_ARGUMENT_DEFAULT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 372 · prototype

```
SOutputLog::SLATE_ARGUMENT_DEFAULT(TOptional<int32>,LoggingLineLimit)
```

AST файла · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-960151"></a>

## SOutputLog::SLATE_ARGUMENT

Source/Developer/OutputLog/Private/SOutputLog.h, строка 374 · prototype

```
SOutputLog::SLATE_ARGUMENT(FDefaultCategorySelectionMap,DefaultCategorySelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-960152"></a>

## SOutputLog::Construct

Source/Developer/OutputLog/Private/SOutputLog.h, строка 389 · prototype

```
void SOutputLog::Construct(const FArguments & InArgs,bool bCreateDrawerDockButton)
```

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs	Declaration used by the SNew() macro to construct this widget
```

<a id="sym-960153"></a>

## SOutputLog::Tick

Source/Developer/OutputLog/Private/SOutputLog.h, строка 392 · prototype

```
void SOutputLog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0961.md#sym-960002)

Комментарий исходника

```
SWidget interface
```

<a id="sym-960154"></a>

## SOutputLog::CreateLogMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 405 · prototype

```
bool SOutputLog::CreateLogMessages(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category,TArray<TSharedPtr<FOutputLogMessage>> & OutMessages)
```

[Разбор связанной реализации](symbols-0961.md#sym-960003)

Комментарий исходника

```
Creates FOutputLogMessage objects from FOutputDevice log callback

@param	V Message text
@param Verbosity Message verbosity
@param Category Message category
@param OutMessages Array to receive created FOutputLogMessage messages
@param Filters [Optional] Filters to apply to Messages

@return true if any messages have been created, false otherwise
```

<a id="sym-960155"></a>

## SOutputLog::RegisterSettingsMenu

Source/Developer/OutputLog/Private/SOutputLog.h, строка 408 · prototype

```
void SOutputLog::RegisterSettingsMenu()
```

[Разбор связанной реализации](symbols-0961.md#sym-960054)

Комментарий исходника

```
Registers settings dropdown tool menu for extensibility.
```

<a id="sym-960156"></a>

## SOutputLog::OnClearLog

Source/Developer/OutputLog/Private/SOutputLog.h, строка 413 · prototype

```
void SOutputLog::OnClearLog()
```

[Разбор связанной реализации](symbols-0961.md#sym-960013)

Комментарий исходника

```
Called when delete all is selected
```

<a id="sym-960157"></a>

## SOutputLog::OnHighlightCategory

Source/Developer/OutputLog/Private/SOutputLog.h, строка 416 · prototype

```
void SOutputLog::OnHighlightCategory(FName NewCategoryToHighlight)
```

[Разбор связанной реализации](symbols-0961.md#sym-960014)

Комментарий исходника

```
Called when a category is selected to be highlighted
```

<a id="sym-960158"></a>

## SOutputLog::HandleSettingChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 419 · prototype

```
void SOutputLog::HandleSettingChanged(FName ChangedSettingName)
```

[Разбор связанной реализации](symbols-0961.md#sym-960015)

Комментарий исходника

```
Called when the editor style settings are modified
```

<a id="sym-960159"></a>

## SOutputLog::RefreshAllPreservingLocation

Source/Developer/OutputLog/Private/SOutputLog.h, строка 421 · prototype

```
void SOutputLog::RefreshAllPreservingLocation()
```

[Разбор связанной реализации](symbols-0961.md#sym-960016)

<a id="sym-960160"></a>

## SOutputLog::CanClearLog

Source/Developer/OutputLog/Private/SOutputLog.h, строка 426 · prototype

```
bool SOutputLog::CanClearLog() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960018)

Комментарий исходника

```
Called to determine whether delete all is currently a valid command
```

<a id="sym-960161"></a>

## SOutputLog::FocusConsoleCommandBox

Source/Developer/OutputLog/Private/SOutputLog.h, строка 429 · prototype

```
void SOutputLog::FocusConsoleCommandBox()
```

[Разбор связанной реализации](symbols-0961.md#sym-960019)

Комментарий исходника

```
Focuses the edit box where you type in console commands
```

<a id="sym-960162"></a>

## SOutputLog::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 432 · prototype

```
void SOutputLog::UpdateOutputLogFilter(const FOutputLogFilter & InFilter)
```

[Разбор связанной реализации](symbols-0961.md#sym-960051)

Комментарий исходника

```
Change the output log's filter. If CategoriesToShow is empty, all categories will be shown.
```

<a id="sym-960163"></a>

## SOutputLog::UpdateOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 433 · prototype

```
void SOutputLog::UpdateOutputLogFilter(const FOutputLogFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0961.md#sym-960052)

<a id="sym-960164"></a>

## SOutputLog::GetOutputLogFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 435 · function

```
const FOutputLogFilter & SOutputLog::GetOutputLogFilter()
```

Границы Ctags · строки 435–435

```
435 Возвращает Filter
```

<a id="sym-960165"></a>

## SOutputLog::Serialize

Source/Developer/OutputLog/Private/SOutputLog.h, строка 438 · prototype

```
void SOutputLog::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-0961.md#sym-960004)

<a id="sym-960166"></a>

## SOutputLog::ExtendTextBoxMenu

Source/Developer/OutputLog/Private/SOutputLog.h, строка 444 · prototype

```
void SOutputLog::ExtendTextBoxMenu(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-0961.md#sym-960008)

Комментарий исходника

```
Extends the context menu used by the text box
```

<a id="sym-960167"></a>

## SOutputLog::OnUserScrolled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 449 · prototype

```
void SOutputLog::OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0961.md#sym-960017)

Комментарий исходника

```
Called when the user scrolls the log window vertically
```

<a id="sym-960168"></a>

## SOutputLog::OnConsoleCommandExecuted

Source/Developer/OutputLog/Private/SOutputLog.h, строка 453 · prototype

```
void SOutputLog::OnConsoleCommandExecuted()
```

[Разбор связанной реализации](symbols-0961.md#sym-960020)

Комментарий исходника

```
Called when a console command is entered for this output log
```

<a id="sym-960169"></a>

## SOutputLog::RequestForceScroll

Source/Developer/OutputLog/Private/SOutputLog.h, строка 457 · prototype

```
void SOutputLog::RequestForceScroll(bool bIfUserHasNotScrolledUp=false)
```

[Разбор связанной реализации](symbols-0961.md#sym-960021)

Комментарий исходника

```
Request we immediately force scroll to the bottom of the log
```

<a id="sym-960170"></a>

## SOutputLog::MakeLogLimitMenuItem

Source/Developer/OutputLog/Private/SOutputLog.h, строка 474 · prototype

```
TSharedRef<SWidget> SOutputLog::MakeLogLimitMenuItem()
```

[Разбор связанной реализации](symbols-0961.md#sym-960005)

Комментарий исходника

```
The log limit menu entry to prevent logs from consuming the output log widget.
```

<a id="sym-960171"></a>

## SOutputLog::BuildInitialLogCategoryFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 476 · prototype

```
void SOutputLog::BuildInitialLogCategoryFilter(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0961.md#sym-960034)

<a id="sym-960172"></a>

## SOutputLog::OnFilterTextChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 479 · prototype

```
void SOutputLog::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0961.md#sym-960035)

Комментарий исходника

```
Called by Slate when the filter box changes text.
```

<a id="sym-960173"></a>

## SOutputLog::OnFilterTextCommitted

Source/Developer/OutputLog/Private/SOutputLog.h, строка 482 · prototype

```
void SOutputLog::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0961.md#sym-960036)

Комментарий исходника

```
Called by Slate when the filter text box is confirmed.
```

<a id="sym-960174"></a>

## SOutputLog::MakeAddFilterMenu

Source/Developer/OutputLog/Private/SOutputLog.h, строка 485 · prototype

```
TSharedRef<SWidget> SOutputLog::MakeAddFilterMenu()
```

[Разбор связанной реализации](symbols-0961.md#sym-960037)

Комментарий исходника

```
Make the "Filters" menu.
```

<a id="sym-960175"></a>

## SOutputLog::MakeSelectCategoriesSubMenu

Source/Developer/OutputLog/Private/SOutputLog.h, строка 488 · prototype

```
void SOutputLog::MakeSelectCategoriesSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0961.md#sym-960039)

Комментарий исходника

```
Make the "Categories" sub-menu.
```

<a id="sym-960176"></a>

## SOutputLog::GetMessagesFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 490 · prototype

```
ELogLevelFilter SOutputLog::GetMessagesFilter() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960041)

<a id="sym-960177"></a>

## SOutputLog::OnMessagesFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 491 · prototype

```
void SOutputLog::OnMessagesFilterChanged(ELogLevelFilter NewFilter)
```

[Разбор связанной реализации](symbols-0961.md#sym-960042)

<a id="sym-960178"></a>

## SOutputLog::GetWarningsFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 493 · prototype

```
ELogLevelFilter SOutputLog::GetWarningsFilter() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960043)

<a id="sym-960179"></a>

## SOutputLog::OnWarningsFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 494 · prototype

```
void SOutputLog::OnWarningsFilterChanged(ELogLevelFilter NewFilter)
```

[Разбор связанной реализации](symbols-0961.md#sym-960044)

<a id="sym-960180"></a>

## SOutputLog::GetErrorsFilter

Source/Developer/OutputLog/Private/SOutputLog.h, строка 496 · prototype

```
ELogLevelFilter SOutputLog::GetErrorsFilter() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960045)

<a id="sym-960181"></a>

## SOutputLog::OnErrorsFilterChanged

Source/Developer/OutputLog/Private/SOutputLog.h, строка 497 · prototype

```
void SOutputLog::OnErrorsFilterChanged(ELogLevelFilter NewFilter)
```

[Разбор связанной реализации](symbols-0961.md#sym-960046)

<a id="sym-960182"></a>

## SOutputLog::CategoriesShowAll_Execute

Source/Developer/OutputLog/Private/SOutputLog.h, строка 500 · prototype

```
void SOutputLog::CategoriesShowAll_Execute()
```

[Разбор связанной реализации](symbols-0961.md#sym-960049)

Комментарий исходника

```
Toggles All Categories true/false.
```

<a id="sym-960183"></a>

## SOutputLog::CategoriesShowAll_IsChecked

Source/Developer/OutputLog/Private/SOutputLog.h, строка 503 · prototype

```
ECheckBoxState SOutputLog::CategoriesShowAll_IsChecked() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960047)

Комментарий исходника

```
Returns the state of "Show All"
```

<a id="sym-960184"></a>

## SOutputLog::CategoriesSingle_Execute

Source/Developer/OutputLog/Private/SOutputLog.h, строка 506 · prototype

```
void SOutputLog::CategoriesSingle_Execute(FName InName)
```

[Разбор связанной реализации](symbols-0961.md#sym-960050)

Комментарий исходника

```
Toggles the given category true/false.
```

<a id="sym-960185"></a>

## SOutputLog::CategoriesSingle_IsChecked

Source/Developer/OutputLog/Private/SOutputLog.h, строка 509 · prototype

```
bool SOutputLog::CategoriesSingle_IsChecked(FName InName) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960048)

Комментарий исходника

```
Returns the state of the given category
```

<a id="sym-960186"></a>

## SOutputLog::Refresh

Source/Developer/OutputLog/Private/SOutputLog.h, строка 512 · prototype

```
void SOutputLog::Refresh()
```

[Разбор связанной реализации](symbols-0961.md#sym-960022)

Комментарий исходника

```
Forces re-population of the messages list
```

<a id="sym-960187"></a>

## SOutputLog::IsWordWrapEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 514 · prototype

```
bool SOutputLog::IsWordWrapEnabled() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960023)

<a id="sym-960188"></a>

## SOutputLog::SetWordWrapEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 516 · prototype

```
void SOutputLog::SetWordWrapEnabled(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-0961.md#sym-960024)

<a id="sym-960189"></a>

## SOutputLog::SetTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.h, строка 518 · prototype

```
void SOutputLog::SetTimestampMode(ELogTimes::Type InValue)
```

[Разбор связанной реализации](symbols-0961.md#sym-960031)

<a id="sym-960190"></a>

## SOutputLog::IsSelectedTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.h, строка 520 · prototype

```
bool SOutputLog::IsSelectedTimestampMode(ELogTimes::Type NewType)
```

[Разбор связанной реализации](symbols-0961.md#sym-960026)

<a id="sym-960191"></a>

## SOutputLog::AddTimestampMenuSection

Source/Developer/OutputLog/Private/SOutputLog.h, строка 522 · prototype

```
void SOutputLog::AddTimestampMenuSection(FMenuBuilder & Menu)
```

[Разбор связанной реализации](symbols-0961.md#sym-960027)

<a id="sym-960192"></a>

## SOutputLog::GetSelectedTimestampMode

Source/Developer/OutputLog/Private/SOutputLog.h, строка 524 · prototype

```
ELogTimes::Type SOutputLog::GetSelectedTimestampMode()
```

[Разбор связанной реализации](symbols-0961.md#sym-960025)

<a id="sym-960193"></a>

## SOutputLog::IsClearOnPIEEnabled

Source/Developer/OutputLog/Private/SOutputLog.h, строка 527 · prototype

```
bool SOutputLog::IsClearOnPIEEnabled() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960032)

<a id="sym-960194"></a>

## SOutputLog::SetClearOnPIE

Source/Developer/OutputLog/Private/SOutputLog.h, строка 529 · prototype

```
void SOutputLog::SetClearOnPIE(ECheckBoxState InValue)
```

[Разбор связанной реализации](symbols-0961.md#sym-960033)

<a id="sym-960195"></a>

## SOutputLog::RegisterSettingsMenu_WordWrap

Source/Developer/OutputLog/Private/SOutputLog.h, строка 532 · prototype

```
void SOutputLog::RegisterSettingsMenu_WordWrap(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960055)

<a id="sym-960196"></a>

## SOutputLog::RegisterSettingsMenu_TimestampMode

Source/Developer/OutputLog/Private/SOutputLog.h, строка 533 · prototype

```
void SOutputLog::RegisterSettingsMenu_TimestampMode(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960058)

<a id="sym-960197"></a>

## SOutputLog::RegisterSettingsMenu_ClearOnPIE

Source/Developer/OutputLog/Private/SOutputLog.h, строка 534 · prototype

```
void SOutputLog::RegisterSettingsMenu_ClearOnPIE(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960061)

<a id="sym-960198"></a>

## SOutputLog::RegisterSettingsMenu_BrowseLogs

Source/Developer/OutputLog/Private/SOutputLog.h, строка 535 · prototype

```
void SOutputLog::RegisterSettingsMenu_BrowseLogs(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960064)

<a id="sym-960199"></a>

## SOutputLog::RegisterSettingsMenu_OpenLogExternal

Source/Developer/OutputLog/Private/SOutputLog.h, строка 536 · prototype

```
void SOutputLog::RegisterSettingsMenu_OpenLogExternal(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960066)

<a id="sym-960200"></a>

## SOutputLog::GetSettingsMenuProfileForFlags

Source/Developer/OutputLog/Private/SOutputLog.h, строка 537 · prototype

```
FName SOutputLog::GetSettingsMenuProfileForFlags(EOutputLogSettingsMenuFlags InFlags)
```

[Разбор связанной реализации](symbols-0961.md#sym-960068)

<a id="sym-960201"></a>

## SOutputLog::GetSettingsMenuContent

Source/Developer/OutputLog/Private/SOutputLog.h, строка 538 · prototype

```
TSharedRef<SWidget> SOutputLog::GetSettingsMenuContent(FName InMenuProfileName)
```

[Разбор связанной реализации](symbols-0961.md#sym-960069)

<a id="sym-960202"></a>

## SOutputLog::CreateDrawerDockButton

Source/Developer/OutputLog/Private/SOutputLog.h, строка 540 · prototype

```
TSharedRef<SWidget> SOutputLog::CreateDrawerDockButton()
```

[Разбор связанной реализации](symbols-0961.md#sym-960070)

<a id="sym-960203"></a>

## SOutputLog::OpenLogFileInExplorer

Source/Developer/OutputLog/Private/SOutputLog.h, строка 542 · prototype

```
void SOutputLog::OpenLogFileInExplorer()
```

[Разбор связанной реализации](symbols-0961.md#sym-960073)

<a id="sym-960204"></a>

## SOutputLog::OpenLogFileInExternalEditor

Source/Developer/OutputLog/Private/SOutputLog.h, строка 544 · prototype

```
void SOutputLog::OpenLogFileInExternalEditor()
```

[Разбор связанной реализации](symbols-0961.md#sym-960074)

<a id="sym-960205"></a>

## SOutputLog::OnDockInLayoutClicked

Source/Developer/OutputLog/Private/SOutputLog.h, строка 546 · prototype

```
FReply SOutputLog::OnDockInLayoutClicked()
```

[Разбор связанной реализации](symbols-0961.md#sym-960075)

<a id="sym-960206"></a>

## FOutputLogTextLayoutMarshaller::Create

Source/Developer/OutputLog/Private/SOutputLog.h, строка 573 · prototype

```
TSharedRef<FOutputLogTextLayoutMarshaller> FOutputLogTextLayoutMarshaller::Create(TArray<TSharedPtr<FOutputLogMessage>> InMessages,FOutputLogFilter * InFilter)
```

[Разбор связанной реализации](symbols-0960.md#sym-959980)

<a id="sym-960207"></a>

## FOutputLogTextLayoutMarshaller::~FOutputLogTextLayoutMarshaller

Source/Developer/OutputLog/Private/SOutputLog.h, строка 575 · prototype

```
FOutputLogTextLayoutMarshaller::~FOutputLogTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-0960.md#sym-959981)

<a id="sym-960208"></a>

## FOutputLogTextLayoutMarshaller::SetText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 578 · prototype

```
void FOutputLogTextLayoutMarshaller::SetText(const FString & SourceString,FTextLayout & TargetTextLayout)
```

[Разбор связанной реализации](symbols-0960.md#sym-959982)

Комментарий исходника

```
ITextLayoutMarshaller
```

<a id="sym-960209"></a>

## FOutputLogTextLayoutMarshaller::GetText

Source/Developer/OutputLog/Private/SOutputLog.h, строка 579 · prototype

```
void FOutputLogTextLayoutMarshaller::GetText(FString & TargetString,const FTextLayout & SourceTextLayout)
```

[Разбор связанной реализации](symbols-0960.md#sym-959983)

<a id="sym-960210"></a>

## FOutputLogTextLayoutMarshaller::AppendPendingMessage

Source/Developer/OutputLog/Private/SOutputLog.h, строка 581 · prototype

```
bool FOutputLogTextLayoutMarshaller::AppendPendingMessage(const TCHAR * InText,const ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

[Разбор связанной реализации](symbols-0960.md#sym-959984)

<a id="sym-960211"></a>

## FOutputLogTextLayoutMarshaller::SubmitPendingMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 582 · prototype

```
bool FOutputLogTextLayoutMarshaller::SubmitPendingMessages()
```

[Разбор связанной реализации](symbols-0960.md#sym-959985)

<a id="sym-960212"></a>

## FOutputLogTextLayoutMarshaller::ClearMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 583 · prototype

```
void FOutputLogTextLayoutMarshaller::ClearMessages()
```

[Разбор связанной реализации](symbols-0960.md#sym-959989)

<a id="sym-960213"></a>

## FOutputLogTextLayoutMarshaller::CountMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 585 · prototype

```
void FOutputLogTextLayoutMarshaller::CountMessages()
```

[Разбор связанной реализации](symbols-0960.md#sym-959990)

<a id="sym-960214"></a>

## FOutputLogTextLayoutMarshaller::GetNumMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 587 · prototype

```
int32 FOutputLogTextLayoutMarshaller::GetNumMessages() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959991)

<a id="sym-960215"></a>

## FOutputLogTextLayoutMarshaller::GetNumFilteredMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 588 · prototype

```
int32 FOutputLogTextLayoutMarshaller::GetNumFilteredMessages()
```

[Разбор связанной реализации](symbols-0960.md#sym-959992)

<a id="sym-960216"></a>

## FOutputLogTextLayoutMarshaller::GetNumCachedMessages

Source/Developer/OutputLog/Private/SOutputLog.h, строка 589 · prototype

```
int32 FOutputLogTextLayoutMarshaller::GetNumCachedMessages()
```

[Разбор связанной реализации](symbols-0960.md#sym-959993)

<a id="sym-960217"></a>

## FOutputLogTextLayoutMarshaller::MarkMessagesCacheAsDirty

Source/Developer/OutputLog/Private/SOutputLog.h, строка 591 · prototype

```
void FOutputLogTextLayoutMarshaller::MarkMessagesCacheAsDirty()
```

[Разбор связанной реализации](symbols-0960.md#sym-959994)

<a id="sym-960218"></a>

## FOutputLogTextLayoutMarshaller::GetCategoryForLocation

Source/Developer/OutputLog/Private/SOutputLog.h, строка 593 · prototype

```
FName FOutputLogTextLayoutMarshaller::GetCategoryForLocation(const FTextLocation Location) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959995)

<a id="sym-960219"></a>

## FOutputLogTextLayoutMarshaller::GetTextLocationAt

Source/Developer/OutputLog/Private/SOutputLog.h, строка 595 · prototype

```
FTextLocation FOutputLogTextLayoutMarshaller::GetTextLocationAt(const FVector2D & Relative) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959996)

<a id="sym-960220"></a>

## FOutputLogTextLayoutMarshaller::GetCategoryToHighlight

Source/Developer/OutputLog/Private/SOutputLog.h, строка 597 · function

```
FName FOutputLogTextLayoutMarshaller::GetCategoryToHighlight() const
```

AST · строки 597–597

```
597 Возвращает CategoryToHighlight
```

<a id="sym-960221"></a>

## FOutputLogTextLayoutMarshaller::SetCategoryToHighlight

Source/Developer/OutputLog/Private/SOutputLog.h, строка 599 · function

```
void FOutputLogTextLayoutMarshaller::SetCategoryToHighlight(FName InCategory)
```

Выполняет присваивание CategoryToHighlight из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–599

```
599 Записывает в CategoryToHighlight значение InCategory
```

<a id="sym-960222"></a>

## FOutputLogTextLayoutMarshaller::FOutputLogTextLayoutMarshaller

Source/Developer/OutputLog/Private/SOutputLog.h, строка 603 · prototype

```
FOutputLogTextLayoutMarshaller::FOutputLogTextLayoutMarshaller(TArray<TSharedPtr<FOutputLogMessage>> InMessages,FOutputLogFilter * InFilter)
```

[Разбор связанной реализации](symbols-0960.md#sym-959997)

<a id="sym-960223"></a>

## FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout

Source/Developer/OutputLog/Private/SOutputLog.h, строка 605 · prototype

```
void FOutputLogTextLayoutMarshaller::AppendPendingMessagesToTextLayout()
```

[Разбор связанной реализации](symbols-0960.md#sym-959987)

<a id="sym-960224"></a>

## FOutputLogTextLayoutMarshaller::GetCategoryHue

Source/Developer/OutputLog/Private/SOutputLog.h, строка 609 · prototype

```
float FOutputLogTextLayoutMarshaller::GetCategoryHue(FName CategoryName)
```

[Разбор связанной реализации](symbols-0960.md#sym-959986)

<a id="sym-960225"></a>

## UE::OutputLog::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/OutputLog/Public/ConsoleInputBoxParameters.h, строка 21 · prototype

```
UE::OutputLog::DECLARE_DELEGATE_RetVal_TwoParams(bool,FInterceptConsoleCommandDelegate,const FName &,const FString &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInterceptConsoleCommandDelegate,const FName &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-960226"></a>

## UE::OutputLog::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/OutputLog/Public/ConsoleInputBoxParameters.h, строка 30 · prototype

```
UE::OutputLog::DECLARE_DELEGATE_RetVal_TwoParams(bool,FHistoryOverrideDelegate,const FName &,TArray<FString> &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FHistoryOverrideDelegate,const FName &,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-960227"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/OutputLog/Public/OutputLogCreationParams.h, строка 25 · prototype

```
EOutputLogSettingsMenuFlags DECLARE_DELEGATE_RetVal_OneParam(bool,FAllowLogCategoryCallback,const FName)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAllowLogCategoryCallback,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-960228"></a>

## FOutputLogModule::StartupModule

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 44 · prototype

```
void FOutputLogModule::StartupModule()
```

[Разбор связанной реализации](symbols-0960.md#sym-959836)

<a id="sym-960229"></a>

## FOutputLogModule::ShutdownModule

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 45 · prototype

```
void FOutputLogModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0960.md#sym-959837)

<a id="sym-960230"></a>

## FOutputLogModule::Get

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 48 · prototype

```
FOutputLogModule & FOutputLogModule::Get()
```

[Разбор связанной реализации](symbols-0960.md#sym-959838)

<a id="sym-960231"></a>

## FOutputLogModule::TryGet

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 49 · prototype

```
FOutputLogModule * FOutputLogModule::TryGet()
```

[Разбор связанной реализации](symbols-0960.md#sym-959839)

<a id="sym-960232"></a>

## FOutputLogModule::ShouldHideConsole

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 52 · prototype

```
bool FOutputLogModule::ShouldHideConsole() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959840)

Комментарий исходника

```
Returns whether debug console widgets should be hidden
```

<a id="sym-960233"></a>

## FOutputLogModule::MakeConsoleInputBox

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 56 · prototype

```
TSharedRef<SWidget> FOutputLogModule::MakeConsoleInputBox(TSharedPtr<SMultiLineEditableTextBox> & OutExposedEditableTextBox,const FSimpleDelegate & OnCloseConsole,const FSimpleDelegate & OnConsoleCommandExecuted) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959841)

Комментарий исходника

```
Generates a console input box widget.  Remember, this widget will become invalid if the
output log DLL is unloaded on the fly.
```

<a id="sym-960234"></a>

## FOutputLogModule::MakeConsoleInputBox

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 66 · prototype

```
UE::OutputLog::FConsoleInputBoxCreationResult FOutputLogModule::MakeConsoleInputBox(const UE::OutputLog::FConsoleInputBoxCreationParams & InCreationParams) const
```

[Разбор связанной реализации](symbols-0960.md#sym-959843)

Комментарий исходника

```
Creates a console input box widget

@note The widget becomes invalid if the OutputLog module is unloaded at runtime

@param InCreationParams Input box creation parameters
@return Result structure that contains the requested widget and additional data
```

<a id="sym-960235"></a>

## FOutputLogModule::MakeOutputLogDrawerWidget

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 68 · prototype

```
TSharedRef<SWidget> FOutputLogModule::MakeOutputLogDrawerWidget(const FSimpleDelegate & OnCloseConsole)
```

[Разбор связанной реализации](symbols-0960.md#sym-959845)

<a id="sym-960236"></a>

## FOutputLogModule::MakeOutputLogWidget

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 70 · prototype

```
TSharedRef<SWidget> FOutputLogModule::MakeOutputLogWidget(const FOutputLogCreationParams & Params)
```

[Разбор связанной реализации](symbols-0960.md#sym-959847)

<a id="sym-960237"></a>

## FOutputLogModule::ToggleDebugConsoleForWindow

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 73 · prototype

```
void FOutputLogModule::ToggleDebugConsoleForWindow(const TSharedRef<SWindow> & Window,const EDebugConsoleStyle::Type InStyle,const FDebugConsoleDelegates & DebugConsoleDelegates)
```

[Разбор связанной реализации](symbols-0960.md#sym-959850)

Комментарий исходника

```
Opens a debug console in the specified window, if not already open
```

<a id="sym-960238"></a>

## FOutputLogModule::CloseDebugConsole

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 76 · prototype

```
void FOutputLogModule::CloseDebugConsole()
```

[Разбор связанной реализации](symbols-0960.md#sym-959851)

Комментарий исходника

```
Closes the debug console for the specified window
```

<a id="sym-960239"></a>

## FOutputLogModule::ClearOnPIE

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 78 · prototype

```
void FOutputLogModule::ClearOnPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0960.md#sym-959852)

<a id="sym-960240"></a>

## FOutputLogModule::FocusOutputLogConsoleBox

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 80 · prototype

```
void FOutputLogModule::FocusOutputLogConsoleBox(const TSharedRef<SWidget> OutputLogToFocus)
```

[Разбор связанной реализации](symbols-0960.md#sym-959853)

<a id="sym-960241"></a>

## FOutputLogModule::GetOutputLog

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 82 · prototype

```
const TSharedPtr<SWidget> FOutputLogModule::GetOutputLog() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959854)

<a id="sym-960242"></a>

## FOutputLogModule::SuspendGlobalLog

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 87 · prototype

```
void FOutputLogModule::SuspendGlobalLog()
```

[Разбор связанной реализации](symbols-0960.md#sym-959848)

Комментарий исходника

```
Suspend the collection of global log data that is used for constructing output log widgets.  This global log will perpetually collect logging information perpetually and may exhaust memory.
```

<a id="sym-960243"></a>

## FOutputLogModule::ResumeGlobalLog

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 92 · prototype

```
void FOutputLogModule::ResumeGlobalLog()
```

[Разбор связанной реализации](symbols-0960.md#sym-959849)

Комментарий исходника

```
Resume global log collection. Note this has a memory impact as log entries are stored for the life of the running edit.
```

<a id="sym-960244"></a>

## FOutputLogModule::FocusOutputLog

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 95 · prototype

```
void FOutputLogModule::FocusOutputLog()
```

[Разбор связанной реализации](symbols-0960.md#sym-959855)

Комментарий исходника

```
Opens and focuses on the Output Log Drawer if the status bar exists, otherwise opens and focuses on the Output Log Tab.
```

<a id="sym-960245"></a>

## FOutputLogModule::FocusOutputLogAndScrollToEnd

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 98 · prototype

```
void FOutputLogModule::FocusOutputLogAndScrollToEnd()
```

[Разбор связанной реализации](symbols-0960.md#sym-959856)

Комментарий исходника

```
Same as FocusOutputLog(), but also scrolls the output log window to the end.
```

<a id="sym-960246"></a>

## FOutputLogModule::GetOutputLogTab

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 100 · function

```
const TSharedPtr<SDockTab> FOutputLogModule::GetOutputLogTab() const
```

Возвращает результат OutputLogTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает OutputLogTab.Pin()
```

<a id="sym-960247"></a>

## FOutputLogModule::UpdateOutputLogFilter

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 111 · prototype

```
void FOutputLogModule::UpdateOutputLogFilter(const TArray<FName> & CategoriesToShow,TOptional<bool> bShowErrors=TOptional<bool> (),TOptional<bool> bShowWarnings=TOptional<bool> (),TOptional<bool> bShowLogs=TOptional<bool> ())
```

[Разбор связанной реализации](symbols-0960.md#sym-959857)

Комментарий исходника

```
Change the output log's filter. If CategoriesToShow is empty, all categories will be shown.
```

<a id="sym-960248"></a>

## FOutputLogModule::UpdateOutputLogFilter

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 112 · prototype

```
void FOutputLogModule::UpdateOutputLogFilter(const TArray<FName> & CategoriesToShow,const FOutputFilterParams & InParams)
```

[Разбор связанной реализации](symbols-0960.md#sym-959858)

<a id="sym-960249"></a>

## FOutputLogModule::OpenOutputLog

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 115 · prototype

```
void FOutputLogModule::OpenOutputLog() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959859)

Комментарий исходника

```
Opens the output log tab, or brings it to front if it's already open
```

<a id="sym-960250"></a>

## FOutputLogModule::ShouldCycleToOutputLogDrawer

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 119 · prototype

```
bool FOutputLogModule::ShouldCycleToOutputLogDrawer() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959860)

Комментарий исходника

```
Returns the value of bCycleToOutputLogDrawer from the module OutputLogSettings. This function helps StatusBar to access properties in OutputLogSetting 
through OutputLogModule to avoid dependencies.
```

<a id="sym-960251"></a>

## FOutputLogModule::GetConsoleCommandExecutorPermissionList

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 124 · prototype

```
const TUniquePtr<FNamePermissionList> & FOutputLogModule::GetConsoleCommandExecutorPermissionList() const
```

[Разбор связанной реализации](symbols-0960.md#sym-959861)

Комментарий исходника

```
Returns list used to filter which command executors are allowed
```

<a id="sym-960252"></a>

## FOutputLogModule::SpawnOutputLogTab

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 127 · prototype

```
TSharedRef<SDockTab> FOutputLogModule::SpawnOutputLogTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0960.md#sym-959833)

<a id="sym-960253"></a>

## FOutputLogModule::SaveDockedTabSettings

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 128 · prototype

```
void FOutputLogModule::SaveDockedTabSettings()
```

[Разбор связанной реализации](symbols-0960.md#sym-959834)

<a id="sym-960254"></a>

## FOutputLogModule::SpawnDeviceOutputLogTab

Source/Developer/OutputLog/Public/OutputLogModule.h, строка 130 · prototype

```
TSharedRef<SDockTab> FOutputLogModule::SpawnDeviceOutputLogTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0960.md#sym-959835)

<a id="sym-960255"></a>

## UOutputLogSettings::UOutputLogSettings

Source/Developer/OutputLog/Public/OutputLogSettings.h, строка 90 · function

```
UOutputLogSettings::UOutputLogSettings()
```

AST · строки 90–95

```
92 Записывает в LogFontSize значение 9
93 Записывает в bCycleToOutputLogDrawer значение true
94 Записывает в LogTimestampMode значение ELogTimes::None
```

<a id="sym-960256"></a>

## UOutputLogSettings::DECLARE_EVENT_OneParam

Source/Developer/OutputLog/Public/OutputLogSettings.h, строка 135 · prototype

```
UOutputLogSettings::DECLARE_EVENT_OneParam(UOutputLogSettings,FSettingChangedEvent,FName)
```

Явное объявление · строки 135–135

```
Объявляет событие. Аргументы объявления — (UOutputLogSettings,FSettingChangedEvent,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-960257"></a>

## UOutputLogSettings::OnSettingChanged

Source/Developer/OutputLog/Public/OutputLogSettings.h, строка 136 · function

```
FSettingChangedEvent & UOutputLogSettings::OnSettingChanged()
```

Границы Ctags · строки 136–136

```
136 Возвращает SettingChangedEvent
```

<a id="sym-960258"></a>

## UOutputLogSettings::PostEditChangeProperty

Source/Developer/OutputLog/Public/OutputLogSettings.h, строка 141 · function

```
void UOutputLogSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 141–148

```
143 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
145 Вызывает SaveConfig()
146 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
147 Вызывает SettingChangedEvent.Broadcast(PropertyName)
```

<a id="sym-960259"></a>

## IMPLEMENT_MODULE

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,PakFileUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-960260"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMakeBinaryConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-960261"></a>

## FUnrealPakScopeCycleCounter::FUnrealPakScopeCycleCounter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 59 · function

```
FUnrealPakScopeCycleCounter::FUnrealPakScopeCycleCounter(volatile int64 & InCounter)
```

AST · строки 59–59

```
59 Инициализирует — : Counter(InCounter)
59 Записывает в StartTime значение FPlatformTime::Cycles()
```

<a id="sym-960262"></a>

## FUnrealPakScopeCycleCounter::~FUnrealPakScopeCycleCounter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 60 · function

```
FUnrealPakScopeCycleCounter::~FUnrealPakScopeCycleCounter()
```

AST · строки 60–69

```
62 Объявляет — uint32 EndTime = FPlatformTime::Cycles();
63 Объявляет — volatile int64 DeltaTime = EndTime;
64 Если (EndTime > StartTime)
66   Записывает в DeltaTime значение EndTime - StartTime
68 Вызывает FPlatformAtomics::InterlockedAdd(&Counter, DeltaTime)
```

<a id="sym-960263"></a>

## ListFilesInPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 78 · prototype

```
bool ListFilesInPak(const TCHAR * InPakFilename,int64 SizeFilter,bool bIncludeDeleted,const FString & CSVFilename,bool bExtractToMountPoint,const FKeyChain & InKeyChain,bool bAppendFile,bool bIncludeFooter)
```

[Разбор связанной реализации](symbols-0961.md#sym-960357)

<a id="sym-960264"></a>

## SignPakFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 80 · function

```
bool SignPakFile(const FString & InPakFilename,const FRSAKeyHandle InSigningKey)
```

AST · строки 80–134

```
82 Объявляет — FString SignatureFilename(FPaths::ChangeExtension(InPakFilename, TEXT(".sig")));
83 Объявляет — TUniquePtr<FArchive> PakFile(IFileManager::Get().CreateFileReader(*InPakFilename));
85 Объявляет — const int64 TotalSize = PakFile->TotalSize();
86 Объявляет — bool bFoundMagic = false;
87 Объявляет — FPakInfo PakInfo;
88 Объявляет — const int64 FileInfoSize = PakInfo.GetSerializedSize(FPakInfo::PakFile_Version_Latest);
89 Если (TotalSize >= FileInfoSize)
91   Объявляет — const int64 FileInfoPos = TotalSize - FileInfoSize;
92   Вызывает PakFile->Seek(FileInfoPos)
93   Вызывает PakInfo.Serialize(*PakFile.Get(), FPakInfo::PakFile_Version_Latest)
94   Записывает в bFoundMagic значение (PakInfo.Magic == FPakInfo::PakFile_Magic)
98 Если (!bFoundMagic)
100   Возвращает false
103 Объявляет — TArray<uint8> ComputedSignatureData;
104 Вызывает ComputedSignatureData.Append(PakInfo.IndexHash.Hash, UE_ARRAY_COUNT(FSHAHash::Hash))
106 Объявляет — const uint64 BlockSize = FPakInfo::MaxChunkDataSize;
107 Объявляет — uint64 Remaining = PakFile->TotalSize();
109 Вызывает PakFile->Seek(0)
111 Объявляет — TArray<uint8> Buffer;
112 Вызывает Buffer.SetNum(BlockSize)
114 Объявляет — TArray<TPakChunkHash> Hashes;
115 Вызывает Hashes.Empty(IntCastChecked<int32>(PakFile->TotalSize() / BlockSize))
117 Цикл с условием — while (Remaining > 0)
119   Объявляет — const uint64 CurrentBlockSize = FMath::Min(BlockSize, Remaining);
120   Обновляет Remaining операцией -= с CurrentBlockSize
122   Вызывает PakFile->Serialize(Buffer.GetData(), CurrentBlockSize)
123   Вызывает Hashes.Add(ComputePakChunkHash(Buffer.GetData(), CurrentBlockSize))
126 Объявляет — FPakSignatureFile Signatures;
127 Вызывает Signatures.SetChunkHashesAndSign(Hashes, ComputedSignatureData, InSigningKey)
129 Объявляет — TUniquePtr<FArchive> SignatureFile(IFileManager::Get().CreateFileWriter(*SignatureFilename));
130 Вызывает Signatures.Serialize(*SignatureFile.Get())
132 Объявляет — const bool bSuccess = !PakFile->IsError() && !SignatureFile->IsError();
133 Возвращает bSuccess
```

<a id="sym-960265"></a>

## SignIOStoreContainer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 136 · function

```
bool SignIOStoreContainer(FArchive & ContainerAr)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-960266"></a>

## FBlockCompressTask::FBlockCompressTask

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 153 · function

```
FBlockCompressTask::FBlockCompressTask(void * InUncompressedBuffer,int32 InUncompressedSize,FName InFormat,int32 InBlockSize,std::atomic<int32> & InRemainingTasksCounter,FGraphEventRef InAllTasksFinishedEvent)
```

AST · строки 153–165

```
153 Инициализирует — : RemainingTasksCounter(InRemainingTasksCounter), AllTasksFinishedEvent(InAllTasksFinishedEvent), UncompressedBuffer(InUncompressedBuffer), UncompressedSize(InUncompressedSize), Format(InFormat), BlockSize(InBlockSize), Result(false)
163 Записывает в CompressedSize значение FCompression::CompressMemoryBound(Format, BlockSize)
164 Записывает в CompressedBuffer значение FMemory::Malloc(CompressedSize)
```

<a id="sym-960267"></a>

## FBlockCompressTask::~FBlockCompressTask

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 167 · function

```
FBlockCompressTask::~FBlockCompressTask()
```

Передаёт управление FMemory::Free с аргументами CompressedBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает FMemory::Free(CompressedBuffer)
```

<a id="sym-960268"></a>

## FBlockCompressTask::DoWork

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 173 · function

```
void FBlockCompressTask::DoWork()
```

AST · строки 173–185

```
175 Ветка препроцессора — #if DETAILED_UNREALPAK_TIMING
176   Объявляет — FUnrealPakScopeCycleCounter Scope(GCompressionTime);
180 Записывает в Result значение FCompression::CompressMemory(Format, CompressedBuffer, CompressedSize, UncompressedBuffer, UncompressedSize, COMPRESS_ForPackaging)
181 Если (--RemainingTasksCounter == 0)
183   Вызывает AllTasksFinishedEvent->DispatchSubsequents()
```

<a id="sym-960269"></a>

## FBlockCompressTask::GetStatId

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 188 · function

```
TStatId FBlockCompressTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами ExampleAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 188–188

```
188 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(ExampleAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-960270"></a>

## FMemoryCompressor::FMemoryCompressor

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 216 · function

```
FMemoryCompressor::FMemoryCompressor(uint8 * UncompressedBuffer,int64 UncompressedSize,FName Format,int32 CompressionBlockSize,FGraphEventRef InCompressionFinishedEvent)
```

AST · строки 216–231

```
217 Инициализирует — : CompressionFinishedEvent(InCompressionFinishedEvent) , Index(0)
222 Объявляет — int64 UncompressedBytes = 0;
223 Цикл с условием — while (UncompressedSize)
225   Объявляет — int32 BlockSize = (int32)FMath::Min<int64>(UncompressedSize, CompressionBlockSize);
226   Объявляет — auto* AsyncTask = new FAsyncTask<FBlockCompressTask>(UncompressedBuffer + UncompressedBytes, BlockSize, Format, BlockSize, RemainingTasksCounter, CompressionFinishedEvent);
227   Вызывает BlockCompressAsyncTasks.Add(AsyncTask)
228   Обновляет UncompressedSize операцией -= с BlockSize
229   Обновляет UncompressedBytes операцией += с BlockSize
```

<a id="sym-960271"></a>

## FMemoryCompressor::~FMemoryCompressor

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 233 · function

```
FMemoryCompressor::~FMemoryCompressor()
```

AST · строки 233–240

```
235 Перебор — for (FAsyncTask<FBlockCompressTask>* AsyncTask : BlockCompressAsyncTasks)
237   Вызывает check(AsyncTask->IsDone())
238   Операция — delete AsyncTask
```

<a id="sym-960272"></a>

## FMemoryCompressor::StartWork

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 242 · function

```
void FMemoryCompressor::StartWork()
```

AST · строки 242–258

```
244 Если (BlockCompressAsyncTasks.IsEmpty())
246   Вызывает CompressionFinishedEvent->DispatchSubsequents()
248 Иначе
250   Объявляет — int32 AsyncTasksCount = BlockCompressAsyncTasks.Num();
251   Записывает в RemainingTasksCounter значение AsyncTasksCount
253   Цикл — for (int32 TaskIndex = 0; TaskIndex < AsyncTasksCount; ++TaskIndex)
255     Вызывает BlockCompressAsyncTasks[TaskIndex]->StartBackgroundTask()
```

<a id="sym-960273"></a>

## FMemoryCompressor::CopyNextCompressedBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 261 · function

```
bool FMemoryCompressor::CopyNextCompressedBuffer(FName Format,void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize)
```

AST · строки 261–286

```
266 Объявляет — FAsyncTask<FBlockCompressTask>* AsyncTask = BlockCompressAsyncTasks[Index++];
267 Цикл с условием — while (!AsyncTask->IsDone())
271   Вызывает FPlatformProcess::Sleep(0)
273 Объявляет — FBlockCompressTask& Task = AsyncTask->GetTask();
274 Вызывает check(Task.Format == Format)
275 Вызывает check(Task.UncompressedBuffer == UncompressedBuffer)
276 Вызывает check(Task.UncompressedSize == UncompressedSize)
277 Вызывает check(CompressedSize >= Task.CompressedSize)
278 Если (!Task.Result)
280   Возвращает false
282 Вызывает FMemory::Memcpy(CompressedBuffer, Task.CompressedBuffer, Task.CompressedSize)
283 Записывает в CompressedSize значение Task.CompressedSize
285 Возвращает true
```

<a id="sym-960274"></a>

## FPakOrderMap::ProcessOrderFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 298 · function

```
bool FPakOrderMap::ProcessOrderFile(const TCHAR * ResponseFile,bool bSecondaryOrderFile,bool bMergeOrder,TOptional<uint64> InOffset)
```

AST · строки 298–388

```
300 Объявляет — uint64 OrderOffset = 0;
301 Объявляет — int32 OpenOrderNumber = 0;
303 Если (InOffset.IsSet())
305   Записывает в OrderOffset значение InOffset.GetValue()
307 Иначе
307   Если (bSecondaryOrderFile || bMergeOrder)
309     Записывает в OrderOffset значение MaxIndex + 1
312 Если (bSecondaryOrderFile)
314   Записывает в MaxPrimaryOrderIndex значение OrderOffset
317 Объявляет — FString Text;
318 Вызывает UE_LOGF(LogPakFile, Display, "Loading pak order file %ls...", ResponseFile)
319 Если (FFileHelper::LoadFileToString(Text, ResponseFile))
322   Объявляет — TArray<FString> Lines;
323   Вызывает Text.ParseIntoArray(Lines, TEXT("\n"), true)
324   Цикл — for (int32 EntryIndex = 0; EntryIndex < Lines.Num(); EntryIndex++)
326     Объявляет — FString Path;
327     Вызывает Lines[EntryIndex].ReplaceInline(TEXT("\r"), TEXT(""))
328     Вызывает Lines[EntryIndex].ReplaceInline(TEXT("\n"), TEXT(""))
329     Объявляет — const TCHAR* OrderLinePtr = *(Lines[EntryIndex]);
331     Если (FCString::Strncmp(OrderLinePtr, TEXT("#"), 1) == 0 || FCString::Strncmp(OrderLinePtr, TEXT("//"), 2) == 0)
333       Переходит к следующей итерации — continue;
336     Если (!FParse::Token(OrderLinePtr, Path, false))
338       Вызывает UE_LOGF(LogPakFile, Error, "Invalid entry in the response file %ls.", *Lines[EntryIndex])
339       Возвращает false
342     Если (Lines[EntryIndex].FindLastChar('"', OpenOrderNumber))
344       Объявляет — FString ReadNum = Lines[EntryIndex].RightChop(OpenOrderNumber + 1);
345       Вызывает Lines[EntryIndex].LeftInline(OpenOrderNumber + 1, EAllowShrinking::No)
346       Вызывает ReadNum.TrimStartInline()
347       Если (ReadNum.Len() == 0)
350         Записывает в OpenOrderNumber значение EntryIndex
352       Иначе
352         Если (ReadNum.IsNumeric())
354           Записывает в OpenOrderNumber значение FCString::Atoi(*ReadNum)
356         Иначе
358           Вызывает UE_LOGF(LogPakFile, Error, "Invalid entry in the response file %ls, couldn't parse an order number after the path.", *Lines[EntryIndex])
359           Возвращает false
362     Иначе
365       Записывает в OpenOrderNumber значение EntryIndex
368     Вызывает FPaths::NormalizeFilename(Path)
369     Записывает в Path значение Path.ToLower()
371     Если ((bSecondaryOrderFile || bMergeOrder) && OrderMap.Contains(Path))
373       Переходит к следующей итерации — continue;
376     Вызывает OrderMap.Add(Path, OpenOrderNumber + OrderOffset)
377     Записывает в MaxIndex значение FMath::Max(MaxIndex, OpenOrderNumber + OrderOffset)
380   Вызывает UE_LOGF(LogPakFile, Display, "Finished loading pak order file %ls.", ResponseFile)
381   Возвращает true
383 Иначе
385   Вызывает UE_LOGF(LogPakFile, Error, "Unable to load pak order file %ls.", ResponseFile)
386   Возвращает false
```

<a id="sym-960275"></a>

## FPakOrderMap::MergeOrderMap

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 390 · function

```
void FPakOrderMap::MergeOrderMap(FPakOrderMap && Other)
```

AST · строки 390–409

```
392 Перебор — for (TPair<FString, uint64>& OrderedFile : Other.OrderMap)
394   Если (OrderMap.Contains(OrderedFile.Key) == false)
396     Вызывает OrderMap.Add(MoveTemp(OrderedFile.Key), OrderedFile.Value)
399 Вызывает Other.OrderMap.Empty()
401 Если (MaxIndex == MAX_uint64)
403   Записывает в MaxIndex значение Other.MaxIndex
405 Иначе
407   Записывает в MaxIndex значение FMath::Max(MaxIndex, Other.MaxIndex)
```

<a id="sym-960276"></a>

## FPakOrderMap::GetFileOrder

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 411 · function

```
uint64 FPakOrderMap::GetFileOrder(const FString & Path,bool bAllowUexpUBulkFallback,bool * OutIsPrimary) const
```

AST · строки 411–467

```
413 Объявляет — FString RegionStr;
414 Объявляет — FString NewPath = RemapLocalizationPathIfNeeded(Path.ToLower(), RegionStr);
415 Объявляет — const uint64* FoundOrder = OrderMap.Find(NewPath);
416 Объявляет — uint64 ReturnOrder = MAX_uint64;
417 Если (FoundOrder != nullptr)
419   Записывает в ReturnOrder значение *FoundOrder
420   Если (OutIsPrimary)
422     Записывает в *OutIsPrimary значение (ReturnOrder < MaxPrimaryOrderIndex)
425 Иначе
425   Если (bAllowUexpUBulkFallback)
428     Если (Path.EndsWith(TEXT("uexp")) || Path.EndsWith(TEXT("ubulk")))
430       Объявляет — uint64 CounterpartOrder = GetFileOrder(FPaths::GetBaseFilename(Path, false) + TEXT(".uasset"), false);
431       Если (CounterpartOrder == MAX_uint64)
433         Записывает в CounterpartOrder значение GetFileOrder(FPaths::GetBaseFilename(Path, false) + TEXT(".umap"), false)
435       Если (CounterpartOrder != MAX_uint64)
437         Если (Path.EndsWith(TEXT("uexp")))
439           Записывает в ReturnOrder значение CounterpartOrder | (1 << 29)
441         Иначе
443           Записывает в ReturnOrder значение CounterpartOrder | (1 << 30)
451 Ветка препроцессора — #if 0
452   Если (ReturnOrder != MAX_uint64)
454     Если (RegionStr.Len() > 0)
456       Объявляет — uint64 RegionOffset = 0;
457       Цикл — for (int i = 0; i < RegionStr.Len(); i++)
459         Объявляет — int8 Letter = (int8)(RegionStr[i] - TEXT('a'));
460         Обновляет RegionOffset операцией |= с (uint64(Letter) << (i * 5))
462       Возвращает ReturnOrder + (RegionOffset << 16)
466 Возвращает ReturnOrder
```

<a id="sym-960277"></a>

## FPakOrderMap::WriteOpenOrder

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 469 · function

```
void FPakOrderMap::WriteOpenOrder(FArchive * Ar)
```

AST · строки 469–476

```
471 Вызывает OrderMap.ValueSort([](const uint64& A, const uint64& B) { return A < B; })
472 Перебор — for (const auto& It : OrderMap)
474   Вызывает Ar->Logf(TEXT("\"%s\" %d"), *It.Key, It.Value)
```

<a id="sym-960278"></a>

## FPakOrderMap::WriteOpenOrder::__anone0a6ee140102

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 471 · function

```
FPakOrderMap::WriteOpenOrder::__anone0a6ee140102(const uint64& A, const uint64& B)
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — []
471 Возвращает A < B
```

<a id="sym-960279"></a>

## FPakOrderMap::RemapLocalizationPathIfNeeded

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 478 · function

```
FString FPakOrderMap::RemapLocalizationPathIfNeeded(const FString & PathLower,FString & OutRegion) const
```

AST · строки 478–501

```
480 Объявляет — static const TCHAR* L10NPrefix = (const TCHAR*)TEXT("/content/l10n/");
481 Объявляет — static const int32 L10NPrefixLength = FCString::Strlen(L10NPrefix);
482 Объявляет — int32 FoundIndex = PathLower.Find(L10NPrefix, ESearchCase::CaseSensitive);
483 Если (FoundIndex > 0)
486   Объявляет — int32 ContentIndex = PathLower.Find(TEXT("/content/"), ESearchCase::CaseSensitive);
487   Если (ContentIndex == FoundIndex)
489     Объявляет — int32 EndL10NOffset = ContentIndex + L10NPrefixLength;
490     Объявляет — int32 NextSlashIndex = PathLower.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, EndL10NOffset);
491     Объявляет — int32 RegionLength = NextSlashIndex - EndL10NOffset;
492     Если (RegionLength >= 2)
494       Объявляет — FString NonLocalizedPath = PathLower.Mid(0, ContentIndex) + TEXT("/content") + PathLower.Mid(NextSlashIndex);
495       Записывает в OutRegion значение PathLower.Mid(EndL10NOffset, RegionLength)
496       Возвращает NonLocalizedPath
500 Возвращает PathLower
```

<a id="sym-960280"></a>

## FPatchSeekOptParams::FPatchSeekOptParams

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 515 · function

```
FPatchSeekOptParams::FPatchSeekOptParams()
```

AST · строки 515–520

```
516 Инициализирует — : MaxGapSize(0) , MaxInflationPercent(0.0f) , Mode(ESeekOptMode::None) , MaxAdjacentOrderDiff(128)
520 Пустое тело функции.
```

<a id="sym-960281"></a>

## FPakCommandLineParameters::FPakCommandLineParameters

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 529 · function

```
FPakCommandLineParameters::FPakCommandLineParameters()
```

AST · строки 529–545

```
530 Инициализирует — : CompressionBlockSize(64 * 1024) , FileSystemBlockSize(0) , PatchFilePadAlign(0) , AlignForMemoryMapping(0) , GeneratePatch(false) , EncryptIndex(false) , UseCustomCompressor(false) , bSign(false) , bPatchCompatibilityMode421(false) , bFallbackOrderForNonUassetFiles(false) , bAlignFilesLargerThanBlock(false) , bForceCompress(false) , bFileRegions(false) , bRequiresRehydration(false)
544 Пустое тело функции.
```

<a id="sym-960282"></a>

## FPakInputPair::FPakInputPair

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 585 · function

```
FPakInputPair::FPakInputPair()
```

AST · строки 585–592

```
586 Инициализирует — : SuggestedOrder(MAX_uint64) , bNeedsCompression(false) , bNeedEncryption(false) , bIsDeleteRecord(false) , bIsInPrimaryOrder(false) , bNeedRehydration(false)
592 Пустое тело функции.
```

<a id="sym-960283"></a>

## FPakInputPair::FPakInputPair

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 594 · function

```
FPakInputPair::FPakInputPair(const FString & InSource,const FString & InDest)
```

AST · строки 594–601

```
595 Инициализирует — : Source(InSource) , Dest(InDest) , bNeedsCompression(false) , bNeedEncryption(false) , bIsDeleteRecord(false) , bNeedRehydration(false)
601 Пустое тело функции.
```

<a id="sym-960284"></a>

## FPakInputPair::operator ==

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 603 · function

```
bool FPakInputPair::operator ==(const FPakInputPair & Other) const
```

Результат определяет оператор == для левого операнда Source и правого операнда Other.Source.

AST · строки 603–606

```
605 Возвращает Source == Other.Source
```

<a id="sym-960285"></a>

## FPakEntryOrder::FPakEntryOrder

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 611 · function

```
FPakEntryOrder::FPakEntryOrder()
```

AST · строки 611–611

```
611 Инициализирует — : Order(MAX_uint64)
611 Пустое тело функции.
```

<a id="sym-960286"></a>

## ExtractFilesFromPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 626 · prototype

```
bool ExtractFilesFromPak(const TCHAR * InPakFilename,TMap<FString,FFileInfo> & InFileHashes,const TCHAR * InDestPath,bool bUseMountPoint,const FKeyChain & InKeyChain,const FString * InFilter,TArray<FPakInputPair> * OutEntries=nullptr,TArray<FPakInputPair> * OutDeletedEntries=nullptr,FPakOrderMap * OutOrderMap=nullptr,TArray<FGuid> * OutUsedEncryptionKeys=nullptr,bool * OutAnyPakSigned=nullptr)
```

[Разбор связанной реализации](symbols-0961.md#sym-960371)

<a id="sym-960287"></a>

## FCompressedFileBuffer::FCompressedFileBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 634 · function

```
FCompressedFileBuffer::FCompressedFileBuffer()
```

AST · строки 634–643

```
635 Инициализирует — : OriginalSize(0) , TotalCompressedSize(0) , FileCompressionBlockSize(0) , CompressedBufferSize(0) , RehydrationCount(0) , RehydrationBytes(0)
641 Пустое тело функции.
```

<a id="sym-960288"></a>

## FCompressedFileBuffer::Reinitialize

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 645 · function

```
void FCompressedFileBuffer::Reinitialize(FName CompressionMethod,int64 CompressionBlockSize)
```

AST · строки 645–652

```
647 Записывает в TotalCompressedSize значение 0
648 Записывает в FileCompressionBlockSize значение 0
649 Записывает в FileCompressionMethod значение CompressionMethod
650 Вызывает CompressedBlocks.Reset()
651 Вызывает CompressedBlocks.AddUninitialized(IntCastChecked<int32>((OriginalSize+CompressionBlockSize-1)/CompressionBlockSize))
```

<a id="sym-960289"></a>

## FCompressedFileBuffer::Empty

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 654 · function

```
void FCompressedFileBuffer::Empty()
```

AST · строки 654–665

```
656 Записывает в OriginalSize значение 0
657 Записывает в TotalCompressedSize значение 0
658 Записывает в FileCompressionBlockSize значение 0
659 Записывает в FileCompressionMethod значение NAME_None
660 Записывает в CompressedBuffer значение nullptr
661 Записывает в CompressedBufferSize значение 0
662 Вызывает CompressedBlocks.Empty()
663 Записывает в RehydrationCount значение 0
664 Записывает в RehydrationBytes значение 0
```

<a id="sym-960290"></a>

## FCompressedFileBuffer::EnsureBufferSpace

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 667 · function

```
void FCompressedFileBuffer::EnsureBufferSpace(int64 RequiredSpace)
```

AST · строки 667–676

```
669 Если (RequiredSpace > CompressedBufferSize)
671   Объявляет — TUniquePtr<uint8[]> NewCompressedBuffer = MakeUnique<uint8[]>(RequiredSpace);
672   Вызывает FMemory::Memcpy(NewCompressedBuffer.Get(), CompressedBuffer.Get(), CompressedBufferSize)
673   Записывает в CompressedBuffer значение MoveTemp(NewCompressedBuffer)
674   Записывает в CompressedBufferSize значение RequiredSpace
```

<a id="sym-960291"></a>

## FCompressedFileBuffer::ResetSource

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 678 · prototype

```
void FCompressedFileBuffer::ResetSource()
```

[Разбор связанной реализации](symbols-0961.md#sym-960304)

<a id="sym-960292"></a>

## FCompressedFileBuffer::ReadSource

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 679 · prototype

```
bool FCompressedFileBuffer::ReadSource(const FPakInputPair & InFile,FCookedPackageStore * PackageStore)
```

[Разбор связанной реализации](symbols-0961.md#sym-960305)

<a id="sym-960293"></a>

## FCompressedFileBuffer::SetSourceAsWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 680 · prototype

```
void FCompressedFileBuffer::SetSourceAsWorkingBuffer()
```

[Разбор связанной реализации](symbols-0961.md#sym-960306)

<a id="sym-960294"></a>

## FCompressedFileBuffer::BeginCompressFileToWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 682 · prototype

```
TUniquePtr<FMemoryCompressor> FCompressedFileBuffer::BeginCompressFileToWorkingBuffer(const FPakInputPair & InFile,FName CompressionMethod,const int32 CompressionBlockSize,FGraphEventRef EndCompressionBarrier)
```

[Разбор связанной реализации](symbols-0961.md#sym-960307)

<a id="sym-960295"></a>

## FCompressedFileBuffer::EndCompressFileToWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 683 · prototype

```
bool FCompressedFileBuffer::EndCompressFileToWorkingBuffer(const FPakInputPair & InFile,FName CompressionMethod,const int32 CompressionBlockSize,FMemoryCompressor & MemoryCompressor)
```

[Разбор связанной реализации](symbols-0961.md#sym-960308)

<a id="sym-960296"></a>

## FCompressedFileBuffer::SerializeDDCData

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 685 · function

```
void FCompressedFileBuffer::SerializeDDCData(FArchive & Ar)
```

AST · строки 685–697

```
687 Операция — Ar << OriginalSize
688 Операция — Ar << TotalCompressedSize
689 Операция — Ar << FileCompressionBlockSize
690 Операция — Ar << FileCompressionMethod
691 Операция — Ar << CompressedBlocks
692 Если (Ar.IsLoading())
694   Вызывает EnsureBufferSpace(TotalCompressedSize)
696 Вызывает Ar.Serialize(CompressedBuffer.Get(), TotalCompressedSize)
```

<a id="sym-960297"></a>

## FCompressedFileBuffer::GetSerializedSizeEstimate

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 699 · function

```
int64 FCompressedFileBuffer::GetSerializedSizeEstimate() const
```

AST · строки 699–706

```
701 Объявляет — int64 Size = 0;
702 Обновляет Size операцией += с sizeof(*this)
703 Обновляет Size операцией += с CompressedBlocks.Num() * sizeof(FPakCompressedBlock)
704 Обновляет Size операцией += с CompressedBufferSize
705 Возвращает Size
```

<a id="sym-960298"></a>

## FCompressedFileBuffer::GetDDCKeyString

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 708 · prototype

```
FString FCompressedFileBuffer::GetDDCKeyString(const uint8 * UncompressedFile,const int64 & UncompressedFileSize,FName CompressionFormat,const int64 & BlockSize)
```

[Разбор связанной реализации](symbols-0961.md#sym-960303)

<a id="sym-960299"></a>

## FCompressedFileBuffer::GetFileSize

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 711 · function

```
int64 FCompressedFileBuffer::GetFileSize() const
```

AST · строки 711–714

```
713 Возвращает OriginalSize
```

<a id="sym-960300"></a>

## ReadSizeParam

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 731 · function

```
bool ReadSizeParam(const TCHAR * CmdLine,const TCHAR * ParamStr,T & SizeOut)
```

AST · строки 731–752

```
733 Объявляет — FString ParamValueStr;
734 Если (FParse::Value(CmdLine, ParamStr, ParamValueStr) && FParse::Value(CmdLine, ParamStr, SizeOut))
737   Если (ParamValueStr.EndsWith(TEXT("GB")))
739     Обновляет SizeOut операцией *= с 1024 * 1024 * 1024
741   Иначе
741     Если (ParamValueStr.EndsWith(TEXT("MB")))
743       Обновляет SizeOut операцией *= с 1024 * 1024
745     Иначе
745       Если (ParamValueStr.EndsWith(TEXT("KB")))
747         Обновляет SizeOut операцией *= с 1024
749   Возвращает true
751 Возвращает false
```

<a id="sym-960301"></a>

## GetLongestPath

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 755 · function

```
FString GetLongestPath(const TArray<FPakInputPair> & FilesToAdd)
```

AST · строки 755–778

```
757 Объявляет — FString LongestPath;
758 Объявляет — int32 MaxNumDirectories = 0;
760 Цикл — for (int32 FileIndex = 0; FileIndex < FilesToAdd.Num(); FileIndex++)
762   Объявляет — const FString& Filename = FilesToAdd[FileIndex].Dest;
763   Объявляет — int32 NumDirectories = 0;
764   Цикл — for (int32 Index = 0; Index < Filename.Len(); Index++)
766     Если (Filename[Index] == '/')
768       Операция — NumDirectories++
771   Если (NumDirectories > MaxNumDirectories)
773     Записывает в LongestPath значение Filename
774     Записывает в MaxNumDirectories значение NumDirectories
777 Возвращает FPaths::GetPath(LongestPath) + TEXT("/")
```

<a id="sym-960302"></a>

## GetCommonRootPath

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 780 · function

```
FString GetCommonRootPath(const TArray<FPakInputPair> & FilesToAdd)
```

AST · строки 780–811

```
782 Объявляет — FString Root = GetLongestPath(FilesToAdd);
783 Цикл — for (int32 FileIndex = 0; FileIndex < FilesToAdd.Num() && Root.Len(); FileIndex++)
785   Объявляет — FString Filename(FilesToAdd[FileIndex].Dest);
786   Объявляет — FString Path = FPaths::GetPath(Filename) + TEXT("/");
787   Объявляет — int32 CommonSeparatorIndex = -1;
788   Объявляет — int32 SeparatorIndex = Path.Find(TEXT("/"), ESearchCase::CaseSensitive);
789   Цикл с условием — while (SeparatorIndex >= 0)
791     Если (FCString::Strnicmp(*Root, *Path, SeparatorIndex + 1) != 0)
793       Выходит из ближайшего цикла или switch — break;
795     Записывает в CommonSeparatorIndex значение SeparatorIndex
796     Если (CommonSeparatorIndex + 1 < Path.Len())
798       Записывает в SeparatorIndex значение Path.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, CommonSeparatorIndex + 1)
800     Иначе
802       Выходит из ближайшего цикла или switch — break;
805   Если ((CommonSeparatorIndex + 1) < Root.Len())
807     Вызывает Root.MidInline(0, CommonSeparatorIndex + 1, EAllowShrinking::No)
810 Возвращает Root
```

<a id="sym-960303"></a>

## FCompressedFileBuffer::GetDDCKeyString

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 814 · function

```
FString FCompressedFileBuffer::GetDDCKeyString(const uint8 * UncompressedFile,const int64 & UncompressedFileSize,FName CompressionFormat,const int64 & BlockSize)
```

AST с фрагментами · строки 814–828

```
816 Объявляет — FString KeyString;
818 Обновляет KeyString операцией += с FString::Printf(TEXT("_F:%s_C:%s_B:%" INT64_FMT "_"), *CompressionFormat.ToString(), *FCompression::GetCompressorDDCSuffix(CompressionFormat), BlockSize)
820 Объявляет — FSHA1 HashState;
821 Вызывает HashState.Update(UncompressedFile, UncompressedFileSize)
822 Вызывает HashState.Final()
823 Объявляет — FSHAHash FinalHash;
824 Вызывает HashState.GetHash(FinalHash.Hash)
825 Обновляет KeyString операцией += с FinalHash.ToString()
825 Операция — ;
827 Возвращает FDerivedDataCacheInterface::BuildCacheKey(TEXT("PAKCOMPRESS_"), PAKCOMPRESS_DERIVEDDATA_VER, *KeyString)
```

<a id="sym-960304"></a>

## FCompressedFileBuffer::ResetSource

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 830 · function

```
void FCompressedFileBuffer::ResetSource()
```

Передаёт управление UncompressedBuffer.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 830–833

```
832 Вызывает UncompressedBuffer.Empty()
```

<a id="sym-960305"></a>

## FCompressedFileBuffer::ReadSource

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 835 · function

```
bool FCompressedFileBuffer::ReadSource(const FPakInputPair & InputInfo,FCookedPackageStore * PackageStore)
```

AST · строки 835–918

```
837 Если (!InputInfo.bNeedRehydration)
839   Объявляет — TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileReader(*InputInfo.Source));
840   Если (FileHandle)
842     Записывает в OriginalSize значение FileHandle->TotalSize()
843     Объявляет — const int64 PaddedEncryptedFileSize = Align(OriginalSize, FAES::AESBlockSize);
845     Вызывает UncompressedBuffer.SetNumUninitialized(PaddedEncryptedFileSize)
847     Вызывает FileHandle->Serialize(UncompressedBuffer.GetData(), OriginalSize)
849     Если (!FileHandle->IsError())
851       Возвращает true
854   Иначе
854     Если (PackageStore && PackageStore->HasZenStoreClient())
856       Объявляет — FString FullFilename = FPaths::ConvertRelativePathToFull(InputInfo.Source);
857       Объявляет — FIoChunkId ChunkId = PackageStore->GetChunkIdFromFileName(FullFilename);
858       Если (ChunkId.IsValid())
860         Объявляет — TIoStatusOr<FIoBuffer> ChunkReadStatus = PackageStore->ReadChunk(ChunkId);
861         Если (ChunkReadStatus.IsOk())
863           Объявляет — FIoBuffer Buffer = ChunkReadStatus.ConsumeValueOrDie();
864           Записывает в OriginalSize значение Buffer.GetSize()
865           Объявляет — const int64 PaddedEncryptedFileSize = Align(OriginalSize, FAES::AESBlockSize);
866           Вызывает UncompressedBuffer.SetNumUninitialized(PaddedEncryptedFileSize)
867           Вызывает FMemory::Memcpy(UncompressedBuffer.GetData(), Buffer.GetData(), Buffer.GetSize())
868           Возвращает true
872   Вызывает UncompressedBuffer.Empty()
873   Записывает в OriginalSize значение -1
874   Возвращает false
876 Иначе
878   Объявляет — using namespace UE::Virtualization;
879   Объявляет — IVirtualizationSystem& System = IVirtualizationSystem::Get();
881   Объявляет — TArray<FString> PackagePath;
882   Вызывает PackagePath.Add(InputInfo.Source)
884   Объявляет — TArray<FSharedBuffer> RehydratedPackage;
885   Объявляет — TArray<FRehydrationInfo> RehydrationInfo;
886   Объявляет — TArray<FText> Errors;
888   Если (System.TryRehydratePackages(PackagePath, FAES::AESBlockSize, Errors, RehydratedPackage, &RehydrationInfo) == ERehydrationResult::Success)
890     Записывает в OriginalSize значение RehydrationInfo[0].RehydratedSize
891     Объявляет — const int64 PaddedEncryptedFileSize = Align(OriginalSize, FAES::AESBlockSize);
894     Вызывает check(RehydratedPackage[0].GetSize() == PaddedEncryptedFileSize)
897     Вызывает UncompressedBuffer.SetNumUninitialized(RehydratedPackage[0].GetSize())
898     Вызывает FMemory::Memcpy(UncompressedBuffer.GetData(), RehydratedPackage[0].GetData(), RehydratedPackage[0].GetSize())
900     Записывает в RehydrationCount значение RehydrationInfo[0].NumPayloadsRehydrated
901     Записывает в RehydrationBytes значение RehydrationInfo[0].RehydratedSize - RehydrationInfo[0].OriginalSize
903     Если (RehydrationCount)
905       Вызывает UE_LOGF(LogPakFile, Verbose, "Rehydrated (+%lld bytes) %ls", RehydrationBytes, *PackagePath[0])
908     Возвращает true
910   Иначе
912     Вызывает UncompressedBuffer.Empty()
913     Записывает в OriginalSize значение -1
915     Возвращает false
```

<a id="sym-960306"></a>

## FCompressedFileBuffer::SetSourceAsWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 920 · function

```
void FCompressedFileBuffer::SetSourceAsWorkingBuffer()
```

AST · строки 920–933

```
923 Вызывает check(!UncompressedBuffer.IsEmpty() || OriginalSize == 0)
927 Записывает в CompressedBufferSize значение UncompressedBuffer.Num()
928 Записывает в CompressedBuffer значение MakeUnique<uint8[]>(CompressedBufferSize)
930 Вызывает FMemory::Memcpy(CompressedBuffer.Get(), UncompressedBuffer.GetData(), CompressedBufferSize)
932 Вызывает UncompressedBuffer.Empty()
```

<a id="sym-960307"></a>

## FCompressedFileBuffer::BeginCompressFileToWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 935 · function

```
TUniquePtr<FMemoryCompressor> FCompressedFileBuffer::BeginCompressFileToWorkingBuffer(const FPakInputPair & InFile,FName CompressionMethod,const int32 CompressionBlockSize,FGraphEventRef EndCompressionBarrier)
```

AST · строки 935–973

```
937 Вызывает check(!UncompressedBuffer.IsEmpty() || OriginalSize == 0)
939 Вызывает Reinitialize(CompressionMethod, CompressionBlockSize)
941 Ветка препроцессора — #if USE_DDC_FOR_COMPRESSED_FILES
942   Объявляет — const bool bShouldUseDDC = true;
943   Объявляет — FString DDCKey;
944   Объявляет — TArray<uint8, TInlineAllocator<4096>> GetData;
945   Если (bShouldUseDDC)
947     Ветка препроцессора — #if DETAILED_UNREALPAK_TIMING
948       Объявляет — FUnrealPakScopeCycleCounter Scope(GDDCSyncReadTime);
950     Записывает в DDCKey значение GetDDCKeyString(UncompressedBuffer.GetData(), FileSize, CompressionMethod, CompressionBlockSize)
952     Если (GetDerivedDataCacheRef().CachedDataProbablyExists(*DDCKey))
954       Объявляет — int32 AsyncHandle = GetDerivedDataCacheRef().GetAsynchronous(*DDCKey, InFile.Dest);
955       Вызывает GetDerivedDataCacheRef().WaitAsynchronousCompletion(AsyncHandle)
956       Вызывает GetData.Empty(GetData.Max())
957       Объявляет — bool Result = false;
958       Вызывает GetDerivedDataCacheRef().GetAsynchronousResults(AsyncHandle, GetData, &Result)
959       Если (Result)
961         Объявляет — FMemoryReader Ar(GetData, true);
962         Вызывает SerializeDDCData(Ar)
963         Вызывает UncompressedBuffer.Empty()
964         Вызывает EndCompressionBarrier->DispatchSubsequents()
965         Возвращает nullptr
972 Возвращает MakeUnique<FMemoryCompressor>(UncompressedBuffer.GetData(), OriginalSize, CompressionMethod, CompressionBlockSize, EndCompressionBarrier)
```

<a id="sym-960308"></a>

## FCompressedFileBuffer::EndCompressFileToWorkingBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 975 · function

```
bool FCompressedFileBuffer::EndCompressFileToWorkingBuffer(const FPakInputPair & InFile,FName CompressionMethod,const int32 CompressionBlockSize,FMemoryCompressor & MemoryCompressor)
```

AST · строки 975–1038

```
979 Объявляет — int64 UncompressedSize = OriginalSize;
982 Объявляет — int32 MaxCompressedBufferSize = Align(FCompression::CompressMemoryBound(CompressionMethod, CompressionBlockSize, COMPRESS_NoFlags), FAES::AESBlockSize);
983 Объявляет — int32 CompressionBufferRemainder = Align(FCompression::CompressMemoryBound(CompressionMethod, int32(UncompressedSize % CompressionBlockSize), COMPRESS_NoFlags), FAES::AESBlockSize);
984 Вызывает EnsureBufferSpace(MaxCompressedBufferSize * (UncompressedSize / CompressionBlockSize) + CompressionBufferRemainder)
986 Записывает в TotalCompressedSize значение 0
987 Объявляет — int64 UncompressedBytes = 0;
988 Объявляет — int32 CurrentBlock = 0;
989 Цикл с условием — while (UncompressedSize)
991   Объявляет — int32 BlockSize = (int32)FMath::Min<int64>(UncompressedSize, CompressionBlockSize);
992   Объявляет — int32 MaxCompressedBlockSize = FCompression::CompressMemoryBound(CompressionMethod, BlockSize, COMPRESS_NoFlags);
993   Объявляет — int32 CompressedBlockSize = FMath::Max<int32>(MaxCompressedBufferSize, MaxCompressedBlockSize);
994   Записывает в FileCompressionBlockSize значение FMath::Max<uint32>(BlockSize, FileCompressionBlockSize)
995   Вызывает EnsureBufferSpace(Align(TotalCompressedSize + CompressedBlockSize, FAES::AESBlockSize))
996   Если (!MemoryCompressor.CopyNextCompressedBuffer(CompressionMethod, CompressedBuffer.Get() + TotalCompressedSize, CompressedBlockSize, UncompressedBuffer.GetData() + UncompressedBytes, BlockSize))
998     Возвращает false
1000   Обновляет UncompressedSize операцией -= с BlockSize
1001   Обновляет UncompressedBytes операцией += с BlockSize
1003   Записывает в CompressedBlocks[CurrentBlock].CompressedStart значение TotalCompressedSize
1004   Записывает в CompressedBlocks[CurrentBlock].CompressedEnd значение TotalCompressedSize + CompressedBlockSize
1005   Операция — ++CurrentBlock
1007   Обновляет TotalCompressedSize операцией += с CompressedBlockSize
1009   Если (InFile.bNeedEncryption)
1011     Объявляет — int64 EncryptionBlockPadding = Align(TotalCompressedSize, FAES::AESBlockSize);
1012     Цикл — for (int64 FillIndex = TotalCompressedSize; FillIndex < EncryptionBlockPadding; ++FillIndex)
1016       Записывает в CompressedBuffer.Get()[FillIndex] значение CompressedBuffer.Get()[FillIndex % TotalCompressedSize]
1018     Обновляет TotalCompressedSize операцией += с EncryptionBlockPadding - TotalCompressedSize
1023 Ветка препроцессора — #if USE_DDC_FOR_COMPRESSED_FILES
1024   Если (bShouldUseDDC)
1026     Ветка препроцессора — #if DETAILED_UNREALPAK_TIMING
1027       Объявляет — FUnrealPakScopeCycleCounter Scope(GDDCSyncWriteTime);
1028       Операция — ++GDDCMisses
1030     Вызывает GetData.Empty(GetData.Max())
1031     Объявляет — FMemoryWriter Ar(GetData, true);
1032     Вызывает SerializeDDCData(Ar)
1033     Вызывает GetDerivedDataCacheRef().Put(*DDCKey, GetData, InFile.Dest)
1037 Возвращает true
```

<a id="sym-960309"></a>

## PrepareCopyFileToPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1040 · function

```
bool PrepareCopyFileToPak(const FString & InMountPoint,const FPakInputPair & InFile,const FCompressedFileBuffer & UncompressedFile,FPakEntryPair & OutNewEntry,uint8 * & OutDataToWrite,int64 & OutSizeToWrite,const FKeyChain & InKeyChain,TArray<FFileRegion> * OutFileRegions)
```

AST · строки 1040–1096

```
1042 Объявляет — const int64 FileSize = UncompressedFile.OriginalSize;
1043 Объявляет — const int64 PaddedEncryptedFileSize = Align(FileSize, FAES::AESBlockSize);
1044 Если (FileSize < 0)
1046   Возвращает false
1048 Вызывает check(UncompressedFile.CompressedBufferSize == PaddedEncryptedFileSize)
1050 Записывает в OutNewEntry.Filename значение InFile.Dest.Mid(InMountPoint.Len())
1051 Записывает в OutNewEntry.Info.Offset значение 0
1052 Записывает в OutNewEntry.Info.Size значение FileSize
1053 Записывает в OutNewEntry.Info.UncompressedSize значение FileSize
1054 Записывает в OutNewEntry.Info.CompressionMethodIndex значение 0
1055 Вызывает OutNewEntry.Info.SetEncrypted( InFile.bNeedEncryption )
1056 Вызывает OutNewEntry.Info.SetDeleteRecord(false)
1059 Записывает в OutSizeToWrite значение FileSize
1060 Объявляет — uint8* UncompressedBuffer = UncompressedFile.CompressedBuffer.Get();
1061 Если (InFile.bNeedEncryption)
1063   Если (FileSize > 0)
1065     Цикл — for (int64 FillIndex = FileSize; FillIndex < PaddedEncryptedFileSize; ++FillIndex)
1069       Записывает в UncompressedBuffer[FillIndex] значение UncompressedBuffer[(FillIndex - FileSize) % FileSize]
1074   Вызывает check(InKeyChain.GetPrincipalEncryptionKey())
1075   Вызывает FAES::EncryptData(UncompressedBuffer, PaddedEncryptedFileSize, InKeyChain.GetPrincipalEncryptionKey()->Key)
1077   Записывает в OutSizeToWrite значение PaddedEncryptedFileSize
1078   Вызывает OutNewEntry.Info.SetEncrypted( true )
1082 Вызывает FSHA1::HashBuffer(UncompressedBuffer, FileSize, OutNewEntry.Info.Hash)
1083 Записывает в OutDataToWrite значение UncompressedBuffer
1086 Если (OutFileRegions)
1089   Объявляет — TUniquePtr<FArchive> RegionsFile(IFileManager::Get().CreateFileReader(*(InFile.Source + FFileRegion::RegionsFileExtension)));
1090   Если (RegionsFile.IsValid())
1092     Вызывает FFileRegion::SerializeFileRegions(*RegionsFile.Get(), *OutFileRegions)
1095 Возвращает true
```

<a id="sym-960310"></a>

## FinalizeCopyCompressedFileToPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1098 · function

```
void FinalizeCopyCompressedFileToPak(FPakInfo & InPakInfo,const FCompressedFileBuffer & CompressedFile,FPakEntryPair & OutNewEntry)
```

AST · строки 1098–1112

```
1100 Вызывает check(CompressedFile.TotalCompressedSize != 0)
1102 Вызывает check(OutNewEntry.Info.CompressionBlocks.Num() == CompressedFile.CompressedBlocks.Num())
1103 Вызывает check(OutNewEntry.Info.CompressionMethodIndex == InPakInfo.GetCompressionMethodIndex(CompressedFile.FileCompressionMethod))
1105 Объявляет — int64 TellPos = OutNewEntry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest);
1106 Объявляет — const TArray<FPakCompressedBlock>& Blocks = CompressedFile.CompressedBlocks;
1107 Цикл — for (int32 BlockIndex = 0, BlockCount = Blocks.Num(); BlockIndex < BlockCount; ++BlockIndex)
1109   Записывает в OutNewEntry.Info.CompressionBlocks[BlockIndex].CompressedStart значение Blocks[BlockIndex].CompressedStart + TellPos
1110   Записывает в OutNewEntry.Info.CompressionBlocks[BlockIndex].CompressedEnd значение Blocks[BlockIndex].CompressedEnd + TellPos
```

<a id="sym-960311"></a>

## PrepareCopyCompressedFileToPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1114 · function

```
bool PrepareCopyCompressedFileToPak(const FString & InMountPoint,FPakInfo & Info,const FPakInputPair & InFile,const FCompressedFileBuffer & CompressedFile,FPakEntryPair & OutNewEntry,uint8 * & OutDataToWrite,int64 & OutSizeToWrite,const FKeyChain & InKeyChain)
```

AST · строки 1114–1152

```
1116 Если (CompressedFile.TotalCompressedSize == 0)
1118   Возвращает false
1121 Записывает в OutNewEntry.Info.CompressionMethodIndex значение Info.GetCompressionMethodIndex(CompressedFile.FileCompressionMethod)
1122 Вызывает OutNewEntry.Info.CompressionBlocks.AddZeroed(CompressedFile.CompressedBlocks.Num())
1124 Если (InFile.bNeedEncryption)
1126   Вызывает check(InKeyChain.GetPrincipalEncryptionKey())
1127   Вызывает FAES::EncryptData(CompressedFile.CompressedBuffer.Get(), CompressedFile.TotalCompressedSize, InKeyChain.GetPrincipalEncryptionKey()->Key)
1131 Объявляет — FSHA1 Hash;
1132 Вызывает Hash.Update(CompressedFile.CompressedBuffer.Get(), CompressedFile.TotalCompressedSize)
1133 Вызывает Hash.Final()
1136 Записывает в OutNewEntry.Info.CompressionBlockSize значение CompressedFile.FileCompressionBlockSize
1137 Записывает в OutNewEntry.Info.UncompressedSize значение CompressedFile.OriginalSize
1138 Записывает в OutNewEntry.Info.Size значение CompressedFile.TotalCompressedSize
1139 Вызывает Hash.GetHash(OutNewEntry.Info.Hash)
1142 Записывает в OutNewEntry.Filename значение InFile.Dest.Mid(InMountPoint.Len())
1143 Записывает в OutNewEntry.Info.Offset значение 0
1144 Вызывает OutNewEntry.Info.SetEncrypted( InFile.bNeedEncryption )
1145 Вызывает OutNewEntry.Info.SetDeleteRecord(false)
1146 Записывает в OutSizeToWrite значение CompressedFile.TotalCompressedSize
1147 Записывает в OutDataToWrite значение CompressedFile.CompressedBuffer.Get()
1151 Возвращает true
```

<a id="sym-960312"></a>

## PrepareDeleteRecordForPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1154 · function

```
void PrepareDeleteRecordForPak(const FString & InMountPoint,const FPakInputPair InDeletedFile,FPakEntryPair & OutNewEntry)
```

AST · строки 1154–1158

```
1156 Записывает в OutNewEntry.Filename значение InDeletedFile.Dest.Mid(InMountPoint.Len())
1157 Вызывает OutNewEntry.Info.SetDeleteRecord(true)
```

<a id="sym-960313"></a>

## ProcessCommonCommandLine

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1160 · function

```
void ProcessCommonCommandLine(const TCHAR * CmdLine,FPakCommandLineParameters & CmdLineParameters)
```

AST · строки 1160–1289

```
1163 Объявляет — FString ClusterSizeString;
1165 Если (FParse::Param(CmdLine, TEXT("patchcompatibilitymode421")))
1167   Записывает в CmdLineParameters.bPatchCompatibilityMode421 значение true
1170 Если (FParse::Param(CmdLine, TEXT("fallbackOrderForNonUassetFiles")))
1172   Записывает в CmdLineParameters.bFallbackOrderForNonUassetFiles значение true
1175 Если (FParse::Value(CmdLine, TEXT("-blocksize="), ClusterSizeString) && FParse::Value(CmdLine, TEXT("-blocksize="), CmdLineParameters.FileSystemBlockSize))
1178   Если (ClusterSizeString.EndsWith(TEXT("MB")))
1180     Обновляет CmdLineParameters.FileSystemBlockSize операцией *= с 1024*1024
1182   Иначе
1182     Если (ClusterSizeString.EndsWith(TEXT("KB")))
1184       Обновляет CmdLineParameters.FileSystemBlockSize операцией *= с 1024
1187 Иначе
1189   Записывает в CmdLineParameters.FileSystemBlockSize значение 0
1192 Объявляет — FString CompBlockSizeString;
1193 Если (FParse::Value(CmdLine, TEXT("-compressionblocksize="), CompBlockSizeString) && FParse::Value(CmdLine, TEXT("-compressionblocksize="), CmdLineParameters.CompressionBlockSize))
1196   Если (CompBlockSizeString.EndsWith(TEXT("MB")))
1198     Обновляет CmdLineParameters.CompressionBlockSize операцией *= с 1024 * 1024
1200   Иначе
1200     Если (CompBlockSizeString.EndsWith(TEXT("KB")))
1202       Обновляет CmdLineParameters.CompressionBlockSize операцией *= с 1024
1206 Если (!FParse::Value(CmdLine, TEXT("-patchpaddingalign="), CmdLineParameters.PatchFilePadAlign))
1208   Записывает в CmdLineParameters.PatchFilePadAlign значение 0
1211 Если (!FParse::Value(CmdLine, TEXT("-AlignForMemoryMapping="), CmdLineParameters.AlignForMemoryMapping))
1213   Записывает в CmdLineParameters.AlignForMemoryMapping значение 0
1216 Если (FParse::Param(CmdLine, TEXT("encryptindex")))
1218   Записывает в CmdLineParameters.EncryptIndex значение true
1221 Если (FParse::Param(CmdLine, TEXT("sign")))
1223   Записывает в CmdLineParameters.bSign значение true
1226 Если (FParse::Param(CmdLine, TEXT("AlignFilesLargerThanBlock")))
1228   Записывает в CmdLineParameters.bAlignFilesLargerThanBlock значение true
1231 Если (FParse::Param(CmdLine, TEXT("ForceCompress")))
1233   Записывает в CmdLineParameters.bForceCompress значение true
1234   Вызывает UE_LOGF(LogPakFile, Warning, "-ForceCompress is deprecated.  It will be removed in a future release.")
1237 Если (FParse::Param(CmdLine, TEXT("FileRegions")))
1239   Записывает в CmdLineParameters.bFileRegions значение true
1242 Объявляет — FString DesiredCompressionFormats;
1244 Если (FParse::Value(CmdLine, TEXT("-compressionformats="), DesiredCompressionFormats) || FParse::Value(CmdLine, TEXT("-compressionformat="), DesiredCompressionFormats))
1246   Объявляет — TArray<FString> Formats;
1247   Вызывает DesiredCompressionFormats.ParseIntoArray(Formats, TEXT(","))
1248   Перебор — for (FString& Format : Formats)
1251     Объявляет — FName FormatName = *Format;
1253     Если (FCompression::IsFormatValid(FormatName))
1255       Вызывает CmdLineParameters.CompressionFormats.Add(FormatName)
1256       Выходит из ближайшего цикла или switch — break;
1258     Иначе
1260       Вызывает UE_LOGF(LogPakFile, Warning, "Compression format %ls is not recognized", *Format)
1266 Если (FParse::Param(CmdLine, TEXT("disablezlib")))
1268   Вызывает UE_LOGF(LogPakFile, Display, "Disabling ZLib as a compression option.")
1270 Иначе
1272   Вызывает CmdLineParameters.CompressionFormats.AddUnique(NAME_Zlib)
1275 Вызывает FParse::Value(CmdLine, TEXT("-patchSeekOptMaxInflationPercent="), CmdLineParameters.SeekOptParams.MaxInflationPercent)
1276 Вызывает ReadSizeParam(CmdLine, TEXT("-patchSeekOptMaxGapSize="), CmdLineParameters.SeekOptParams.MaxGapSize)
1277 Вызывает FParse::Value(CmdLine, TEXT("-patchSeekOptMaxAdjacentOrderDiff="), CmdLineParameters.SeekOptParams.MaxAdjacentOrderDiff)
1280 Если (CmdLineParameters.SeekOptParams.MaxGapSize > 0)
1282   Записывает в CmdLineParameters.SeekOptParams.Mode значение ESeekOptMode::OnePass
1284 Вызывает FParse::Value(CmdLine, TEXT("-patchSeekOptMode="), (int32&)CmdLineParameters.SeekOptParams.Mode)
1286 Вызывает FParse::Value(CmdLine, TEXT("csv="), CmdLineParameters.CsvPath)
1288 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ProjectStore="), CmdLineParameters.ProjectStoreFilename)
```

<a id="sym-960314"></a>

## ProcessPakFileSpecificCommandLine

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1291 · function

```
void ProcessPakFileSpecificCommandLine(const TCHAR * CmdLine,const TArray<FString> & NonOptionArguments,TArray<FPakInputPair> & Entries,FPakCommandLineParameters & CmdLineParameters)
```

AST · строки 1291–1478

```
1293 Объявляет — FString ResponseFile;
1294 Если (FParse::Value(CmdLine, TEXT("-create="), ResponseFile))
1296   Записывает в CmdLineParameters.GeneratePatch значение FParse::Value(CmdLine, TEXT("-generatepatch="), CmdLineParameters.SourcePatchPakFilename)
1297   Вызывает FParse::Value(CmdLine, TEXT("-outputchangedfiles="), CmdLineParameters.ChangedFilesOutputFilename)
1299   Объявляет — bool bCompress = FParse::Param(CmdLine, TEXT("compress"));
1300   Если ( bCompress )
1304     Вызывает UE_LOGF(LogPakFile, Warning, "-compress is deprecated, use -compressed with UAT instead")
1307   Объявляет — bool bEncrypt = FParse::Param(CmdLine, TEXT("encrypt"));
1310   Если (ResponseFile.EndsWith(TEXT(".pak"), ESearchCase::IgnoreCase) && CmdLineParameters.GeneratePatch)
1312     Объявляет — FString OutputPath;
1313     Если (FParse::Value(CmdLine, TEXT("extractedpaktemp="), OutputPath) == false)
1315       Вызывает UE_LOGF(LogPakFile, Error, "-extractedpaktemp= not specified.  Required when specifying pak file as the response file.")
1318     Объявляет — FString ExtractedPakKeysFile;
1319     Объявляет — FKeyChain ExtractedPakKeys;
1320     Если ( FParse::Value(CmdLine, TEXT("extractedpakcryptokeys="), ExtractedPakKeysFile) )
1322       Вызывает KeyChainUtilities::LoadKeyChainFromFile(ExtractedPakKeysFile, ExtractedPakKeys)
1323       Вызывает KeyChainUtilities::ApplyEncryptionKeys(ExtractedPakKeys)
1326     Объявляет — TMap<FString, FFileInfo> FileHashes;
1327     Вызывает ExtractFilesFromPak(*ResponseFile, FileHashes, *OutputPath, true, ExtractedPakKeys, nullptr, &Entries, nullptr, nullptr, nullptr, nullptr)
1329   Иначе
1331     Объявляет — TArray<FString> Lines;
1332     Объявляет — bool bParseLines = true;
1333     Если (IFileManager::Get().DirectoryExists(*ResponseFile))
1335       Вызывает IFileManager::Get().FindFilesRecursive(Lines, *ResponseFile, TEXT("*"), true, false)
1336       Записывает в bParseLines значение false
1338     Иначе
1340       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadResponseFile)
1341       Объявляет — FString Text;
1342       Вызывает UE_LOGF(LogPakFile, Display, "Loading response file %ls", *ResponseFile)
1343       Если (FFileHelper::LoadFileToString(Text, *ResponseFile))
1346         Вызывает Text.ReplaceInline(TEXT("\r"), TEXT(""))
1348         Вызывает Text.ParseIntoArray(Lines, TEXT("\n"), true)
1350       Иначе
1352         Вызывает UE_LOGF(LogPakFile, Error, "Failed to load %ls", *ResponseFile)
1356     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddEntries)
1358     Вызывает Entries.Reserve(Lines.Num())
1359     Объявляет — FString NextToken;
1360     Цикл — for (int32 EntryIndex = 0; EntryIndex < Lines.Num(); EntryIndex++)
1362       Объявляет — FPakInputPair& Input = Entries.AddDefaulted_GetRef();
1363       Если (bParseLines)
1365         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CommandLineParseHelper)
1366         Объявляет — bool bHasParsedSource = false;
1367         Объявляет — bool bHasParsedDest = false;
1368         Объявляет — const TCHAR* LinePtr = *Lines[EntryIndex];
1369         Цикл с условием — while (FParse::Token(LinePtr, NextToken, false))
1371           Объявляет — FStringView TokenView(NextToken);
1372           Если (TokenView[0] == TCHAR('-'))
1374             Объявляет — FStringView Switch = TokenView.Mid(1);
1375             Если (Switch == TEXT("compress"))
1377               Записывает в Input.bNeedsCompression значение true
1379             Иначе
1379               Если (Switch == TEXT("encrypt"))
1381                 Записывает в Input.bNeedEncryption значение true
1383               Иначе
1383                 Если (Switch == TEXT("delete"))
1385                   Записывает в Input.bIsDeleteRecord значение true
1387                 Иначе
1387                   Если (Switch == TEXT("rehydrate"))
1389                     Записывает в Input.bNeedRehydration значение true
1390                     Записывает в CmdLineParameters.bRequiresRehydration значение true
1393           Иначе
1395             Если (!bHasParsedSource)
1397               Записывает в Input.Source значение MoveTemp(NextToken)
1398               Записывает в bHasParsedSource значение true
1400             Иначе
1400               Если (!bHasParsedDest)
1402                 Записывает в Input.Dest значение MoveTemp(NextToken)
1403                 Записывает в bHasParsedDest значение true
1407         Если (!bHasParsedSource)
1409           Вызывает Entries.Pop(EAllowShrinking::No)
1410           Переходит к следующей итерации — continue;
1413         Если (!bHasParsedDest || Input.bIsDeleteRecord)
1415           Записывает в Input.Dest значение Input.Source
1418       Иначе
1420         Записывает в Input.Source значение MoveTemp(Lines[EntryIndex])
1421         Записывает в Input.Dest значение Input.Source
1425       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OtherPathStuff)
1426       Вызывает FPaths::NormalizeFilename(Input.Source)
1427       Вызывает FPaths::NormalizeFilename(Input.Dest)
1430       Обновляет Input.bNeedsCompression операцией |= с bCompress
1431       Обновляет Input.bNeedEncryption операцией |= с bEncrypt
1433       Вызывает UE_LOGF(LogPakFile, Verbose, "Added file Source: %ls Dest: %ls", *Input.Source, *Input.Dest)
1435       Объявляет — bool bIsMappedBulk = Input.Source.EndsWith(TEXT(".m.ubulk"));
1436       Если (bIsMappedBulk && CmdLineParameters.AlignForMemoryMapping > 0 && Input.bNeedsCompression && !Input.bNeedEncryption)
1440         Записывает в Input.bNeedsCompression значение false
1441         Вызывает UE_LOGF(LogPakFile, Verbose, "Stripped compression from %ls for memory mapping.", *Input.Dest)
1446   Вызывает UE_LOGF(LogPakFile, Display, "Added %d entries to add to pak file.", Entries.Num())
1448 Иначе
1451   Объявляет — FString MountPoint;
1452   Вызывает FParse::Value(CmdLine, TEXT("-dest="), MountPoint)
1453   Вызывает FPaths::NormalizeFilename(MountPoint)
1454   Вызывает FPakFile::MakeDirectoryFromPath(MountPoint)
1457   Цикл — for (int32 Index = 1; Index < NonOptionArguments.Num(); Index++)
1460     Объявляет — FPakInputPair Input;
1461     Записывает в Input.Source значение *NonOptionArguments[Index]
1462     Вызывает FPaths::NormalizeFilename(Input.Source)
1463     Если (MountPoint.Len() > 0)
1465       Объявляет — FString SourceDirectory( FPaths::GetPath(Input.Source) );
1466       Вызывает FPakFile::MakeDirectoryFromPath(SourceDirectory)
1467       Записывает в Input.Dest значение Input.Source.Replace(*SourceDirectory, *MountPoint, ESearchCase::IgnoreCase)
1469     Иначе
1471       Записывает в Input.Dest значение FPaths::GetPath(Input.Source)
1472       Вызывает FPakFile::MakeDirectoryFromPath(Input.Dest)
1474     Вызывает FPaths::NormalizeFilename(Input.Dest)
1475     Вызывает Entries.Add(Input)
```

<a id="sym-960315"></a>

## ProcessCommandLine

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1480 · function

```
void ProcessCommandLine(const TCHAR * CmdLine,const TArray<FString> & NonOptionArguments,TArray<FPakInputPair> & Entries,FPakCommandLineParameters & CmdLineParameters)
```

AST · строки 1480–1484

```
1482 Вызывает ProcessCommonCommandLine(CmdLine, CmdLineParameters)
1483 Вызывает ProcessPakFileSpecificCommandLine(CmdLine, NonOptionArguments, Entries, CmdLineParameters)
```

<a id="sym-960316"></a>

## InitializeVirtualizationSystem

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1486 · function

```
bool InitializeVirtualizationSystem()
```

AST · строки 1486–1543

```
1488 Если (UE::Virtualization::IVirtualizationSystem::IsInitialized())
1490   Возвращает true
1493 Вызывает UE_LOGF(LogPakFile, Display, "Initializing the virtualization system...")
1495 Если (FModuleManager::Get().LoadModule(TEXT("Virtualization"), ELoadModuleFlags::LogFailures) == nullptr)
1497   Вызывает UE_LOGF(LogPakFile, Error, "Failed to load the virtualization module")
1498   Возвращает false
1501 Объявляет — IPluginManager& PluginMgr = IPluginManager::Get();
1503 Объявляет — const FString PerforcePluginPath = FPaths::EnginePluginsDir() / TEXT("Developer/PerforceSourceControl/PerforceSourceControl.uplugin");
1504 Объявляет — FText ErrorMsg;
1505 Если (!PluginMgr.AddToPluginsList(PerforcePluginPath, &ErrorMsg))
1507   Вызывает UE_LOGF(LogPakFile, Error, "Failed to find 'PerforceSourceControl' plugin due to: %ls", *ErrorMsg.ToString())
1508   Возвращает false
1511 Вызывает PluginMgr.MountNewlyCreatedPlugin(TEXT("PerforceSourceControl"))
1513 Объявляет — TSharedPtr<IPlugin> Plugin = PluginMgr.FindPlugin(TEXT("PerforceSourceControl"));
1514 Если (Plugin == nullptr || !Plugin->IsEnabled())
1516   Вызывает UE_LOGF(LogPakFile, Error, "The 'PerforceSourceControl' plugin is disabled.")
1517   Возвращает false
1520 Объявляет — FConfigFile Config;
1522 Объявляет — const FString ProjectPath = FPaths::GetPath(FPaths::GetProjectFilePath());
1523 Объявляет — const FString EngineConfigPath = FPaths::Combine(FPaths::EngineDir(), TEXT("Config/"));
1524 Объявляет — const FString ProjectConfigPath = FPaths::Combine(ProjectPath, TEXT("Config/"));
1526 Если (!FConfigCacheIni::LoadExternalIniFile(Config, TEXT("Engine"), *EngineConfigPath, *ProjectConfigPath, true))
1528   Вызывает UE_LOGF(LogPakFile, Error, "Failed to load config files for the project '%ls", *ProjectPath)
1529   Возвращает false
1533 Ветка препроцессора — #if !USE_DDC_FOR_COMPRESSED_FILES
1534   Вызывает GetDerivedDataCacheRef()
1537 Объявляет — UE::Virtualization::FInitParams InitParams(FApp::GetProjectName(), Config);
1538 Вызывает UE::Virtualization::Initialize(InitParams, UE::Virtualization::EInitializationFlags::ForceInitialize)
1540 Вызывает UE_LOGF(LogPakFile, Display, "Virtualization system initialized")
1542 Возвращает true
```

<a id="sym-960317"></a>

## CollectFilesToAdd

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1546 · function

```
void CollectFilesToAdd(TArray<FPakInputPair> & OutFilesToAdd,const TArray<FPakInputPair> & InEntries,const FPakOrderMap & OrderMap,const FPakCommandLineParameters & CmdLineParameters)
```

AST с фрагментами · строки 1546–1684

```
1548 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollectFilesToAdd)
1549 Вызывает UE_LOGF(LogPakFile, Display, "Collecting files to add to pak file...")
1550 Объявляет — const double StartTime = FPlatformTime::Seconds();
1553 Объявляет — TSet<FString> AddedFiles;
1554 Цикл — for (int32 Index = 0; Index < InEntries.Num(); Index++)
1556   Объявляет — const FPakInputPair& Input = InEntries[Index];
1557   Объявляет — const FString& Source = Input.Source;
1558   Объявляет — bool bCompression = Input.bNeedsCompression;
1559   Объявляет — bool bEncryption = Input.bNeedEncryption;
1560   Объявляет — bool bRehydrate = Input.bNeedRehydration;
1562   Если (Input.bIsDeleteRecord)
1565     Вызывает OutFilesToAdd.Add(Input)
1566     Переходит к следующей итерации — continue;
1569   Объявляет — FString Filename = FPaths::GetCleanFilename(Source);
1570   Объявляет — FString Directory = FPaths::GetPath(Source);
1571   Вызывает FPaths::MakeStandardFilename(Directory)
1572   Вызывает FPakFile::MakeDirectoryFromPath(Directory)
1574   Если (Filename.IsEmpty())
1576     Записывает в Filename значение TEXT("*.*")
1578   Если ( Filename.Contains(TEXT("*")) )
1581     Объявляет — TArray<FString> FoundFiles;
1582     Вызывает IFileManager::Get().FindFilesRecursive(FoundFiles, *Directory, *Filename, true, false)
1584     Объявляет — FString DestDirectory = FPaths::GetPath(Input.Dest);
1585     Цикл — for (int32 FileIndex = 0; FileIndex < FoundFiles.Num(); FileIndex++)
1587       Объявляет — FPakInputPair FileInput;
1588       Записывает в FileInput.Source значение FoundFiles[FileIndex]
1589       Вызывает FPaths::MakeStandardFilename(FileInput.Source)
1590       Записывает в FileInput.Dest значение FPaths::Combine(DestDirectory, FPaths::GetCleanFilename(FileInput.Source))
1592       Объявляет — uint64 FileOrder = OrderMap.GetFileOrder(FileInput.Dest, false, &FileInput.bIsInPrimaryOrder);
1593       Если (FileOrder != MAX_uint64)
1595         Записывает в FileInput.SuggestedOrder значение FileOrder
1597       Иначе
1600         Записывает в FileInput.SuggestedOrder значение (1 << 28)
1602         Если (FileInput.Dest.EndsWith(TEXT("uexp")) || FileInput.Dest.EndsWith(TEXT("ubulk")))
1604           Записывает в FileOrder значение OrderMap.GetFileOrder(FPaths::GetBaseFilename(FileInput.Dest, false) + TEXT(".uasset"), false, &FileInput.bIsInPrimaryOrder)
1605           Если (FileOrder == MAX_uint64)
1607             Записывает в FileOrder значение OrderMap.GetFileOrder(FPaths::GetBaseFilename(FileInput.Dest, false) + TEXT(".umap"), false, &FileInput.bIsInPrimaryOrder)
1609           Если (FileInput.Dest.EndsWith(TEXT("uexp")))
1611             Записывает в FileInput.SuggestedOrder значение ((FileOrder != MAX_uint64) ? FileOrder : 0) + (1 << 29)
1613           Иначе
1615             Записывает в FileInput.SuggestedOrder значение ((FileOrder != MAX_uint64) ? FileOrder : 0) + (1 << 30)
1619       Записывает в FileInput.bNeedsCompression значение bCompression
1620       Записывает в FileInput.bNeedEncryption значение bEncryption
1621       Записывает в FileInput.bNeedRehydration значение bRehydrate
1623       Если (!AddedFiles.Contains(FileInput.Source))
1625         Вызывает OutFilesToAdd.Add(FileInput)
1626         Вызывает AddedFiles.Add(FileInput.Source)
1628       Иначе
1630         Объявляет — int32 FoundIndex;
1631         Вызывает OutFilesToAdd.Find(FileInput,FoundIndex)
1632         Обновляет OutFilesToAdd[FoundIndex].bNeedEncryption операцией |= с bEncryption
1633         Обновляет OutFilesToAdd[FoundIndex].bNeedsCompression операцией |= с bCompression
1634         Обновляет OutFilesToAdd[FoundIndex].bNeedRehydration операцией |= с bRehydrate
1635         Записывает в OutFilesToAdd[FoundIndex].SuggestedOrder значение FMath::Min<uint64>(OutFilesToAdd[FoundIndex].SuggestedOrder, FileInput.SuggestedOrder)
1639   Иначе
1642     Объявляет — FPakInputPair FileInput;
1643     Записывает в FileInput.Source значение Input.Source
1644     Вызывает FPaths::MakeStandardFilename(FileInput.Source)
1645     Записывает в FileInput.Dest значение Input.Dest.EndsWith(TEXT("/")) ? FileInput.Source.Replace(*Directory, *Input.Dest, ESearchCase::IgnoreCase) : Input.Dest
1648     Объявляет — uint64 FileOrder = OrderMap.GetFileOrder(FileInput.Dest, CmdLineParameters.bFallbackOrderForNonUassetFiles, &FileInput.bIsInPrimaryOrder);
1649     Если (FileOrder != MAX_uint64)
1651       Записывает в FileInput.SuggestedOrder значение FileOrder
1653     Записывает в FileInput.bNeedEncryption значение bEncryption
1654     Записывает в FileInput.bNeedsCompression значение bCompression
1655     Записывает в FileInput.bNeedRehydration значение bRehydrate
1657     Если (AddedFiles.Contains(FileInput.Source))
1659       Объявляет — int32 FoundIndex;
1660       Вызывает OutFilesToAdd.Find(FileInput, FoundIndex)
1661       Обновляет OutFilesToAdd[FoundIndex].bNeedEncryption операцией |= с bEncryption
1662       Обновляет OutFilesToAdd[FoundIndex].bNeedsCompression операцией |= с bCompression
1663       Обновляет OutFilesToAdd[FoundIndex].bNeedRehydration операцией |= с bRehydrate
1664       Записывает в OutFilesToAdd[FoundIndex].SuggestedOrder значение FMath::Min<uint64>(OutFilesToAdd[FoundIndex].SuggestedOrder, FileInput.SuggestedOrder)
1666     Иначе
1668       Вызывает OutFilesToAdd.Add(FileInput)
1669       Вызывает AddedFiles.Add(FileInput.Source)
1675 Операция — struct FInputPairSort { FORCEINLINE bool operator()(const FPakInputPair& A, const FPakInputPair& B) const { return A.bIsDeleteRecord == B.bIsDeleteRecord ? (A.SuggestedOrder == B.SuggestedOrder ? A.Dest < B.Dest : A.SuggestedOrder < B.SuggestedOrder) : A.bIsDeleteRecord < B.bIsDeleteRecord; } }
1682 Вызывает OutFilesToAdd.Sort(FInputPairSort())
1683 Вызывает UE_LOGF(LogPakFile, Display, "Collected %d files in %.2lfs.", OutFilesToAdd.Num(), FPlatformTime::Seconds() - StartTime)
```

<a id="sym-960318"></a>

## CollectFilesToAdd::FInputPairSort::operator ()

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1677 · function

```
bool CollectFilesToAdd::FInputPairSort::operator ()(const FPakInputPair & A,const FPakInputPair & B) const
```

AST · строки 1677–1680

```
1679 Возвращает A.bIsDeleteRecord == B.bIsDeleteRecord ? (A.SuggestedOrder == B.SuggestedOrder ? A.Dest < B.Dest : A.SuggestedOrder < B.SuggestedOrder) : A.bIsDeleteRecord < B.bIsDeleteRecord
```

<a id="sym-960319"></a>

## BufferedCopyFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1686 · function

```
bool BufferedCopyFile(FArchive & Dest,FArchive & Source,const FPakFile & PakFile,const FPakEntry & Entry,void * Buffer,int64 BufferSize,const FKeyChain & InKeyChain)
```

AST · строки 1686–1708

```
1689 Записывает в BufferSize значение BufferSize & ~(FAES::AESBlockSize-1)
1690 Объявляет — int64 RemainingSizeToCopy = Entry.Size;
1691 Цикл с условием — while (RemainingSizeToCopy > 0)
1693   Объявляет — const int64 SizeToCopy = FMath::Min(BufferSize, RemainingSizeToCopy);
1695   Объявляет — int64 SizeToRead = Entry.IsEncrypted() ? Align(SizeToCopy,FAES::AESBlockSize) : SizeToCopy;
1697   Вызывает Source.Serialize(Buffer,SizeToRead)
1698   Если (Entry.IsEncrypted())
1700     Объявляет — const FNamedAESKey* Key = InKeyChain.GetPrincipalEncryptionKey();
1701     Вызывает check(Key)
1702     Вызывает FAES::DecryptData((uint8*)Buffer, SizeToRead, Key->Key)
1704   Вызывает Dest.Serialize(Buffer, SizeToCopy)
1705   Обновляет RemainingSizeToCopy операцией -= с SizeToRead
1707 Возвращает true
```

<a id="sym-960320"></a>

## UncompressCopyFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1710 · function

```
bool UncompressCopyFile(FArchive & Dest,FArchive & Source,const FPakEntry & Entry,uint8 * & PersistentBuffer,int64 & BufferSize,const FKeyChain & InKeyChain,const FPakFile & PakFile)
```

AST · строки 1710–1763

```
1712 Если (Entry.UncompressedSize == 0)
1714   Возвращает false
1720 Объявляет — FName EntryCompressionMethod = PakFile.GetInfo().GetCompressionMethod(Entry.CompressionMethodIndex);
1721 Объявляет — int32 MaxCompressionBlockSize = FCompression::CompressMemoryBound(EntryCompressionMethod, Entry.CompressionBlockSize);
1722 Перебор — for (const FPakCompressedBlock& Block : Entry.CompressionBlocks)
1724   Записывает в MaxCompressionBlockSize значение FMath::Max<int32>(MaxCompressionBlockSize, IntCastChecked<int32>(Block.CompressedEnd - Block.CompressedStart))
1727 Объявляет — int64 WorkingSize = Entry.CompressionBlockSize + MaxCompressionBlockSize;
1728 Если (BufferSize < WorkingSize)
1730   Записывает в PersistentBuffer значение (uint8*)FMemory::Realloc(PersistentBuffer, WorkingSize)
1731   Записывает в BufferSize значение WorkingSize
1734 Объявляет — uint8* UncompressedBuffer = PersistentBuffer+MaxCompressionBlockSize;
1736 Цикл — for (uint32 BlockIndex=0, BlockIndexNum=Entry.CompressionBlocks.Num(); BlockIndex < BlockIndexNum; ++BlockIndex)
1738   Объявляет — int64 CompressedBlockSize = Entry.CompressionBlocks[BlockIndex].CompressedEnd - Entry.CompressionBlocks[BlockIndex].CompressedStart;
1739   Объявляет — int64 UncompressedBlockSize = FMath::Min<int64>(Entry.UncompressedSize - Entry.CompressionBlockSize*BlockIndex, Entry.CompressionBlockSize);
1740   Вызывает Source.Seek(Entry.CompressionBlocks[BlockIndex].CompressedStart + (PakFile.GetInfo().HasRelativeCompressedChunkOffsets() ? Entry.Offset : 0))
1741   Объявляет — int64 SizeToRead = Entry.IsEncrypted() ? Align(CompressedBlockSize, FAES::AESBlockSize) : CompressedBlockSize;
1742   Вызывает Source.Serialize(PersistentBuffer, SizeToRead)
1744   Если (Entry.IsEncrypted())
1746     Объявляет — const FNamedAESKey* Key = InKeyChain.GetEncryptionKeys().Find(PakFile.GetInfo().EncryptionKeyGuid);
1747     Если (Key == nullptr)
1749       Записывает в Key значение InKeyChain.GetPrincipalEncryptionKey()
1751     Вызывает check(Key)
1752     Вызывает FAES::DecryptData(PersistentBuffer, SizeToRead, Key->Key)
1755   Если (!FCompression::UncompressMemory(EntryCompressionMethod, UncompressedBuffer, IntCastChecked<int32>(UncompressedBlockSize), PersistentBuffer, IntCastChecked<int32>(CompressedBlockSize)))
1757     Возвращает false
1759   Вызывает Dest.Serialize(UncompressedBuffer,UncompressedBlockSize)
1762 Возвращает true
```

<a id="sym-960321"></a>

## ParseEncryptionIntFromJson

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1765 · function

```
TEncryptionInt ParseEncryptionIntFromJson(TSharedPtr<FJsonObject> InObj,const TCHAR * InName)
```

AST · строки 1765–1779

```
1767 Объявляет — FString Base64;
1768 Если (InObj->TryGetStringField(InName, Base64))
1770   Объявляет — TArray<uint8> Bytes;
1771   Вызывает FBase64::Decode(Base64, Bytes)
1772   Вызывает check(Bytes.Num() == sizeof(TEncryptionInt))
1773   Возвращает TEncryptionInt((uint32*)&Bytes[0])
1775 Иначе
1777   Возвращает TEncryptionInt()
```

<a id="sym-960322"></a>

## LoadKeyChain

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1781 · function

```
void LoadKeyChain(const TCHAR * CmdLine,FKeyChain & OutCryptoSettings)
```

AST · строки 1781–1964

```
1783 Вызывает OutCryptoSettings.SetSigningKey( InvalidRSAKeyHandle )
1784 Вызывает OutCryptoSettings.GetEncryptionKeys().Empty()
1787 Объявляет — FString CryptoKeysCacheFilename;
1788 Если (FParse::Value(CmdLine, TEXT("cryptokeys="), CryptoKeysCacheFilename))
1790   Вызывает UE_LOGF(LogPakFile, Display, "Parsing crypto keys from a crypto key cache file")
1791   Вызывает KeyChainUtilities::LoadKeyChainFromFile(CryptoKeysCacheFilename, OutCryptoSettings)
1793 Иначе
1793   Если (FParse::Param(CmdLine, TEXT("encryptionini")))
1795     Объявляет — FString ProjectDir, EngineDir, Platform;
1797     Если (FParse::Value(CmdLine, TEXT("projectdir="), ProjectDir, false) && FParse::Value(CmdLine, TEXT("enginedir="), EngineDir, false) && FParse::Value(CmdLine, TEXT("platform="), Platform, false))
1801       Вызывает UE_LOGF(LogPakFile, Warning, "A legacy command line syntax is being used for crypto config. Please update to using the -cryptokey parameter as soon as possible as this mode is deprecated")
1803       Объявляет — FConfigFile EngineConfig;
1805       Вызывает FConfigCacheIni::LoadExternalIniFile(EngineConfig, TEXT("Engine"), *FPaths::Combine(EngineDir, TEXT("Config\\")), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *Platform)
1806       Объявляет — bool bDataCryptoRequired = false;
1807       Вызывает EngineConfig.GetBool(TEXT("PlatformCrypto"), TEXT("PlatformRequiresDataCrypto"), bDataCryptoRequired)
1809       Если (!bDataCryptoRequired)
1811         Завершает вызов без значения
1814       Объявляет — FConfigFile ConfigFile;
1815       Вызывает FConfigCacheIni::LoadExternalIniFile(ConfigFile, TEXT("Crypto"), *FPaths::Combine(EngineDir, TEXT("Config\\")), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *Platform)
1816       Объявляет — bool bSignPak = false;
1817       Объявляет — bool bEncryptPakIniFiles = false;
1818       Объявляет — bool bEncryptPakIndex = false;
1819       Объявляет — bool bEncryptAssets = false;
1820       Объявляет — bool bEncryptPak = false;
1822       Если (ConfigFile.Num())
1824         Вызывает UE_LOGF(LogPakFile, Display, "Using new format crypto.ini files for crypto configuration")
1826         Объявляет — static const TCHAR* SectionName = TEXT("/Script/CryptoKeys.CryptoKeysSettings");
1828         Вызывает ConfigFile.GetBool(SectionName, TEXT("bEnablePakSigning"), bSignPak)
1829         Вызывает ConfigFile.GetBool(SectionName, TEXT("bEncryptPakIniFiles"), bEncryptPakIniFiles)
1830         Вызывает ConfigFile.GetBool(SectionName, TEXT("bEncryptPakIndex"), bEncryptPakIndex)
1831         Вызывает ConfigFile.GetBool(SectionName, TEXT("bEncryptAssets"), bEncryptAssets)
1832         Записывает в bEncryptPak значение bEncryptPakIniFiles || bEncryptPakIndex || bEncryptAssets
1834         Если (bSignPak)
1836           Объявляет — FString PublicExpBase64, PrivateExpBase64, ModulusBase64;
1837           Вызывает ConfigFile.GetString(SectionName, TEXT("SigningPublicExponent"), PublicExpBase64)
1838           Вызывает ConfigFile.GetString(SectionName, TEXT("SigningPrivateExponent"), PrivateExpBase64)
1839           Вызывает ConfigFile.GetString(SectionName, TEXT("SigningModulus"), ModulusBase64)
1841           Объявляет — TArray<uint8> PublicExp, PrivateExp, Modulus;
1842           Вызывает FBase64::Decode(PublicExpBase64, PublicExp)
1843           Вызывает FBase64::Decode(PrivateExpBase64, PrivateExp)
1844           Вызывает FBase64::Decode(ModulusBase64, Modulus)
1846           Вызывает OutCryptoSettings.SetSigningKey(FRSA::CreateKey(PublicExp, PrivateExp, Modulus))
1848           Вызывает UE_LOGF(LogPakFile, Display, "Parsed signature keys from config files.")
1851         Если (bEncryptPak)
1853           Объявляет — FString EncryptionKeyString;
1854           Вызывает ConfigFile.GetString(SectionName, TEXT("EncryptionKey"), EncryptionKeyString)
1856           Если (EncryptionKeyString.Len() > 0)
1858             Объявляет — TArray<uint8> Key;
1859             Вызывает FBase64::Decode(EncryptionKeyString, Key)
1860             Вызывает check(Key.Num() == sizeof(FAES::FAESKey::Key))
1861             Объявляет — FNamedAESKey NewKey;
1862             Записывает в NewKey.Name значение TEXT("Default")
1863             Записывает в NewKey.Guid значение FGuid()
1864             Вызывает FMemory::Memcpy(NewKey.Key.Key, &Key[0], sizeof(FAES::FAESKey::Key))
1865             Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
1866             Вызывает UE_LOGF(LogPakFile, Display, "Parsed AES encryption key from config files.")
1870       Иначе
1872         Объявляет — static const TCHAR* SectionName = TEXT("Core.Encryption");
1874         Вызывает UE_LOGF(LogPakFile, Display, "Using old format encryption.ini files for crypto configuration")
1876         Вызывает FConfigCacheIni::LoadExternalIniFile(ConfigFile, TEXT("Encryption"), *FPaths::Combine(EngineDir, TEXT("Config\\")), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *Platform)
1877         Вызывает ConfigFile.GetBool(SectionName, TEXT("SignPak"), bSignPak)
1878         Вызывает ConfigFile.GetBool(SectionName, TEXT("EncryptPak"), bEncryptPak)
1880         Если (bSignPak)
1882           Объявляет — FString RSAPublicExp, RSAPrivateExp, RSAModulus;
1883           Вызывает ConfigFile.GetString(SectionName, TEXT("rsa.publicexp"), RSAPublicExp)
1884           Вызывает ConfigFile.GetString(SectionName, TEXT("rsa.privateexp"), RSAPrivateExp)
1885           Вызывает ConfigFile.GetString(SectionName, TEXT("rsa.modulus"), RSAModulus)
1893           Вызывает UE_LOGF(LogPakFile, Display, "Parsed signature keys from config files.")
1896         Если (bEncryptPak)
1898           Объявляет — FString EncryptionKeyString;
1899           Вызывает ConfigFile.GetString(SectionName, TEXT("aes.key"), EncryptionKeyString)
1900           Объявляет — FNamedAESKey NewKey;
1901           Записывает в NewKey.Name значение TEXT("Default")
1902           Записывает в NewKey.Guid значение FGuid()
1903           Если (EncryptionKeyString.Len() == 32 && TCString<TCHAR>::IsPureAnsi(*EncryptionKeyString))
1905             Цикл — for (int32 Index = 0; Index < 32; ++Index)
1907               Записывает в NewKey.Key.Key[Index] значение (uint8)EncryptionKeyString[Index]
1909             Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
1910             Вызывает UE_LOGF(LogPakFile, Display, "Parsed AES encryption key from config files.")
1916   Иначе
1918     Вызывает UE_LOGF(LogPakFile, Display, "Using command line for crypto configuration")
1920     Объявляет — FString EncryptionKeyString;
1921     Вызывает FParse::Value(CmdLine, TEXT("aes="), EncryptionKeyString, false)
1923     Если (EncryptionKeyString.Len() > 0)
1925       Вызывает UE_LOGF(LogPakFile, Warning, "A legacy command line syntax is being used for crypto config. Please update to using the -cryptokey parameter as soon as possible as this mode is deprecated")
1927       Объявляет — FNamedAESKey NewKey;
1928       Записывает в NewKey.Name значение TEXT("Default")
1929       Записывает в NewKey.Guid значение FGuid()
1930       Объявляет — const uint32 RequiredKeyLength = sizeof(NewKey.Key);
1933       Если (EncryptionKeyString.Len() < RequiredKeyLength)
1935         Вызывает UE_LOGF(LogPakFile, Fatal, "AES encryption key must be %d characters long", RequiredKeyLength)
1938       Если (EncryptionKeyString.Len() > RequiredKeyLength)
1940         Вызывает UE_LOGF(LogPakFile, Warning, "AES encryption key is more than %d characters long, so will be truncated!", RequiredKeyLength)
1941         Вызывает EncryptionKeyString.LeftInline(RequiredKeyLength)
1944       Если (!FCString::IsPureAnsi(*EncryptionKeyString))
1946         Вызывает UE_LOGF(LogPakFile, Fatal, "AES encryption key must be a pure ANSI string!")
1949       Объявляет — const auto AsAnsi = StringCast<ANSICHAR>(*EncryptionKeyString);
1950       Вызывает check(AsAnsi.Length() == RequiredKeyLength)
1951       Вызывает FMemory::Memcpy(NewKey.Key.Key, AsAnsi.Get(), RequiredKeyLength)
1952       Вызывает OutCryptoSettings.GetEncryptionKeys().Add(NewKey.Guid, NewKey)
1953       Вызывает UE_LOGF(LogPakFile, Display, "Parsed AES encryption key from command line.")
1957 Объявляет — FString EncryptionKeyOverrideGuidString;
1958 Объявляет — FGuid EncryptionKeyOverrideGuid;
1959 Если (FParse::Value(CmdLine, TEXT("EncryptionKeyOverrideGuid="), EncryptionKeyOverrideGuidString))
1961   Вызывает FGuid::Parse(EncryptionKeyOverrideGuidString, EncryptionKeyOverrideGuid)
1963 Вызывает OutCryptoSettings.SetPrincipalEncryptionKey(OutCryptoSettings.GetEncryptionKeys().Find(EncryptionKeyOverrideGuid))
```

<a id="sym-960323"></a>

## CreatePakWriter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 1969 · function

```
FArchive * CreatePakWriter(const TCHAR * Filename,const FKeyChain & InKeyChain,bool bSign)
```

AST · строки 1969–1993

```
1971 Если (IFileManager::Get().FileExists(Filename))
1973   Вызывает UE_LOGF(LogPakFile, Error, "Failed to create pak at %ls. File already exists at that location.", Filename)
1974   Возвращает nullptr
1977 Объявляет — FArchive* Writer = IFileManager::Get().CreateFileWriter(Filename);
1979 Если (Writer)
1981   Если (bSign)
1983     Вызывает UE_LOGF(LogPakFile, Display, "Creating signed pak %ls.", Filename)
1984     Записывает в Writer значение new FSignedArchiveWriter(*Writer, Filename, InKeyChain.GetSigningKey())
1986   Иначе
1988     Вызывает UE_LOGF(LogPakFile, Display, "Creating pak %ls.", Filename)
1992 Возвращает Writer
```

<a id="sym-960324"></a>

## FSecondaryIndexWriter::FSecondaryIndexWriter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2010 · function

```
FSecondaryIndexWriter::FSecondaryIndexWriter(TArray<uint8> & InSecondaryIndexData,bool bInShouldWrite,TArray<uint8> & InPrimaryIndexData,FMemoryWriter & InPrimaryIndexWriter)
```

AST · строки 2010–2021

```
2011 Инициализирует — : SecondaryIndexData(InSecondaryIndexData) , SecondaryWriter(SecondaryIndexData) , PrimaryIndexData(InPrimaryIndexData) , PrimaryIndexWriter(InPrimaryIndexWriter) , bShouldWrite(bInShouldWrite)
2017 Если (bShouldWrite)
2019   Вызывает SecondaryWriter.SetByteSwapping(PrimaryIndexWriter.ForceByteSwapping())
```

<a id="sym-960325"></a>

## FSecondaryIndexWriter::WritePlaceholderToPrimary

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2027 · function

```
void FSecondaryIndexWriter::WritePlaceholderToPrimary()
```

AST · строки 2027–2037

```
2029 Операция — PrimaryIndexWriter << bShouldWrite
2030 Если (bShouldWrite)
2032   Записывает в OffsetToDataInPrimaryIndex значение PrimaryIndexData.Num()
2033   Операция — PrimaryIndexWriter << OffsetToSecondaryInPakFile
2034   Операция — PrimaryIndexWriter << SecondarySize
2035   Операция — PrimaryIndexWriter << SecondaryHash
```

<a id="sym-960326"></a>

## FSecondaryIndexWriter::GetSecondaryWriter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2039 · function

```
FMemoryWriter & FSecondaryIndexWriter::GetSecondaryWriter()
```

Границы Ctags · строки 2039–2042

```
2041 Возвращает SecondaryWriter
```

<a id="sym-960327"></a>

## FSecondaryIndexWriter::FinalizeAndRecordOffset

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2045 · function

```
void FSecondaryIndexWriter::FinalizeAndRecordOffset(int64 OffsetInPakFile,const TFunction<void (TArray<uint8> & IndexData,FSHAHash & OutHash)> & FinalizeIndexBlock)
```

AST · строки 2045–2060

```
2047 Если (!bShouldWrite)
2049   Завершает вызов без значения
2052 Вызывает FinalizeIndexBlock(SecondaryIndexData, SecondaryHash)
2053 Записывает в SecondarySize значение SecondaryIndexData.Num()
2054 Записывает в OffsetToSecondaryInPakFile значение OffsetInPakFile
2056 Вызывает PrimaryIndexWriter.Seek(OffsetToDataInPrimaryIndex)
2057 Операция — PrimaryIndexWriter << OffsetToSecondaryInPakFile
2058 Операция — PrimaryIndexWriter << SecondarySize
2059 Операция — PrimaryIndexWriter << SecondaryHash
```

<a id="sym-960328"></a>

## VerifyIndexesMatch

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2064 · function

```
void VerifyIndexesMatch(TArray<FPakEntryPair> & EntryList,FPakFile::FDirectoryIndex & DirectoryIndex,FPakFile::FPathHashIndex & PathHashIndex,uint64 PathHashSeed,const FString & MountPoint,const TArray<uint8> & EncodedPakEntries,const TArray<FPakEntry> & NonEncodableEntries,int32 NumEncodedEntries,int32 NumDeletedEntries,FPakInfo & Info)
```

AST · строки 2064–2092

```
2067 Вызывает check(NumEncodedEntries + NonEncodableEntries.Num() + NumDeletedEntries == EntryList.Num())
2069 Объявляет — FPakEntry EncodedEntry;
2070 Перебор — for (FPakEntryPair& Pair : EntryList)
2072   Объявляет — FString FullPath = FPaths::Combine(MountPoint, Pair.Filename);
2074   Объявляет — const FPakEntryLocation* PakEntryLocation = FPakFile::FindLocationFromIndex(FullPath, MountPoint, DirectoryIndex);
2075   Если (!PakEntryLocation)
2077     Вызывает check(false)
2078     Переходит к следующей итерации — continue;
2080   Объявляет — const FPakEntryLocation* PathHashLocation = FPakFile::FindLocationFromIndex(FullPath, MountPoint, PathHashIndex, PathHashSeed, Info.Version);
2081   Если (!PathHashLocation)
2083     Вызывает check(false)
2084     Переходит к следующей итерации — continue;
2086   Вызывает check(*PakEntryLocation == *PathHashLocation)
2088   Вызывает check(FPakFile::GetPakEntry(*PakEntryLocation, &EncodedEntry, EncodedPakEntries, NonEncodableEntries, Info) != FPakFile::EFindResult::NotFound)
2089   Вызывает check(Pair.Info.IsDeleteRecord() == EncodedEntry.IsDeleteRecord())
2090   Вызывает check(Pair.Info.IsDeleteRecord() || Pair.Info.IndexDataEquals(EncodedEntry))
```

<a id="sym-960329"></a>

## FPakWriterContext::Initialize

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2097 · prototype

```
bool FPakWriterContext::Initialize(const FPakCommandLineParameters & InCmdLineParameters)
```

[Разбор связанной реализации](symbols-0961.md#sym-960339)

<a id="sym-960330"></a>

## FPakWriterContext::AddPakFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2098 · prototype

```
bool FPakWriterContext::AddPakFile(const TCHAR * Filename,const TArray<FPakInputPair> & FilesToAdd,const FKeyChain & InKeyChain)
```

[Разбор связанной реализации](symbols-0961.md#sym-960342)

<a id="sym-960331"></a>

## FPakWriterContext::Flush

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2099 · prototype

```
bool FPakWriterContext::Flush()
```

[Разбор связанной реализации](symbols-0961.md#sym-960350)

<a id="sym-960332"></a>

## FPakWriterContext::FOutputPakFileEntry::AccessCompressedBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2128 · function

```
FCompressedFileBuffer & FPakWriterContext::FOutputPakFileEntry::AccessCompressedBuffer()
```

Границы Ctags · строки 2128–2131

```
2130 Возвращает CompressedFileBuffer
```

<a id="sym-960333"></a>

## FPakWriterContext::FOutputPakFileEntry::GetCompressedBuffer

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2133 · function

```
const FCompressedFileBuffer & FPakWriterContext::FOutputPakFileEntry::GetCompressedBuffer() const
```

Границы Ctags · строки 2133–2136

```
2135 Возвращает CompressedFileBuffer
```

<a id="sym-960334"></a>

## FPakWriterContext::BeginCompress

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2174 · prototype

```
void FPakWriterContext::BeginCompress(FOutputPakFileEntry * Entry)
```

[Разбор связанной реализации](symbols-0961.md#sym-960345)

<a id="sym-960335"></a>

## FPakWriterContext::EndCompress

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2175 · prototype

```
void FPakWriterContext::EndCompress(FOutputPakFileEntry * Entry)
```

[Разбор связанной реализации](symbols-0961.md#sym-960346)

<a id="sym-960336"></a>

## FPakWriterContext::Retire

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2176 · prototype

```
void FPakWriterContext::Retire(FOutputPakFileEntry * Entry)
```

[Разбор связанной реализации](symbols-0961.md#sym-960347)

<a id="sym-960337"></a>

## FPakWriterContext::CompressionThreadFunc

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2177 · prototype

```
void FPakWriterContext::CompressionThreadFunc()
```

[Разбор связанной реализации](symbols-0961.md#sym-960348)

<a id="sym-960338"></a>

## FPakWriterContext::WriterThreadFunc

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2178 · prototype

```
void FPakWriterContext::WriterThreadFunc()
```

[Разбор связанной реализации](symbols-0961.md#sym-960349)

<a id="sym-960339"></a>

## FPakWriterContext::Initialize

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2202 · function

```
bool FPakWriterContext::Initialize(const FPakCommandLineParameters & InCmdLineParameters)
```

AST · строки 2202–2291

```
2204 Ветка препроцессора — #if USE_DDC_FOR_COMPRESSED_FILES
2205   Вызывает GetDerivedDataCacheRef()
2208 Записывает в CmdLineParameters значение InCmdLineParameters
2210 Объявляет — int64 PaddingBufferSize = 64 * 1024;
2211 Записывает в PaddingBufferSize значение FMath::Max(PaddingBufferSize, CmdLineParameters.AlignForMemoryMapping)
2212 Записывает в PaddingBufferSize значение FMath::Max(PaddingBufferSize, CmdLineParameters.PatchFilePadAlign)
2213 Вызывает PaddingBuffer.SetNumZeroed(PaddingBufferSize)
2216 Записывает в CompressionFormatsAndNone значение CmdLineParameters.CompressionFormats
2217 Вызывает CompressionFormatsAndNone.AddUnique(NAME_None)
2222 Объявляет — FString FormatLogLine(TEXT("CompressionFormats in priority order: "));
2223 Цикл — for (int32 MethodIndex = 0; MethodIndex < CmdLineParameters.CompressionFormats.Num(); MethodIndex++)
2225   Объявляет — FName CompressionMethod = CompressionFormatsAndNone[MethodIndex];
2226   Если ( MethodIndex > 0 )
2228     Обновляет FormatLogLine операцией += с TEXT(", ")
2230   Обновляет FormatLogLine операцией += с CompressionMethod.ToString()
2232 Вызывает UE_LOGF(LogPakFile, Display, "%ls", *FormatLogLine)
2235 Если (!CmdLineParameters.ProjectStoreFilename.IsEmpty())
2237   Объявляет — TUniquePtr<FCookedPackageStore> NewPackageStore = MakeUnique<FCookedPackageStore>(FPaths::GetPath(CmdLineParameters.ProjectStoreFilename));
2238   Объявляет — FIoStatus Status = NewPackageStore->LoadProjectStore(*CmdLineParameters.ProjectStoreFilename);
2239   Если (Status.IsOk())
2241     Записывает в PackageStore значение MoveTemp(NewPackageStore)
2243   Иначе
2245     Вызывает UE_LOGF(LogPakFile, Fatal, "Failed loading project store '%ls'", *CmdLineParameters.ProjectStoreFilename)
2252 Объявляет — bool bDoUseOodleDespiteNoPluginCompression = false;
2253 Вызывает GConfig->GetBool(TEXT("Pak"), TEXT("bDoUseOodleDespiteNoPluginCompression"), bDoUseOodleDespiteNoPluginCompression, GEngineIni)
2255 Если ( bDoUseOodleDespiteNoPluginCompression && CompressionFormatsAndNone[0] == NAME_Oodle )
2259   Вызывает UE_LOGF(LogPakFile, Display, "Oodle enabled on 'NoPluginCompression' files")
2261 Иначе
2263   Объявляет — TArray<FString> ExtensionsToNotUsePluginCompression;
2264   Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("ExtensionsToNotUsePluginCompression"), ExtensionsToNotUsePluginCompression, GEngineIni)
2265   Перебор — for (const FString& Ext : ExtensionsToNotUsePluginCompression)
2267     Вызывает NoPluginCompressionExtensions.Add(Ext)
2270   Объявляет — TArray<FString> FileNamesToNotUsePluginCompression;
2271   Вызывает GConfig->GetArray(TEXT("Pak"), TEXT("FileNamesToNotUsePluginCompression"), FileNamesToNotUsePluginCompression, GEngineIni)
2272   Перебор — for (const FString& FileName : FileNamesToNotUsePluginCompression)
2274     Вызывает NoPluginCompressionFileNames.Add(FileName)
2278 Записывает в CompressionThread значение Async(EAsyncExecution::Thread, [this]() { CompressionThreadFunc(); })
2283 Записывает в WriterThread значение Async(EAsyncExecution::Thread, [this]() { WriterThreadFunc(); })
2290 Возвращает true
```

<a id="sym-960340"></a>

## FPakWriterContext::Initialize::__anone0a6ee140202

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2279 · function

```
FPakWriterContext::Initialize::__anone0a6ee140202()
```

Лямбда AST · строки 2279–2281

```
2278 Захват лямбды — [this]
2280 Вызывает CompressionThreadFunc()
```

<a id="sym-960341"></a>

## FPakWriterContext::Initialize::__anone0a6ee140302

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2284 · function

```
FPakWriterContext::Initialize::__anone0a6ee140302()
```

Лямбда AST · строки 2284–2286

```
2283 Захват лямбды — [this]
2285 Вызывает WriterThreadFunc()
```

<a id="sym-960342"></a>

## FPakWriterContext::AddPakFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2293 · function

```
bool FPakWriterContext::AddPakFile(const TCHAR * Filename,const TArray<FPakInputPair> & FilesToAdd,const FKeyChain & InKeyChain)
```

AST · строки 2293–2404

```
2295 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddPakFile)
2296 Вызывает check(!bFlushed)
2298 Объявляет — TUniquePtr<FOutputPakFile> OutputPakFile = MakeUnique<FOutputPakFile>();
2300 Записывает в OutputPakFile->Filename значение Filename
2301 Записывает в OutputPakFile->KeyChain значение InKeyChain
2304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateFileHandle)
2305 Вызывает OutputPakFile->PakFileHandle.Reset(CreatePakWriter(Filename, InKeyChain, CmdLineParameters.bSign))
2307 Если (!OutputPakFile->PakFileHandle)
2309   Вызывает UE_LOGF(LogPakFile, Error, "Unable to create pak file \"%ls\".", Filename)
2310   Возвращает false
2313 Если (CmdLineParameters.bFileRegions)
2315   Объявляет — FString RegionsFilename = FString(Filename) + FFileRegion::RegionsFileExtension;
2317   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateRegionsFileHandle)
2318   Вызывает OutputPakFile->PakFileRegionsHandle.Reset(IFileManager::Get().CreateFileWriter(*RegionsFilename))
2320   Если (!OutputPakFile->PakFileRegionsHandle)
2322     Вызывает UE_LOGF(LogPakFile, Error, "Unable to create pak regions file \"%ls\".", *RegionsFilename)
2323     Возвращает false
2327 Если (InKeyChain.GetPrincipalEncryptionKey())
2329   Вызывает UE_LOGF(LogPakFile, Display, "Using encryption key '%ls' [%ls]", *InKeyChain.GetPrincipalEncryptionKey()->Name, *InKeyChain.GetPrincipalEncryptionKey()->Guid.ToString())
2332 Записывает в OutputPakFile->Info.bEncryptedIndex значение (InKeyChain.GetPrincipalEncryptionKey() && CmdLineParameters.EncryptIndex)
2333 Записывает в OutputPakFile->Info.EncryptionKeyGuid значение InKeyChain.GetPrincipalEncryptionKey() ? InKeyChain.GetPrincipalEncryptionKey()->Guid : FGuid()
2335 Если (CmdLineParameters.bPatchCompatibilityMode421)
2338   Вызывает OutputPakFile->Info.GetCompressionMethodIndex(NAME_None)
2339   Вызывает OutputPakFile->Info.GetCompressionMethodIndex(NAME_Zlib)
2340   Вызывает OutputPakFile->Info.GetCompressionMethodIndex(NAME_Gzip)
2341   Вызывает OutputPakFile->Info.GetCompressionMethodIndex(TEXT("Bogus"))
2342   Вызывает OutputPakFile->Info.GetCompressionMethodIndex(TEXT("Oodle"))
2345 Вызывает OutputPakFile->Compressor_Stat_Count.SetNumZeroed(CompressionFormatsAndNone.Num())
2346 Вызывает OutputPakFile->Compressor_Stat_RawBytes.SetNumZeroed(CompressionFormatsAndNone.Num())
2347 Вызывает OutputPakFile->Compressor_Stat_CompBytes.SetNumZeroed(CompressionFormatsAndNone.Num())
2349 Записывает в OutputPakFile->MountPoint значение GetCommonRootPath(FilesToAdd)
2351 Вызывает OutputPakFile->Entries.SetNum(FilesToAdd.Num())
2352 Цикл — for (int32 FileIndex = 0; FileIndex < FilesToAdd.Num(); FileIndex++)
2354   Объявляет — FOutputPakFileEntry& OutputEntry = OutputPakFile->Entries[FileIndex];
2355   Записывает в OutputEntry.PakFile значение OutputPakFile.Get()
2356   Записывает в OutputEntry.InputPair значение FilesToAdd[FileIndex]
2358   Записывает в OutputEntry.bIsMappedBulk значение FilesToAdd[FileIndex].Source.EndsWith(TEXT(".m.ubulk"))
2359   Записывает в OutputEntry.bIsLastFileInPak значение FileIndex + 1 == FilesToAdd.Num()
2360   Если (FileIndex > 0)
2362     Если (FPaths::GetBaseFilename(FilesToAdd[FileIndex - 1].Dest, false) == FPaths::GetBaseFilename(FilesToAdd[FileIndex].Dest, false) && FPaths::GetExtension(FilesToAdd[FileIndex - 1].Dest, true) == TEXT(".uasset") && FPaths::GetExtension(FilesToAdd[FileIndex].Dest, true) == TEXT(".uexp"))
2366       Записывает в OutputEntry.bIsUAssetUExpPairUExp значение true
2369   Если (!OutputEntry.bIsUAssetUExpPairUExp && FileIndex + 1 < FilesToAdd.Num())
2371     Если (FPaths::GetBaseFilename(FilesToAdd[FileIndex].Dest, false) == FPaths::GetBaseFilename(FilesToAdd[FileIndex + 1].Dest, false) && FPaths::GetExtension(FilesToAdd[FileIndex].Dest, true) == TEXT(".uasset") && FPaths::GetExtension(FilesToAdd[FileIndex + 1].Dest, true) == TEXT(".uexp"))
2375       Записывает в OutputEntry.bIsUAssetUExpPairUAsset значение true
2376       Записывает в OutputEntry.UExpFileInPair значение &OutputPakFile->Entries[FileIndex + 1]
2379   Записывает в OutputEntry.BeginCompressionBarrier значение FGraphEvent::CreateGraphEvent()
2380   Записывает в OutputEntry.BeginCompressionTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, &OutputEntry]() { BeginCompress(&OutputEntry); }, TStatId(), OutputEntry.BeginCompressionBarrier, ENamedThreads::AnyHiPriThreadHiPriTask)
2384   Записывает в OutputEntry.EndCompressionBarrier значение FGraphEvent::CreateGraphEvent()
2385   Записывает в OutputEntry.EndCompressionTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, &OutputEntry]() { EndCompress(&OutputEntry); }, TStatId(), OutputEntry.EndCompressionBarrier, ENamedThreads::AnyHiPriThreadHiPriTask)
2389   Вызывает CompressionQueue.Enqueue(&OutputEntry)
2390   Вызывает WriteQueue.Enqueue(&OutputEntry)
2393 Вызывает CompressionQueueEntryAddedEvent->Trigger()
2394 Вызывает WriteQueueEntryAddedEvent->Trigger()
2396 Обновляет TotalEntriesCount операцией += с OutputPakFile->Entries.Num()
2397 Если (OutputPakFile->Entries.IsEmpty())
2399   Вызывает OutputPakFile->AllEntriesRetiredEvent->Trigger()
2401 Вызывает OutputPakFiles.Add(MoveTemp(OutputPakFile))
2403 Возвращает true
```

<a id="sym-960343"></a>

## FPakWriterContext::AddPakFile::__anone0a6ee140402

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2381 · function

```
FPakWriterContext::AddPakFile::__anone0a6ee140402()
```

Лямбда AST · строки 2381–2383

```
2380 Захват лямбды — [this, &OutputEntry]
2382 Вызывает BeginCompress(&OutputEntry)
```

<a id="sym-960344"></a>

## FPakWriterContext::AddPakFile::__anone0a6ee140502

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2386 · function

```
FPakWriterContext::AddPakFile::__anone0a6ee140502()
```

Лямбда AST · строки 2386–2388

```
2385 Захват лямбды — [this, &OutputEntry]
2387 Вызывает EndCompress(&OutputEntry)
```

<a id="sym-960345"></a>

## FPakWriterContext::BeginCompress

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2406 · function

```
void FPakWriterContext::BeginCompress(FOutputPakFileEntry * Entry)
```

AST · строки 2406–2453

```
2408 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BeginCompress)
2410 Если (!Entry->AccessCompressedBuffer().ReadSource(Entry->InputPair, PackageStore.Get()))
2413   Записывает в Entry->bSomeCompressionSucceeded значение true
2414   Вызывает Entry->EndCompressionBarrier->DispatchSubsequents()
2415   Завершает вызов без значения
2420 Если (Entry->AccessCompressedBuffer().GetFileSize() < 1024 || !Entry->InputPair.bNeedsCompression)
2422   Вызывает Entry->AccessCompressedBuffer().SetSourceAsWorkingBuffer()
2424   Записывает в Entry->bSomeCompressionSucceeded значение true
2425   Вызывает Entry->EndCompressionBarrier->DispatchSubsequents()
2427   Завершает вызов без значения
2434 Объявляет — const int32 MethodIndex = 0;
2436 Записывает в Entry->CompressionMethod значение CmdLineParameters.CompressionFormats[MethodIndex]
2441 Если (NoPluginCompressionExtensions.Find(FPaths::GetExtension(Entry->InputPair.Source)) != nullptr || NoPluginCompressionFileNames.Find(FPaths::GetCleanFilename(Entry->InputPair.Source)) != nullptr)
2444   Записывает в Entry->CompressionMethod значение NAME_Zlib
2448 Записывает в Entry->MemoryCompressor значение Entry->AccessCompressedBuffer().BeginCompressFileToWorkingBuffer(Entry->InputPair, Entry->CompressionMethod, CmdLineParameters.CompressionBlockSize, Entry->EndCompressionBarrier)
2449 Если (Entry->MemoryCompressor != nullptr)
2451   Вызывает Entry->MemoryCompressor->StartWork()
```

<a id="sym-960346"></a>

## FPakWriterContext::EndCompress

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2455 · function

```
void FPakWriterContext::EndCompress(FOutputPakFileEntry * Entry)
```

AST · строки 2455–2520

```
2457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EndCompress)
2459 Объявляет — const int32 MethodIndex = 0;
2461 Если (Entry->MemoryCompressor && Entry->AccessCompressedBuffer().EndCompressFileToWorkingBuffer(Entry->InputPair, Entry->CompressionMethod, CmdLineParameters.CompressionBlockSize, *Entry->MemoryCompressor.Get()))
2465   Объявляет — bool bNotEnoughCompression = Entry->GetCompressedBuffer().TotalCompressedSize >= Entry->OriginalFileSize;
2467   Если (Entry->CompressionMethod == NAME_Zlib)
2472     Записывает в bNotEnoughCompression значение (Entry->OriginalFileSize - Entry->GetCompressedBuffer().TotalCompressedSize) < 1024
2473     Если (!bNotEnoughCompression)
2478       Объявляет — float PercentLess = ((float)Entry->GetCompressedBuffer().TotalCompressedSize / ((float)Entry->OriginalFileSize / 100.f));
2479       Записывает в bNotEnoughCompression значение (PercentLess > 90.f) && ((Entry->OriginalFileSize - Entry->GetCompressedBuffer().TotalCompressedSize) < 65536)
2483   Объявляет — const bool bIsLastCompressionFormat = MethodIndex == CmdLineParameters.CompressionFormats.Num() - 1;
2484   Если (bNotEnoughCompression && (!CmdLineParameters.bForceCompress || !bIsLastCompressionFormat))
2488   Иначе
2490     Вызывает Entry->Entry.Info.CompressionBlocks.AddUninitialized(Entry->GetCompressedBuffer().CompressedBlocks.Num())
2491     Записывает в Entry->RealFileSize значение Entry->GetCompressedBuffer().TotalCompressedSize + Entry->Entry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest)
2492     Вызывает Entry->Entry.Info.CompressionBlocks.Reset()
2495     Записывает в Entry->bSomeCompressionSucceeded значение true
2497     Если (bNotEnoughCompression)
2502       Операция — TotalFilesWithPoorForcedCompression++
2503       Обновляет TotalExtraMemoryForPoorForcedCompression операцией += с FMath::Max(Entry->GetCompressedBuffer().TotalCompressedSize - Entry->OriginalFileSize, (int64)0)
2508 Вызывает Entry->MemoryCompressor.Reset()
2511 Если (Entry->bSomeCompressionSucceeded)
2513   Вызывает Entry->AccessCompressedBuffer().ResetSource()
2515 Иначе
2517   Записывает в Entry->CompressionMethod значение NAME_None
2518   Вызывает Entry->AccessCompressedBuffer().SetSourceAsWorkingBuffer()
```

<a id="sym-960347"></a>

## FPakWriterContext::Retire

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2522 · function

```
void FPakWriterContext::Retire(FOutputPakFileEntry * Entry)
```

AST · строки 2522–2534

```
2524 Операция — ++RetiredEntriesCount
2525 Вызывает Entry->AccessCompressedBuffer().Empty()
2527 Обновляет ScheduledFileSize операцией -= с Entry->OriginalFileSize
2528 Вызывает EntryRetiredEvent->Trigger()
2529 Операция — ++Entry->PakFile->RetiredEntriesCount
2530 Если (Entry->PakFile->RetiredEntriesCount == Entry->PakFile->Entries.Num())
2532   Вызывает Entry->PakFile->AllEntriesRetiredEvent->Trigger()
```

<a id="sym-960348"></a>

## FPakWriterContext::CompressionThreadFunc

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2536 · function

```
void FPakWriterContext::CompressionThreadFunc()
```

AST · строки 2536–2579

```
2538 Объявляет — const int64 MaxScheduledFileSize = 2ll << 30;
2539 Цикл — for (;;)
2541   Объявляет — TOptional<FOutputPakFileEntry*> FromQueue = CompressionQueue.Dequeue();
2542   Если (FromQueue.IsSet())
2544     Объявляет — FOutputPakFileEntry* Entry = FromQueue.GetValue();
2545     Если (!Entry->OriginalFileSize)
2547       Записывает в Entry->OriginalFileSize значение IFileManager::Get().FileSize(*Entry->InputPair.Source)
2549     Записывает в Entry->RealFileSize значение Entry->OriginalFileSize + Entry->Entry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest)
2550     Если (Entry->UExpFileInPair)
2553       Записывает в Entry->UExpFileInPair->OriginalFileSize значение IFileManager::Get().FileSize(*Entry->UExpFileInPair->InputPair.Source)
2556     Объявляет — int64 LocalScheduledFileSize = ScheduledFileSize;
2557     Если (LocalScheduledFileSize + Entry->OriginalFileSize > MaxScheduledFileSize)
2559       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForMemory)
2560       Цикл с условием — while (LocalScheduledFileSize > 0 && LocalScheduledFileSize + Entry->OriginalFileSize > MaxScheduledFileSize)
2562         Вызывает EntryRetiredEvent->Wait()
2563         Записывает в LocalScheduledFileSize значение ScheduledFileSize
2566     Обновляет ScheduledFileSize операцией += с Entry->OriginalFileSize
2567     Вызывает Entry->BeginCompressionBarrier->DispatchSubsequents()
2569   Иначе
2571     Если (bFlushed)
2573       Завершает вызов без значения
2575     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForWork)
2576     Вызывает CompressionQueueEntryAddedEvent->Wait()
```

<a id="sym-960349"></a>

## FPakWriterContext::WriterThreadFunc

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2581 · function

```
void FPakWriterContext::WriterThreadFunc()
```

AST с фрагментами · строки 2581–2821

```
2583 Объявляет — const int64 RequiredPatchPadding = CmdLineParameters.PatchFilePadAlign;
2585 Цикл — for (;;)
2587   Объявляет — TOptional<FOutputPakFileEntry*> FromQueue = WriteQueue.Dequeue();
2588   Если (!FromQueue.IsSet())
2590     Если (bFlushed)
2592       Завершает вызов без значения
2594     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingForWork)
2595     Вызывает WriteQueueEntryAddedEvent->Wait()
2596     Переходит к следующей итерации — continue;
2599   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFile)
2601   Объявляет — FOutputPakFileEntry* OutputEntry = FromQueue.GetValue();
2602   Объявляет — bool bDeleted = OutputEntry->InputPair.bIsDeleteRecord;
2605   Объявляет — FArchive* PakFileHandle = OutputEntry->PakFile->PakFileHandle.Get();
2606   Объявляет — int64 NewEntryOffset = PakFileHandle->Tell();
2607   Объявляет — FPakEntryPair& NewEntry = OutputEntry->Entry;
2609   Если (!OutputEntry->EndCompressionTask->IsComplete())
2611     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForCompression)
2612     Вызывает OutputEntry->EndCompressionTask->Wait()
2615   Объявляет — const FName& CompressionMethod = OutputEntry->CompressionMethod;
2616   Объявляет — const FCompressedFileBuffer& CompressedFileBuffer = OutputEntry->GetCompressedBuffer();
2618   Если (!bDeleted)
2620     Объявляет — const int64& RealFileSize = OutputEntry->RealFileSize;
2621     Объявляет — const int64& OriginalFileSize = OutputEntry->OriginalFileSize;
2622     Объявляет — const int32 CompressionBlockSize = CmdLineParameters.CompressionBlockSize;
2623     Записывает в NewEntry.Info.CompressionMethodIndex значение OutputEntry->PakFile->Info.GetCompressionMethodIndex(CompressionMethod)
2626     Если (!OutputEntry->bIsUAssetUExpPairUExp && // don't split uexp / uasset pairs CmdLineParameters.FileSystemBlockSize > 0 && OriginalFileSize != INDEX_NONE && (CmdLineParameters.bAlignFilesLargerThanBlock || RealFileSize <= CmdLineParameters.FileSystemBlockSize) && (NewEntryOffset / CmdLineParameters.FileSystemBlockSize) != ((NewEntryOffset + RealFileSize - 1) / CmdLineParameters.FileSystemBlockSize))
2632       Объявляет — int64 OldOffset = NewEntryOffset;
2633       Записывает в NewEntryOffset значение AlignArbitrary(NewEntryOffset, CmdLineParameters.FileSystemBlockSize)
2634       Объявляет — int64 PaddingRequired = NewEntryOffset - OldOffset;
2636       Вызывает check(PaddingRequired >= 0)
2637       Вызывает check(PaddingRequired < RealFileSize)
2638       Если (PaddingRequired > 0)
2640         Вызывает UE_LOGF(LogPakFile, Verbose, "%14llu - %14llu : %14llu padding.", PakFileHandle->Tell(), PakFileHandle->Tell() + PaddingRequired, PaddingRequired)
2641         Цикл с условием — while (PaddingRequired > 0)
2643           Объявляет — int64 AmountToWrite = FMath::Min(PaddingRequired, PaddingBuffer.Num());
2644           Вызывает PakFileHandle->Serialize(PaddingBuffer.GetData(), AmountToWrite)
2645           Обновляет PaddingRequired операцией -= с AmountToWrite
2648         Вызывает check(PakFileHandle->Tell() == NewEntryOffset)
2653     Если (OutputEntry->bIsMappedBulk && CmdLineParameters.AlignForMemoryMapping > 0 && OriginalFileSize != INDEX_NONE && !bDeleted)
2655       Если (!IsAligned(NewEntryOffset + NewEntry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest), CmdLineParameters.AlignForMemoryMapping))
2657         Объявляет — int64 OldOffset = NewEntryOffset;
2658         Записывает в NewEntryOffset значение AlignArbitrary(NewEntryOffset + NewEntry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest), CmdLineParameters.AlignForMemoryMapping) - NewEntry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest)
2659         Объявляет — int64 PaddingRequired = NewEntryOffset - OldOffset;
2661         Вызывает check(PaddingRequired > 0)
2662         Вызывает check(PaddingBuffer.Num() >= PaddingRequired)
2665         Вызывает UE_LOGF(LogPakFile, Verbose, "%14llu - %14llu : %14llu bulk padding.", PakFileHandle->Tell(), PakFileHandle->Tell() + PaddingRequired, PaddingRequired)
2666         Вызывает PakFileHandle->Serialize(PaddingBuffer.GetData(), PaddingRequired)
2667         Вызывает check(PakFileHandle->Tell() == NewEntryOffset)
2673   Объявляет — TArray<FFileRegion> CurrentFileRegions;
2675   Объявляет — int64 SizeToWrite = 0;
2676   Объявляет — uint8* DataToWrite = nullptr;
2677   Если (bDeleted)
2679     Вызывает PrepareDeleteRecordForPak(OutputEntry->PakFile->MountPoint, OutputEntry->InputPair, NewEntry)
2680     Записывает в OutputEntry->bCopiedToPak значение false
2683     Вызывает OutputEntry->PakFile->Index.Add(NewEntry)
2685   Иначе
2685     Если (OutputEntry->InputPair.bNeedsCompression && CompressionMethod != NAME_None)
2687       Записывает в OutputEntry->bCopiedToPak значение PrepareCopyCompressedFileToPak(OutputEntry->PakFile->MountPoint, OutputEntry->PakFile->Info, OutputEntry->InputPair, CompressedFileBuffer, NewEntry, DataToWrite, SizeToWrite, OutputEntry->PakFile->KeyChain)
2689     Иначе
2691       Записывает в OutputEntry->bCopiedToPak значение PrepareCopyFileToPak(OutputEntry->PakFile->MountPoint, OutputEntry->InputPair, CompressedFileBuffer, NewEntry, DataToWrite, SizeToWrite, OutputEntry->PakFile->KeyChain, CmdLineParameters.bFileRegions ? &CurrentFileRegions : nullptr)
2694   Объявляет — int64 TotalSizeToWrite = SizeToWrite + NewEntry.Info.GetSerializedSize(FPakInfo::PakFile_Version_Latest);
2695   Если (OutputEntry->bCopiedToPak)
2697     Если (RequiredPatchPadding > 0 && !(OutputEntry->bIsMappedBulk && CmdLineParameters.AlignForMemoryMapping > 0) // don't wreck the bulk padding with patch padding )
2703       Объявляет — bool bCrossesBoundary = (NewEntryOffset / RequiredPatchPadding) != ((NewEntryOffset + TotalSizeToWrite - 1) / RequiredPatchPadding);
2704       Объявляет — bool bPatchPadded = false;
2705       Если (!OutputEntry->bIsUAssetUExpPairUExp)
2707         Объявляет — bool bPairProbablyCrossesBoundary = false;
2708         Если (OutputEntry->bIsUAssetUExpPairUAsset)
2710           Объявляет — int64 UExpFileSize = OutputEntry->UExpFileInPair->OriginalFileSize / 2;
2711           Записывает в bPairProbablyCrossesBoundary значение (NewEntryOffset / RequiredPatchPadding) != ((NewEntryOffset + TotalSizeToWrite + UExpFileSize - 1) / RequiredPatchPadding)
2713         Если (TotalSizeToWrite >= RequiredPatchPadding || // if it exactly the padding size and by luck does not cross a boundary, we still consider it "over" because it can't be packed with anything else bCrossesBoundary || bPairProbablyCrossesBoundary)
2716           Записывает в NewEntryOffset значение AlignArbitrary(NewEntryOffset, RequiredPatchPadding)
2717           Объявляет — int64 CurrentLoc = PakFileHandle->Tell();
2718           Объявляет — int64 PaddingSize = NewEntryOffset - CurrentLoc;
2719           Вызывает check(PaddingSize >= 0)
2720           Если (PaddingSize)
2722             Вызывает UE_LOGF(LogPakFile, Verbose, "%14llu - %14llu : %14llu patch padding.", PakFileHandle->Tell(), PakFileHandle->Tell() + PaddingSize, PaddingSize)
2723             Вызывает check(PaddingSize <= PaddingBuffer.Num())
2727             Вызывает PakFileHandle->Serialize(PaddingBuffer.GetData(), PaddingSize)
2729           Вызывает check(PakFileHandle->Tell() == NewEntryOffset)
2730           Записывает в bPatchPadded значение true
2737       Если (bPatchPadded || OutputEntry->bIsLastFileInPak)
2740         Объявляет — const uint64 ContiguousGroupedFilePatchWarningThreshhold = 50 * 1024 * 1024;
2741         Если (OutputEntry->PakFile->ContiguousTotalSizeSmallerThanBlockSize > ContiguousGroupedFilePatchWarningThreshhold)
2743           Вызывает UE_LOG(LogPakFile, Display, TEXT("%" UINT64_FMT " small files (%" INT64_FMT ") totaling %" UINT64_FMT " contiguous bytes found before first 'large' file.  Changes to any of these files could cause the whole group to be 'dirty' in a per-file binary diff based patching system."), OutputEntry->PakFile->ContiguousFilesSmallerThanBlockSize, RequiredPatchPadding, OutputEntry->PakFile->ContiguousTotalSizeSmallerThanBlockSize)
2745         Записывает в OutputEntry->PakFile->ContiguousTotalSizeSmallerThanBlockSize значение 0
2746         Записывает в OutputEntry->PakFile->ContiguousFilesSmallerThanBlockSize значение 0
2748       Иначе
2750         Обновляет OutputEntry->PakFile->ContiguousTotalSizeSmallerThanBlockSize операцией += с TotalSizeToWrite
2751         Операция — OutputEntry->PakFile->ContiguousFilesSmallerThanBlockSize++
2754     Если (OutputEntry->InputPair.bNeedsCompression && CompressionMethod != NAME_None)
2756       Вызывает FinalizeCopyCompressedFileToPak(OutputEntry->PakFile->Info, CompressedFileBuffer, NewEntry)
2764     Объявляет — int32 CompressionMethodIndex;
2765     Если (CompressionFormatsAndNone.Find(CompressionMethod, CompressionMethodIndex))
2767       Обновляет OutputEntry->PakFile->Compressor_Stat_Count[CompressionMethodIndex] операцией += с 1
2768       Обновляет OutputEntry->PakFile->Compressor_Stat_RawBytes[CompressionMethodIndex] операцией += с NewEntry.Info.UncompressedSize
2769       Обновляет OutputEntry->PakFile->Compressor_Stat_CompBytes[CompressionMethodIndex] операцией += с NewEntry.Info.Size
2775     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WriteToFile)
2776     Объявляет — int64 Offset = PakFileHandle->Tell();
2777     Вызывает NewEntry.Info.Serialize(*PakFileHandle, FPakInfo::PakFile_Version_Latest)
2778     Объявляет — int64 PayloadOffset = PakFileHandle->Tell();
2779     Вызывает PakFileHandle->Serialize(DataToWrite, SizeToWrite)
2780     Объявляет — int64 EndOffset = PakFileHandle->Tell();
2782     Если (CmdLineParameters.bFileRegions)
2784       Вызывает FFileRegion::AccumulateFileRegions(OutputEntry->PakFile->AllFileRegions, Offset, PayloadOffset, EndOffset, CurrentFileRegions)
2787     Вызывает UE_LOGF(LogPakFile, Verbose, "%14llu [header] - %14llu - %14llu : %14llu header+file %ls.", Offset, PayloadOffset, EndOffset, EndOffset - Offset, *NewEntry.Filename)
2791     Записывает в NewEntry.Info.Offset значение NewEntryOffset
2792     Вызывает OutputEntry->PakFile->Index.Add(NewEntry)
2793     Объявляет — const TCHAR* EncryptedString = TEXT("");
2795     Если (OutputEntry->InputPair.bNeedEncryption)
2797       Операция — OutputEntry->PakFile->TotalRequestedEncryptedFiles++
2799       Если (OutputEntry->PakFile->KeyChain.GetPrincipalEncryptionKey())
2801         Операция — OutputEntry->PakFile->TotalEncryptedFiles++
2802         Обновляет OutputEntry->PakFile->TotalEncryptedDataSize операцией += с SizeToWrite
2803         Записывает в EncryptedString значение TEXT("encrypted ")
2807     Если (OutputEntry->InputPair.bNeedsCompression && CompressionMethod != NAME_None)
2809       Обновляет OutputEntry->PakFile->TotalCompressedSize операцией += с NewEntry.Info.Size
2810       Обновляет OutputEntry->PakFile->TotalUncompressedSize операцией += с NewEntry.Info.UncompressedSize
2813     Если (OutputEntry->InputPair.bNeedRehydration)
2815       Обновляет OutputEntry->PakFile->RehydratedCount операцией += с OutputEntry->AccessCompressedBuffer().RehydrationCount
2816       Обновляет OutputEntry->PakFile->RehydratedBytes операцией += с OutputEntry->AccessCompressedBuffer().RehydrationBytes
2819   Вызывает Retire(OutputEntry)
```

<a id="sym-960350"></a>

## FPakWriterContext::Flush

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 2823 · function

```
bool FPakWriterContext::Flush()
```

AST с фрагментами · строки 2823–3082

```
2825 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Flush)
2826 Вызывает check(!bFlushed)
2827 Записывает в bFlushed значение true
2829 Вызывает CompressionQueueEntryAddedEvent->Trigger()
2830 Вызывает WriteQueueEntryAddedEvent->Trigger()
2832 Объявляет — const int64 RequiredPatchPadding = CmdLineParameters.PatchFilePadAlign;
2834 Перебор — for (TUniquePtr<FOutputPakFile>& OutputPakFile : OutputPakFiles)
2837   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForWritesToComplete)
2838   Цикл — for (;;)
2840     Объявляет — bool bCompleted = OutputPakFile->AllEntriesRetiredEvent->Wait(2000);
2841     Если (bCompleted)
2843       Выходит из ближайшего цикла или switch — break;
2845     Вызывает UE_LOGF(LogPakFile, Display, "Writing entries (%llu/%llu)...", RetiredEntriesCount.Load(), TotalEntriesCount)
2849   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FinalizePakFile)
2851   Объявляет — bool bPakFileIsEmpty = OutputPakFile->Index.Num() == 0;
2853   Если (bPakFileIsEmpty)
2855     Вызывает UE_LOGF(LogPakFile, Display, "Created empty pak file: %ls", *OutputPakFile->Filename)
2857   Иначе
2859     Вызывает UE_LOGF(LogPakFile, Display, "Created pak file: %ls", *OutputPakFile->Filename)
2862   Перебор — for (FOutputPakFileEntry& OutputEntry : OutputPakFile->Entries)
2864     Если (!OutputEntry.bSomeCompressionSucceeded)
2866       Вызывает UE_LOGF(LogPakFile, Verbose, "File \"%ls\" did not get small enough from compression, or compression failed.", *OutputEntry.InputPair.Source)
2868     Если (OutputEntry.bCopiedToPak)
2870       Объявляет — const TCHAR* EncryptedString = TEXT("");
2872       Если (OutputEntry.InputPair.bNeedEncryption)
2874         Если (OutputEntry.PakFile->KeyChain.GetPrincipalEncryptionKey())
2876           Записывает в EncryptedString значение TEXT("encrypted ")
2880       Если (OutputEntry.InputPair.bNeedsCompression && OutputEntry.CompressionMethod != NAME_None)
2882         Объявляет — float PercentLess = ((float)OutputEntry.Entry.Info.Size / ((float)OutputEntry.Entry.Info.UncompressedSize / 100.f));
2883         Если (OutputEntry.InputPair.SuggestedOrder < MAX_uint64)
2885           Вызывает UE_LOGF(LogPakFile, Verbose, "Added compressed %lsfile \"%ls\", %.2f%% of original size. Compressed with %ls, Size %lld bytes, Original Size %lld bytes (order %llu).", EncryptedString, *OutputEntry.Entry.Filename, PercentLess, *OutputEntry.CompressionMethod.ToString(), OutputEntry.Entry.Info.Size, OutputEntry.Entry.Info.UncompressedSize, OutputEntry.InputPair.SuggestedOrder)
2887         Иначе
2889           Вызывает UE_LOGF(LogPakFile, Verbose, "Added compressed %lsfile \"%ls\", %.2f%% of original size. Compressed with %ls, Size %lld bytes, Original Size %lld bytes (no order given).", EncryptedString, *OutputEntry.Entry.Filename, PercentLess, *OutputEntry.CompressionMethod.ToString(), OutputEntry.Entry.Info.Size, OutputEntry.Entry.Info.UncompressedSize)
2892       Иначе
2894         Если (OutputEntry.InputPair.SuggestedOrder < MAX_uint64)
2896           Вызывает UE_LOGF(LogPakFile, Verbose, "Added %lsfile \"%ls\", %lld bytes (order %llu).", EncryptedString, *OutputEntry.Entry.Filename, OutputEntry.Entry.Info.Size, OutputEntry.InputPair.SuggestedOrder)
2898         Иначе
2900           Вызывает UE_LOGF(LogPakFile, Verbose, "Added %lsfile \"%ls\", %lld bytes (no order given).", EncryptedString, *OutputEntry.Entry.Filename, OutputEntry.Entry.Info.Size)
2904     Иначе
2906       Если (OutputEntry.InputPair.bIsDeleteRecord)
2908         Вызывает UE_LOGF(LogPakFile, Verbose, "Created delete record for file \"%ls\".", *OutputEntry.InputPair.Source)
2910       Иначе
2912         Вызывает UE_LOGF(LogPakFile, Warning, "Missing file \"%ls\" will not be added to PAK file.", *OutputEntry.InputPair.Source)
2917   Если (RequiredPatchPadding > 0)
2919     Перебор — for (const FPakEntryPair& Pair : OutputPakFile->Index)
2921       Объявляет — const FString& EntryFilename = Pair.Filename;
2922       Объявляет — const FPakEntry& PakEntry = Pair.Info;
2923       Объявляет — int64 EntrySize = PakEntry.GetSerializedSize(FPakInfo::PakFile_Version_Latest);
2924       Объявляет — int64 TotalSizeToWrite = PakEntry.Size + EntrySize;
2925       Если (TotalSizeToWrite >= RequiredPatchPadding)
2927         Объявляет — int64 RealStart = PakEntry.Offset;
2928         Если ((RealStart % RequiredPatchPadding) != 0 && !EntryFilename.EndsWith(TEXT("uexp")) && // these are export sections of larger files and may be packed with uasset/umap and so we don't need a warning here !(EntryFilename.EndsWith(TEXT(".m.ubulk")) && CmdLineParameters.AlignForMemoryMapping > 0))
2932           Вызывает UE_LOG(LogPakFile, Warning, TEXT("File at offset %" INT64_FMT " of size %" INT64_FMT " not aligned to patch size %" INT64_FMT), RealStart, PakEntry.Size, RequiredPatchPadding)
2939   Объявляет — FPakFooterInfo Footer(*OutputPakFile->Filename, OutputPakFile->MountPoint, OutputPakFile->Info, OutputPakFile->Index);
2940   Вызывает Footer.SetEncryptionInfo(OutputPakFile->KeyChain, &OutputPakFile->TotalEncryptedDataSize)
2941   Вызывает Footer.SetFileRegionInfo(CmdLineParameters.bFileRegions, OutputPakFile->AllFileRegions)
2942   Вызывает WritePakFooter(*OutputPakFile->PakFileHandle, Footer)
2944   Если (CmdLineParameters.bSign)
2946     Объявляет — TArray<uint8> SignatureData;
2947     Вызывает SignatureData.Append(OutputPakFile->Info.IndexHash.Hash, UE_ARRAY_COUNT(FSHAHash::Hash))
2948     Вызывает ((FSignedArchiveWriter*)OutputPakFile->PakFileHandle.Get())->SetSignatureData(SignatureData)
2951   Объявляет — uint64 TotalPakFileSize = OutputPakFile->PakFileHandle->TotalSize();
2952   Вызывает OutputPakFile->PakFileHandle->Close()
2953   Вызывает OutputPakFile->PakFileHandle.Reset()
2955   Если (CmdLineParameters.bFileRegions)
2957     Вызывает FFileRegion::SerializeFileRegions(*OutputPakFile->PakFileRegionsHandle.Get(), OutputPakFile->AllFileRegions)
2958     Вызывает OutputPakFile->PakFileRegionsHandle->Close()
2959     Вызывает OutputPakFile->PakFileRegionsHandle.Reset()
2962   Если (bPakFileIsEmpty == false)
2965     Цикл — for (int32 MethodIndex = 0; MethodIndex < CompressionFormatsAndNone.Num(); MethodIndex++)
2967       Если (OutputPakFile->Compressor_Stat_Count[MethodIndex])
2969         Объявляет — FName CompressionMethod = CompressionFormatsAndNone[MethodIndex];
2970         Вызывает UE_LOGF(LogPakFile, Display, "CompressionFormat %d [%ls] : %d files, %lld -> %lld bytes", MethodIndex, *(CompressionMethod.ToString()), OutputPakFile->Compressor_Stat_Count[MethodIndex], OutputPakFile->Compressor_Stat_RawBytes[MethodIndex], OutputPakFile->Compressor_Stat_CompBytes[MethodIndex] )
2978     Вызывает UE_LOGF(LogPakFile, Display, "Added %d files, %lld bytes total", OutputPakFile->Index.Num(), TotalPakFileSize)
2979     Вызывает UE_LOG(LogPakFile, Display, TEXT("PrimaryIndex size: %" INT64_FMT " bytes"), Footer.PrimaryIndexSize)
2980     Вызывает UE_LOG(LogPakFile, Display, TEXT("PathHashIndex size: %" INT64_FMT " bytes"), Footer.PathHashIndexSize)
2981     Вызывает UE_LOG(LogPakFile, Display, TEXT("FullDirectoryIndex size: %" INT64_FMT " bytes"), Footer.FullDirectoryIndexSize)
2982     Если (OutputPakFile->TotalUncompressedSize)
2984       Объявляет — float PercentLess = ((float)OutputPakFile->TotalCompressedSize / ((float)OutputPakFile->TotalUncompressedSize / 100.f));
2985       Вызывает UE_LOG(LogPakFile, Display, TEXT("Compression summary: %.2f%% of original size. Compressed Size %" UINT64_FMT " bytes, Original Size %" UINT64_FMT " bytes. "), PercentLess, OutputPakFile->TotalCompressedSize, OutputPakFile->TotalUncompressedSize)
2988     Если (OutputPakFile->RehydratedCount > 0)
2990       Вызывает UE_LOGF(LogPakFile, Display, "Asset Rehydration")
2992       Вызывает UE_LOG(LogPakFile, Display, TEXT("  Rehydrated: %" UINT64_FMT " payloads"), OutputPakFile->RehydratedCount)
2993       Вызывает UE_LOG(LogPakFile, Display, TEXT("  Rehydrated: %" UINT64_FMT " bytes (%.2fMB)"), OutputPakFile->RehydratedBytes, (float)OutputPakFile->RehydratedBytes / 1024.0f / 1024.0f)
2996     Если (OutputPakFile->TotalEncryptedDataSize)
2998       Вызывает UE_LOGF(LogPakFile, Display, "Encryption - ENABLED")
2999       Вызывает UE_LOG(LogPakFile, Display, TEXT("  Files: %" UINT64_FMT), OutputPakFile->TotalEncryptedFiles)
3001       Если (OutputPakFile->Info.bEncryptedIndex)
3003         Вызывает UE_LOG(LogPakFile, Display, TEXT("  Index: Encrypted (%" INT64_FMT " bytes, %.2fMB)"), OutputPakFile->Info.IndexSize, (float)OutputPakFile->Info.IndexSize / 1024.0f / 1024.0f)
3005       Иначе
3007         Вызывает UE_LOGF(LogPakFile, Display, "  Index: Unencrypted")
3011       Вызывает UE_LOG(LogPakFile, Display, TEXT("  Total: %" UINT64_FMT " bytes (%.2fMB)"), OutputPakFile->TotalEncryptedDataSize, (float)OutputPakFile->TotalEncryptedDataSize / 1024.0f / 1024.0f)
3013     Иначе
3015       Вызывает UE_LOGF(LogPakFile, Display, "Encryption - DISABLED")
3018     Если (OutputPakFile->TotalEncryptedFiles < OutputPakFile->TotalRequestedEncryptedFiles)
3020       Вызывает UE_LOG(LogPakFile, Display, TEXT("%" UINT64_FMT " files requested encryption, but no AES key was supplied! Encryption was skipped for these files"), OutputPakFile->TotalRequestedEncryptedFiles)
3022     Вызывает UE_LOGF(LogPakFile, Display, "")
3026 Вызывает WriterThread.Wait()
3027 Вызывает CompressionThread.Wait()
3028 Вызывает UE_LOGF(LogPakFile, Display, "Writer and Compression Threads exited.")
3030 Если (TotalFilesWithPoorForcedCompression > 0)
3032   Вызывает UE_LOG(LogPakFile, Display, TEXT("Num files forcibly compressed due to -forcecompress option: %" INT64_FMT ", using %" INT64_FMT "bytes extra"), (int64)TotalFilesWithPoorForcedCompression, (int64)TotalExtraMemoryForPoorForcedCompression)
3035 Ветка препроцессора — #if DETAILED_UNREALPAK_TIMING
3036   Вызывает UE_LOGF(LogPakFile, Display, "Detailed timing stats")
3037   Вызывает UE_LOGF(LogPakFile, Display, "Compression time: %lf", ((double)GCompressionTime) * FPlatformTime::GetSecondsPerCycle())
3038   Вызывает UE_LOGF(LogPakFile, Display, "DDC Hits: %d", GDDCHits)
3039   Вызывает UE_LOGF(LogPakFile, Display, "DDC Misses: %d", GDDCMisses)
3040   Вызывает UE_LOGF(LogPakFile, Display, "DDC Sync Read Time: %lf", ((double)GDDCSyncReadTime) * FPlatformTime::GetSecondsPerCycle())
3041   Вызывает UE_LOGF(LogPakFile, Display, "DDC Sync Write Time: %lf", ((double)GDDCSyncWriteTime) * FPlatformTime::GetSecondsPerCycle())
3044 Если (CmdLineParameters.CsvPath.Len() > 0)
3046   Объявляет — int64 SizeFilter = 0;
3047   Объявляет — bool bIncludeDeleted = true;
3048   Объявляет — bool bExtractToMountPoint = true;
3050   Объявляет — bool bPerPakCsvFiles = FPaths::DirectoryExists(CmdLineParameters.CsvPath);
3051   Объявляет — FString CsvFilename;
3052   Если (!bPerPakCsvFiles)
3056     Записывает в CsvFilename значение CmdLineParameters.CsvPath + TEXT(".pak.csv")
3058   Объявляет — bool bAppendFile = false;
3059   Перебор — for (TUniquePtr<FOutputPakFile>& OutputPakFile : OutputPakFiles)
3061     Если (bPerPakCsvFiles)
3064       Записывает в CsvFilename значение CmdLineParameters.CsvPath / FPaths::GetCleanFilename(OutputPakFile->Filename) + TEXT(".csv")
3066     Вызывает ListFilesInPak( *OutputPakFile->Filename, SizeFilter, bIncludeDeleted, CsvFilename, bExtractToMountPoint, OutputPakFile->KeyChain, bAppendFile, false)
3075     Если (!bPerPakCsvFiles)
3077       Записывает в bAppendFile значение true
3081 Возвращает true
```

<a id="sym-960351"></a>

## CreatePakFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3084 · function

```
bool CreatePakFile(const TCHAR * Filename,const TArray<FPakInputPair> & FilesToAdd,const FPakCommandLineParameters & CmdLineParameters,const FKeyChain & InKeyChain)
```

AST · строки 3084–3102

```
3086 Объявляет — const double StartTime = FPlatformTime::Seconds();
3089 Объявляет — FPakWriterContext PakWriterContext;
3090 Если (!PakWriterContext.Initialize(CmdLineParameters))
3092   Возвращает false
3095 Если (!PakWriterContext.AddPakFile(Filename, FilesToAdd, InKeyChain))
3097   Вызывает PakWriterContext.Flush()
3098   Возвращает false
3101 Возвращает PakWriterContext.Flush()
```

<a id="sym-960352"></a>

## WritePakFooter

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3104 · function

```
void WritePakFooter(FArchive & PakHandle,FPakFooterInfo & Footer)
```

AST · строки 3104–3262

```
3110 Объявляет — auto FinalizeIndexBlockSize = [&Footer](TArray<uint8>& IndexData) { if (Footer.Info.bEncryptedIndex) { int32 OriginalSize = IndexData.Num(); int32 AlignedSize = Align(OriginalSize, FAES::AESBlockSize); for (int32 PaddingIndex = IndexData.Num(); PaddingIndex < AlignedSize; ++PaddingIndex) { uint8 Byte = IndexData[PaddingIndex % OriginalSize]; IndexData.Add(Byte); } } };
3124 Объявляет — auto FinalizeIndexBlock = [&PakHandle, &Footer, &FinalizeIndexBlockSize](TArray<uint8>& IndexData, FSHAHash& OutHash) { FinalizeIndexBlockSize(IndexData); FSHA1::HashBuffer(IndexData.GetData(), IndexData.Num(), OutHash.Hash); if (Footer.Info.bEncryptedIndex) { check(Footer.KeyChain && Footer.KeyChain->GetPrincipalEncryptionKey() && Footer.TotalEncryptedDataSize); FAES::EncryptData(IndexData.GetData(), IndexData.Num(), Footer.KeyChain->GetPrincipalEncryptionKey()->Key); *Footer.TotalEncryptedDataSize += IndexData.Num(); } };
3138 Объявляет — TArray<uint8> EncodedPakEntries;
3139 Объявляет — int32 NumEncodedEntries = 0;
3140 Объявляет — int32 NumDeletedEntries = 0;
3141 Объявляет — TArray<FPakEntry> NonEncodableEntries;
3143 Объявляет — FPakFile::FDirectoryIndex DirectoryIndex;
3144 Объявляет — FPakFile::FPathHashIndex PathHashIndex;
3145 Объявляет — TMap<uint64, FString> CollisionDetection;
3146 Объявляет — uint64 PathHashSeed;
3147 Объявляет — int32 NextIndex = 0;
3148 Объявляет — auto ReadNextEntry = [&Footer, &NextIndex]() -> FPakEntryPair& { return Footer.Index[NextIndex++]; };
3153 Вызывает FPakFile::EncodePakEntriesIntoIndex(Footer.Index.Num(), ReadNextEntry, Footer.Filename, Footer.Info, Footer.MountPoint, NumEncodedEntries, NumDeletedEntries, &PathHashSeed, &DirectoryIndex, &PathHashIndex, EncodedPakEntries, NonEncodableEntries, &CollisionDetection, FPakInfo::PakFile_Version_Latest)
3157 Вызывает VerifyIndexesMatch(Footer.Index, DirectoryIndex, PathHashIndex, PathHashSeed, Footer.MountPoint, EncodedPakEntries, NonEncodableEntries, NumEncodedEntries, NumDeletedEntries, Footer.Info)
3173 Объявляет — TMap<FString, FPakDirectory> PrunedDirectoryIndex;
3174 Вызывает FPakFile::PruneDirectoryIndex(DirectoryIndex, &PrunedDirectoryIndex, Footer.MountPoint)
3176 Объявляет — bool bWritePathHashIndex = FPakFile::IsPakWritePathHashIndex();
3177 Объявляет — bool bWriteFullDirectoryIndex = FPakFile::IsPakWriteFullDirectoryIndex();
3178 Вызывает checkf(bWritePathHashIndex || bWriteFullDirectoryIndex, TEXT("At least one of Engine:[Pak]:WritePathHashIndex and Engine:[Pak]:WriteFullDirectoryIndex must be true"))
3180 Объявляет — TArray<uint8> PrimaryIndexData;
3181 Объявляет — TArray<uint8> PathHashIndexData;
3182 Объявляет — TArray<uint8> FullDirectoryIndexData;
3183 Записывает в Footer.Info.IndexOffset значение PakHandle.Tell()
3186 Объявляет — FMemoryWriter PrimaryIndexWriter(PrimaryIndexData);
3187 Вызывает PrimaryIndexWriter.SetByteSwapping(PakHandle.ForceByteSwapping())
3189 Операция — PrimaryIndexWriter << const_cast<FString&>(Footer.MountPoint)
3190 Объявляет — int32 NumEntries = Footer.Index.Num();
3191 Операция — PrimaryIndexWriter << NumEntries
3192 Операция — PrimaryIndexWriter << PathHashSeed
3194 Объявляет — FSecondaryIndexWriter PathHashIndexWriter(PathHashIndexData, bWritePathHashIndex, PrimaryIndexData, PrimaryIndexWriter);
3195 Вызывает PathHashIndexWriter.WritePlaceholderToPrimary()
3197 Объявляет — FSecondaryIndexWriter FullDirectoryIndexWriter(FullDirectoryIndexData, bWriteFullDirectoryIndex, PrimaryIndexData, PrimaryIndexWriter);
3198 Вызывает FullDirectoryIndexWriter.WritePlaceholderToPrimary()
3200 Операция — PrimaryIndexWriter << EncodedPakEntries
3201 Объявляет — int32 NonEncodableEntriesNum = NonEncodableEntries.Num();
3202 Операция — PrimaryIndexWriter << NonEncodableEntriesNum
3203 Перебор — for (FPakEntry& PakEntry : NonEncodableEntries)
3205   Вызывает PakEntry.Serialize(PrimaryIndexWriter, FPakInfo::PakFile_Version_Latest)
3210 Вызывает FinalizeIndexBlockSize(PrimaryIndexData)
3213 Если (bWritePathHashIndex)
3216   Объявляет — FMemoryWriter& SecondaryWriter = PathHashIndexWriter.GetSecondaryWriter();
3217   Операция — SecondaryWriter << PathHashIndex
3218   Вызывает FPakFile::SaveIndexInternal_DirectoryIndex(SecondaryWriter, PrunedDirectoryIndex)
3220   Вызывает PathHashIndexWriter.FinalizeAndRecordOffset(Footer.Info.IndexOffset + PrimaryIndexData.Num(), FinalizeIndexBlock)
3224 Если (bWriteFullDirectoryIndex)
3227   Объявляет — FMemoryWriter& SecondaryWriter = FullDirectoryIndexWriter.GetSecondaryWriter();
3228   Вызывает FPakFile::SaveIndexInternal_DirectoryIndex(SecondaryWriter, DirectoryIndex)
3230   Вызывает FullDirectoryIndexWriter.FinalizeAndRecordOffset(Footer.Info.IndexOffset + PrimaryIndexData.Num() + PathHashIndexData.Num(), FinalizeIndexBlock)
3234 Вызывает FinalizeIndexBlock(PrimaryIndexData, Footer.Info.IndexHash)
3238 Записывает в Footer.Info.IndexSize значение PrimaryIndexData.Num()
3239 Вызывает PakHandle.Serialize(PrimaryIndexData.GetData(), PrimaryIndexData.Num())
3240 Если (bWritePathHashIndex)
3242   Вызывает PakHandle.Serialize(PathHashIndexData.GetData(), PathHashIndexData.Num())
3244 Если (bWriteFullDirectoryIndex)
3246   Вызывает PakHandle.Serialize(FullDirectoryIndexData.GetData(), FullDirectoryIndexData.Num())
3250 Вызывает Footer.Info.Serialize(PakHandle, FPakInfo::PakFile_Version_Latest)
3252 Если (Footer.bFileRegions)
3254   Вызывает check(Footer.AllFileRegions)
3256   Вызывает FFileRegion::AccumulateFileRegions(*Footer.AllFileRegions, Footer.Info.IndexOffset, Footer.Info.IndexOffset, PakHandle.Tell(), {})
3259 Записывает в Footer.PrimaryIndexSize значение PrimaryIndexData.Num()
3260 Записывает в Footer.PathHashIndexSize значение PathHashIndexData.Num()
3261 Записывает в Footer.FullDirectoryIndexSize значение FullDirectoryIndexData.Num()
```

<a id="sym-960353"></a>

## WritePakFooter::__anone0a6ee140602

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3111 · function

```
WritePakFooter::__anone0a6ee140602(TArray<uint8>& IndexData)
```

Лямбда AST · строки 3111–3123

```
3110 Захват лямбды — [&Footer]
3112 Если (Footer.Info.bEncryptedIndex)
3114   Объявляет — int32 OriginalSize = IndexData.Num();
3115   Объявляет — int32 AlignedSize = Align(OriginalSize, FAES::AESBlockSize);
3117   Цикл — for (int32 PaddingIndex = IndexData.Num(); PaddingIndex < AlignedSize; ++PaddingIndex)
3119     Объявляет — uint8 Byte = IndexData[PaddingIndex % OriginalSize];
3120     Вызывает IndexData.Add(Byte)
```

<a id="sym-960354"></a>

## WritePakFooter::__anone0a6ee140702

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3125 · function

```
WritePakFooter::__anone0a6ee140702(TArray<uint8>& IndexData, FSHAHash& OutHash)
```

Лямбда AST · строки 3125–3136

```
3124 Захват лямбды — [&PakHandle, &Footer, &FinalizeIndexBlockSize]
3126 Вызывает FinalizeIndexBlockSize(IndexData)
3128 Вызывает FSHA1::HashBuffer(IndexData.GetData(), IndexData.Num(), OutHash.Hash)
3130 Если (Footer.Info.bEncryptedIndex)
3132   Вызывает check(Footer.KeyChain && Footer.KeyChain->GetPrincipalEncryptionKey() && Footer.TotalEncryptedDataSize)
3133   Вызывает FAES::EncryptData(IndexData.GetData(), IndexData.Num(), Footer.KeyChain->GetPrincipalEncryptionKey()->Key)
3134   Обновляет *Footer.TotalEncryptedDataSize операцией += с IndexData.Num()
```

<a id="sym-960355"></a>

## WritePakFooter::__anone0a6ee140802

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3149 · function

```
FPakEntryPair & WritePakFooter::__anone0a6ee140802()
```

Лямбда AST · строки 3149–3151

```
3148 Захват лямбды — [&Footer, &NextIndex]
3150 Возвращает Footer.Index[NextIndex++]
```

<a id="sym-960356"></a>

## TestPakFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3264 · function

```
bool TestPakFile(const TCHAR * Filename,bool TestHashes)
```

AST · строки 3264–3276

```
3266 Объявляет — TRefCountPtr<FPakFile> PakFile = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), Filename, /*bIsSigned=*/ false);
3267 Если (PakFile->IsValid())
3269   Возвращает TestHashes ? PakFile->Check() : true
3271 Иначе
3273   Вызывает UE_LOGF(LogPakFile, Error, "Unable to open pak file \"%ls\".", Filename)
3274   Возвращает false
```

<a id="sym-960357"></a>

## ListFilesInPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3278 · function

```
bool ListFilesInPak(const TCHAR * InPakFilename,int64 SizeFilter,bool bIncludeDeleted,const FString & CSVFilename,bool bExtractToMountPoint,const FKeyChain & InKeyChain,bool bAppendFile,bool bIncludeFooter)
```

AST с фрагментами · строки 3278–3485

```
3280 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ListFilesInPak)
3281 Объявляет — IPlatformFile* LowerLevelPlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
3282 Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(LowerLevelPlatformFile, InPakFilename, /*bIsSigned=*/ false);
3283 Объявляет — FPakFile& PakFile = *PakFilePtr;
3284 Объявляет — int32 FileCount = 0;
3285 Объявляет — int64 FileSize = 0;
3286 Объявляет — int64 FilteredSize = 0;
3288 Если (PakFile.IsValid())
3290   Вызывает UE_LOGF(LogPakFile, Display, "Listing %ls with mount point \"%ls\"", *FPaths::GetCleanFilename(InPakFilename), *PakFile.GetMountPoint())
3293   Объявляет — TArray<TPair<TOptional<FString>, FPakEntry>> Records;
3295   Цикл — for (FPakFile::FPakEntryIterator It(PakFile,bIncludeDeleted); It; ++It)
3297     Объявляет — const FString* Filename = It.TryGetFilename();
3298     Вызывает Records.Add({ Filename ? TOptional<FString>(*Filename) : TOptional<FString>(), It.Info()})
3301   Операция — struct FOffsetSort { FORCEINLINE bool operator()(const TPair<TOptional<FString>, FPakEntry>& A, const TPair<TOptional<FString>, FPakEntry>& B) const { return A.Value.Offset < B.Value.Offset; } }
3310   Вызывает Records.Sort(FOffsetSort())
3312   Объявляет — const FString MountPoint = bExtractToMountPoint ? PakFile.GetMountPoint() : TEXT("");
3313   Записывает в FileCount значение Records.Num()
3317   Объявляет — TArray<uint8> HashesBuffer;
3318   Вызывает HashesBuffer.SetNum(FileCount * sizeof(FPakEntry::Hash))
3319   Объявляет — uint8* Hashes = HashesBuffer.GetData();
3320   Объявляет — int32 EntryIndex = 0;
3322   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadHashFromPayload)
3324   Объявляет — FSharedPakReader SharedReader = PakFile.GetSharedReader(nullptr);
3326   Перебор — for (const TPair<TOptional<FString>, FPakEntry>& It : Records)
3328     Вызывает SharedReader->Seek(It.Value.Offset)
3330     Объявляет — FPakEntry SerializedPakEntry;
3331     Вызывает SerializedPakEntry.Serialize(SharedReader.GetArchive(), PakFile.GetInfo().Version)
3332     Вызывает FMemory::Memcpy(Hashes + (EntryIndex++) * sizeof(FPakEntry::Hash), &SerializedPakEntry.Hash, sizeof(SerializedPakEntry.Hash))
3336   Если (CSVFilename.Len() > 0)
3338     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WriteCsv)
3339     Объявляет — uint32 WriteFlags = bAppendFile ? FILEWRITE_Append : 0;
3340     Объявляет — TUniquePtr<FArchive> OutputArchive(IFileManager::Get().CreateFileWriter(*CSVFilename, WriteFlags));
3341     Если (!OutputArchive.IsValid())
3343       Вызывает UE_LOGF(LogPakFile, Display, "Failed to save CSV file %ls", *CSVFilename)
3344       Возвращает false
3347     Если (!bAppendFile)
3349       Вызывает OutputArchive->Logf(TEXT("Filename, Offset, Size, Hash, Deleted, Compressed, CompressionMethod"))
3351     Записывает в EntryIndex значение 0
3352     Перебор — for (const TPair<TOptional<FString>, FPakEntry>& It : Records)
3354       Объявляет — const FPakEntry& Entry = It.Value;
3355       Объявляет — uint8* Hash = Hashes + (EntryIndex++)*sizeof(FPakEntry::Hash);
3357       Объявляет — bool bWasCompressed = Entry.CompressionMethodIndex != 0;
3358       Вызывает OutputArchive->Logf( TEXT("%s%s, %lld, %lld, %s, %s, %s, %d"), *MountPoint, It.Key ? **It.Key : TEXT("<FileNamesNotLoaded>"), Entry.Offset, Entry.Size, *BytesToHex(Hash, sizeof(FPakEntry::Hash)), Entry.IsDeleteRecord() ? TEXT("true") : TEXT("false"), bWasCompressed ? TEXT("true") : TEXT("false"), Entry.CompressionMethodIndex)
3367     Если (bIncludeFooter)
3372       Объявляет — int64 RecordEndOffset = 0;
3373       Если (Records.Num())
3375         Объявляет — const FPakEntry& LastEntry = Records[Records.Num()-1].Value;
3376         Записывает в RecordEndOffset значение LastEntry.Offset + LastEntry.Size
3378       Вызывает OutputArchive->Logf( TEXT("<Footer>, %lld, %lld, 0, false, false, 0"), RecordEndOffset, PakFile.TotalSize() - RecordEndOffset)
3383     Вызывает OutputArchive->Flush()
3384     Вызывает UE_LOGF(LogPakFile, Display, "Saved CSV file to %ls", *CSVFilename)
3385     Возвращает true
3388   Объявляет — TSet<int32> InspectChunks;
3389   Объявляет — FString InspectChunkString;
3390   Вызывает FParse::Value(FCommandLine::Get(), TEXT("InspectChunk="), InspectChunkString, false)
3391   Объявляет — TArray<FString> InspectChunkRanges;
3392   Если (InspectChunkString.TrimStartAndEnd().ParseIntoArray(InspectChunkRanges, TEXT(",")))
3394     Перебор — for (const FString& InspectChunkRangeString : InspectChunkRanges)
3396       Объявляет — TArray<FString> RangeLimits;
3397       Если (InspectChunkRangeString.TrimStartAndEnd().ParseIntoArray(RangeLimits, TEXT("-")))
3399         Если (RangeLimits.Num() == 1)
3401           Объявляет — int32 Chunk = -1;
3402           Вызывает LexFromString(Chunk, *InspectChunkRangeString)
3403           Если (Chunk != -1)
3405             Вызывает InspectChunks.Add(Chunk)
3408         Иначе
3408           Если (RangeLimits.Num() == 2)
3410             Объявляет — int32 FirstChunk = -1;
3411             Объявляет — int32 LastChunk = -1;
3412             Вызывает LexFromString(FirstChunk, *RangeLimits[0])
3413             Вызывает LexFromString(LastChunk, *RangeLimits[1])
3414             Если (FirstChunk != -1 && LastChunk != -1)
3416               Цикл — for (int32 Chunk = FirstChunk; Chunk <= LastChunk; ++Chunk)
3418                 Вызывает InspectChunks.Add(Chunk)
3422           Иначе
3424             Вызывает UE_LOGF(LogPakFile, Error, "Error parsing inspect chunk range '%ls'", *InspectChunkRangeString)
3429   Записывает в EntryIndex значение 0
3430   Перебор — for (const TPair<TOptional<FString>, FPakEntry>& It : Records)
3432     Объявляет — const FPakEntry& Entry = It.Value;
3433     Объявляет — uint8* Hash = Hashes + (EntryIndex++) * sizeof(FPakEntry::Hash);
3434     Если (Entry.Size >= SizeFilter)
3436       Если (InspectChunkRanges.Num() > 0)
3438         Объявляет — int32 FirstChunk = IntCastChecked<int32>(Entry.Offset) / (64 * 1024);
3439         Объявляет — int32 LastChunk = IntCastChecked<int32>(Entry.Offset + Entry.Size) / (64 * 1024);
3441         Цикл — for (int32 Chunk = FirstChunk; Chunk <= LastChunk; ++Chunk)
3443           Если (InspectChunks.Contains(Chunk))
3445             Вызывает UE_LOG(LogPakFile, Display, TEXT("[%d - %d] \"%s%s\" offset: %" INT64_FMT ", size: %" INT64_FMT " bytes, sha1: %s, compression: %s."), FirstChunk, LastChunk, *MountPoint, It.Key ? **It.Key : TEXT("<FileNamesNotLoaded"), Entry.Offset, Entry.Size, *BytesToHex(Hash, sizeof(FPakEntry::Hash)), *PakFile.GetInfo().GetCompressionMethod(Entry.CompressionMethodIndex).ToString())
3450             Выходит из ближайшего цикла или switch — break;
3454       Иначе
3456         Вызывает UE_LOG(LogPakFile, Display, TEXT("\"%s%s\" offset: %" INT64_FMT ", size: %" INT64_FMT " bytes, sha1: %s, compression: %s."), *MountPoint, It.Key ? **It.Key : TEXT("<FileNamesNotLoaded"), Entry.Offset, Entry.Size, *BytesToHex(Hash, sizeof(FPakEntry::Hash)), *PakFile.GetInfo().GetCompressionMethod(Entry.CompressionMethodIndex).ToString())
3462     Обновляет FileSize операцией += с Entry.Size
3464   Вызывает UE_LOGF(LogPakFile, Display, "%d files (%lld bytes), (%lld filtered bytes).", FileCount, FileSize, FilteredSize)
3466   Возвращает true
3468 Иначе
3470   Если (PakFile.GetInfo().Magic != 0 && PakFile.GetInfo().EncryptionKeyGuid.IsValid() && !InKeyChain.GetEncryptionKeys().Contains(PakFile.GetInfo().EncryptionKeyGuid))
3472     Вызывает UE_LOGF(LogPakFile, Fatal, "Missing encryption key %ls for pak file \"%ls\".", *PakFile.GetInfo().EncryptionKeyGuid.ToString(), InPakFilename)
3474   Иначе
3474     Если (LegacyListIoStoreContainer(InPakFilename, SizeFilter, CSVFilename, InKeyChain))
3476       Возвращает true
3478     Иначе
3480       Вызывает UE_LOGF(LogPakFile, Fatal, "Unable to open pak file \"%ls\".", InPakFilename)
3483   Возвращает false
```

<a id="sym-960358"></a>

## ListFilesInPak::FOffsetSort::operator ()

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3303 · function

```
bool ListFilesInPak::FOffsetSort::operator ()(const TPair<TOptional<FString>,FPakEntry> & A,const TPair<TOptional<FString>,FPakEntry> & B) const
```

Результат определяет оператор < для левого операнда A.Value.Offset и правого операнда B.Value.Offset.

AST · строки 3303–3307

```
3306 Возвращает A.Value.Offset < B.Value.Offset
```

<a id="sym-960359"></a>

## GetPakPriorityFromFilename

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3487 · function

```
int32 GetPakPriorityFromFilename(const FString & PakFilename)
```

AST · строки 3487–3507

```
3490 Объявляет — int32 PakPriority = -1;
3491 Если (PakFilename.EndsWith("_P.pak"))
3493   Объявляет — FString PakIndexFromFilename = PakFilename.LeftChop(6);
3494   Объявляет — int32 PakIndexStart = INDEX_NONE;
3495   Вызывает PakIndexFromFilename.FindLastChar('_', PakIndexStart)
3496   Если (PakIndexStart != INDEX_NONE)
3498     Вызывает PakIndexFromFilename.RightChopInline(PakIndexStart + 1, EAllowShrinking::No)
3499     Если (PakIndexFromFilename.IsNumeric())
3501       Записывает в PakPriority значение FCString::Atoi(*PakIndexFromFilename)
3506 Возвращает PakPriority
```

<a id="sym-960360"></a>

## GetPakChunkIndexFromFilename

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3509 · function

```
int32 GetPakChunkIndexFromFilename(const FString & PakFilePath)
```

AST · строки 3509–3530

```
3511 Объявляет — FStringView PakChunkPrefix(FGenericPlatformMisc::GetPakFilenamePrefix());
3512 Объявляет — const int32 PakChunkPrefixLength = 8;
3514 Объявляет — int32 PakChunkIndex = -1;
3515 Объявляет — FString PakFilename = FPaths::GetCleanFilename(PakFilePath);
3516 Если (PakFilename.StartsWith(PakChunkPrefix))
3518   Объявляет — int32 ChunkIndexStart = INDEX_NONE;
3519   Если ( PakFilename.FindChar(TEXT('-'), ChunkIndexStart ) )
3521     Объявляет — FString PakChunkFromFilename = PakFilename.Mid( PakChunkPrefixLength, ChunkIndexStart - PakChunkPrefixLength );
3522     Если ( PakChunkFromFilename.IsNumeric() )
3524       Записывает в PakChunkIndex значение FCString::Atoi(*PakChunkFromFilename)
3529 Возвращает PakChunkIndex
```

<a id="sym-960361"></a>

## AuditPakFiles

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3532 · function

```
bool AuditPakFiles(const FString & InputPath,bool bOnlyDeleted,const FString & CSVFilename,const FPakOrderMap & OrderMap,bool bSortByOrdering)
```

AST с фрагментами · строки 3532–3825

```
3535 Объявляет — FString PakFileDirectory;
3536 Объявляет — TArray<FString> PakFileList;
3537 Если (FPaths::DirectoryExists(InputPath))
3540   Вызывает IFileManager::Get().FindFiles(PakFileList, *InputPath, TEXT(".pak") )
3541   Записывает в PakFileDirectory значение InputPath
3543 Иначе
3546   Вызывает IFileManager::Get().FindFiles(PakFileList, *InputPath, true, false)
3547   Записывает в PakFileDirectory значение FPaths::GetPath(InputPath)
3549 Если (PakFileList.Num() == 0)
3551   Вызывает UE_LOGF(LogPakFile, Error, "No pak files found searching \"%ls\".", *InputPath)
3552   Возвращает false
3555 Операция — struct FFilePakRevision { FString PakFilename; int32 PakPriority; int64 Size; }
3561 Объявляет — TMap<FString, FFilePakRevision> FileRevisions;
3562 Объявляет — TMap<FString, FFilePakRevision> DeletedRevisions;
3563 Объявляет — TMap<FString, FString> PakFilenameToPatchDotChunk;
3564 Объявляет — int32 HighestPakPriority = -1;
3567 Цикл — for (int32 PakFileIndex = 0; PakFileIndex < PakFileList.Num(); PakFileIndex++)
3569   Объявляет — FString PakFilename = PakFileDirectory + "\\" + PakFileList[PakFileIndex];
3570   Объявляет — int32 PakPriority = GetPakPriorityFromFilename(PakFilename);
3571   Записывает в HighestPakPriority значение FMath::Max( HighestPakPriority, PakPriority )
3573   Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *PakFilename, /*bIsSigned=*/ false);
3574   Объявляет — FPakFile& PakFile = *PakFilePtr;
3575   Если (PakFile.IsValid())
3577     Объявляет — FString PakMountPoint = PakFile.GetMountPoint().Replace(TEXT("../../../"), TEXT(""));
3579     Объявляет — const bool bIncludeDeleted = true;
3580     Если (!PakFile.HasFilenames())
3582       Вызывает UE_LOGF(LogPakFile, Error, "Pakfiles were loaded without Filenames, cannot audit.")
3583       Возвращает false
3586     Цикл — for (FPakFile::FPakEntryIterator It(PakFile,bIncludeDeleted); It; ++It)
3588       Объявляет — FString AssetName = PakMountPoint;
3589       Если (!AssetName.IsEmpty() && !AssetName.EndsWith("/"))
3591         Обновляет AssetName операцией += с "/"
3593       Обновляет AssetName операцией += с *It.TryGetFilename()
3595       Объявляет — FFilePakRevision Revision;
3596       Записывает в Revision.PakFilename значение PakFileList[PakFileIndex]
3597       Записывает в Revision.PakPriority значение PakPriority
3598       Записывает в Revision.Size значение It.Info().Size
3601       Объявляет — TMap<FString, FFilePakRevision>& AppropriateRevisions = (It.Info().IsDeleteRecord()) ? DeletedRevisions : FileRevisions;
3602       Если (!AppropriateRevisions.Contains(AssetName))
3604         Вызывает AppropriateRevisions.Add(AssetName, Revision)
3606       Иначе
3606         Если (AppropriateRevisions[AssetName].PakPriority < Revision.PakPriority)
3608           Записывает в AppropriateRevisions[AssetName] значение Revision
3614     Объявляет — FString PatchDotChunk;
3615     Обновляет PatchDotChunk операцией += с FString::Printf( TEXT("%d."), PakPriority+1 )
3616     Объявляет — int32 ChunkIndex = GetPakChunkIndexFromFilename( PakFilename );
3617     Если ( ChunkIndex != -1 )
3619       Обновляет PatchDotChunk операцией += с FString::Printf( TEXT("%d"), ChunkIndex )
3621     Вызывает PakFilenameToPatchDotChunk.Add( PakFileList[PakFileIndex], PatchDotChunk )
3623   Иначе
3625     Вызывает UE_LOGF(LogPakFile, Error, "Unable to open pak file \"%ls\".", *PakFilename)
3626     Возвращает false
3630 Объявляет — bool bHasOpenOrder = (OrderMap.Num() > 0);
3633 Объявляет — FArchive* CSVFileWriter = nullptr;
3634 Если ( !CSVFilename.IsEmpty() )
3636   Записывает в CSVFileWriter значение IFileManager::Get().CreateFileWriter(*CSVFilename)
3637   Если (CSVFileWriter == nullptr)
3639     Вызывает UE_LOGF(LogPakFile, Error, "Unable to open csv file \"%ls\".", *CSVFilename)
3640     Возвращает false
3645 Объявляет — auto WriteCSVLine = [CSVFileWriter]( const FString& Text ) { if( CSVFileWriter ) { CSVFileWriter->Logf( TEXT("%s"), *Text ); } else { UE_LOGF(LogPakFile, Display, "%ls", *Text ); } };
3658 Объявляет — TMap<FString,uint64> CachedOpenOrder;
3659 Если ( bHasOpenOrder )
3661   Вызывает UE_LOGF(LogPakFile, Display, "Checking open order data" )
3662   Перебор — for (auto Itr : FileRevisions)
3664     Объявляет — const FString& AssetPath = Itr.Key;
3665     Объявляет — FString OpenOrderAssetName = FString::Printf( TEXT("../../../%s"), *AssetPath );
3666     Вызывает FPaths::NormalizeFilename(OpenOrderAssetName)
3667     Вызывает OpenOrderAssetName.ToLowerInline()
3669     Объявляет — uint64 OrderIndex = OrderMap.GetFileOrder(OpenOrderAssetName, false);
3670     Если (OrderIndex != MAX_uint64)
3672       Вызывает CachedOpenOrder.Add( AssetPath, OrderIndex )
3678 Объявляет — auto FindOpenOrder = [&]( const FString& AssetPath ) { if( const uint64* OrderIndexPtr = CachedOpenOrder.Find( AssetPath ) ) { return (*OrderIndexPtr); } return uint64(UINT64_MAX); };
3689 Если ( bSortByOrdering && bHasOpenOrder )
3691   Вызывает UE_LOGF(LogPakFile, Display, "Sorting pak audit data by open order" )
3692   Вызывает FileRevisions.KeySort([&]( const FString& A, const FString& B ) { return FindOpenOrder(A) < FindOpenOrder(B); })
3696   Вызывает DeletedRevisions.KeySort([&]( const FString& A, const FString& B ) { return FindOpenOrder(A) < FindOpenOrder(B); })
3701 Иначе
3703   Вызывает UE_LOGF(LogPakFile, Display, "Sorting pak audit data by name" )
3704   Вызывает FileRevisions.KeySort([]( const FString& A, const FString& B ) { return A.Compare(B, ESearchCase::IgnoreCase) < 0; })
3708   Вызывает DeletedRevisions.KeySort([]( const FString& A, const FString& B ) { return A.Compare(B, ESearchCase::IgnoreCase) < 0; })
3714 Объявляет — FString PreviousPatchDotChunk;
3715 Объявляет — int NumSeeks = 0;
3716 Объявляет — int NumReads = 0;
3718 Вызывает UE_CLOGF((CSVFileWriter!=nullptr),LogPakFile, Display, "Writing pak audit CSV file %ls...", *CSVFilename )
3719 Вызывает WriteCSVLine( TEXT("AssetName,State,Pak,Prev.Pak,Rev,Prev.Rev,Size,AssetPath,Patch.Chunk,OpenOrder" ) )
3720 Перебор — for (auto Itr : FileRevisions)
3722   Объявляет — const FString& AssetPath = Itr.Key;
3723   Объявляет — const FString AssetName = FPaths::GetCleanFilename(AssetPath);
3724   Объявляет — const FFilePakRevision* DeletedRevision = DeletedRevisions.Find(AssetPath);
3727   Объявляет — FString OpenOrderText = "";
3728   Объявляет — uint64 OpenOrder = FindOpenOrder(AssetPath);
3729   Если ( OpenOrder != UINT64_MAX )
3731     Записывает в OpenOrderText значение FString::Printf( TEXT("%llu"), OpenOrder )
3735   Объявляет — FString PatchDotChunk = "";
3736   Если ( const FString* PatchDotChunkPtr = PakFilenameToPatchDotChunk.Find(Itr.Value.PakFilename) )
3738     Записывает в PatchDotChunk значение *PatchDotChunkPtr
3741   Объявляет — bool bFileExists = true;
3742   Если (DeletedRevision == nullptr)
3744     Если (bOnlyDeleted)
3748     Иначе
3748       Если (Itr.Value.PakPriority == HighestPakPriority)
3750         Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Fresh,%s,,%d,,%" INT64_FMT ",%s,%s,%s"), *AssetName, *Itr.Value.PakFilename, Itr.Value.PakPriority, Itr.Value.Size, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3752       Иначе
3754         Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Inherited,%s,,%d,,%" INT64_FMT ",%s,%s,%s"), *AssetName, *Itr.Value.PakFilename, Itr.Value.PakPriority, Itr.Value.Size, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3757   Иначе
3757     Если (DeletedRevision->PakPriority == Itr.Value.PakPriority)
3759       Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Moved,%s,%s,%d,,%" INT64_FMT ",%s,%s,%s"), *AssetName, *Itr.Value.PakFilename, *DeletedRevision->PakFilename, Itr.Value.PakPriority, Itr.Value.Size, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3761     Иначе
3761       Если (DeletedRevision->PakPriority > Itr.Value.PakPriority)
3763         Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Deleted,%s,%s,%d,%d,,%s,%s,%s"), *AssetName, *DeletedRevision->PakFilename, *Itr.Value.PakFilename, DeletedRevision->PakPriority, Itr.Value.PakPriority, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3764         Записывает в bFileExists значение false
3766       Иначе
3766         Если (DeletedRevision->PakPriority < Itr.Value.PakPriority)
3768           Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Restored,%s,%s,%d,%d,%" INT64_FMT ",%s,%s,%s"), *AssetName, *Itr.Value.PakFilename, *DeletedRevision->PakFilename, Itr.Value.PakPriority, DeletedRevision->PakPriority, Itr.Value.Size, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3771   Если ( bFileExists && bSortByOrdering && bHasOpenOrder )
3773     Операция — NumReads++
3774     Если ( PreviousPatchDotChunk != PatchDotChunk )
3776       Записывает в PreviousPatchDotChunk значение PatchDotChunk
3777       Операция — NumSeeks++
3783 Перебор — for (auto Itr : DeletedRevisions)
3785   Объявляет — const FString& AssetPath = Itr.Key;
3786   Объявляет — const FFilePakRevision* Revision = FileRevisions.Find(AssetPath);
3787   Если (Revision == nullptr)
3790     Объявляет — FString OpenOrderText = "";
3791     Объявляет — uint64 OpenOrder = FindOpenOrder(AssetPath);
3792     Если ( OpenOrder != UINT64_MAX )
3794       Записывает в OpenOrderText значение FString::Printf( TEXT("%llu"), OpenOrder )
3798     Объявляет — FString PatchDotChunk = "";
3799     Если ( const FString* PatchDotChunkPtr = PakFilenameToPatchDotChunk.Find(Itr.Value.PakFilename) )
3801       Записывает в PatchDotChunk значение *PatchDotChunkPtr
3804     Объявляет — const FString AssetName = FPaths::GetCleanFilename(AssetPath);
3805     Вызывает WriteCSVLine( FString::Printf( TEXT("%s,Deleted,%s,Error,%d,,,%s,%s,%s"), *AssetName, *Itr.Value.PakFilename, Itr.Value.PakPriority, *AssetPath, *PatchDotChunk, *OpenOrderText ) )
3810 Если (CSVFileWriter)
3812   Вызывает CSVFileWriter->Close()
3813   Операция — delete CSVFileWriter
3814   Записывает в CSVFileWriter значение NULL
3819 Если ( bSortByOrdering && bHasOpenOrder && NumReads > 0 )
3821   Вызывает UE_LOGF( LogPakFile, Display, "%d guaranteed seeks out of %d files read (%.2f%%) with the given open order", NumSeeks, NumReads, (float)(NumSeeks*100.0) / (float)NumReads )
3824 Возвращает true
```

<a id="sym-960362"></a>

## AuditPakFiles::__anone0a6ee140902

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3646 · function

```
AuditPakFiles::__anone0a6ee140902( const FString& Text )
```

Лямбда AST · строки 3646–3655

```
3645 Захват лямбды — [CSVFileWriter]
3647 Если ( CSVFileWriter )
3649   Вызывает CSVFileWriter->Logf( TEXT("%s"), *Text )
3651 Иначе
3653   Вызывает UE_LOGF(LogPakFile, Display, "%ls", *Text )
```

<a id="sym-960363"></a>

## AuditPakFiles::__anone0a6ee140a02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3679 · function

```
AuditPakFiles::__anone0a6ee140a02( const FString& AssetPath )
```

Лямбда AST · строки 3679–3686

```
3678 Захват лямбды — [&]
3680 Если ( const uint64* OrderIndexPtr = CachedOpenOrder.Find( AssetPath ) )
3682   Возвращает (*OrderIndexPtr)
3685 Возвращает uint64(UINT64_MAX)
```

<a id="sym-960364"></a>

## AuditPakFiles::__anone0a6ee140b02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3693 · function

```
AuditPakFiles::__anone0a6ee140b02( const FString& A, const FString& B )
```

Лямбда AST · строки 3693–3695

```
3692 Захват лямбды — [&]
3694 Возвращает FindOpenOrder(A) < FindOpenOrder(B)
```

<a id="sym-960365"></a>

## AuditPakFiles::__anone0a6ee140c02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3697 · function

```
AuditPakFiles::__anone0a6ee140c02( const FString& A, const FString& B )
```

Лямбда AST · строки 3697–3699

```
3696 Захват лямбды — [&]
3698 Возвращает FindOpenOrder(A) < FindOpenOrder(B)
```

<a id="sym-960366"></a>

## AuditPakFiles::__anone0a6ee140d02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3705 · function

```
AuditPakFiles::__anone0a6ee140d02( const FString& A, const FString& B )
```

Лямбда AST · строки 3705–3707

```
3704 Захват лямбды — []
3706 Возвращает A.Compare(B, ESearchCase::IgnoreCase) < 0
```

<a id="sym-960367"></a>

## AuditPakFiles::__anone0a6ee140e02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3709 · function

```
AuditPakFiles::__anone0a6ee140e02( const FString& A, const FString& B )
```

Лямбда AST · строки 3709–3711

```
3708 Захват лямбды — []
3710 Возвращает A.Compare(B, ESearchCase::IgnoreCase) < 0
```

<a id="sym-960368"></a>

## ListFilesAtOffset

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3827 · function

```
bool ListFilesAtOffset(const TCHAR * InPakFileName,const TArray<int64> & InOffsets)
```

AST с фрагментами · строки 3827–3878

```
3829 Если ( InOffsets.Num() == 0 )
3831   Вызывает UE_LOGF(LogPakFile, Error, "No offsets specified" )
3832   Возвращает false
3835 Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), InPakFileName, /*bIsSigned=*/ false);
3836 Объявляет — FPakFile& PakFile = *PakFilePtr;
3837 Если (!PakFile.IsValid())
3839   Вызывает UE_LOGF(LogPakFile, Error, "Failed to open %ls", InPakFileName )
3840   Возвращает false
3843 Вызывает UE_LOGF( LogPakFile, Display, "%-12ls%-12ls%-12ls%ls", TEXT("Offset"), TEXT("File Offset"), TEXT("File Size"), TEXT("File Name") )
3845 Объявляет — TArray<int64> OffsetsToCheck = InOffsets;
3846 Объявляет — FSharedPakReader PakReader = PakFile.GetSharedReader(NULL);
3847 Цикл — for (FPakFile::FPakEntryIterator It(PakFile); It; ++It)
3849   Объявляет — const FPakEntry& Entry = It.Info();
3852   Объявляет — int64 FoundOffset = INDEX_NONE;
3853   Перебор — for( int64 Offset : OffsetsToCheck )
3855     Если ( Offset >= Entry.Offset && Offset <= Entry.Offset+Entry.Size )
3857       Объявляет — const FString* Filename = It.TryGetFilename();
3858       Вызывает UE_LOG( LogPakFile, Display, TEXT("%-12" INT64_FMT "%-12" INT64_FMT "%-12" INT64_FMT "%s"), Offset, Entry.Offset, Entry.Size, Filename ? **Filename : TEXT("<FileNamesNotLoaded>") )
3859       Записывает в FoundOffset значение Offset
3860       Выходит из ближайшего цикла или switch — break;
3865   Если ( FoundOffset != INDEX_NONE )
3867     Вызывает OffsetsToCheck.Remove(FoundOffset)
3872 Перебор — for( int64 InvalidOffset : OffsetsToCheck )
3874   Вызывает UE_LOG(LogPakFile, Display, TEXT("%-12" INT64_FMT " - invalid offset"), InvalidOffset )
3877 Возвращает true
```

<a id="sym-960369"></a>

## ShowCompressionBlockCRCs

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3881 · function

```
bool ShowCompressionBlockCRCs(const TCHAR * InPakFileName,TArray<int64> & InOffsets,const FKeyChain & InKeyChain)
```

AST с фрагментами · строки 3881–3989

```
3884 Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), InPakFileName, /*bIsSigned=*/ false);
3885 Объявляет — FPakFile& PakFile = *PakFilePtr;
3886 Если (!PakFile.IsValid())
3888   Вызывает UE_LOGF(LogPakFile, Error, "Failed to open %ls", InPakFileName )
3889   Возвращает false
3893 Объявляет — FSharedPakReader PakReader = PakFile.GetSharedReader(NULL);
3894 Вызывает UE_LOGF(LogPakFile, Display, "" )
3895 Перебор — for( int64 Offset : InOffsets )
3898   Если (Offset < 0 || Offset > PakFile.TotalSize() )
3900     Вызывает UE_LOG(LogPakFile, Error, TEXT("Offset: %" INT64_FMT " - out of range (max size is %" INT64_FMT ")"), Offset, PakFile.TotalSize() )
3901     Переходит к следующей итерации — continue;
3905   Объявляет — const FPakEntry* Entry = nullptr;
3906   Цикл — for (FPakFile::FPakEntryIterator It(PakFile); It; ++It)
3908     Объявляет — const FPakEntry& ThisEntry = It.Info();
3909     Если ( Offset >= ThisEntry.Offset && Offset <= ThisEntry.Offset+ThisEntry.Size )
3911       Записывает в Entry значение &ThisEntry
3912       Объявляет — FString EntryFilename = It.TryGetFilename() ? *It.TryGetFilename() : TEXT("<FileNamesNotLoaded>");
3913       Объявляет — FName EntryCompressionMethod = PakFile.GetInfo().GetCompressionMethod(Entry->CompressionMethodIndex);
3915       Вызывает UE_LOG(LogPakFile, Display, TEXT("Offset: %" INT64_FMT "  -> EntrySize: %" INT64_FMT "  Encrypted: %-3s  Compression: %-8s  [%s]"), Offset, Entry->Size, Entry->IsEncrypted() ? TEXT("Yes") : TEXT("No"), *EntryCompressionMethod.ToString(), *EntryFilename )
3916       Выходит из ближайшего цикла или switch — break;
3919   Если (Entry == nullptr)
3921     Вызывает UE_LOGF(LogPakFile, Error, "Offset: %lld - no entry found.", Offset )
3922     Переходит к следующей итерации — continue;
3926   Если (Entry->CompressionMethodIndex == 0)
3928     Вызывает UE_LOGF(LogPakFile, Error, "    Entry isn't compressed (not supported)" )
3929     Переходит к следующей итерации — continue;
3931   Если (Entry->IsDeleteRecord())
3933     Вызывает UE_LOGF(LogPakFile, Error, "    Entry is deleted" )
3934     Переходит к следующей итерации — continue;
3940   Объявляет — FName EntryCompressionMethod = PakFile.GetInfo().GetCompressionMethod(Entry->CompressionMethodIndex);
3941   Объявляет — int32 MaxCompressionBlockSize = FCompression::CompressMemoryBound(EntryCompressionMethod, Entry->CompressionBlockSize);
3942   Перебор — for (const FPakCompressedBlock& Block : Entry->CompressionBlocks)
3944     Записывает в MaxCompressionBlockSize значение FMath::Max<int32>(MaxCompressionBlockSize, IntCastChecked<int32>(Block.CompressedEnd - Block.CompressedStart))
3947   Объявляет — int64 WorkingSize = Entry->CompressionBlockSize + MaxCompressionBlockSize;
3948   Объявляет — uint8* PersistentBuffer = (uint8*)FMemory::Malloc(WorkingSize);
3950   Цикл — for (uint32 BlockIndex=0, BlockIndexNum=Entry->CompressionBlocks.Num(); BlockIndex < BlockIndexNum; ++BlockIndex)
3952     Объявляет — int64 CompressedBlockSize = Entry->CompressionBlocks[BlockIndex].CompressedEnd - Entry->CompressionBlocks[BlockIndex].CompressedStart;
3953     Вызывает PakReader->Seek(Entry->CompressionBlocks[BlockIndex].CompressedStart + (PakFile.GetInfo().HasRelativeCompressedChunkOffsets() ? Entry->Offset : 0))
3954     Объявляет — int64 SizeToRead = Entry->IsEncrypted() ? Align(CompressedBlockSize, FAES::AESBlockSize) : CompressedBlockSize;
3955     Вызывает PakReader->Serialize(PersistentBuffer, SizeToRead)
3957     Если (Entry->IsEncrypted())
3959       Объявляет — const FNamedAESKey* Key = InKeyChain.GetPrincipalEncryptionKey();
3960       Вызывает check(Key)
3961       Вызывает FAES::DecryptData(PersistentBuffer, SizeToRead, Key->Key)
3965     Объявляет — int32 ProcessedSize = Entry->CompressionBlockSize;
3966     Если (BlockIndex == BlockIndexNum - 1)
3968       Записывает в ProcessedSize значение Entry->UncompressedSize % Entry->CompressionBlockSize
3969       Если (!ProcessedSize)
3971         Записывает в ProcessedSize значение Entry->CompressionBlockSize
3976     Объявляет — uint32 TruncatedCompressedBlockSize = IntCastChecked<uint32>(CompressedBlockSize);
3977     Объявляет — const uint32 BlockCrc32 = FCrc::MemCrc32(PersistentBuffer, TruncatedCompressedBlockSize);
3978     Объявляет — const FString HexBytes = BytesToHex(PersistentBuffer,FMath::Min(TruncatedCompressedBlockSize,32U));
3979     Вызывает UE_LOG(LogPakFile, Display, TEXT("    Block:%-6d  ProcessedSize: %-6d  DecompressionRawSize: %-6" INT64_FMT "  Crc32: %-12u [%s...]"), BlockIndex, ProcessedSize, CompressedBlockSize, BlockCrc32, *HexBytes )
3982   Вызывает FMemory::Free(PersistentBuffer)
3983   Вызывает UE_LOGF(LogPakFile, Display, "" )
3987 Вызывает UE_LOGF(LogPakFile, Display, "done" )
3988 Возвращает true
```

<a id="sym-960370"></a>

## GeneratePIXMappingFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 3991 · function

```
bool GeneratePIXMappingFile(const TArray<FString> InPakFileList,const FString & OutputPath)
```

AST с фрагментами · строки 3991–4051

```
3993 Если (!InPakFileList.Num())
3995   Вызывает UE_LOGF(LogPakFile, Error, "Pak file list can not be empty.")
3996   Возвращает false
3999 Если (!FPaths::DirectoryExists(OutputPath))
4001   Вызывает UE_LOGF(LogPakFile, Error, "Output path doesn't exist.  Create %ls.", *OutputPath)
4002   Вызывает FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*OutputPath)
4005 Перебор — for (const FString& PakFileName : InPakFileList)
4008   Объявляет — FArchive* CSVFileWriter = nullptr;
4009   Объявляет — FString OutputMappingFilename = OutputPath / FPaths::GetBaseFilename(PakFileName) + TEXT(".csv");
4010   Если (!OutputMappingFilename.IsEmpty())
4012     Записывает в CSVFileWriter значение IFileManager::Get().CreateFileWriter(*OutputMappingFilename)
4013     Если (CSVFileWriter == nullptr)
4015       Вызывает UE_LOGF(LogPakFile, Error, "Unable to open csv file \"%ls\".", *OutputMappingFilename)
4016       Возвращает false
4020   Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *PakFileName, /*bIsSigned=*/ false);
4021   Объявляет — FPakFile& PakFile = *PakFilePtr;
4022   Если (!PakFile.IsValid())
4024     Вызывает UE_LOGF(LogPakFile, Error, "Failed to open %ls", *PakFileName)
4025     Возвращает false
4028   Вызывает CSVFileWriter->Logf(TEXT("%s"), *PakFileName)
4030   Объявляет — const FString PakFileMountPoint = PakFile.GetMountPoint();
4031   Объявляет — FSharedPakReader PakReader = PakFile.GetSharedReader(NULL);
4032   Если (!PakFile.HasFilenames())
4034     Вызывает UE_LOGF(LogPakFile, Error, "PakFiles were loaded without filenames, cannot generate PIX mapping file.")
4035     Возвращает false
4038   Цикл — for (FPakFile::FPakEntryIterator It(PakFile); It; ++It)
4040     Объявляет — const FPakEntry& Entry = It.Info();
4042     Вызывает CSVFileWriter->Logf(TEXT("0x%010" INT64_FMT ",0x%08" INT64_FMT ",%s"), Entry.Offset, Entry.Size, *(PakFileMountPoint / *It.TryGetFilename()))
4045   Вызывает CSVFileWriter->Close()
4046   Операция — delete CSVFileWriter
4047   Записывает в CSVFileWriter значение nullptr
4050 Возвращает true
```

<a id="sym-960371"></a>

## ExtractFilesFromPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4053 · function

```
bool ExtractFilesFromPak(const TCHAR * InPakFilename,TMap<FString,FFileInfo> & InFileHashes,const TCHAR * InDestPath,bool bUseMountPoint,const FKeyChain & InKeyChain,const FString * InFilter,TArray<FPakInputPair> * OutEntries,TArray<FPakInputPair> * OutDeletedEntries,FPakOrderMap * OutOrderMap,TArray<FGuid> * OutUsedEncryptionKeys,bool * OutAnyPakSigned)
```

AST · строки 4053–4273

```
4059 Объявляет — TArray<FString> PakFileList;
4060 Объявляет — FString PakFileDirectory = FPaths::GetPath(InPakFilename);
4062 Если (IFileManager::Get().FileExists(InPakFilename))
4064   Вызывает PakFileList.Add(*FPaths::GetCleanFilename(InPakFilename))
4066 Иначе
4068   Вызывает IFileManager::Get().FindFiles(PakFileList, *PakFileDirectory, *FPaths::GetCleanFilename(InPakFilename))
4071 Если (PakFileList.Num() == 0)
4074   Возвращает false
4077 Если (OutOrderMap)
4079   Если (PakFileList.Num() > 1)
4081     Вызывает UE_LOGF(LogPakFile, Error, "ExtractFilesFromPak: Collecting the order of the files in a pak is not implemented when multiple packs are specified by wildcard. " "ExtractFilesFromPak was called on '%ls', which matched %d pakfiles.", InPakFilename, PakFileList.Num())
4085     Возвращает false
4087   Вызывает OutOrderMap->Empty()
4091 Объявляет — bool bIncludeDeleted = (OutDeletedEntries != nullptr);
4093 Объявляет — const FString DestPath = FPaths::ConvertRelativePathToFull(InDestPath);
4094 Цикл — for (int32 PakFileIndex = 0; PakFileIndex < PakFileList.Num(); PakFileIndex++)
4096   Объявляет — FString PakFilename = PakFileDirectory + "\\" + PakFileList[PakFileIndex];
4097   Объявляет — int32 PakPriority = GetPakPriorityFromFilename(PakFilename);
4099   Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *PakFilename, /*bIsSigned=*/ false);
4100   Объявляет — FPakFile& PakFile = *PakFilePtr;
4101   Если (PakFile.IsValid())
4103     Если (OutUsedEncryptionKeys)
4105       Вызывает OutUsedEncryptionKeys->Add(PakFile.GetInfo().EncryptionKeyGuid)
4108     Если (OutAnyPakSigned && *OutAnyPakSigned == false)
4110       Объявляет — FString SignatureFile(FPaths::ChangeExtension(PakFilename, TEXT(".sig")));
4111       Если (FPaths::FileExists(SignatureFile))
4113         Записывает в *OutAnyPakSigned значение true
4117     Объявляет — FString PakMountPoint = bUseMountPoint ? PakFile.GetMountPoint().Replace(TEXT("../../../"), TEXT("")) : TEXT("");
4118     Если (!PakFile.HasFilenames())
4120       Вызывает UE_LOGF(LogPakFile, Error, "PakFiles were loaded without filenames, cannot extract.")
4121       Возвращает false
4124     Объявляет — FSharedPakReader PakReader = PakFile.GetSharedReader(NULL);
4125     Объявляет — const int64 BufferSize = 8 * 1024 * 1024;
4126     Объявляет — void* Buffer = FMemory::Malloc(BufferSize);
4127     Объявляет — int64 CompressionBufferSize = 0;
4128     Объявляет — uint8* PersistentCompressionBuffer = NULL;
4129     Объявляет — int32 ErrorCount = 0;
4130     Объявляет — int32 FileCount = 0;
4131     Объявляет — int32 ExtractedCount = 0;
4133     Цикл — for (FPakFile::FPakEntryIterator It(PakFile,bIncludeDeleted); It; ++It, ++FileCount)
4136       Объявляет — const FString& EntryFileName = *It.TryGetFilename();
4137       Объявляет — FFileInfo* HashFileInfo = InFileHashes.Find(EntryFileName);
4138       Если (HashFileInfo == nullptr || HashFileInfo->PatchIndex == PakPriority)
4140         Объявляет — FString DestFilename = FPaths::ConvertRelativePathToFull(DestPath / PakMountPoint / EntryFileName);
4142         Объявляет — const FPakEntry& Entry = It.Info();
4143         Если (Entry.IsDeleteRecord())
4145           Вызывает checkSlow(OutDeletedEntries)
4146           Вызывает UE_LOGF(LogPakFile, Display, "Found delete record for \"%ls\".", *EntryFileName)
4148           Объявляет — FPakInputPair DeleteRecord;
4149           Записывает в DeleteRecord.bIsDeleteRecord значение true
4150           Записывает в DeleteRecord.Source значение DestFilename
4151           Записывает в DeleteRecord.Dest значение PakFile.GetMountPoint() / EntryFileName
4152           Вызывает OutDeletedEntries->Add(DeleteRecord)
4153           Переходит к следующей итерации — continue;
4156         Если (InFilter && (!EntryFileName.MatchesWildcard(*InFilter)))
4158           Переходит к следующей итерации — continue;
4161         Если (!FPaths::IsUnderDirectory(DestFilename, DestPath))
4163           Объявляет — FString EntryPath = FPaths::GetPath(EntryFileName);
4164           Объявляет — uint64 EntryHash = FXxHash64::HashBuffer(*EntryPath, EntryPath.Len() * sizeof(TCHAR)).Hash;
4165           Объявляет — FString HashDir = FString::Printf(TEXT("%016llx"), EntryHash);
4166           Объявляет — FString SafeDestFilename = FPaths::ConvertRelativePathToFull(DestPath / HashDir / FPaths::GetCleanFilename(EntryFileName));
4167           Вызывает UE_LOGF(LogPakFile, Display, "Fixup extract path for \"%ls\": from \"%ls\" to \"%ls\"", *EntryFileName, *DestFilename, *SafeDestFilename)
4169           Записывает в DestFilename значение SafeDestFilename
4172         Вызывает PakReader->Seek(Entry.Offset)
4173         Объявляет — uint32 SerializedCrcTest = 0;
4174         Объявляет — FPakEntry EntryInfo;
4175         Вызывает EntryInfo.Serialize(PakReader.GetArchive(), PakFile.GetInfo().Version)
4176         Если (EntryInfo.IndexDataEquals(Entry))
4178           Объявляет — TUniquePtr<FArchive> FileHandle(IFileManager::Get().CreateFileWriter(*DestFilename));
4179           Если (FileHandle)
4181             Если (Entry.CompressionMethodIndex == 0)
4183               Вызывает BufferedCopyFile(*FileHandle, PakReader.GetArchive(), PakFile, Entry, Buffer, BufferSize, InKeyChain)
4185             Иначе
4187               Вызывает UncompressCopyFile(*FileHandle, PakReader.GetArchive(), Entry, PersistentCompressionBuffer, CompressionBufferSize, InKeyChain, PakFile)
4189             Вызывает UE_LOGF(LogPakFile, Display, "Extracted \"%ls\" to \"%ls\" Offset %lld.", *EntryFileName, *DestFilename, Entry.Offset)
4190             Операция — ExtractedCount++
4192             Если (OutOrderMap != nullptr)
4194               Вызывает OutOrderMap->AddOffset(PakFile.GetMountPoint() / EntryFileName, It.Info().Offset)
4197             Если (OutEntries != nullptr)
4199               Объявляет — FPakInputPair Input;
4201               Записывает в Input.Source значение DestFilename
4202               Вызывает FPaths::NormalizeFilename(Input.Source)
4204               Записывает в Input.Dest значение PakFile.GetMountPoint() / EntryFileName
4206               Записывает в Input.bNeedsCompression значение Entry.CompressionMethodIndex != 0
4207               Записывает в Input.bNeedEncryption значение Entry.IsEncrypted()
4209               Вызывает OutEntries->Add(Input)
4212           Иначе
4214             Вызывает UE_LOGF(LogPakFile, Error, "Unable to create file \"%ls\".", *DestFilename)
4215             Операция — ErrorCount++
4218         Иначе
4220           Вызывает UE_LOGF(LogPakFile, Error, "PakEntry mismatch for \"%ls\".", *EntryFileName)
4221           Операция — ErrorCount++
4225     Вызывает FMemory::Free(Buffer)
4226     Вызывает FMemory::Free(PersistentCompressionBuffer)
4228     Вызывает UE_LOGF(LogPakFile, Log, "Finished extracting %d (including %d errors).", ExtractedCount, ErrorCount)
4230   Иначе
4232     Объявляет — TMap<FString, uint64> IoStoreContainerOrderMap;
4233     Объявляет — bool bIoStoreContainerIsSigned;
4234     Если (!ExtractFilesFromIoStoreContainer( *PakFilename, InDestPath, InKeyChain, InFilter, OutOrderMap ? &IoStoreContainerOrderMap : nullptr, OutUsedEncryptionKeys, &bIoStoreContainerIsSigned))
4243       Вызывает UE_LOGF(LogPakFile, Error, "Unable to open pak file \"%ls\".", *PakFilename)
4244       Возвращает false
4247     Если (OutEntries)
4249       Вызывает UE_LOGF(LogPakFile, Warning, "Generating response files from IoStore containers is not supported.")
4252     Если (OutOrderMap)
4254       Перебор — for (const auto& KV : IoStoreContainerOrderMap)
4256         Вызывает OutOrderMap->AddOffset(KV.Key, KV.Value)
4260     Если (OutAnyPakSigned)
4262       Обновляет *OutAnyPakSigned операцией |= с bIoStoreContainerIsSigned
4267 Если (OutOrderMap)
4269   Вызывает OutOrderMap->ConvertOffsetsToOrder()
4272 Возвращает true
```

<a id="sym-960372"></a>

## CreateDiffRelativePathMap

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4275 · function

```
void CreateDiffRelativePathMap(TArray<FString> & FileNames,const FString & RootPath,TMap<FName,FString> & OutMap)
```

AST · строки 4275–4283

```
4277 Цикл — for (int32 i = 0; i < FileNames.Num(); ++i)
4279   Объявляет — const FString& FullPath = FileNames[i];
4280   Объявляет — FString RelativePath = FullPath.Mid(RootPath.Len());
4281   Вызывает OutMap.Add(FName(*RelativePath), FullPath)
```

<a id="sym-960373"></a>

## DumpPakInfo

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4285 · function

```
bool DumpPakInfo(const FString & InPakFilename,const FKeyChain & InKeyChain)
```

AST с фрагментами · строки 4285–4319

```
4287 Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *InPakFilename, /*bIsSigned=*/ false);
4288 Объявляет — FPakFile& PakFile = *PakFilePtr;
4290 Если (!PakFile.IsValid())
4292   Если (DumpIoStoreContainerInfo(*InPakFilename, InKeyChain))
4294     Возвращает true
4296   Иначе
4298     Возвращает false
4303 Объявляет — const FPakInfo& Info = PakFile.GetInfo();
4305 Вызывает UE_LOGF(LogPakFile, Display, "Pak File: %ls", *InPakFilename)
4306 Вызывает UE_LOGF(LogPakFile, Display, "    Version: %d", Info.Version)
4307 Вызывает UE_LOG(LogPakFile, Display, TEXT("    IndexOffset: %" INT64_FMT), Info.IndexOffset)
4308 Вызывает UE_LOG(LogPakFile, Display, TEXT("    IndexSize: %" INT64_FMT), Info.IndexSize)
4309 Вызывает UE_LOGF(LogPakFile, Display, "    IndexHash: %ls", *Info.IndexHash.ToString())
4310 Вызывает UE_LOGF(LogPakFile, Display, "    bEncryptedIndex: %d", Info.bEncryptedIndex)
4311 Вызывает UE_LOGF(LogPakFile, Display, "    EncryptionKeyGuid: %ls", *Info.EncryptionKeyGuid.ToString())
4312 Вызывает UE_LOGF(LogPakFile, Display, "    CompressionMethods:")
4313 Перебор — for (FName Method : Info.CompressionMethods)
4315   Вызывает UE_LOGF(LogPakFile, Display, "        %ls", *Method.ToString())
4318 Возвращает true
```

<a id="sym-960374"></a>

## DiffFilesInPaks

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4321 · function

```
bool DiffFilesInPaks(const FString & InPakFilename1,const FString & InPakFilename2,const bool bLogUniques1,const bool bLogUniques2,const FKeyChain & InKeyChain1,const FKeyChain & InKeyChain2)
```

AST с фрагментами · строки 4321–4475

```
4323 Объявляет — int32 NumUniquePAK1 = 0;
4324 Объявляет — int32 NumUniquePAK2 = 0;
4325 Объявляет — int32 NumDifferentContents = 0;
4326 Объявляет — int32 NumEqualContents = 0;
4328 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
4330 Объявляет — TRefCountPtr<FPakFile> PakFilePtr1 = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *InPakFilename1, /*bIsSigned=*/ false);
4331 Объявляет — FPakFile& PakFile1 = *PakFilePtr1;
4332 Объявляет — TRefCountPtr<FPakFile> PakFilePtr2 = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *InPakFilename2, /*bIsSigned=*/ false);
4333 Объявляет — FPakFile& PakFile2 = *PakFilePtr2;
4334 Если (PakFile1.IsValid() && PakFile2.IsValid())
4336   Вызывает UE_LOGF(LogPakFile, Log, "FileEventType, FileName, Size1, Size2")
4338   Если (!PakFile1.HasFilenames() || !PakFile2.HasFilenames())
4340     Вызывает UE_LOGF(LogPakFile, Error, "Pakfiles were loaded without Filenames, cannot diff.")
4341     Возвращает false
4344   Объявляет — FSharedPakReader PakReader1 = PakFile1.GetSharedReader(NULL);
4345   Объявляет — FSharedPakReader PakReader2 = PakFile2.GetSharedReader(NULL);
4347   Объявляет — const int64 BufferSize = 8 * 1024 * 1024;
4348   Объявляет — void* Buffer = FMemory::Malloc(BufferSize);
4349   Объявляет — int64 CompressionBufferSize = 0;
4350   Объявляет — uint8* PersistentCompressionBuffer = NULL;
4351   Объявляет — int32 ErrorCount = 0;
4352   Объявляет — int32 FileCount = 0;
4355   Цикл — for (FPakFile::FPakEntryIterator It(PakFile1); It; ++It, ++FileCount)
4357     Объявляет — const FString& PAK1FileName = *It.TryGetFilename();
4360     Объявляет — const FPakEntry& Entry1 = It.Info();
4361     Вызывает PakReader1->Seek(Entry1.Offset)
4363     Объявляет — FPakEntry EntryInfo1;
4364     Вызывает EntryInfo1.Serialize(PakReader1.GetArchive(), PakFile1.GetInfo().Version)
4366     Если (!EntryInfo1.IndexDataEquals(Entry1))
4368       Вызывает UE_LOGF(LogPakFile, Log, "PakEntry1Invalid, %ls, 0, 0", *PAK1FileName)
4369       Переходит к следующей итерации — continue;
4373     Объявляет — FPakEntry Entry2;
4374     Объявляет — FPakFile::EFindResult FoundEntry2 = PakFile2.Find(PakFile1.GetMountPoint() / PAK1FileName, &Entry2);
4375     Если (FoundEntry2 != FPakFile::EFindResult::Found)
4377       Операция — ++NumUniquePAK1
4378       Если (bLogUniques1)
4380         Вызывает UE_LOG(LogPakFile, Log, TEXT("UniqueToFirstPak, %s, %" INT64_FMT ", 0"), *PAK1FileName, EntryInfo1.UncompressedSize)
4382       Переходит к следующей итерации — continue;
4386     Вызывает PakReader2->Seek(Entry2.Offset)
4387     Объявляет — FPakEntry EntryInfo2;
4388     Вызывает EntryInfo2.Serialize(PakReader2.GetArchive(), PakFile2.GetInfo().Version)
4389     Если (!EntryInfo2.IndexDataEquals(Entry2))
4391       Вызывает UE_LOGF(LogPakFile, Log, "PakEntry2Invalid, %ls, 0, 0", *PAK1FileName)
4392       Переходит к следующей итерации — continue;
4392       Операция — ;
4396     Если (EntryInfo1.UncompressedSize != EntryInfo2.UncompressedSize)
4398       Вызывает UE_LOG(LogPakFile, Log, TEXT("FilesizeDifferent, %s, %" INT64_FMT ", %" INT64_FMT), *PAK1FileName, EntryInfo1.UncompressedSize, EntryInfo2.UncompressedSize)
4399       Переходит к следующей итерации — continue;
4404     Объявляет — FLargeMemoryWriter PAKWriter1(EntryInfo1.UncompressedSize);
4405     Объявляет — FLargeMemoryWriter PAKWriter2(EntryInfo2.UncompressedSize);
4407     Если (EntryInfo1.CompressionMethodIndex == 0)
4409       Вызывает BufferedCopyFile(PAKWriter1, PakReader1.GetArchive(), PakFile1, Entry1, Buffer, BufferSize, InKeyChain1)
4411     Иначе
4413       Вызывает UncompressCopyFile(PAKWriter1, PakReader1.GetArchive(), Entry1, PersistentCompressionBuffer, CompressionBufferSize, InKeyChain1, PakFile1)
4416     Если (EntryInfo2.CompressionMethodIndex == 0)
4418       Вызывает BufferedCopyFile(PAKWriter2, PakReader2.GetArchive(), PakFile2, Entry2, Buffer, BufferSize, InKeyChain2)
4420     Иначе
4422       Вызывает UncompressCopyFile(PAKWriter2, PakReader2.GetArchive(), Entry2, PersistentCompressionBuffer, CompressionBufferSize, InKeyChain2, PakFile2)
4425     Если (FMemory::Memcmp(PAKWriter1.GetData(), PAKWriter2.GetData(), EntryInfo1.UncompressedSize) != 0)
4427       Операция — ++NumDifferentContents
4428       Вызывает UE_LOG(LogPakFile, Log, TEXT("ContentsDifferent, %s, %" INT64_FMT ", %" INT64_FMT), *PAK1FileName, EntryInfo1.UncompressedSize, EntryInfo2.UncompressedSize)
4430     Иначе
4432       Операция — ++NumEqualContents
4438   Цикл — for (FPakFile::FPakEntryIterator It(PakFile2); It; ++It, ++FileCount)
4440     Объявляет — const FPakEntry& Entry2 = It.Info();
4441     Вызывает PakReader2->Seek(Entry2.Offset)
4443     Объявляет — FPakEntry EntryInfo2;
4444     Вызывает EntryInfo2.Serialize(PakReader2.GetArchive(), PakFile2.GetInfo().Version)
4446     Если (EntryInfo2.IndexDataEquals(Entry2))
4448       Объявляет — const FString& PAK2FileName = *It.TryGetFilename();
4449       Объявляет — FPakEntry Entry1;
4450       Объявляет — FPakFile::EFindResult FoundEntry1 = PakFile1.Find(PakFile2.GetMountPoint() / PAK2FileName, &Entry1);
4451       Если (FoundEntry1 != FPakFile::EFindResult::Found)
4453         Операция — ++NumUniquePAK2
4454         Если (bLogUniques2)
4456           Вызывает UE_LOG(LogPakFile, Log, TEXT("UniqueToSecondPak, %s, 0, %" INT64_FMT), *PAK2FileName, Entry2.UncompressedSize)
4458         Переходит к следующей итерации — continue;
4463   Вызывает FMemory::Free(Buffer)
4464   Записывает в Buffer значение nullptr
4466   Вызывает UE_LOGF(LogPakFile, Display, "Unique to first pak: %i, Unique to second pak: %i, Num Different: %i, NumEqual: %i", NumUniquePAK1, NumUniquePAK2, NumDifferentContents, NumEqualContents)
4467   Возвращает true
4469 Иначе
4469   Если (LegacyDiffIoStoreContainers(*InPakFilename1, *InPakFilename2, bLogUniques1, bLogUniques2, InKeyChain1, &InKeyChain2))
4471     Возвращает true
4474 Возвращает false
```

<a id="sym-960375"></a>

## GenerateHashForFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4477 · function

```
void GenerateHashForFile(uint8 * ByteBuffer,uint64 TotalSize,FFileInfo & FileHash)
```

AST · строки 4477–4483

```
4479 Объявляет — FMD5 FileHasher;
4480 Вызывает FileHasher.Update(ByteBuffer, TotalSize)
4481 Вызывает FileHasher.Final(FileHash.Hash)
4482 Записывает в FileHash.FileSize значение TotalSize
```

<a id="sym-960376"></a>

## GenerateHashForFile

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4485 · function

```
bool GenerateHashForFile(FString Filename,FFileInfo & FileHash)
```

AST · строки 4485–4505

```
4487 Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*Filename);
4489 Если ( File == NULL )
4490   Возвращает false
4492 Объявляет — uint64 TotalSize = File->TotalSize();
4494 Объявляет — uint8* ByteBuffer = new uint8[TotalSize];
4496 Вызывает File->Serialize(ByteBuffer, TotalSize)
4498 Операция — delete File
4499 Записывает в File значение NULL
4501 Вызывает GenerateHashForFile(ByteBuffer, TotalSize, FileHash)
4503 Операция — delete[] ByteBuffer
4504 Возвращает true
```

<a id="sym-960377"></a>

## GenerateHashesFromPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4507 · function

```
bool GenerateHashesFromPak(const TCHAR * InPakFilename,const TCHAR * InDestPakFilename,TMap<FString,FFileInfo> & FileHashes,bool bUseMountPoint,const FKeyChain & InKeyChain,int32 & OutLowestSourcePakVersion,TArray<FGuid> * OutUsedEncryptionKeys=nullptr)
```

AST · строки 4507–4648

```
4509 Записывает в OutLowestSourcePakVersion значение FPakInfo::PakFile_Version_Invalid
4512 Объявляет — TArray<FString> PakFileList;
4513 Вызывает IFileManager::Get().FindFiles(PakFileList, InPakFilename, true, false)
4515 Объявляет — FString PakFileDirectory = FPaths::GetPath(InPakFilename);
4517 Цикл — for (int32 PakFileIndex = 0; PakFileIndex < PakFileList.Num(); PakFileIndex++)
4519   Объявляет — FString PakFilename = PakFileDirectory + "\\" + PakFileList[PakFileIndex];
4521   Если (PakFilename.Equals(InDestPakFilename))
4523     Переходит к следующей итерации — continue;
4525   Объявляет — int32 PakPriority = GetPakPriorityFromFilename(PakFilename);
4526   Объявляет — int32 PakChunkIndex = GetPakChunkIndexFromFilename(PakFilename);
4528   Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *PakFilename, /*bIsSigned=*/ false);
4529   Объявляет — FPakFile& PakFile = *PakFilePtr;
4530   Если (PakFile.IsValid())
4532     Если (OutUsedEncryptionKeys != nullptr)
4534       Вызывает OutUsedEncryptionKeys->Add( PakFile.GetInfo().EncryptionKeyGuid)
4537     Объявляет — FString PakMountPoint = bUseMountPoint ? PakFile.GetMountPoint().Replace(TEXT("../../../"), TEXT("")) : TEXT("");
4538     Если (!PakFile.HasFilenames())
4540       Вызывает UE_LOGF(LogPakFile, Error, "Pakfiles were loaded without Filenames, cannot GenerateHashesFromPak.")
4541       Возвращает false
4544     Объявляет — FSharedPakReader PakReader = PakFile.GetSharedReader(NULL);
4545     Объявляет — const int64 BufferSize = 8 * 1024 * 1024;
4546     Объявляет — void* Buffer = FMemory::Malloc(BufferSize);
4547     Объявляет — int64 CompressionBufferSize = 0;
4548     Объявляет — uint8* PersistentCompressionBuffer = NULL;
4549     Объявляет — int32 ErrorCount = 0;
4550     Объявляет — int32 FileCount = 0;
4553     Если ( PakPriority != -1 )
4555       Записывает в OutLowestSourcePakVersion значение FMath::Min( OutLowestSourcePakVersion, PakFile.GetInfo().Version )
4558     Объявляет — const bool bIncludeDeleted = true;
4559     Цикл — for (FPakFile::FPakEntryIterator It(PakFile,bIncludeDeleted); It; ++It, ++FileCount)
4561       Объявляет — const FPakEntry& Entry = It.Info();
4562       Объявляет — FFileInfo FileHash = {};
4563       Объявляет — bool bEntryValid = false;
4565       Объявляет — FString FullFilename = PakMountPoint;
4566       Если (!FullFilename.IsEmpty() && !FullFilename.EndsWith("/"))
4568         Обновляет FullFilename операцией += с "/"
4570       Обновляет FullFilename операцией += с *It.TryGetFilename()
4572       Если (Entry.IsDeleteRecord())
4574         Записывает в FileHash.PatchIndex значение PakPriority
4575         Записывает в FileHash.bIsDeleteRecord значение true
4576         Записывает в FileHash.bForceInclude значение false
4577         Записывает в bEntryValid значение true
4579       Иначе
4581         Вызывает PakReader->Seek(Entry.Offset)
4582         Объявляет — uint32 SerializedCrcTest = 0;
4583         Объявляет — FPakEntry EntryInfo;
4584         Вызывает EntryInfo.Serialize(PakReader.GetArchive(), PakFile.GetInfo().Version)
4585         Если (EntryInfo.IndexDataEquals(Entry))
4588           Объявляет — FLargeMemoryWriter MemoryFile;
4589           Объявляет — FArchive* FileHandle = &MemoryFile;
4592           Если (Entry.CompressionMethodIndex == 0)
4594             Вызывает BufferedCopyFile(*FileHandle, PakReader.GetArchive(), PakFile, Entry, Buffer, BufferSize, InKeyChain)
4596           Иначе
4598             Вызывает UncompressCopyFile(*FileHandle, PakReader.GetArchive(), Entry, PersistentCompressionBuffer, CompressionBufferSize, InKeyChain, PakFile)
4601           Вызывает UE_LOGF(LogPakFile, Display, "Generated hash for \"%ls\"", *FullFilename)
4602           Вызывает GenerateHashForFile(MemoryFile.GetData(), MemoryFile.TotalSize(), FileHash)
4603           Записывает в FileHash.PatchIndex значение PakPriority
4604           Записывает в FileHash.bIsDeleteRecord значение false
4605           Записывает в FileHash.bForceInclude значение false
4606           Записывает в bEntryValid значение true
4615         Иначе
4617           Вызывает UE_LOGF(LogPakFile, Error, "Serialized hash mismatch for \"%ls\".", **It.TryGetFilename())
4618           Операция — ErrorCount++
4622       Если (bEntryValid)
4625         Если (!FileHashes.Contains(FullFilename))
4627           Вызывает FileHashes.Add(FullFilename, FileHash)
4629         Иначе
4629           Если (FileHashes[FullFilename].PatchIndex < FileHash.PatchIndex)
4631             Записывает в FileHashes[FullFilename] значение FileHash
4635     Вызывает FMemory::Free(Buffer)
4636     Вызывает FMemory::Free(PersistentCompressionBuffer)
4638     Вызывает UE_LOGF(LogPakFile, Log, "Finished extracting %d files (including %d errors).", FileCount, ErrorCount)
4640   Иначе
4642     Вызывает UE_LOGF(LogPakFile, Error, "Unable to open pak file \"%ls\".", *PakFilename)
4643     Возвращает false
4647 Возвращает true
```

<a id="sym-960378"></a>

## FileIsIdentical

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4650 · function

```
bool FileIsIdentical(FString SourceFile,FString DestFilename,const FFileInfo * Hash,int64 * DestSizeOut=nullptr)
```

AST с фрагментами · строки 4650–4702

```
4652 Объявляет — int64 SourceTotalSize = Hash ? Hash->FileSize : IFileManager::Get().FileSize(*SourceFile);
4653 Объявляет — int64 DestTotalSize = IFileManager::Get().FileSize(*DestFilename);
4655 Если (DestSizeOut != nullptr)
4657   Записывает в *DestSizeOut значение DestTotalSize
4660 Если (SourceTotalSize != DestTotalSize)
4663   Вызывает UE_LOG(LogPakFile, Display, TEXT("Source file size for %s %" INT64_FMT " bytes doesn't match %s %" INT64_FMT " bytes, did find %d"), *SourceFile, SourceTotalSize, *DestFilename, DestTotalSize, Hash ? 1 : 0)
4664   Возвращает false
4667 Объявляет — FFileInfo SourceFileHash;
4668 Если (!Hash)
4670   Если (GenerateHashForFile(SourceFile, SourceFileHash) == false)
4673     Вызывает UE_LOGF(LogPakFile, Display, "Source file size %ls doesn't exist will be included in build", *SourceFile)
4674     Возвращает false
4674     Операция — ;
4676   Иначе
4678     Вызывает UE_LOGF(LogPakFile, Warning, "Generated hash for file %ls but it should have been in the FileHashes array", *SourceFile)
4681 Иначе
4683   Записывает в SourceFileHash значение *Hash
4686 Объявляет — FFileInfo DestFileHash;
4687 Если (GenerateHashForFile(DestFilename, DestFileHash) == false)
4690   Вызывает UE_LOGF(LogPakFile, Display, "File was removed from destination cooked content %ls not included in patch", *DestFilename)
4691   Возвращает false
4694 Объявляет — int32 Diff = FMemory::Memcmp(&SourceFileHash.Hash, &DestFileHash.Hash, sizeof(DestFileHash.Hash));
4695 Если (Diff != 0)
4697   Вызывает UE_LOGF(LogPakFile, Display, "Source file hash for %ls doesn't match dest file hash %ls and will be included in patch", *SourceFile, *DestFilename)
4698   Возвращает false
4701 Возвращает true
```

<a id="sym-960379"></a>

## GetFragmentationPercentage

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4704 · function

```
float GetFragmentationPercentage(const TArray<FPakInputPair> & FilesToPak,const TBitArray<> & IncludeBitMask,int64 MaxAdjacentOrderDiff,bool bConsiderSecondaryFiles)
```

AST · строки 4704–4731

```
4706 Объявляет — uint64 PrevOrder = MAX_uint64;
4707 Объявляет — bool bPrevBit = false;
4708 Объявляет — int32 DiffCount = 0;
4709 Объявляет — int32 ConsideredCount = 0;
4710 Цикл — for (int32 i = 0; i < IncludeBitMask.Num(); i++)
4712   Если (!bConsiderSecondaryFiles && !FilesToPak[i].bIsInPrimaryOrder)
4714     Записывает в PrevOrder значение MAX_uint64
4715     Переходит к следующей итерации — continue;
4717   Объявляет — uint64 CurrentOrder = FilesToPak[i].SuggestedOrder;
4718   Объявляет — bool bCurrentBit = IncludeBitMask[i];
4719   Объявляет — uint64 OrderDiff = CurrentOrder - PrevOrder;
4720   Если (OrderDiff > (uint64)(MaxAdjacentOrderDiff) || bCurrentBit != bPrevBit)
4722     Операция — DiffCount++
4724   Операция — ConsideredCount++
4725   Записывает в PrevOrder значение CurrentOrder
4726   Записывает в bPrevBit значение bCurrentBit
4729 Операция — DiffCount--
4730 Возвращает ConsideredCount ? (100.0f * float(DiffCount) / float(ConsideredCount)) : 0
```

<a id="sym-960380"></a>

## ComputePatchSize

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4733 · function

```
int64 ComputePatchSize(const TArray<FPakInputPair> & FilesToPak,const TArray<int64> & FileSizes,TBitArray<> & IncludeFilesMask,int32 & OutFileCount)
```

AST · строки 4733–4746

```
4735 Объявляет — int64 TotalPatchSize = 0;
4736 Записывает в OutFileCount значение 0
4737 Цикл — for (int i = 0; i < FilesToPak.Num(); i++)
4739   Если (IncludeFilesMask[i])
4741     Операция — OutFileCount++
4742     Обновляет TotalPatchSize операцией += с FileSizes[i]
4745 Возвращает TotalPatchSize
```

<a id="sym-960381"></a>

## AddOrphanedFiles

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4748 · function

```
int32 AddOrphanedFiles(const TArray<FPakInputPair> & FilesToPak,const TArray<int64> & FileSizes,const TArray<int32> & UAssetToUexpMapping,TBitArray<> & IncludeFilesMask,int64 & OutSizeIncrease)
```

AST · строки 4748–4781

```
4750 Объявляет — int32 UExpCount = 0;
4751 Объявляет — int32 UAssetCount = 0;
4752 Объявляет — int32 FilesAddedCount = 0;
4753 Записывает в OutSizeIncrease значение 0
4755 Цикл — for (int i = 0; i < FilesToPak.Num(); i++)
4757   Объявляет — int32 CounterpartFileIndex = UAssetToUexpMapping[i];
4758   Если (CounterpartFileIndex != -1)
4760     Объявляет — const FPakInputPair& File = FilesToPak[i];
4761     Объявляет — const FPakInputPair& CounterpartFile = FilesToPak[CounterpartFileIndex];
4762     Если (IncludeFilesMask[i] != IncludeFilesMask[CounterpartFileIndex])
4764       Если (!IncludeFilesMask[i])
4767         Записывает в IncludeFilesMask[i] значение true
4768         Обновляет OutSizeIncrease операцией += с FileSizes[i]
4770       Иначе
4773         Записывает в IncludeFilesMask[CounterpartFileIndex] значение true
4774         Обновляет OutSizeIncrease операцией += с FileSizes[CounterpartFileIndex]
4776       Операция — FilesAddedCount++
4780 Возвращает FilesAddedCount
```

<a id="sym-960382"></a>

## DoGapFillingIteration

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4784 · function

```
bool DoGapFillingIteration(const TArray<FPakInputPair> & FilesToPak,const TArray<int64> & FileSizes,const TArray<int32> & UAssetToUexpMapping,TBitArray<> & InOutIncludeFilesMask,int64 MaxGapSizeBytes,int64 MaxAdjacentOrderDiff,bool bForce,int64 MaxPatchSize=0,bool bFillPrimaryOrderFiles=true,bool bFillSecondaryOrderFiles=true)
```

AST с фрагментами · строки 4784–4891

```
4786 Объявляет — TBitArray<> IncludeFilesMask = InOutIncludeFilesMask;
4788 Объявляет — float FragmentationPercentageOriginal = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, MaxAdjacentOrderDiff, true);
4790 Объявляет — int64 SizeIncrease = 0;
4791 Объявляет — int64 CurrentOffset = 0;
4792 Объявляет — int64 CurrentPatchOffset = 0;
4793 Объявляет — int64 CurrentGapSize = 0;
4794 Объявляет — bool bPrevKeepFile = false;
4795 Объявляет — uint64 PrevOrder = MAX_uint64;
4796 Объявляет — int32 OriginalKeepCount = 0;
4797 Объявляет — int32 LastKeepIndex = -1;
4798 Объявляет — bool bCurrentGapIsUnbroken = true;
4799 Объявляет — int32 PatchFilesAddedCount = 0;
4800 Цикл — for (int i = 0; i < FilesToPak.Num(); i++)
4802   Объявляет — bool bKeepFile = IncludeFilesMask[i];
4803   Объявляет — const FPakInputPair& File = FilesToPak[i];
4804   Объявляет — uint64 Order = File.SuggestedOrder;
4807   Если (Order == MAX_uint64 || (File.bIsInPrimaryOrder && !bFillPrimaryOrderFiles) || (!File.bIsInPrimaryOrder && !bFillSecondaryOrderFiles))
4809     Переходит к следующей итерации — continue;
4811   Обновляет CurrentOffset операцией += с FileSizes[i]
4812   Если (bKeepFile)
4814     Операция — OriginalKeepCount++
4815     Записывает в CurrentPatchOffset значение CurrentOffset
4817   Иначе
4819     Если (OriginalKeepCount > 0)
4821       Записывает в CurrentGapSize значение CurrentOffset - CurrentPatchOffset
4826   Объявляет — uint64 OrderDiff = Order - PrevOrder;
4827   Если (bCurrentGapIsUnbroken && OrderDiff > uint64(MaxAdjacentOrderDiff))
4829     Записывает в bCurrentGapIsUnbroken значение false
4833   Если (bKeepFile && !bPrevKeepFile && CurrentGapSize > 0)
4835     Если (CurrentGapSize <= MaxGapSizeBytes)
4837       Если (bCurrentGapIsUnbroken)
4840         Цикл — for (int j = LastKeepIndex + 1; j < i; j++)
4842           Записывает в IncludeFilesMask[j] значение true
4843           Обновляет SizeIncrease операцией += с FileSizes[j]
4844           Операция — PatchFilesAddedCount++
4848     Записывает в bCurrentGapIsUnbroken значение true
4850   Записывает в bPrevKeepFile значение bKeepFile
4851   Если (bKeepFile)
4853     Записывает в LastKeepIndex значение i
4855   Записывает в PrevOrder значение Order
4858 Ветка препроцессора — #if GUARANTEE_UASSET_AND_UEXP_IN_SAME_PAK
4859   Объявляет — int64 OrphanedFilesSizeIncrease = 0;
4860   Объявляет — int32 OrphanedFileCount = AddOrphanedFiles(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, OrphanedFilesSizeIncrease);
4863 Объявляет — int32 PatchFileCount = 0;
4864 Объявляет — int64 PatchSize = ComputePatchSize(FilesToPak, FileSizes, IncludeFilesMask, PatchFileCount);
4866 Объявляет — FString PrefixString = TEXT("");
4867 Если (bFillPrimaryOrderFiles && !bFillSecondaryOrderFiles)
4869   Записывает в PrefixString значение TEXT("[PRIMARY]")
4871 Иначе
4871   Если (bFillSecondaryOrderFiles && !bFillPrimaryOrderFiles)
4873     Записывает в PrefixString значение TEXT("[SECONDARY]")
4875 Если (PatchSize > MaxPatchSize && !bForce)
4877   Вызывает UE_LOG(LogPakFile, SEEK_OPT_VERBOSITY, TEXT("Patch seek optimization step %s - Gap size: %" INT64_FMT "KB - FAILED (patch too big)"), *PrefixString, MaxGapSizeBytes / 1024)
4878   Возвращает false
4882 Объявляет — float FragmentationPercentageAfterGapFill = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, MaxAdjacentOrderDiff, true);
4883 Если (FragmentationPercentageAfterGapFill >= FragmentationPercentageOriginal && !bForce)
4885   Вызывает UE_LOG(LogPakFile, SEEK_OPT_VERBOSITY, TEXT("Patch seek optimization step %s - Gap size: %" INT64_FMT "KB - FAILED (contiguous block count didn't improve)"), *PrefixString, MaxGapSizeBytes / 1024)
4886   Возвращает false
4888 Записывает в InOutIncludeFilesMask значение IncludeFilesMask
4889 Вызывает UE_LOG(LogPakFile, SEEK_OPT_VERBOSITY, TEXT("Patch seek optimization step %s - Gap size: %" INT64_FMT "KB - SUCCEEDED"), *PrefixString, MaxGapSizeBytes / 1024)
4890 Возвращает true
```

<a id="sym-960383"></a>

## DoIncrementalGapFilling

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4893 · function

```
bool DoIncrementalGapFilling(const TArray<FPakInputPair> & FilesToPak,const TArray<int64> & FileSizes,const TArray<int32> & UAssetToUexpMapping,TBitArray<> & IncludeFilesMask,int64 MinGapSize,int64 MaxGapSize,int64 MaxAdjacentOrderDiff,bool bFillPrimaryOrderFiles,bool bFillSecondaryOrderFiles,int64 MaxPatchSize)
```

AST · строки 4893–4912

```
4895 Объявляет — int64 GapSize = MinGapSize;
4896 Объявляет — bool bSuccess = false;
4897 Цикл с условием — while (GapSize <= MaxGapSize)
4899   Если (DoGapFillingIteration(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, GapSize, MaxAdjacentOrderDiff, false, MaxPatchSize, bFillPrimaryOrderFiles, bFillSecondaryOrderFiles))
4901     Записывает в bSuccess значение true
4903   Иначе
4906     Обновляет bSuccess операцией |= с DoGapFillingIteration(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, (int64)((double)GapSize*0.75), MaxAdjacentOrderDiff, false, MaxPatchSize, bFillPrimaryOrderFiles, bFillSecondaryOrderFiles)
4907     Выходит из ближайшего цикла или switch — break;
4909   Обновляет GapSize операцией *= с 2
4911 Возвращает bSuccess
```

<a id="sym-960384"></a>

## ApplyGapFilling

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4914 · function

```
void ApplyGapFilling(const TArray<FPakInputPair> & FilesToPak,const TArray<int64> & FileSizes,const TArray<int32> & UAssetToUexpMapping,TBitArray<> & IncludeFilesMask,const FPatchSeekOptParams & SeekOptParams)
```

AST · строки 4914–4982

```
4916 Вызывает UE_CLOGF(SeekOptParams.MaxGapSize == 0, LogPakFile, Fatal, "ApplyGapFilling requires MaxGapSize > 0")
4917 Вызывает check(SeekOptParams.MaxGapSize > 0)
4918 Объявляет — float FragmentationPercentageOriginal = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, SeekOptParams.MaxAdjacentOrderDiff, true);
4919 Объявляет — float FragmentationPercentageOriginalPrimary = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, SeekOptParams.MaxAdjacentOrderDiff, false);
4920 Объявляет — int32 OriginalPatchFileCount = 0;
4921 Объявляет — int64 OriginalPatchSize = ComputePatchSize(FilesToPak, FileSizes, IncludeFilesMask, OriginalPatchFileCount);
4922 Объявляет — int64 IncrementalMaxPatchSize = int64(double(OriginalPatchSize) + double(OriginalPatchSize) * double(SeekOptParams.MaxInflationPercent) * 0.01);
4923 Объявляет — int64 MinIncrementalGapSize = 4 * 1024;
4925 Объявляет — ESeekOptMode SeekOptMode = SeekOptParams.Mode;
4926 Выбор ветви — switch (SeekOptMode)
4928   Ветка ESeekOptMode::OnePass
4930     Вызывает DoGapFillingIteration(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, SeekOptParams.MaxGapSize, SeekOptParams.MaxAdjacentOrderDiff, true)
4932     Выходит из ближайшего цикла или switch — break;
4933   Ветка ESeekOptMode::Incremental
4934   Ветка ESeekOptMode::Incremental_OnlyPrimaryOrder
4936     Вызывает UE_CLOGF(SeekOptParams.MaxInflationPercent == 0.0f, LogPakFile, Fatal, "ESeekOptMode::Incremental* requires MaxInflationPercent > 0.0")
4937     Объявляет — bool bFillSecondaryOrderFiles = (SeekOptParams.Mode == ESeekOptMode::Incremental);
4938     Вызывает DoIncrementalGapFilling(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, MinIncrementalGapSize, SeekOptParams.MaxGapSize, SeekOptParams.MaxAdjacentOrderDiff, true, bFillSecondaryOrderFiles, IncrementalMaxPatchSize)
4940     Выходит из ближайшего цикла или switch — break;
4941   Ветка ESeekOptMode::Incremental_PrimaryThenSecondary
4943     Вызывает UE_CLOGF(SeekOptParams.MaxInflationPercent == 0.0f, LogPakFile, Fatal, "ESeekOptMode::Incremental* requires MaxInflationPercent > 0.0")
4944     Объявляет — int64 PassMaxPatchSize[3];
4945     Записывает в PassMaxPatchSize[0] значение OriginalPatchSize + (int64)((double)(IncrementalMaxPatchSize - OriginalPatchSize) * 0.9)
4946     Записывает в PassMaxPatchSize[1] значение IncrementalMaxPatchSize
4947     Записывает в PassMaxPatchSize[2] значение IncrementalMaxPatchSize
4948     Цикл — for (int32 i = 0; i < 3; i++)
4950       Объявляет — bool bFillPrimaryOrderFiles = (i == 0) || (i == 2);
4951       Объявляет — bool bFillSecondaryOrderFiles = (i == 1);
4952       Вызывает DoIncrementalGapFilling(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, MinIncrementalGapSize, SeekOptParams.MaxGapSize, SeekOptParams.MaxAdjacentOrderDiff, bFillPrimaryOrderFiles, bFillSecondaryOrderFiles, PassMaxPatchSize[i])
4955     Выходит из ближайшего цикла или switch — break;
4958 Объявляет — int32 NewPatchFileCount = 0;
4959 Объявляет — int64 NewPatchSize = ComputePatchSize(FilesToPak, FileSizes, IncludeFilesMask, NewPatchFileCount);
4961 Объявляет — double OriginalSizeMB = double(OriginalPatchSize) / 1024.0 / 1024.0;
4962 Объявляет — double SizeIncreaseMB = double(NewPatchSize - OriginalPatchSize) / 1024.0 / 1024.0;
4963 Объявляет — double TotalSizeMB = OriginalSizeMB + SizeIncreaseMB;
4964 Объявляет — double SizeIncreasePercent = 100.0 * SizeIncreaseMB / OriginalSizeMB;
4965 Если (NewPatchFileCount == OriginalPatchSize)
4967   Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Patch seek optimization did not modify patch pak size (no additional files added)")
4969 Иначе
4971   Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Patch seek optimization increased estimated patch pak size from %.2fMB to %.2fMB (+%.1f%%)", OriginalSizeMB, TotalSizeMB, SizeIncreasePercent)
4972   Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Total files added : %d (from %d)", NewPatchFileCount - OriginalPatchFileCount, OriginalPatchFileCount)
4976 Объявляет — float FragmentationPercentageNew = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, SeekOptParams.MaxAdjacentOrderDiff, true);
4977 Объявляет — float FragmentationPercentageNewPrimary = GetFragmentationPercentage(FilesToPak, IncludeFilesMask, SeekOptParams.MaxAdjacentOrderDiff, false);
4978 Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Fragmentation pre-optimization: %.2f%%", FragmentationPercentageOriginal)
4979 Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Fragmentation final: %.2f%%", FragmentationPercentageNew)
4980 Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Fragmentation pre-optimization (primary files): %.2f%%", FragmentationPercentageOriginalPrimary)
4981 Вызывает UE_LOGF(LogPakFile, SEEK_OPT_VERBOSITY, "Fragmentation final (primary files): %.2f%%", FragmentationPercentageNewPrimary)
```

<a id="sym-960385"></a>

## RemoveIdenticalFiles

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 4984 · function

```
void RemoveIdenticalFiles(TArray<FPakInputPair> & FilesToPak,const FString & SourceDirectory,const TMap<FString,FFileInfo> & FileHashes,const FPatchSeekOptParams & SeekOptParams,const FString ChangedFilesOutputFilename)
```

AST · строки 4984–5136

```
4986 Объявляет — FArchive* ChangedFilesArchive = nullptr;
4987 Если (ChangedFilesOutputFilename.IsEmpty() == false)
4989   Записывает в ChangedFilesArchive значение IFileManager::Get().CreateFileWriter(*ChangedFilesOutputFilename)
4992 Объявляет — FString HashFilename = SourceDirectory / TEXT("Hashes.txt");
4994 Если (IFileManager::Get().FileExists(*HashFilename) )
4996   Объявляет — FString EntireFile;
4997   Вызывает FFileHelper::LoadFileToString(EntireFile, *HashFilename)
5000 Объявляет — TBitArray<> IncludeFilesMask;
5001 Вызывает IncludeFilesMask.Add(true, FilesToPak.Num())
5003 Объявляет — TMap<FString, int32> SourceFileToIndex;
5004 Цикл — for (int i = 0; i < FilesToPak.Num(); i++)
5006   Вызывает SourceFileToIndex.Add(FilesToPak[i].Source, i)
5010 Объявляет — TArray<int32> UAssetToUexpMapping;
5011 Вызывает UAssetToUexpMapping.Empty(FilesToPak.Num())
5012 Цикл — for (int i = 0; i<FilesToPak.Num(); i++)
5014   Вызывает UAssetToUexpMapping.Add(-1)
5017 Вызывает ParallelFor(FilesToPak.Num(), [&FilesToPak, &SourceFileToIndex, &UAssetToUexpMapping](int32 Idx) { const auto& NewFile = FilesToPak[Idx]; FString Ext(FPaths::GetExtension(FilesToPak[Idx].Source)); if (Ext.Equals("uasset", ESearchCase::IgnoreCase) || Ext.Equals("umap", ESearchCase::IgnoreCase)) { FString UexpDestFilename = FPaths::ChangeExtension(NewFile.Source, "uexp"); int32* UexpIndexPtr = SourceFileToIndex.Find(UexpDestFilename); if (UexpIndexPtr) { UAssetToUexpMapping[*UexpIndexPtr] = Idx; UAssetToUexpMapping[Idx] = *UexpIndexPtr; } } })
5032 Объявляет — TArray<int64> FileSizes;
5033 Вызывает FileSizes.AddDefaulted(FilesToPak.Num())
5035 Объявляет — TArray<FString> ChangedFilesArchiveArray;
5036 Вызывает ChangedFilesArchiveArray.SetNum(FilesToPak.Num())
5038 Вызывает ParallelFor(FilesToPak.Num(), [SourceDirectory, ChangedFilesArchive, &FilesToPak, &FileHashes, &FileSizes, &IncludeFilesMask, &ChangedFilesArchiveArray](int32 Idx) { const auto& NewFile = FilesToPak[Idx]; if (NewFile.bIsDeleteRecord) { return; } FString SourceFileNoMountPoint = NewFile.Dest.Replace(TEXT("../../../"), TEXT("")); FString SourceFilename = SourceDirectory / SourceFileNoMountPoint; const FFileInfo* FoundFileHash = FileHashes.Find(SourceFileNoMountPoint); if (!FoundFileHash) { FoundFileHash = FileHashes.Find(NewFile.Dest); } if (!FoundFileHash) { UE_LOGF(LogPakFile, Display, "Didn't find hash for %ls No mount %ls", *SourceFilename, *SourceFileNoMountPoint); } #if GUARANTEE_UASSET_AND_UEXP_IN_SAME_PAK // uexp files are always handled with their corresponding uasset file bool bForceInclude = false; if (!FPaths::GetExtension(SourceFilename).Equals("uexp", ESearchCase::IgnoreCase)) { bForceInclude = FoundFileHash && FoundFileHash->bForceInclude; } #else bool bForceInclude = FoundFileHash && FoundFileHash->bForceInclude; #endif FString DestFilename = NewFile.Source; bool bFileIsIdentical = FileIsIdentical(SourceFilename, DestFilename, FoundFileHash, &FileSizes[Idx]); if (ChangedFilesArchive && !bFileIsIdentical) { ChangedFilesArchiveArray[Idx] = DestFilename; } if (!bForceInclude && bFileIsIdentical) { UE_LOGF(LogPakFile, Display, "Source file %ls matches dest file %ls and will not be included in patch", *SourceFilename, *DestFilename); // remove from the files to pak list IncludeFilesMask[Idx] = false; } })
5085 Если (ChangedFilesArchive)
5087   Перебор — for (const FString& Log : ChangedFilesArchiveArray)
5089     Если (!Log.IsEmpty())
5091       Вызывает ChangedFilesArchive->Logf(TEXT("%s\n"), *Log)
5097 Ветка препроцессора — #if GUARANTEE_UASSET_AND_UEXP_IN_SAME_PAK
5098   Вызывает ParallelFor(FilesToPak.Num(), [&FilesToPak, &UAssetToUexpMapping, &IncludeFilesMask](int32 Idx) { int32 CounterpartFileIndex = UAssetToUexpMapping[Idx]; if (CounterpartFileIndex != -1) { if (IncludeFilesMask[Idx] != IncludeFilesMask[CounterpartFileIndex]) { UE_LOGF(LogPakFile, Display, "One of %ls and %ls is different from source, so both will be included in patch", *FilesToPak[Idx].Source, *FilesToPak[CounterpartFileIndex].Source); IncludeFilesMask[Idx] = true; IncludeFilesMask[CounterpartFileIndex] = true; } } })
5113 Если (SeekOptParams.Mode != ESeekOptMode::None)
5115   Вызывает ApplyGapFilling(FilesToPak, FileSizes, UAssetToUexpMapping, IncludeFilesMask, SeekOptParams)
5119 Объявляет — int32 WriteIndex = 0;
5120 Цикл — for ( int ReadIndex=0; ReadIndex<IncludeFilesMask.Num(); ReadIndex++)
5122   Если (IncludeFilesMask[ReadIndex])
5124     Записывает в FilesToPak[WriteIndex++] значение FilesToPak[ReadIndex]
5127 Объявляет — int NumToRemove = FilesToPak.Num() - WriteIndex;
5128 Вызывает FilesToPak.RemoveAt(WriteIndex, NumToRemove, EAllowShrinking::Yes)
5130 Если (ChangedFilesArchive)
5132   Вызывает ChangedFilesArchive->Close()
5133   Операция — delete ChangedFilesArchive
5134   Записывает в ChangedFilesArchive значение nullptr
```

<a id="sym-960386"></a>

## RemoveIdenticalFiles::__anone0a6ee140f02

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5018 · function

```
RemoveIdenticalFiles::__anone0a6ee140f02(int32 Idx)
```

Лямбда AST · строки 5018–5031

```
5017 Захват лямбды — [&FilesToPak, &SourceFileToIndex, &UAssetToUexpMapping]
5019 Объявляет — const auto& NewFile = FilesToPak[Idx];
5020 Объявляет — FString Ext(FPaths::GetExtension(FilesToPak[Idx].Source));
5021 Если (Ext.Equals("uasset", ESearchCase::IgnoreCase) || Ext.Equals("umap", ESearchCase::IgnoreCase))
5023   Объявляет — FString UexpDestFilename = FPaths::ChangeExtension(NewFile.Source, "uexp");
5024   Объявляет — int32* UexpIndexPtr = SourceFileToIndex.Find(UexpDestFilename);
5025   Если (UexpIndexPtr)
5027     Записывает в UAssetToUexpMapping[*UexpIndexPtr] значение Idx
5028     Записывает в UAssetToUexpMapping[Idx] значение *UexpIndexPtr
```

<a id="sym-960387"></a>

## RemoveIdenticalFiles::__anone0a6ee141002

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5039 · function

```
RemoveIdenticalFiles::__anone0a6ee141002(int32 Idx)
```

Лямбда AST · строки 5039–5084

```
5038 Захват лямбды — [SourceDirectory, ChangedFilesArchive, &FilesToPak, &FileHashes, &FileSizes, &IncludeFilesMask, &ChangedFilesArchiveArray]
5040 Объявляет — const auto& NewFile = FilesToPak[Idx];
5041 Если (NewFile.bIsDeleteRecord)
5043   Завершает вызов без значения
5045 Объявляет — FString SourceFileNoMountPoint = NewFile.Dest.Replace(TEXT("../../../"), TEXT(""));
5046 Объявляет — FString SourceFilename = SourceDirectory / SourceFileNoMountPoint;
5048 Объявляет — const FFileInfo* FoundFileHash = FileHashes.Find(SourceFileNoMountPoint);
5049 Если (!FoundFileHash)
5051   Записывает в FoundFileHash значение FileHashes.Find(NewFile.Dest)
5054 Если (!FoundFileHash)
5056   Вызывает UE_LOGF(LogPakFile, Display, "Didn't find hash for %ls No mount %ls", *SourceFilename, *SourceFileNoMountPoint)
5059 Ветка препроцессора — #if GUARANTEE_UASSET_AND_UEXP_IN_SAME_PAK
5061   Объявляет — bool bForceInclude = false;
5062   Если (!FPaths::GetExtension(SourceFilename).Equals("uexp", ESearchCase::IgnoreCase))
5064     Записывает в bForceInclude значение FoundFileHash && FoundFileHash->bForceInclude
5066   Ветка препроцессора — #else
5067     Объявляет — bool bForceInclude = FoundFileHash && FoundFileHash->bForceInclude;
5070 Объявляет — FString DestFilename = NewFile.Source;
5071 Объявляет — bool bFileIsIdentical = FileIsIdentical(SourceFilename, DestFilename, FoundFileHash, &FileSizes[Idx]);
5073 Если (ChangedFilesArchive && !bFileIsIdentical)
5075   Записывает в ChangedFilesArchiveArray[Idx] значение DestFilename
5078 Если (!bForceInclude && bFileIsIdentical)
5080   Вызывает UE_LOGF(LogPakFile, Display, "Source file %ls matches dest file %ls and will not be included in patch", *SourceFilename, *DestFilename)
5082   Записывает в IncludeFilesMask[Idx] значение false
```

<a id="sym-960388"></a>

## RemoveIdenticalFiles::__anone0a6ee141102

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5099 · function

```
RemoveIdenticalFiles::__anone0a6ee141102(int32 Idx)
```

Лямбда AST · строки 5099–5110

```
5098 Захват лямбды — [&FilesToPak, &UAssetToUexpMapping, &IncludeFilesMask]
5100 Объявляет — int32 CounterpartFileIndex = UAssetToUexpMapping[Idx];
5101 Если (CounterpartFileIndex != -1)
5103   Если (IncludeFilesMask[Idx] != IncludeFilesMask[CounterpartFileIndex])
5105     Вызывает UE_LOGF(LogPakFile, Display, "One of %ls and %ls is different from source, so both will be included in patch", *FilesToPak[Idx].Source, *FilesToPak[CounterpartFileIndex].Source)
5106     Записывает в IncludeFilesMask[Idx] значение true
5107     Записывает в IncludeFilesMask[CounterpartFileIndex] значение true
```

<a id="sym-960389"></a>

## ProcessLegacyFileMoves

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5138 · function

```
void ProcessLegacyFileMoves(TArray<FPakInputPair> & InDeleteRecords,TMap<FString,FFileInfo> & InExistingPackagedFileHashes,const FString & InInputPath,const TArray<FPakInputPair> & InFilesToPak,int32 CurrentPatchChunkIndex)
```

AST · строки 5138–5278

```
5140 Объявляет — double StartTime = FPlatformTime::Seconds();
5143 Объявляет — TArray<FString> PakFileList;
5144 Вызывает IFileManager::Get().FindFiles(PakFileList, *InInputPath, TEXT(".pak") )
5145 Если ( PakFileList.Num() == 0 )
5147   Вызывает UE_LOGF( LogPakFile, Error, "No pak files searching \"%ls\"", *InInputPath )
5148   Завершает вызов без значения
5151 Операция — struct FFileChunkRevisionInfo { FString PakFilename; int32 PakPriority; int32 PakChunkIndex; int32 PakVersion; }
5158 Объявляет — TMap<FString, FFileChunkRevisionInfo> DeletedFileRevisions;
5159 Объявляет — TMap<FString, FFileChunkRevisionInfo> RequiredFileRevisions;
5161 Объявляет — TSet<FString> DeleteRecordSourceNames;
5162 Перебор — for (const FPakInputPair& DeleteRecord : InDeleteRecords)
5164   Вызывает DeleteRecordSourceNames.Add(DeleteRecord.Source)
5167 Объявляет — TSet<FString> FilesToPakDestNames;
5168 Перебор — for (const FPakInputPair& FileToPak : InFilesToPak)
5170   Вызывает FilesToPakDestNames.Add(FileToPak.Dest)
5173 Цикл — for (int32 PakFileIndex = 0; PakFileIndex < PakFileList.Num(); PakFileIndex++)
5175   Объявляет — FString PakFilename = InInputPath + "\\" + PakFileList[PakFileIndex];
5176   Объявляет — int32 PakPriority = GetPakPriorityFromFilename(PakFilename);
5177   Объявляет — int32 PakChunkIndex = GetPakChunkIndexFromFilename(PakFilename);
5179   Вызывает UE_LOGF(LogPakFile, Display, "Checking old pak file \"%ls\" Pri:%d Chunk:%d.", *PakFilename, PakPriority, PakChunkIndex )
5182   Объявляет — TRefCountPtr<FPakFile> PakFilePtr = MakeRefCount<FPakFile>(&FPlatformFileManager::Get().GetPlatformFile(), *PakFilename, /*bIsSigned=*/ false);
5183   Объявляет — FPakFile& PakFile = *PakFilePtr;
5184   Если (PakFile.IsValid())
5186     Объявляет — FString PakMountPoint = PakFile.GetMountPoint().Replace(TEXT("../../../"), TEXT(""));
5188     Объявляет — const bool bIncludeDeleted = true;
5189     Если (!PakFile.HasFilenames())
5191       Вызывает UE_LOGF(LogPakFile, Error, "Pakfiles were loaded without Filenames, cannot ProcessLegacyFileMoves.")
5192       Завершает вызов без значения
5194     Цикл — for (FPakFile::FPakEntryIterator It(PakFile,bIncludeDeleted); It; ++It)
5196       Объявляет — FString AssetName = PakMountPoint;
5197       Если (!AssetName.IsEmpty() && !AssetName.EndsWith("/"))
5199         Обновляет AssetName операцией += с "/"
5201       Обновляет AssetName операцией += с *It.TryGetFilename()
5203       Объявляет — bool bHasNewDeleteRecord = DeleteRecordSourceNames.Contains(AssetName);
5205       Объявляет — FFileChunkRevisionInfo Revision;
5206       Записывает в Revision.PakFilename значение PakFileList[PakFileIndex]
5207       Записывает в Revision.PakPriority значение PakPriority
5208       Записывает в Revision.PakChunkIndex значение PakChunkIndex
5209       Записывает в Revision.PakVersion значение PakFile.GetInfo().Version
5211       Объявляет — TMap<FString, FFileChunkRevisionInfo>* DestList = nullptr;
5213       Если ( bHasNewDeleteRecord )
5215         Записывает в DestList значение &DeletedFileRevisions
5217       Иначе
5217         Если ( InExistingPackagedFileHashes.Contains(AssetName) )
5219           Объявляет — FString DestAssetName = TEXT("../../../") + AssetName;
5220           Объявляет — bool bRequiredFile = FilesToPakDestNames.Contains(DestAssetName);
5222           Если (bRequiredFile)
5224             Записывает в DestList значение &RequiredFileRevisions
5228       Если ( DestList != nullptr )
5230         Если ( !DestList->Contains(AssetName) )
5232           Вызывает DestList->Add(AssetName,Revision)
5234         Иначе
5234           Если ( (*DestList)[AssetName].PakPriority < PakPriority )
5236             Записывает в (*DestList)[AssetName] значение Revision
5245 Перебор — for (auto Itr : DeletedFileRevisions)
5247   Вызывает UE_LOGF(LogPakFile, Display, "checking deleted revision %ls chunk %d vs %d   pak version %d vs %d", *Itr.Key, Itr.Value.PakChunkIndex, CurrentPatchChunkIndex, Itr.Value.PakVersion, FPakInfo::PakFile_Version_DeleteRecords )
5250   Если ( Itr.Value.PakChunkIndex != CurrentPatchChunkIndex )
5252     Объявляет — int NumDeleted = InDeleteRecords.RemoveAll( [&]( const FPakInputPair& InPair ) { return InPair.Source == Itr.Key; });
5256     Если ( NumDeleted > 0 )
5258       Вызывает UE_LOGF( LogPakFile, Display, "Ignoring delete record for %ls - it was moved to %ls before delete records were created", *Itr.Key, *FPaths::GetCleanFilename(Itr.Value.PakFilename) )
5265 Перебор — for (auto Itr : RequiredFileRevisions)
5267   Если (Itr.Value.PakVersion < FPakInfo::PakFile_Version_DeleteRecords && Itr.Value.PakChunkIndex != CurrentPatchChunkIndex )
5269     Если ( InExistingPackagedFileHashes.Contains(Itr.Key) )
5271       Вызывает UE_LOGF( LogPakFile, Display, "Ensuring %ls is included in the pak file - it was moved to %ls before delete records were created", *Itr.Key, *FPaths::GetCleanFilename(Itr.Value.PakFilename) )
5272       Записывает в InExistingPackagedFileHashes[Itr.Key].bForceInclude значение true
5277 Вызывает UE_LOGF(LogPakFile, Display, "...took %.2fs to manage legacy patch pak files", FPlatformTime::Seconds() - StartTime )
```

<a id="sym-960390"></a>

## ProcessLegacyFileMoves::__anone0a6ee141202

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5253 · function

```
ProcessLegacyFileMoves::__anone0a6ee141202( const FPakInputPair& InPair )
```

Лямбда AST · строки 5253–5255

```
5252 Захват лямбды — [&]
5254 Возвращает InPair.Source == Itr.Key
```

<a id="sym-960391"></a>

## GetNewDeleteRecords

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5281 · function

```
TArray<FPakInputPair> GetNewDeleteRecords(const TArray<FPakInputPair> & InFilesToPak,const TMap<FString,FFileInfo> & InExistingPackagedFileHashes)
```

AST · строки 5281–5322

```
5283 Объявляет — double StartTime = FPlatformTime::Seconds();
5284 Объявляет — TArray<FPakInputPair> DeleteRecords;
5287 Объявляет — TSet<FString> FilesToPack;
5288 Перебор — for (const FPakInputPair& PakEntry : InFilesToPak)
5290   Объявляет — FString PakFilename = PakEntry.Dest.Replace(TEXT("../../../"), TEXT(""));
5291   Вызывает FilesToPack.Add(PakFilename)
5295 Перебор — for (const TTuple<FString, FFileInfo>& Pair : InExistingPackagedFileHashes)
5298   Если (Pair.Value.bIsDeleteRecord)
5300     Переходит к следующей итерации — continue;
5304   Объявляет — FString SourceFileName = Pair.Key;
5305   Объявляет — bool bFound = FilesToPack.Contains(SourceFileName);
5307   Если (bFound == false)
5310     Объявляет — FPakInputPair DeleteRecord;
5311     Записывает в DeleteRecord.bIsDeleteRecord значение true
5312     Записывает в DeleteRecord.Source значение SourceFileName
5313     Записывает в DeleteRecord.Dest значение TEXT("../../../") + SourceFileName
5314     Вызывает DeleteRecords.Add(DeleteRecord)
5315     Вызывает UE_LOGF(LogPakFile, Display, "Existing pak entry %ls not found in new pak asset list, so a delete record will be created in the patch pak.", *SourceFileName)
5320 Вызывает UE_LOGF(LogPakFile, Display, "Took %.2fS for delete records", FPlatformTime::Seconds()-StartTime )
5321 Возвращает DeleteRecords
```

<a id="sym-960392"></a>

## AtLeastOnePakFileExists

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5324 · function

```
bool AtLeastOnePakFileExists(const FString & PakFilename)
```

AST · строки 5324–5339

```
5326 Если (IFileManager::Get().FileExists(*PakFilename))
5328   Возвращает true
5330 Иначе
5333   Объявляет — TArray<FString> PakFileList;
5334   Объявляет — FString PakFileDirectory = FPaths::GetPath(PakFilename);
5335   Вызывает IFileManager::Get().FindFiles(PakFileList, *PakFileDirectory, *FPaths::GetCleanFilename(PakFilename))
5337   Возвращает PakFileList.Num() > 0
```

<a id="sym-960393"></a>

## GetPakPath

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5341 · function

```
FString GetPakPath(const TCHAR * SpecifiedPath,bool bIsForCreation)
```

AST · строки 5341–5359

```
5343 Объявляет — FString PakFilename(SpecifiedPath);
5344 Вызывает FPaths::MakeStandardFilename(PakFilename)
5347 Если (!bIsForCreation && !AtLeastOnePakFileExists(PakFilename))
5349   Записывает в PakFilename значение FPaths::LaunchDir() + SpecifiedPath
5351   Если (!AtLeastOnePakFileExists(PakFilename))
5353     Вызывает UE_LOGF(LogPakFile, Fatal, "Existing pak file %ls could not be found (checked against binary and launch directories)", SpecifiedPath)
5354     Возвращает TEXT("")
5358 Возвращает PakFilename
```

<a id="sym-960394"></a>

## Repack

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5361 · function

```
bool Repack(const FString & InputPakFile,const FString & OutputPakFile,const FPakCommandLineParameters & CmdLineParameters,const FKeyChain & InKeyChain,bool bIncludeDeleted)
```

AST · строки 5361–5423

```
5363 Объявляет — bool bResult = false;
5366 Объявляет — TMap<FString, FFileInfo> Hashes;
5367 Объявляет — TArray<FPakInputPair> Entries;
5368 Объявляет — TArray<FPakInputPair> DeletedEntries;
5369 Объявляет — FPakOrderMap OrderMap;
5370 Объявляет — TArray<FGuid> EncryptionKeys;
5371 Объявляет — bool bAnySigned = false;
5372 Объявляет — FString TempDir = FPaths::EngineIntermediateDir() / TEXT("UnrealPak") / TEXT("Repack") / FPaths::GetBaseFilename(InputPakFile);
5373 Если (ExtractFilesFromPak(*InputPakFile, Hashes, *TempDir, false, InKeyChain, nullptr, &Entries, &DeletedEntries, &OrderMap, &EncryptionKeys, &bAnySigned))
5375   Объявляет — TArray<FPakInputPair> FilesToAdd;
5376   Вызывает CollectFilesToAdd(FilesToAdd, Entries, OrderMap, CmdLineParameters)
5378   Если (bIncludeDeleted)
5380     Перебор — for( const FPakInputPair& Entry : DeletedEntries )
5382       Вызывает FilesToAdd.Add(Entry)
5385   Иначе
5385     Если (DeletedEntries.Num() > 0)
5387       Вызывает UE_LOGF(LogPakFile, Display, "%ls has %d delete records - these will not be included in the repackage. Specify -IncludeDeleted to include them", *InputPakFile, DeletedEntries.Num() )
5391   Объявляет — FString TempOutputPakFile = FPaths::CreateTempFilename(*FPaths::GetPath(OutputPakFile), *FPaths::GetCleanFilename(OutputPakFile));
5393   Объявляет — FPakCommandLineParameters ModifiedCmdLineParameters = CmdLineParameters;
5394   Записывает в ModifiedCmdLineParameters.bSign значение bAnySigned && (InKeyChain.GetSigningKey() != InvalidRSAKeyHandle)
5396   Объявляет — FKeyChain ModifiedKeyChain = InKeyChain;
5397   Вызывает ModifiedKeyChain.SetPrincipalEncryptionKey( InKeyChain.GetEncryptionKeys().Find(EncryptionKeys.Num() ? EncryptionKeys[0] : FGuid()) )
5400   Вызывает UE_LOGF(LogPakFile, Display, "Creating %ls...", *OutputPakFile)
5401   Если (CreatePakFile(*TempOutputPakFile, FilesToAdd, ModifiedCmdLineParameters, ModifiedKeyChain))
5403     Вызывает IFileManager::Get().Move(*OutputPakFile, *TempOutputPakFile)
5405     Объявляет — FString OutputSigFile = FPaths::ChangeExtension(OutputPakFile, TEXT(".sig"));
5406     Если (IFileManager::Get().FileExists(*OutputSigFile))
5408       Вызывает IFileManager::Get().Delete(*OutputSigFile)
5411     Объявляет — FString TempOutputSigFile = FPaths::ChangeExtension(TempOutputPakFile, TEXT(".sig"));
5412     Если (IFileManager::Get().FileExists(*TempOutputSigFile))
5414       Вызывает IFileManager::Get().Move(*OutputSigFile, *TempOutputSigFile)
5417     Записывает в bResult значение true
5420 Вызывает IFileManager::Get().DeleteDirectory(*TempDir, false, true)
5422 Возвращает bResult
```

<a id="sym-960395"></a>

## NumberOfWorkerThreadsDesired

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5427 · function

```
int32 NumberOfWorkerThreadsDesired()
```

AST · строки 5427–5433

```
5429 Объявляет — const int32 MaxThreads = 64;
5430 Объявляет — const int32 NumberOfCores = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
5432 Возвращает FMath::Max(FMath::Min(NumberOfCores - 1, MaxThreads), 1)
```

<a id="sym-960396"></a>

## CheckAndReallocThreadPool

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5435 · function

```
void CheckAndReallocThreadPool()
```

AST · строки 5435–5453

```
5437 Если (FPlatformProcess::SupportsMultithreading())
5439   Объявляет — const int32 ThreadsSpawned = GThreadPool->GetNumThreads();
5440   Объявляет — const int32 DesiredThreadCount = NumberOfWorkerThreadsDesired();
5441   Если (ThreadsSpawned < DesiredThreadCount)
5443     Вызывает UE_LOGF(LogPakFile, Log, "Engine only spawned %d worker threads, bumping up to %d!", ThreadsSpawned, DesiredThreadCount)
5444     Вызывает GThreadPool->Destroy()
5445     Записывает в GThreadPool значение FQueuedThreadPool::Allocate()
5446     Вызывает verify(GThreadPool->Create(DesiredThreadCount, 128 * 1024))
5448   Иначе
5450     Вызывает UE_LOGF(LogPakFile, Log, "Continuing with %d spawned worker threads.", ThreadsSpawned)
```

<a id="sym-960397"></a>

## MakeBinaryConfig

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5455 · function

```
bool MakeBinaryConfig(const TCHAR * CmdLine)
```

AST · строки 5455–5653

```
5457 Объявляет — FString OutputFile;
5458 Если (!FParse::Value(CmdLine, TEXT("OutputFile="), OutputFile))
5460   Вызывает UE_LOGF(LogMakeBinaryConfig, Error, "OutputFile= parameter required")
5461   Возвращает false
5464 Объявляет — FString StagedPluginsFile;
5465 Если (!FParse::Value(CmdLine, TEXT("StagedPluginsFile="), StagedPluginsFile))
5467   Вызывает UE_LOGF(LogMakeBinaryConfig, Error, "StagedPluginsFile= parameter required")
5468   Возвращает false
5471 Объявляет — FString ProjectFile;
5472 Если (!FParse::Value(CmdLine, TEXT("Project="), ProjectFile))
5474   Вызывает UE_LOGF(LogMakeBinaryConfig, Error, "ProjectFile= parameter required (path to .uproject file)")
5475   Возвращает false
5478 Объявляет — FString PlatformName;
5479 Если (!FParse::Value(CmdLine, TEXT("Platform="), PlatformName))
5481   Вызывает UE_LOGF(LogMakeBinaryConfig, Error, "Platform= parameter required (Ini platform name, not targetplatform name - Windows, not Win64 or WindowsClient)")
5482   Возвращает false
5485 Объявляет — FString ProjectDir = FPaths::GetPath(ProjectFile);
5486 Записывает в ProjectDir значение ProjectDir.Replace(TEXT("\\"), TEXT("/"))
5487 Записывает в ProjectDir значение ProjectDir.Replace(*FPaths::RootDir(), TEXT("../../../"))
5489 Объявляет — FConfigCacheIni Config(EConfigCacheType::Temporary, *PlatformName);
5490 Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(&Config, PlatformName);
5491 Записывает в Context.ProjectConfigDir значение FPaths::Combine(ProjectDir, TEXT("Config/"))
5492 Записывает в Context.bIsMakingBinaryConfig значение true
5494 Объявляет — auto LoadIniCache = [] (FConfigCacheIni& Config, const TArray<FString>&PluginAndConfigsList, bool bUseLocalPaths) { // reset any current cache delete Config.StagedGlobalConfigCache; Config.StagedGlobalConfigCache = nullptr; Config.StagedPluginConfigCache.Empty(); FName CurrentPlugin = NAME_None; for (const FString& Line : PluginAndConfigsList) { // indented lines are staged paths to config files if (Line.StartsWith(TEXT("  "))) { // a line looks like: "  D:\UE\Engine\Foo.png|Engine/Foo.png" int PipeLoc; Line.FindChar('|', PipeLoc); FString CachedPath; if (bUseLocalPaths) { CachedPath = Line.Mid(2, PipeLoc - 2); // must be relative so that the config discovery code matches paths correctly CachedPath = CachedPath.Replace(TEXT("\\"), TEXT("/")); CachedPath = CachedPath.Replace(*FPaths::RootDir(), TEXT("../../../")); } else { CachedPath = FString(TEXT("../../../")) + Line.Mid(PipeLoc + 1); } // the first set of lines are configs without a plugin, so those are global if (CurrentPlugin == NAME_None) { if (Config.StagedGlobalConfigCache == nullptr) { Config.StagedGlobalConfigCache = new TSet<FString>(); } Config.StagedGlobalConfigCache->Add(CachedPath); } else { Config.StagedPluginConfigCache[CurrentPlugin].Add(CachedPath); } } else { CurrentPlugin = *Line; Config.StagedPluginConfigCache.FindOrAdd(CurrentPlugin); } } };
5547 Объявляет — TArray<FString> PluginAndConfigsList;
5548 Если (!FFileHelper::LoadFileToStringArray(PluginAndConfigsList, *StagedPluginsFile))
5550   Вызывает UE_LOGF(LogMakeBinaryConfig, Fatal, "Failed to load required file %ls", *StagedPluginsFile)
5556 Вызывает LoadIniCache(Config, PluginAndConfigsList, true)
5558 Объявляет — FString ScalabilityPlatformOverride;
5559 Вызывает FParse::Value(FCommandLine::Get(), TEXT("ScalabilityIniPlatformOverride="), ScalabilityPlatformOverride)
5560 Если (!ScalabilityPlatformOverride.IsEmpty())
5562   Объявляет — FString EngineConfigPlatformOverride = FString::Format(TEXT("{0}{1}/{1}Scalability.ini"), { *Context.EngineConfigDir, *ScalabilityPlatformOverride });
5563   Объявляет — FString ProjectConfigPlatformOverride = FString::Format(TEXT("{0}{1}/{1}Scalability.ini"), { *Context.ProjectConfigDir, *ScalabilityPlatformOverride });
5564   Если (Config.StagedGlobalConfigCache == nullptr)
5566     Записывает в Config.StagedGlobalConfigCache значение new TSet<FString>()
5568   Вызывает Config.StagedGlobalConfigCache->Add(EngineConfigPlatformOverride)
5569   Вызывает Config.StagedGlobalConfigCache->Add(ProjectConfigPlatformOverride)
5571 Вызывает Config.InitializeKnownConfigFiles(Context)
5574 Вызывает LoadIniCache(Config, PluginAndConfigsList, false)
5575 Записывает в Config.bIsReadyForUse значение true
5579 Объявляет — TArray<FString> KeyDenyListStrings;
5580 Объявляет — TArray<FString> SectionsDenyList;
5581 Вызывает Config.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("IniKeyDenylist"), KeyDenyListStrings, GGameIni)
5582 Вызывает Config.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("IniSectionDenylist"), SectionsDenyList, GGameIni)
5583 Объявляет — TArray<FName> KeysDenyList;
5584 Перебор — for (const FString& Key : KeyDenyListStrings)
5586   Вызывает KeysDenyList.Add(FName(*Key))
5589 Перебор — for (const FString& Filename : Config.GetFilenames())
5591   Объявляет — FConfigBranch* Branch = Config.FindBranch(*Filename, Filename);
5592   Вызывает Branch->RunOnEachFile([&SectionsDenyList, &KeysDenyList](FConfigFile& File, const FString& Name) { for (const FString& Section : SectionsDenyList) { File.Remove(Section); } // now go over any remaining sections and remove keys for (const TPair<FString, FConfigSection>& SectionPair : (const FConfigFile&)File) { for (FName Key : KeysDenyList) { File.RemoveKeyFromSection(*SectionPair.Key, Key); } } })
5609   Вызывает Branch->RunOnEachCommandStream([&SectionsDenyList, &KeysDenyList](FConfigCommandStream& Stream, const FString& Name) { for (const FString& Section : SectionsDenyList) { Stream.Remove(Section); } // now go over any remaining sections and remove keys for (TPair<FString, FConfigCommandStreamSection>& SectionPair : Stream) { for (FName Key : KeysDenyList) { SectionPair.Value.Remove(Key); } } })
5628 Вызывает KeyDenyListStrings.Empty()
5629 Вызывает Config.GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("IniKeyDenylist"), KeyDenyListStrings, GGameIni)
5630 Вызывает check(KeyDenyListStrings.Num() == 0)
5633 Объявляет — FCoreDelegates::FExtraBinaryConfigData ExtraData(Config, true);
5634 Вызывает FCoreDelegates::TSAccessExtraBinaryConfigData().Broadcast(ExtraData)
5637 Объявляет — TArray<uint8> FileContent;
5640 Объявляет — FMemoryWriter MemoryWriter(FileContent, true);
5642 Вызывает Config.Serialize(MemoryWriter)
5643 Операция — MemoryWriter << ExtraData.Data
5646 Если (!FFileHelper::SaveArrayToFile(FileContent, *OutputFile))
5648   Вызывает UE_LOGF(LogMakeBinaryConfig, Error, "Failed to create binary config file '%ls'", *OutputFile)
5649   Возвращает false
5652 Возвращает true
```

<a id="sym-960398"></a>

## MakeBinaryConfig::__anone0a6ee141302

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5495 · function

```
MakeBinaryConfig::__anone0a6ee141302(FConfigCacheIni& Config, const TArray<FString>&PluginAndConfigsList, bool bUseLocalPaths)
```

Лямбда AST · строки 5495–5544

```
5494 Захват лямбды — []
5497 Операция — delete Config.StagedGlobalConfigCache
5498 Записывает в Config.StagedGlobalConfigCache значение nullptr
5499 Вызывает Config.StagedPluginConfigCache.Empty()
5501 Объявляет — FName CurrentPlugin = NAME_None;
5502 Перебор — for (const FString& Line : PluginAndConfigsList)
5505   Если (Line.StartsWith(TEXT("  ")))
5508     Объявляет — int PipeLoc;
5509     Вызывает Line.FindChar('|', PipeLoc)
5511     Объявляет — FString CachedPath;
5512     Если (bUseLocalPaths)
5514       Записывает в CachedPath значение Line.Mid(2, PipeLoc - 2)
5516       Записывает в CachedPath значение CachedPath.Replace(TEXT("\\"), TEXT("/"))
5517       Записывает в CachedPath значение CachedPath.Replace(*FPaths::RootDir(), TEXT("../../../"))
5519     Иначе
5521       Записывает в CachedPath значение FString(TEXT("../../../")) + Line.Mid(PipeLoc + 1)
5525     Если (CurrentPlugin == NAME_None)
5527       Если (Config.StagedGlobalConfigCache == nullptr)
5529         Записывает в Config.StagedGlobalConfigCache значение new TSet<FString>()
5531       Вызывает Config.StagedGlobalConfigCache->Add(CachedPath)
5533     Иначе
5535       Вызывает Config.StagedPluginConfigCache[CurrentPlugin].Add(CachedPath)
5538   Иначе
5540     Записывает в CurrentPlugin значение *Line
5541     Вызывает Config.StagedPluginConfigCache.FindOrAdd(CurrentPlugin)
```

<a id="sym-960399"></a>

## MakeBinaryConfig::__anone0a6ee141402

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5593 · function

```
MakeBinaryConfig::__anone0a6ee141402(FConfigFile& File, const FString& Name)
```

Лямбда AST · строки 5593–5607

```
5592 Захват лямбды — [&SectionsDenyList, &KeysDenyList]
5594 Перебор — for (const FString& Section : SectionsDenyList)
5596   Вызывает File.Remove(Section)
5600 Перебор — for (const TPair<FString, FConfigSection>& SectionPair : (const FConfigFile&)File)
5602   Перебор — for (FName Key : KeysDenyList)
5604     Вызывает File.RemoveKeyFromSection(*SectionPair.Key, Key)
```

<a id="sym-960400"></a>

## MakeBinaryConfig::__anone0a6ee141502

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5610 · function

```
MakeBinaryConfig::__anone0a6ee141502(FConfigCommandStream& Stream, const FString& Name)
```

Лямбда AST · строки 5610–5624

```
5609 Захват лямбды — [&SectionsDenyList, &KeysDenyList]
5611 Перебор — for (const FString& Section : SectionsDenyList)
5613   Вызывает Stream.Remove(Section)
5617 Перебор — for (TPair<FString, FConfigCommandStreamSection>& SectionPair : Stream)
5619   Перебор — for (FName Key : KeysDenyList)
5621     Вызывает SectionPair.Value.Remove(Key)
```

<a id="sym-960401"></a>

## ExecuteUnrealPak

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5666 · function

```
bool ExecuteUnrealPak(const TCHAR * CmdLine)
```

AST · строки 5666–6550

```
5668 Вызывает UE_LOGF(LogPakFile, Display, "ProjectDir: %ls", *FPaths::ProjectDir())
5670 Объявляет — FString IoStoreArg;
5671 Если (FParse::Value(CmdLine, TEXT("-CreateGlobalContainer="), IoStoreArg) || FParse::Value(CmdLine, TEXT("-CreateDLCContainer="), IoStoreArg))
5674   Возвращает CreateIoStoreContainerFiles(CmdLine) == 0
5677 Если (FParse::Value(CmdLine, TEXT("-ListContainer="), IoStoreArg))
5679   Возвращает ListIoStoreContainer(CmdLine)
5682 Если (FParse::Value(CmdLine, TEXT("-ListContainerBulkData="), IoStoreArg))
5684   Возвращает ListIoStoreContainerBulkData(CmdLine)
5687 Если (FParse::Value(CmdLine, TEXT("-ListContainerMetadataFile="), IoStoreArg))
5689   Возвращает ListIoStoreContainerMetadataFile(CmdLine)
5692 Если (FParse::Value(CmdLine, TEXT("-DiffContainer="), IoStoreArg))
5694   Возвращает DiffIoStoreContainer(CmdLine)
5699 Объявляет — TArray<FString> NonOptionArguments;
5700 Цикл — for (const TCHAR* CmdLineEnd = CmdLine; *CmdLineEnd != 0;)
5702   Объявляет — FString Argument = FParse::Token(CmdLineEnd, false);
5703   Если (Argument.Len() > 0 && !Argument.StartsWith(TEXT("-")))
5705     Вызывает NonOptionArguments.Add(Argument)
5709 Если (NonOptionArguments.Num() && NonOptionArguments[0] == TEXT("IoStore"))
5711   Возвращает CreateIoStoreContainerFiles(CmdLine) == 0
5714 Если (NonOptionArguments.Num() && NonOptionArguments[0] == TEXT("MakeBinaryConfig"))
5716   Возвращает MakeBinaryConfig(CmdLine)
5719 Объявляет — FString ProjectArg;
5720 Если (FParse::Value(CmdLine, TEXT("-Project="), ProjectArg))
5722   Если (!IFileManager::Get().FileExists(*ProjectArg))
5724     Вызывает UE_LOGF(LogPakFile, Error, "Project file does not exist: %ls", *ProjectArg)
5727   Вызывает UE_LOGF(LogPakFile, Error, "Project should be specified as a first unnamed argument. E.g. 'UnrealPak %ls -arg1 -arg2", *ProjectArg)
5728   Возвращает false
5731 Если (FParse::Param(CmdLine, TEXT("listformats")))
5733   Объявляет — TArray<ICompressionFormat*> Formats = IModularFeatures::Get().GetModularFeatureImplementations<ICompressionFormat>(COMPRESSION_FORMAT_FEATURE_NAME);
5734   Вызывает UE_LOGF(LogPakFile, Display, "Supported Pak Formats:")
5735   Перебор — for (auto& Format : Formats)
5737     Вызывает UE_LOGF(LogPakFile, Display, "\t%ls %d", *Format->GetCompressionFormatName().ToString(), Format->GetVersion())
5739   Возвращает true
5742 Объявляет — FString BatchFileName;
5743 Если (FParse::Value(CmdLine, TEXT("-Batch="), BatchFileName))
5745   Объявляет — TArray<FString> Commands;
5746   Если (!FFileHelper::LoadFileToStringArray(Commands, *BatchFileName))
5748     Вызывает UE_LOGF(LogPakFile, Error, "Unable to read '%ls'", *BatchFileName)
5749     Возвращает false
5752   Вызывает UE_LOGF(LogPakFile, Display, "Running UnrealPak in batch mode with commands:")
5753   Цикл — for (int i = 0; i < Commands.Num(); i++)
5755     Вызывает UE_LOGF(LogPakFile, Display, "[%d] : %ls", i, *Commands[i])
5758   Объявляет — TAtomic<bool> Result(true);
5759   Вызывает ParallelFor(Commands.Num(), [&Commands, &Result](int32 Idx) { if (!ExecuteUnrealPak(*Commands[Idx])) { Result = false; } })
5760   Возвращает Result
5764 Объявляет — FKeyChain KeyChain;
5765 Вызывает LoadKeyChain(CmdLine, KeyChain)
5766 Вызывает KeyChainUtilities::ApplyEncryptionKeys(KeyChain)
5768 Объявляет — bool IsTestCommand = FParse::Param(CmdLine, TEXT("Test"));
5769 Объявляет — bool IsVerifyCommand = FParse::Param(CmdLine, TEXT("Verify"));
5770 Если (IsTestCommand || IsVerifyCommand)
5772   Если (NonOptionArguments.Num() != 1)
5774     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -Test <PakFile>")
5775     Возвращает false
5778   Объявляет — FString PakFilename = GetPakPath(*NonOptionArguments[0], false);
5779   Возвращает TestPakFile(*PakFilename, IsVerifyCommand)
5782 Если (FParse::Param(CmdLine, TEXT("List")))
5784   Объявляет — TArray<FPakInputPair> Entries;
5785   Объявляет — FPakCommandLineParameters CmdLineParameters;
5786   Вызывает ProcessCommandLine(CmdLine, NonOptionArguments, Entries, CmdLineParameters)
5788   Если (NonOptionArguments.Num() != 1)
5790     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -List <PakFile> [-SizeFilter=N]")
5791     Возвращает false
5794   Объявляет — int64 SizeFilter = 0;
5795   Вызывает FParse::Value(CmdLine, TEXT("SizeFilter="), SizeFilter)
5797   Объявляет — bool bExcludeDeleted = FParse::Param( CmdLine, TEXT("ExcludeDeleted") );
5802   Объявляет — FString RawFileName = NonOptionArguments[0];
5803   Объявляет — TArray<FString> FilesToList;
5804   Если (IFileManager::Get().DirectoryExists(*RawFileName))
5807     Объявляет — FString Directory = RawFileName;
5808     Вызывает FPaths::NormalizeDirectoryName(Directory)
5810     Объявляет — TArray<FString> FoundPaks;
5811     Вызывает IFileManager::Get().FindFiles(FoundPaks, *(Directory / TEXT("*.pak")), true, false)
5813     Перебор — for (const FString& Filename : FoundPaks)
5815       Вызывает FilesToList.Emplace(Directory / Filename)
5818   Иначе
5818     Если (RawFileName.Contains("*"))
5822       Объявляет — FString Directory = FPaths::GetPath(RawFileName);
5823       Вызывает FPaths::NormalizeDirectoryName(Directory)
5825       Объявляет — TArray<FString> FoundPaks;
5826       Вызывает IFileManager::Get().FindFiles(FoundPaks, *RawFileName, true, false)
5828       Перебор — for (const FString& Filename : FoundPaks)
5830         Вызывает FilesToList.Emplace(Directory / Filename)
5833     Иначе
5836       Вызывает FilesToList.Emplace(GetPakPath(*NonOptionArguments[0], false))
5839   Объявляет — FString CSVFilename;
5840   Вызывает FParse::Value(CmdLine, TEXT("csv="), CSVFilename)
5842   Объявляет — const bool bOutputCSV = !CSVFilename.IsEmpty();
5845   Объявляет — bool bAppendCSV = false;
5846   Если (bOutputCSV)
5848     Если (FilesToList.Num() > 1)
5850       Записывает в bAppendCSV значение !IFileManager::Get().DirectoryExists(*CSVFilename)
5852     Иначе
5855       Если (IFileManager::Get().DirectoryExists(*CSVFilename))
5857         Записывает в CSVFilename значение CSVFilename / FPaths::GetCleanFilename(FilesToList[0]) + TEXT(".csv")
5862   Объявляет — bool bExtractToMountPoint = FParse::Param(CmdLine, TEXT("ExtractToMountPoint"));
5863   Объявляет — bool bIncludeFooter = FParse::Param(CmdLine, TEXT("IncludeFooters"));
5865   Объявляет — bool bAllSucceeded = true;
5866   Объявляет — TArray<bool> bSucceeded;
5867   Вызывает bSucceeded.SetNum(FilesToList.Num())
5869   Вызывает ParallelFor(FilesToList.Num(), [&FilesToList, &CSVFilename, &bOutputCSV, &bAppendCSV, &bExtractToMountPoint, &KeyChain, &bIncludeFooter, &SizeFilter, &bExcludeDeleted, &bSucceeded](int32 Idx) { const FString& PakFilename = FilesToList[Idx]; FString ThisPaksCSV = CSVFilename; if (bOutputCSV && !bAppendCSV && FilesToList.Num() > 1) { // It's a directory. ThisPaksCSV = CSVFilename / FPaths::GetCleanFilename(PakFilename) + TEXT(".csv"); } bSucceeded[Idx] = ListFilesInPak(*PakFilename, SizeFilter, !bExcludeDeleted, *ThisPaksCSV, bExtractToMountPoint, KeyChain, bAppendCSV, bIncludeFooter); })
5891   Перебор — for (const bool &bDidSucceed : bSucceeded)
5893     Обновляет bAllSucceeded операцией &= с bDidSucceed
5896   Возвращает bAllSucceeded
5899 Если (FParse::Param(CmdLine, TEXT("Info")))
5901   Если (NonOptionArguments.Num() != 1)
5903     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -Info <PakFile>")
5904     Возвращает false
5907   Объявляет — FString PakFilename = GetPakPath(*NonOptionArguments[0], false);
5909   Возвращает DumpPakInfo(PakFilename, KeyChain)
5912 Если (FParse::Param(CmdLine, TEXT("Diff")))
5914   Если (NonOptionArguments.Num() != 2)
5916     Вызывает UE_LOGF(LogPakFile,Error,"Incorrect arguments. Expected: -Diff <PakFile1|PakPath1> <PakFile2|PakPath2> [-NoUniques] [-NoUniquesFile1] [-NoUniquesFile2] -CryptoKeys2=<cryptofile>")
5917     Возвращает false
5920   Объявляет — auto GetPakFiles = [](const FString& PakFileOrFolder, FString& OutFolder, TArray<FString>& OutFiles) { if (FPaths::DirectoryExists(PakFileOrFolder)) { OutFolder = PakFileOrFolder; IFileManager::Get().FindFiles(OutFiles, *PakFileOrFolder, TEXT(".pak")); } else { FString PakFile = GetPakPath(*PakFileOrFolder, false); OutFolder = FPaths::GetPath(PakFile); OutFiles.Emplace(FPaths::GetCleanFilename(PakFile)); } };
5934   Объявляет — FString SourceFolderName;
5935   Объявляет — FString TargetFolderName;
5936   Объявляет — TArray<FString> SourcePakFiles;
5937   Объявляет — TArray<FString> TargetPakFiles;
5938   Вызывает GetPakFiles(NonOptionArguments[0], SourceFolderName, SourcePakFiles)
5939   Вызывает GetPakFiles(NonOptionArguments[1], TargetFolderName, TargetPakFiles)
5942   Объявляет — const bool bLogUniques = !FParse::Param(CmdLine, TEXT("nouniques"));
5943   Объявляет — const bool bLogUniques1 = bLogUniques && !FParse::Param(CmdLine, TEXT("nouniquesfile1"));
5944   Объявляет — const bool bLogUniques2 = bLogUniques && !FParse::Param(CmdLine, TEXT("nouniquesfile2"));
5946   Объявляет — FString CryptoKeysFilename2;
5947   Объявляет — FKeyChain KeyChain2;
5948   Если (FParse::Value(FCommandLine::Get(), TEXT("CryptoKeys2="), CryptoKeysFilename2) || FParse::Value(FCommandLine::Get(), TEXT("TargetCryptoKeys="), CryptoKeysFilename2))
5951     Вызывает KeyChainUtilities::LoadKeyChainFromFile(CryptoKeysFilename2, KeyChain2)
5952     Вызывает KeyChainUtilities::ApplyEncryptionKeys(KeyChain2)
5954   Иначе
5956     Записывает в KeyChain2 значение KeyChain
5959   Объявляет — TSet<FString> SourcePakFileSet;
5960   Объявляет — TSet<FString> TargetPakFileSet;
5961   Вызывает SourcePakFileSet.Append(SourcePakFiles)
5962   Вызывает TargetPakFileSet.Append(TargetPakFiles)
5964   Вызывает UE_LOGF(LogPakFile, Display, "Diff Source Pak Folder: %ls - %d pak file(s)", *SourceFolderName, SourcePakFiles.Num())
5966   Вызывает UE_LOGF(LogPakFile, Display, "Diff Target Pak Folder: %ls - %d pak file(s)", *TargetFolderName, TargetPakFiles.Num())
5969   Цикл — for (int32 I = SourcePakFiles.Num() - 1; I >= 0; --I)
5971     Если (!TargetPakFileSet.Contains(SourcePakFiles[I]))
5973       Если (bLogUniques1)
5975         Вызывает UE_LOGF(LogPakFile, Display, "Source PakFile '%ls' is missing in target folder", *SourcePakFiles[I])
5978       Вызывает SourcePakFiles.RemoveAtSwap(I, EAllowShrinking::No)
5981   Если (bLogUniques2)
5983     Цикл — for (int32 I = TargetPakFiles.Num() - 1; I >= 0; --I)
5985       Если (!SourcePakFileSet.Contains(TargetPakFiles[I]))
5987         Вызывает UE_LOGF(LogPakFile, Display, "Target PakFile '%ls' is missing in source folder", *TargetPakFiles[I])
5993   Объявляет — bool Success = true;
5994   Объявляет — FString SourceFile;
5995   Объявляет — FString TargetFile;
5996   Перебор — for (const FString& PakFile : SourcePakFiles)
5998     Записывает в SourceFile значение SourceFolderName / PakFile
5999     Вызывает SourceFile.ReplaceInline(TEXT("/"), TEXT("\\"))
6000     Записывает в TargetFile значение TargetFolderName / PakFile
6001     Вызывает TargetFile.ReplaceInline(TEXT("/"), TEXT("\\"))
6002     Вызывает UE_LOGF(LogPakFile, Display, "Diffing PakFile '%ls'", *PakFile)
6003     Обновляет Success операцией &= с DiffFilesInPaks(SourceFile, TargetFile, bLogUniques1, bLogUniques2, KeyChain, KeyChain2)
6005   Возвращает Success
6008 Если (FParse::Param(CmdLine, TEXT("Extract")))
6010   Объявляет — TArray<FPakInputPair> Entries;
6011   Объявляет — FPakCommandLineParameters CmdLineParameters;
6012   Вызывает ProcessCommandLine(CmdLine, NonOptionArguments, Entries, CmdLineParameters)
6014   Если (NonOptionArguments.Num() != 2)
6016     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -Extract <PakFile> <OutputPath> [-responsefile=<outputresponsefilename> -order=<outputordermap>]")
6017     Возвращает false
6020   Объявляет — FString PakFilename = GetPakPath(*NonOptionArguments[0], false);
6022   Объявляет — FString ResponseFileName;
6023   Объявляет — FString OrderMapFileName;
6024   Объявляет — bool bGenerateResponseFile = FParse::Value(CmdLine, TEXT("responseFile="), ResponseFileName);
6025   Объявляет — bool bGenerateOrderMap = FParse::Value(CmdLine, TEXT("outorder="), OrderMapFileName);
6026   Объявляет — bool bUseFilter = false;
6027   Объявляет — FString Filter;
6028   Объявляет — FString DestPath = NonOptionArguments[1];
6030   Записывает в bUseFilter значение FParse::Value(CmdLine, TEXT("Filter="), Filter)
6031   Объявляет — bool bExtractToMountPoint = FParse::Param(CmdLine, TEXT("ExtractToMountPoint"));
6032   Объявляет — TMap<FString, FFileInfo> EmptyMap;
6033   Объявляет — TArray<FPakInputPair> ResponseContent;
6034   Объявляет — TArray<FPakInputPair>* UsedResponseContent = nullptr;
6035   Объявляет — TArray<FPakInputPair> DeletedContent;
6036   Объявляет — TArray<FPakInputPair>* UsedDeletedContent = nullptr;
6037   Если (bGenerateResponseFile)
6039     Записывает в UsedResponseContent значение &ResponseContent
6040     Записывает в UsedDeletedContent значение &DeletedContent
6042   Объявляет — FPakOrderMap OrderMap;
6043   Объявляет — FPakOrderMap* UsedOrderMap = nullptr;
6044   Если (bGenerateOrderMap)
6046     Записывает в UsedOrderMap значение &OrderMap
6048   Если (ExtractFilesFromPak(*PakFilename, EmptyMap, *DestPath, bExtractToMountPoint, KeyChain, bUseFilter ? &Filter : nullptr, UsedResponseContent, UsedDeletedContent, UsedOrderMap) == false)
6050     Возвращает false
6053   Если (bGenerateResponseFile)
6055     Объявляет — FArchive* ResponseArchive = IFileManager::Get().CreateFileWriter(*ResponseFileName);
6056     Вызывает ResponseArchive->SetIsTextFormat(true)
6058     Если (FParse::Param(CmdLine, TEXT("includedeleted")))
6060       Цикл — for (int32 I = 0; I < DeletedContent.Num(); ++I)
6062         Вызывает ResponseArchive->Logf(TEXT("%s -delete"), *DeletedContent[I].Dest)
6066     Цикл — for (int32 I = 0; I < ResponseContent.Num(); ++I)
6068       Объявляет — const FPakInputPair& Response = ResponseContent[I];
6069       Объявляет — FString Line = FString::Printf(TEXT("%s %s"), *Response.Source, *Response.Dest);
6070       Если (Response.bNeedEncryption)
6072         Обновляет Line операцией += с " -encrypt"
6074       Если (Response.bNeedsCompression)
6076         Обновляет Line операцией += с " -compress"
6078       Вызывает ResponseArchive->Logf(TEXT("%s"), *Line)
6080     Вызывает ResponseArchive->Close()
6081     Операция — delete ResponseArchive
6083   Если (bGenerateOrderMap)
6085     Объявляет — FArchive* OutputFile = IFileManager::Get().CreateFileWriter(*OrderMapFileName);
6086     Вызывает OutputFile->SetIsTextFormat(true)
6087     Вызывает OrderMap.WriteOpenOrder(OutputFile)
6088     Вызывает OutputFile->Close()
6089     Операция — delete OutputFile
6092   Возвращает true
6095 Если (FParse::Param(CmdLine, TEXT("AuditFiles")))
6097   Если (NonOptionArguments.Num() != 1)
6099     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -AuditFiles <PakFolder> -CSV=<OutputPath> [-OnlyDeleted] [-Order=<OrderingFile>] [-SortByOrdering]")
6100     Возвращает false
6103   Объявляет — FString PakFilenames = *NonOptionArguments[0];
6104   Вызывает FPaths::MakeStandardFilename(PakFilenames)
6106   Объявляет — FString CSVFilename;
6107   Вызывает FParse::Value( CmdLine, TEXT("CSV="), CSVFilename )
6109   Объявляет — bool bOnlyDeleted = FParse::Param( CmdLine, TEXT("OnlyDeleted") );
6110   Объявляет — bool bSortByOrdering = FParse::Param(CmdLine, TEXT("SortByOrdering"));
6112   Объявляет — FPakOrderMap OrderMap;
6113   Объявляет — FString GameOpenOrderStr;
6114   Если (FParse::Value(CmdLine, TEXT("-order="), GameOpenOrderStr, false))
6116     Объявляет — TArray<FString> GameOpenOrderFiles;
6117     Вызывает GameOpenOrderStr.ParseIntoArray(GameOpenOrderFiles, TEXT(","), true)
6118     Объявляет — bool bMergeOrder = false;
6119     Перебор — for (const FString& GameOpenOrder : GameOpenOrderFiles)
6121       Если (!OrderMap.ProcessOrderFile(*GameOpenOrder, false, bMergeOrder))
6123         Возвращает false
6125       Записывает в bMergeOrder значение true
6128   Объявляет — FString SecondOrderStr;
6129   Если (FParse::Value(CmdLine, TEXT("-secondaryOrder="), SecondOrderStr, false))
6131     Объявляет — TArray<FString> SecondOrderFiles;
6132     Вызывает SecondOrderStr.ParseIntoArray(SecondOrderFiles, TEXT(","), true)
6133     Перебор — for (const FString& SecondOpenOrder : SecondOrderFiles)
6136       Если (!OrderMap.ProcessOrderFile(*SecondOpenOrder, true, true))
6138         Возвращает false
6143   Возвращает AuditPakFiles(*PakFilenames, bOnlyDeleted, CSVFilename, OrderMap, bSortByOrdering )
6146 Если (FParse::Param(CmdLine, TEXT("WhatsAtOffset")))
6148   Если (NonOptionArguments.Num() < 2)
6150     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -WhatsAtOffset <PakFile> [Offset...]")
6151     Возвращает false
6154   Объявляет — FString PakFilename = GetPakPath(*NonOptionArguments[0], false);
6156   Объявляет — TArray<int64> Offsets;
6157   Цикл — for( int ArgI = 1; ArgI < NonOptionArguments.Num(); ArgI++ )
6159     Если ( FCString::IsNumeric(*NonOptionArguments[ArgI]) )
6161       Вызывает Offsets.Add( FCString::Strtoi64( *NonOptionArguments[ArgI], nullptr, 10 ) )
6165   Возвращает ListFilesAtOffset( *PakFilename, Offsets )
6168 Если (FParse::Param(CmdLine, TEXT("CalcCompressionBlockCRCs")))
6170   Если (NonOptionArguments.Num() < 2)
6172     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected -CalcCompressionBlockCRCs <PakFile> [Offset...] " )
6173     Возвращает false
6176   Объявляет — FString PakFilename = GetPakPath(*NonOptionArguments[0], false);
6178   Объявляет — TArray<int64> Offsets;
6179   Цикл — for( int ArgI = 1; ArgI < NonOptionArguments.Num(); ArgI++ )
6181     Если ( FCString::IsNumeric(*NonOptionArguments[ArgI]) )
6183       Вызывает Offsets.Add( FCString::Strtoi64( *NonOptionArguments[ArgI], nullptr, 10 ) )
6187   Возвращает ShowCompressionBlockCRCs( *PakFilename, Offsets, KeyChain )
6190 Если (FParse::Param(CmdLine, TEXT("GeneratePIXMappingFile")))
6192   Если (NonOptionArguments.Num() != 1)
6194     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -GeneratePIXMappingFile <PakFile> [-OutputPath=<OutputPath>]")
6195     Возвращает false
6198   Объявляет — TArray<FString> PakFileList;
6199   Объявляет — const FString& PakFolderName = NonOptionArguments[0];
6200   Если (FPaths::DirectoryExists(PakFolderName))
6202     Объявляет — TArray<FString> PakFilesInFolder;
6203     Вызывает IFileManager::Get().FindFiles(PakFilesInFolder, *PakFolderName, TEXT(".pak"))
6204     Перебор — for (const FString& PakFile : PakFilesInFolder)
6206       Объявляет — FString FullPakFileName = PakFolderName / PakFile;
6207       Вызывает FullPakFileName.ReplaceInline(TEXT("/"), TEXT("\\"))
6208       Вызывает PakFileList.AddUnique(GetPakPath(*FullPakFileName, false))
6212   Объявляет — FString OutputPath;
6213   Вызывает FParse::Value(CmdLine, TEXT("OutputPath="), OutputPath)
6214   Возвращает GeneratePIXMappingFile(PakFileList, OutputPath)
6217 Если (FParse::Param(CmdLine, TEXT("Repack")))
6219   Если (NonOptionArguments.Num() != 1)
6221     Вызывает UE_LOGF(LogPakFile, Error, "Incorrect arguments. Expected: -Repack <PakFile> [-Output=<PakFile>]")
6222     Возвращает false
6225   Объявляет — TArray<FPakInputPair> Entries;
6226   Объявляет — FPakCommandLineParameters CmdLineParameters;
6227   Вызывает ProcessCommandLine(CmdLine, NonOptionArguments, Entries, CmdLineParameters)
6230   Объявляет — FString InputDir = FPaths::GetPath(*NonOptionArguments[0]);
6232   Объявляет — TArray<FString> InputPakFiles;
6233   Если (FPaths::FileExists(NonOptionArguments[0]))
6235     Вызывает InputPakFiles.Add(NonOptionArguments[0])
6237   Иначе
6239     Вызывает IFileManager::Get().FindFiles(InputPakFiles, *InputDir, *FPaths::GetCleanFilename(*NonOptionArguments[0]))
6241     Цикл — for (int Idx = 0; Idx < InputPakFiles.Num(); Idx++)
6243       Записывает в InputPakFiles[Idx] значение InputDir / InputPakFiles[Idx]
6247   Если (InputPakFiles.Num() == 0)
6249     Вызывает UE_LOGF(LogPakFile, Error, "No files found matching '%ls'", *NonOptionArguments[0])
6250     Возвращает false
6254   Объявляет — TArray<FString> OutputPakFiles;
6256   Объявляет — FString OutputPath;
6257   Если (!FParse::Value(CmdLine, TEXT("Output="), OutputPath, false))
6259     Перебор — for (const FString& InputPakFile : InputPakFiles)
6261       Вызывает OutputPakFiles.Add(InputPakFile)
6264   Иначе
6264     Если (IFileManager::Get().DirectoryExists(*OutputPath))
6266       Перебор — for (const FString& InputPakFile : InputPakFiles)
6268         Вызывает OutputPakFiles.Add(FPaths::Combine(OutputPath, FPaths::GetCleanFilename(InputPakFile)))
6271     Иначе
6273       Перебор — for (const FString& InputPakFile : InputPakFiles)
6275         Вызывает OutputPakFiles.Add(OutputPath)
6279   Объявляет — bool bExcludeDeleted = FParse::Param(CmdLine, TEXT("ExcludeDeleted"));
6282   Цикл — for (int Idx = 0; Idx < InputPakFiles.Num(); Idx++)
6284     Вызывает UE_LOGF(LogPakFile, Display, "Repacking %ls into %ls", *InputPakFiles[Idx], *OutputPakFiles[Idx])
6285     Если (!Repack(InputPakFiles[Idx], OutputPakFiles[Idx], CmdLineParameters, KeyChain, !bExcludeDeleted))
6287       Возвращает false
6291   Возвращает true
6294 Объявляет — TArray<FString> CreatePakCommandsList;
6296 Объявляет — FString CreateMultipleCommandListPath;
6297 Если (FParse::Value(CmdLine, TEXT("-CreateMultiple="), CreateMultipleCommandListPath))
6299   Если (!FFileHelper::LoadFileToStringArray(CreatePakCommandsList, *CreateMultipleCommandListPath))
6301     Вызывает UE_LOGF(LogPakFile, Error, "Failed to read command list file '%ls'.", *CreateMultipleCommandListPath)
6302     Возвращает false
6306 Если (NonOptionArguments.Num() > 0 || !CreatePakCommandsList.IsEmpty())
6308   Если (CreatePakCommandsList.IsEmpty())
6310     Вызывает CreatePakCommandsList.Add(CmdLine)
6313   Вызывает CheckAndReallocThreadPool()
6315   Объявляет — FPakCommandLineParameters CommonCmdLineParameters;
6316   Вызывает ProcessCommonCommandLine(CmdLine, CommonCmdLineParameters)
6318   Объявляет — FPakWriterContext PakWriterContext;
6319   Если (!PakWriterContext.Initialize(CommonCmdLineParameters))
6321     Возвращает false
6324   Объявляет — FPakOrderMap OrderMap;
6325   Объявляет — FString GameOpenOrderStr;
6326   Если (FParse::Value(CmdLine, TEXT("-order="), GameOpenOrderStr, false))
6328     Объявляет — TArray<FString> GameOpenOrderFiles;
6329     Вызывает GameOpenOrderStr.ParseIntoArray(GameOpenOrderFiles, TEXT(","), true)
6330     Объявляет — bool bMergeOrder = false;
6331     Перебор — for (const FString& GameOpenOrder : GameOpenOrderFiles)
6333       Если (!OrderMap.ProcessOrderFile(*GameOpenOrder, false, bMergeOrder))
6335         Возвращает false
6337       Записывает в bMergeOrder значение true
6341   Объявляет — FString SecondOrderStr;
6342   Если (FParse::Value(CmdLine, TEXT("-secondaryOrder="), SecondOrderStr, false))
6344     Объявляет — TArray<FString> SecondOrderFiles;
6345     Вызывает SecondOrderStr.ParseIntoArray(SecondOrderFiles, TEXT(","), true)
6346     Перебор — for (const FString& SecondOpenOrder : SecondOrderFiles)
6349       Если (!OrderMap.ProcessOrderFile(*SecondOpenOrder, true, true))
6351         Возвращает false
6358   Объявляет — FString PatchReferenceCryptoKeysFilename;
6359   Объявляет — FKeyChain PatchKeyChain;
6361   Если (FParse::Value(FCommandLine::Get(), TEXT("PatchCryptoKeys="), PatchReferenceCryptoKeysFilename))
6363     Вызывает KeyChainUtilities::LoadKeyChainFromFile(PatchReferenceCryptoKeysFilename, PatchKeyChain)
6364     Вызывает KeyChainUtilities::ApplyEncryptionKeys(PatchKeyChain)
6366   Иначе
6368     Записывает в PatchKeyChain значение KeyChain
6371   Вызывает KeyChainUtilities::ApplyEncryptionKeys(KeyChain)
6373   Объявляет — TArray<FString> TempOutputDirectoriesToDelete;
6374   Объявляет — bool bResult = true;
6375   Перебор — for (const FString& CreatePakCommand : CreatePakCommandsList)
6377     Объявляет — TArray<FString> NonOptionArgumentsForPakFile;
6378     Цикл — for (const TCHAR* CmdLineEnd = *CreatePakCommand; *CmdLineEnd != 0;)
6380       Объявляет — FString Argument = FParse::Token(CmdLineEnd, false);
6381       Если (Argument.Len() > 0 && !Argument.StartsWith(TEXT("-")))
6383         Вызывает NonOptionArgumentsForPakFile.Add(Argument)
6388     Объявляет — FString PakFilename = GetPakPath(*NonOptionArgumentsForPakFile[0], true);
6391     Объявляет — TArray<FPakInputPair> Entries;
6392     Объявляет — FPakCommandLineParameters CmdLineParameters = CommonCmdLineParameters;
6393     Вызывает ProcessPakFileSpecificCommandLine(*CreatePakCommand, NonOptionArgumentsForPakFile, Entries, CmdLineParameters)
6395     Если (CmdLineParameters.bRequiresRehydration)
6397       Если (!InitializeVirtualizationSystem())
6399         Записывает в bResult значение false
6400         Выходит из ближайшего цикла или switch — break;
6404     Объявляет — FKeyChain KeyChainForPakFile = KeyChain;
6405     Объявляет — FString EncryptionKeyOverrideGuidString;
6406     Объявляет — FGuid EncryptionKeyOverrideGuid;
6407     Если (FParse::Value(*CreatePakCommand, TEXT("EncryptionKeyOverrideGuid="), EncryptionKeyOverrideGuidString))
6409       Вызывает FGuid::Parse(EncryptionKeyOverrideGuidString, EncryptionKeyOverrideGuid)
6411     Вызывает KeyChainForPakFile.SetPrincipalEncryptionKey( KeyChainForPakFile.GetEncryptionKeys().Find(EncryptionKeyOverrideGuid) )
6413     Объявляет — int32 LowestSourcePakVersion = 0;
6414     Объявляет — TMap<FString, FFileInfo> SourceFileHashes;
6416     Если (CmdLineParameters.GeneratePatch)
6418       Объявляет — FString TempOutputPath;
6419       Если (!FParse::Value(*CreatePakCommand, TEXT("TempFiles="), TempOutputPath))
6421         Записывает в TempOutputPath значение FPaths::GetPath(PakFilename) / FString(TEXT("TempFiles"))
6424       Вызывает IFileManager::Get().DeleteDirectory(*TempOutputPath)
6426       Вызывает UE_LOGF(LogPakFile, Display, "Generating patch from %ls.", *CmdLineParameters.SourcePatchPakFilename)
6428       Объявляет — TArray<FGuid> UsedEncryptionKeys;
6429       Если (!GenerateHashesFromPak(*CmdLineParameters.SourcePatchPakFilename, *PakFilename, SourceFileHashes, true, PatchKeyChain, /*Out*/LowestSourcePakVersion, &UsedEncryptionKeys))
6431         Вызывает UE_LOGF(LogPakFile, Warning, "Unable to generate hashes from pak file %ls", *CmdLineParameters.SourcePatchPakFilename)
6432         Если (ExtractFilesFromPak(*CmdLineParameters.SourcePatchPakFilename, SourceFileHashes, *TempOutputPath, true, PatchKeyChain, nullptr, nullptr, nullptr, nullptr, &UsedEncryptionKeys) == false)
6434           Вызывает UE_LOGF(LogPakFile, Warning, "Unable to extract files from source pak file for patch")
6436         Иначе
6438           Вызывает TempOutputDirectoriesToDelete.Add(TempOutputPath)
6439           Записывает в CmdLineParameters.SourcePatchDiffDirectory значение TempOutputPath
6443       Если (UsedEncryptionKeys.Num() == 1)
6445         Если (UsedEncryptionKeys[0].IsValid())
6447           Вызывает UE_LOGF(LogPakFile, Display, "Found encryption key %ls in pak file %ls will use to encrypt patch", *((UsedEncryptionKeys[0]).ToString()), *CmdLineParameters.SourcePatchPakFilename)
6448           Вызывает KeyChainForPakFile.SetPrincipalEncryptionKey(KeyChainForPakFile.GetEncryptionKeys().Find(UsedEncryptionKeys[0]))
6454     Объявляет — TArray<FPakInputPair> FilesToAdd;
6455     Вызывает CollectFilesToAdd(FilesToAdd, Entries, OrderMap, CmdLineParameters)
6457     Если (FParse::Param(CmdLine, TEXT("writepakchunkorder")))
6459       Объявляет — FString PakOrderFilename = FPaths::GetPath(PakFilename) + FPaths::GetBaseFilename(PakFilename) + FString(TEXT("-order")) + FString(TEXT(".txt"));
6460       Объявляет — FArchive* PakOrderListArchive = IFileManager::Get().CreateFileWriter(*PakOrderFilename);
6461       Вызывает PakOrderListArchive->SetIsTextFormat(true)
6463       Цикл — for (int32 I = 0; I < FilesToAdd.Num(); ++I)
6465         Объявляет — const FPakInputPair& Entry = FilesToAdd[I];
6466         Объявляет — FString Line = FString::Printf(TEXT("%s %lld"), *Entry.Source, Entry.SuggestedOrder);
6467         Вызывает PakOrderListArchive->Logf(TEXT("%s"), *Line)
6469       Вызывает PakOrderListArchive->Close()
6470       Операция — delete PakOrderListArchive
6473     Если (CmdLineParameters.GeneratePatch)
6476       Объявляет — TArray<FPakInputPair> DeleteRecords = GetNewDeleteRecords(FilesToAdd, SourceFileHashes);
6479       Если (LowestSourcePakVersion < FPakInfo::PakFile_Version_DeleteRecords)
6481         Объявляет — int32 CurrentPatchChunkIndex = GetPakChunkIndexFromFilename(PakFilename);
6483         Вызывает UE_LOGF(LogPakFile, Display, "Some patch source paks were generated with an earlier version of UnrealPak that didn't support delete records. checking for historic assets that have moved between chunks to avoid creating invalid delete records")
6484         Объявляет — FString SourcePakFolder = FPaths::GetPath(CmdLineParameters.SourcePatchPakFilename);
6487         Вызывает ProcessLegacyFileMoves(DeleteRecords, SourceFileHashes, SourcePakFolder, FilesToAdd, CurrentPatchChunkIndex)
6489       Вызывает FilesToAdd.Append(DeleteRecords)
6492       Вызывает RemoveIdenticalFiles(FilesToAdd, CmdLineParameters.SourcePatchDiffDirectory, SourceFileHashes, CmdLineParameters.SeekOptParams, CmdLineParameters.ChangedFilesOutputFilename)
6495     Если (!PakWriterContext.AddPakFile(*PakFilename, FilesToAdd, KeyChainForPakFile))
6497       Записывает в bResult значение false
6498       Выходит из ближайшего цикла или switch — break;
6502   Обновляет bResult операцией &= с PakWriterContext.Flush()
6504   Перебор — for (const FString& TempOutputDirectory : TempOutputDirectoriesToDelete)
6507     Вызывает IFileManager::Get().DeleteDirectory(*TempOutputDirectory, false, true)
6510   Ветка препроцессора — #if USE_DDC_FOR_COMPRESSED_FILES
6511     Вызывает GetDerivedDataCacheRef().WaitForQuiescence(true)
6514   Возвращает bResult
6517 Вызывает UE_LOGF(LogPakFile, Error, "No pak file name specified. Usage:")
6518 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Test")
6519 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Verify")
6520 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Info")
6521 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -List [-ExcludeDeleted]")
6522 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> <GameUProjectName> <GameFolderName> -ExportDependencies=<OutputFileBase> -NoAssetRegistryCache -ForceDependsGathering")
6523 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Extract <ExtractDir> [-Filter=<filename>]")
6524 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Create=<ResponseFile> [Options]")
6525 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Dest=<MountPoint>")
6526 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -Repack [-Output=Path] [-ExcludeDeleted] [Options]")
6527 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename1> <PakFilename2> -diff")
6528 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFolder> -AuditFiles [-OnlyDeleted] [-CSV=<filename>] [-order=<OrderingFile>] [-SortByOrdering]")
6529 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFilename> -WhatsAtOffset [offset1] [offset2] [offset3] [...]")
6530 Вызывает UE_LOGF(LogPakFile, Error, "  UnrealPak <PakFolder> -GeneratePIXMappingFile -OutputPath=<Path>")
6531 Вызывает UE_LOGF(LogPakFile, Error, "  Options:")
6532 Вызывает UE_LOGF(LogPakFile, Error, "    -blocksize=<BlockSize>")
6533 Вызывает UE_LOGF(LogPakFile, Error, "    -bitwindow=<BitWindow>")
6534 Вызывает UE_LOGF(LogPakFile, Error, "    -compress")
6535 Вызывает UE_LOGF(LogPakFile, Error, "    -encrypt")
6536 Вызывает UE_LOGF(LogPakFile, Error, "    -order=<OrderingFile>")
6537 Вызывает UE_LOGF(LogPakFile, Error, "    -diff (requires 2 filenames first)")
6538 Вызывает UE_LOGF(LogPakFile, Error, "    -enginedir (specify engine dir for when using ini encryption configs)")
6539 Вызывает UE_LOGF(LogPakFile, Error, "    -projectdir (specify project dir for when using ini encryption configs)")
6540 Вызывает UE_LOGF(LogPakFile, Error, "    -cryptokeys=<cryptofile> (For example Crypto.json in cooked data)")
6541 Вызывает UE_LOGF(LogPakFile, Error, "    -encryptionini (specify ini base name to gather encryption settings from)")
6542 Вызывает UE_LOGF(LogPakFile, Error, "    -extracttomountpoint (Extract to mount point path of pak file)")
6543 Вызывает UE_LOGF(LogPakFile, Error, "    -encryptindex (encrypt the pak file index, making it unusable in unrealpak without supplying the key)")
6544 Вызывает UE_LOGF(LogPakFile, Error, "    -compressionformat[s]=<Format[,format2,...]> (set the format(s) to compress with, falling back on failures)")
6545 Вызывает UE_LOGF(LogPakFile, Error, "    -encryptionkeyoverrideguid (override the encryption key guid used for encrypting data in this pak file)")
6546 Вызывает UE_LOGF(LogPakFile, Error, "    -sign (generate a signature (.sig) file alongside the pak)")
6547 Вызывает UE_LOGF(LogPakFile, Error, "    -fallbackOrderForNonUassetFiles (if order is not specified for ubulk/uexp files, figure out implicit order based on the uasset order. Generally applies only to the cooker order)")
6549 Возвращает false
```

<a id="sym-960402"></a>

## ExecuteUnrealPak::__anone0a6ee141602

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5759 · function

```
ExecuteUnrealPak::__anone0a6ee141602(int32 Idx)
```

Лямбда AST · строки 5759–5759

```
5759 Захват лямбды — [&Commands, &Result]
5759 Если (!ExecuteUnrealPak(*Commands[Idx]))
5759   Записывает в Result значение false
```

<a id="sym-960403"></a>

## ExecuteUnrealPak::__anone0a6ee141702

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5879 · function

```
ExecuteUnrealPak::__anone0a6ee141702(int32 Idx)
```

Лямбда AST · строки 5879–5889

```
5869 Захват лямбды — [&FilesToList, &CSVFilename, &bOutputCSV, &bAppendCSV, &bExtractToMountPoint, &KeyChain, &bIncludeFooter, &SizeFilter, &bExcludeDeleted, &bSucceeded]
5880 Объявляет — const FString& PakFilename = FilesToList[Idx];
5881 Объявляет — FString ThisPaksCSV = CSVFilename;
5882 Если (bOutputCSV && !bAppendCSV && FilesToList.Num() > 1)
5885   Записывает в ThisPaksCSV значение CSVFilename / FPaths::GetCleanFilename(PakFilename) + TEXT(".csv")
5888 Записывает в bSucceeded[Idx] значение ListFilesInPak(*PakFilename, SizeFilter, !bExcludeDeleted, *ThisPaksCSV, bExtractToMountPoint, KeyChain, bAppendCSV, bIncludeFooter)
```

<a id="sym-960404"></a>

## ExecuteUnrealPak::__anone0a6ee141802

Source/Developer/PakFileUtilities/Private/PakFileUtilities.cpp, строка 5921 · function

```
ExecuteUnrealPak::__anone0a6ee141802(const FString& PakFileOrFolder, FString& OutFolder, TArray<FString>& OutFiles)
```

Лямбда AST · строки 5921–5933

```
5920 Захват лямбды — []
5922 Если (FPaths::DirectoryExists(PakFileOrFolder))
5924   Записывает в OutFolder значение PakFileOrFolder
5925   Вызывает IFileManager::Get().FindFiles(OutFiles, *PakFileOrFolder, TEXT(".pak"))
5927 Иначе
5929   Объявляет — FString PakFile = GetPakPath(*PakFileOrFolder, false);
5930   Записывает в OutFolder значение FPaths::GetPath(PakFile)
5931   Вызывает OutFiles.Emplace(FPaths::GetCleanFilename(PakFile))
```

<a id="sym-960405"></a>

## FSignedArchiveWriter::FSignedArchiveWriter

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 8 · function

```
FSignedArchiveWriter::FSignedArchiveWriter(FArchive & InPak,const FString & InPakFilename,const FRSAKeyHandle InSigningKey)
```

AST · строки 8–19

```
9 Инициализирует — : FArchive(InPak) , BufferArchive(Buffer) , PakWriter(InPak) , PakSignaturesFilename(FPaths::ChangeExtension(InPakFilename, TEXT("sig"))) , SizeOnDisk(0) , PakSize(0) , SigningKey(InSigningKey)
17 Вызывает check(IsSaving())
18 Вызывает Buffer.Reserve(FPakInfo::MaxChunkDataSize)
```

<a id="sym-960406"></a>

## FSignedArchiveWriter::~FSignedArchiveWriter

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 21 · function

```
FSignedArchiveWriter::~FSignedArchiveWriter()
```

AST · строки 21–28

```
23 Если (BufferArchive.Tell() > 0)
25   Вызывает SerializeBufferAndSign()
27 Операция — delete &PakWriter
```

<a id="sym-960407"></a>

## FSignedArchiveWriter::SerializeBufferAndSign

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 30 · function

```
void FSignedArchiveWriter::SerializeBufferAndSign()
```

AST · строки 30–39

```
33 Вызывает ChunkHashes.Add(ComputePakChunkHash(&Buffer[0], Buffer.Num()))
36 Вызывает PakWriter.Serialize(&Buffer[0], Buffer.Num())
37 Вызывает BufferArchive.Seek(0)
38 Вызывает Buffer.Empty(FPakInfo::MaxChunkDataSize)
```

<a id="sym-960408"></a>

## FSignedArchiveWriter::Close

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 41 · function

```
bool FSignedArchiveWriter::Close()
```

AST · строки 41–55

```
43 Если (BufferArchive.Tell() > 0)
45   Вызывает SerializeBufferAndSign()
48 Объявляет — FArchive* SignatureWriter = IFileManager::Get().CreateFileWriter(*PakSignaturesFilename);
49 Объявляет — FPakSignatureFile SignatureFile;
50 Вызывает SignatureFile.SetChunkHashesAndSign(ChunkHashes, SignatureData, SigningKey)
51 Вызывает SignatureFile.Serialize(*SignatureWriter)
52 Операция — delete SignatureWriter
54 Возвращает FArchive::Close()
```

<a id="sym-960409"></a>

## FSignedArchiveWriter::Serialize

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 57 · function

```
void FSignedArchiveWriter::Serialize(void * Data,int64 Length)
```

AST · строки 57–84

```
61 Объявляет — uint8* DataToWrite = (uint8*)Data;
62 Объявляет — int64 RemainingSize = Length;
63 Цикл с условием — while (RemainingSize > 0)
65   Объявляет — int64 BufferPos = BufferArchive.Tell();
66   Объявляет — int64 SizeToWrite = RemainingSize;
67   Если (BufferPos + SizeToWrite > FPakInfo::MaxChunkDataSize)
69     Записывает в SizeToWrite значение FPakInfo::MaxChunkDataSize - BufferPos
72   Вызывает BufferArchive.Serialize(DataToWrite, SizeToWrite)
73   Если (BufferArchive.Tell() == FPakInfo::MaxChunkDataSize)
75     Вызывает SerializeBufferAndSign()
78   Обновляет SizeOnDisk операцией += с SizeToWrite
79   Обновляет PakSize операцией += с SizeToWrite
81   Обновляет RemainingSize операцией -= с SizeToWrite
82   Обновляет DataToWrite операцией += с SizeToWrite
```

<a id="sym-960410"></a>

## FSignedArchiveWriter::Tell

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 86 · function

```
int64 FSignedArchiveWriter::Tell()
```

AST · строки 86–89

```
88 Возвращает PakSize
```

<a id="sym-960411"></a>

## FSignedArchiveWriter::TotalSize

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 91 · function

```
int64 FSignedArchiveWriter::TotalSize()
```

AST · строки 91–94

```
93 Возвращает PakSize
```

<a id="sym-960412"></a>

## FSignedArchiveWriter::Seek

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.cpp, строка 96 · function

```
void FSignedArchiveWriter::Seek(int64 InPos)
```

Передаёт управление UE_LOGF с аргументами LogPakFile, Fatal, "Seek is not supported in FSignedArchiveWriter.". Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает UE_LOGF(LogPakFile, Fatal, "Seek is not supported in FSignedArchiveWriter.")
```

<a id="sym-960413"></a>

## FSignedArchiveWriter::SerializeBufferAndSign

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 37 · prototype

```
void FSignedArchiveWriter::SerializeBufferAndSign()
```

[Разбор связанной реализации](symbols-0961.md#sym-960407)

Комментарий исходника

```
Serializes and signs a buffer
```

<a id="sym-960414"></a>

## FSignedArchiveWriter::FSignedArchiveWriter

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 41 · prototype

```
FSignedArchiveWriter::FSignedArchiveWriter(FArchive & InPak,const FString & InPakFilename,const FRSAKeyHandle InSigningKey)
```

[Разбор связанной реализации](symbols-0961.md#sym-960405)

<a id="sym-960415"></a>

## FSignedArchiveWriter::~FSignedArchiveWriter

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 42 · prototype

```
FSignedArchiveWriter::~FSignedArchiveWriter()
```

[Разбор связанной реализации](symbols-0961.md#sym-960406)

<a id="sym-960416"></a>

## FSignedArchiveWriter::Close

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 45 · prototype

```
bool FSignedArchiveWriter::Close()
```

[Разбор связанной реализации](symbols-0961.md#sym-960408)

Комментарий исходника

```
FArchive interface
```

<a id="sym-960417"></a>

## FSignedArchiveWriter::Serialize

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 46 · prototype

```
void FSignedArchiveWriter::Serialize(void * Data,int64 Length)
```

[Разбор связанной реализации](symbols-0961.md#sym-960409)

<a id="sym-960418"></a>

## FSignedArchiveWriter::Tell

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 47 · prototype

```
int64 FSignedArchiveWriter::Tell()
```

[Разбор связанной реализации](symbols-0961.md#sym-960410)

<a id="sym-960419"></a>

## FSignedArchiveWriter::TotalSize

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 48 · prototype

```
int64 FSignedArchiveWriter::TotalSize()
```

[Разбор связанной реализации](symbols-0961.md#sym-960411)

<a id="sym-960420"></a>

## FSignedArchiveWriter::Seek

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 49 · prototype

```
void FSignedArchiveWriter::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-0961.md#sym-960412)

<a id="sym-960421"></a>

## FSignedArchiveWriter::SetSignatureData

Source/Developer/PakFileUtilities/Private/SignedArchiveWriter.h, строка 51 · function

```
void FSignedArchiveWriter::SetSignatureData(TArray<uint8> & InSignatureData)
```

AST · строки 51–54

```
53 Записывает в SignatureData значение MoveTemp(InSignatureData)
```

<a id="sym-960422"></a>

## FKeyChainTest::RunTest

Source/Developer/PakFileUtilities/Private/Tests/KeyChainTest.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FKeyChainTest,"System.Core.Misc.KeyChain",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FKeyChainTest::RunTest(const FString & Parameters)
```

AST · строки 13–150

```
15 Объявляет — const FGuid DefaultGuid;
16 Объявляет — uint32 SigningKeyDummy = 42;
17 Объявляет — const FRSAKeyHandle DefaultSigningKey = reinterpret_cast<const FRSAKeyHandle>(&SigningKeyDummy);
21 Объявляет — FKeyChain Chain;
22 Вызывает TestTrue(TEXT("Default construct - principal key is invalid"), Chain.GetPrincipalEncryptionKey() == nullptr)
23 Вызывает TestTrue(TEXT("Default construct - signing key is invalid"), Chain.GetSigningKey() == nullptr)
24 Вызывает TestTrue(TEXT("Default construct - encryption keys are empty"), Chain.GetEncryptionKeys().Num() == 0)
29 Объявляет — FKeyChain Chain;
30 Вызывает Chain.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey { TEXT("Default"), DefaultGuid, FAES::FAESKey() })
31 Вызывает Chain.SetPrincipalEncryptionKey(Chain.GetEncryptionKeys().Find(DefaultGuid))
32 Вызывает Chain.SetSigningKey(DefaultSigningKey)
34 Объявляет — FKeyChain Copy(Chain);
36 Вызывает TestTrue(TEXT("Copy construct - with valid principal key does NOT copy pointer"), Copy.GetPrincipalEncryptionKey() != Chain.GetPrincipalEncryptionKey())
38 Вызывает TestTrue(TEXT("Copy construct - principal key name matches"), Copy.GetPrincipalEncryptionKey()->Name == Chain.GetPrincipalEncryptionKey()->Name)
40 Вызывает TestTrue(TEXT("Copy construct - principal key GUID name matches"), Copy.GetPrincipalEncryptionKey()->Guid == Chain.GetPrincipalEncryptionKey()->Guid)
42 Вызывает TestTrue(TEXT("Copy construct - with valid principal key sets principal key"), Copy.GetPrincipalEncryptionKey() == Copy.GetEncryptionKeys().Find(DefaultGuid))
44 Вызывает TestTrue(TEXT("Copy construct - signing key matches"), Copy.GetSigningKey() == Chain.GetSigningKey())
51 Объявляет — FKeyChain Chain;
52 Вызывает Chain.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey{TEXT("Default"), DefaultGuid, FAES::FAESKey()})
53 Вызывает Chain.SetPrincipalEncryptionKey(Chain.GetEncryptionKeys().Find(DefaultGuid))
54 Вызывает Chain.SetSigningKey(DefaultSigningKey)
56 Объявляет — FKeyChain Copy;
57 Записывает в Copy значение Chain
59 Вызывает TestTrue(TEXT("Copy assign - with valid principal key does NOT copy pointer"), Copy.GetPrincipalEncryptionKey() != Chain.GetPrincipalEncryptionKey())
61 Вызывает TestTrue(TEXT("Copy assign - principal key name matches"), Copy.GetPrincipalEncryptionKey()->Name == Chain.GetPrincipalEncryptionKey()->Name)
63 Вызывает TestTrue(TEXT("Copy assign - principal key GUID name matches"), Copy.GetPrincipalEncryptionKey()->Guid == Chain.GetPrincipalEncryptionKey()->Guid)
65 Вызывает TestTrue(TEXT("Copy assign - with valid principal key sets principal key"), Copy.GetPrincipalEncryptionKey() == Copy.GetEncryptionKeys().Find(DefaultGuid))
67 Вызывает TestTrue(TEXT("Copy assign - signing key matches"), Copy.GetSigningKey() == Chain.GetSigningKey())
72 Объявляет — FKeyChain Copy;
73 Вызывает Copy.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey { TEXT("Default"), DefaultGuid, FAES::FAESKey() })
74 Вызывает Copy.SetPrincipalEncryptionKey(Copy.GetEncryptionKeys().Find(DefaultGuid))
75 Вызывает Copy.SetSigningKey(DefaultSigningKey)
77 Объявляет — FKeyChain Chain;
78 Записывает в Copy значение Chain
80 Вызывает TestTrue(TEXT("Copy assign - empty instance, clears principal key"), Copy.GetPrincipalEncryptionKey() == nullptr)
82 Вызывает TestTrue(TEXT("Copy assign - empty instance, clears encryption keys"), Copy.GetEncryptionKeys().Num() == 0)
84 Вызывает TestTrue(TEXT("Copy assign - signing key is invalid"), Copy.GetSigningKey() == nullptr)
91 Объявляет — FKeyChain Moved;
92 Вызывает Moved.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey { TEXT("Default"), DefaultGuid, FAES::FAESKey() })
93 Вызывает Moved.SetPrincipalEncryptionKey(Moved.GetEncryptionKeys().Find(DefaultGuid))
94 Вызывает Moved.SetSigningKey(DefaultSigningKey)
96 Объявляет — FKeyChain Chain(MoveTemp(Moved));
98 Вызывает TestTrue(TEXT("Move construct - with valid principal key sets principal key"), Chain.GetPrincipalEncryptionKey() == Chain.GetEncryptionKeys().Find(DefaultGuid))
100 Вызывает TestTrue(TEXT("Move construct - with valid principal key sets signing key"), Chain.GetSigningKey() == DefaultSigningKey)
102 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetPrincipalEncryptionKey() == nullptr)
104 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetSigningKey() == InvalidRSAKeyHandle)
106 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetEncryptionKeys().Num() == 0)
113 Объявляет — FKeyChain Moved;
114 Вызывает Moved.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey{TEXT("Default"), DefaultGuid, FAES::FAESKey()})
115 Вызывает Moved.SetPrincipalEncryptionKey(Moved.GetEncryptionKeys().Find(DefaultGuid))
116 Вызывает Moved.SetSigningKey(DefaultSigningKey)
118 Объявляет — FKeyChain Chain;
119 Записывает в Chain значение MoveTemp(Moved)
121 Вызывает TestTrue(TEXT("Move construct - with valid principal key sets principal key"), Chain.GetPrincipalEncryptionKey() == Chain.GetEncryptionKeys().Find(DefaultGuid))
123 Вызывает TestTrue(TEXT("Move construct - with valid principal key sets signing key"), Chain.GetSigningKey() == DefaultSigningKey)
125 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetPrincipalEncryptionKey() == nullptr)
127 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetSigningKey() == InvalidRSAKeyHandle)
129 Вызывает TestTrue(TEXT("Move construct - invalidates moved instance"), Moved.GetEncryptionKeys().Num() == 0)
134 Объявляет — FKeyChain Copy;
135 Вызывает Copy.GetEncryptionKeys().Add(DefaultGuid, FNamedAESKey{TEXT("Default"), DefaultGuid, FAES::FAESKey()})
136 Вызывает Copy.SetPrincipalEncryptionKey(Copy.GetEncryptionKeys().Find(DefaultGuid))
138 Записывает в Copy значение FKeyChain()
140 Вызывает TestTrue(TEXT("Move assign - empty instance, clears principal key"), Copy.GetPrincipalEncryptionKey() == nullptr)
142 Вызывает TestTrue(TEXT("Move assign - empty instance, clears encryption keys"), Copy.GetEncryptionKeys().Num() == 0)
144 Вызывает TestTrue(TEXT("Move assign - invalidates signing key"), Copy.GetSigningKey() == InvalidRSAKeyHandle)
149 Возвращает true
```

<a id="sym-960423"></a>

## FPakOrderMap::FPakOrderMap

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 31 · function

```
FPakOrderMap::FPakOrderMap()
```

AST · строки 31–34

```
32 Инициализирует — : MaxPrimaryOrderIndex(MAX_uint64) , MaxIndex(0)
34 Пустое тело функции.
```

<a id="sym-960424"></a>

## FPakOrderMap::Empty

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 36 · function

```
void FPakOrderMap::Empty()
```

AST · строки 36–41

```
38 Вызывает OrderMap.Empty()
39 Записывает в MaxPrimaryOrderIndex значение MAX_uint64
40 Записывает в MaxIndex значение 0
```

<a id="sym-960425"></a>

## FPakOrderMap::Num

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 43 · function

```
int32 FPakOrderMap::Num() const
```

Возвращает результат OrderMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает OrderMap.Num()
```

<a id="sym-960426"></a>

## FPakOrderMap::Add

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 49 · function

```
void FPakOrderMap::Add(const FString & Filename,uint64 Index)
```

AST · строки 49–53

```
51 Вызывает OrderMap.Add(Filename, Index)
52 Записывает в MaxIndex значение FMath::Max(MaxIndex, Index)
```

<a id="sym-960427"></a>

## FPakOrderMap::AddOffset

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 59 · function

```
void FPakOrderMap::AddOffset(const FString & Filename,uint64 Offset)
```

AST · строки 59–63

```
61 Вызывает OrderMap.Add(Filename, Offset)
62 Записывает в MaxIndex значение FMath::Max(MaxIndex, Offset)
```

<a id="sym-960428"></a>

## FPakOrderMap::ConvertOffsetsToOrder

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 66 · function

```
void FPakOrderMap::ConvertOffsetsToOrder()
```

AST · строки 66–84

```
68 Объявляет — TArray<TPair<FString, uint64>> FilenameAndOffsets;
69 Перебор — for (auto& FilenameAndOffset : OrderMap)
71   Вызывает FilenameAndOffsets.Add(FilenameAndOffset)
73 Вызывает FilenameAndOffsets.Sort([](const TPair<FString, uint64>& A, const TPair<FString, uint64>& B) { return A.Value < B.Value; })
77 Объявляет — int64 Index = 0;
78 Перебор — for (auto& FilenameAndOffset : FilenameAndOffsets)
80   Записывает в OrderMap[FilenameAndOffset.Key] значение Index
81   Операция — ++Index
83 Записывает в MaxIndex значение Index - 1
```

<a id="sym-960429"></a>

## FPakOrderMap::ConvertOffsetsToOrder::__anone82cb1bd0102

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 74 · function

```
FPakOrderMap::ConvertOffsetsToOrder::__anone82cb1bd0102(const TPair<FString, uint64>& A, const TPair<FString, uint64>& B)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает A.Value < B.Value
```

<a id="sym-960430"></a>

## FPakOrderMap::ProcessOrderFile

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 86 · prototype

```
bool FPakOrderMap::ProcessOrderFile(const TCHAR * ResponseFile,bool bSecondaryOrderFile=false,bool bMergeOrder=false,TOptional<uint64> InOffset={})
```

[Разбор связанной реализации](symbols-0961.md#sym-960274)

<a id="sym-960431"></a>

## FPakOrderMap::MergeOrderMap

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 89 · prototype

```
void FPakOrderMap::MergeOrderMap(FPakOrderMap && Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960275)

Комментарий исходника

```
Merge another order map into this one where the files are not already ordered by this map. Steals the strings and empties the other order map.
```

<a id="sym-960432"></a>

## FPakOrderMap::GetFileOrder

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 91 · prototype

```
uint64 FPakOrderMap::GetFileOrder(const FString & Path,bool bAllowUexpUBulkFallback,bool * OutIsPrimary=nullptr) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960276)

<a id="sym-960433"></a>

## FPakOrderMap::WriteOpenOrder

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 93 · prototype

```
void FPakOrderMap::WriteOpenOrder(FArchive * Ar)
```

[Разбор связанной реализации](symbols-0961.md#sym-960277)

<a id="sym-960434"></a>

## FPakOrderMap::GetMaxIndex

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 95 · function

```
uint64 FPakOrderMap::GetMaxIndex()
```

AST · строки 95–95

```
95 Возвращает MaxIndex
```

<a id="sym-960435"></a>

## FPakOrderMap::RemapLocalizationPathIfNeeded

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 98 · prototype

```
FString FPakOrderMap::RemapLocalizationPathIfNeeded(const FString & PathLower,FString & OutRegion) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960279)

<a id="sym-960436"></a>

## ExecuteUnrealPak

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 106 · prototype

```
bool ExecuteUnrealPak(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-0961.md#sym-960401)

<a id="sym-960437"></a>

## FPakFooterInfo::FPakFooterInfo

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 111 · function

```
FPakFooterInfo::FPakFooterInfo(const TCHAR * InFilename,const FString & InMountPoint,FPakInfo & InInfo,TArray<FPakEntryPair> & InIndex)
```

AST · строки 111–117

```
112 Инициализирует — : Filename(InFilename) , MountPoint(InMountPoint) , Info(InInfo) , Index(InIndex)
116 Пустое тело функции.
```

<a id="sym-960438"></a>

## FPakFooterInfo::SetEncryptionInfo

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 118 · function

```
void FPakFooterInfo::SetEncryptionInfo(const FKeyChain & InKeyChain,uint64 * InTotalEncryptedDataSize)
```

AST · строки 118–122

```
120 Записывает в KeyChain значение &InKeyChain
121 Записывает в TotalEncryptedDataSize значение InTotalEncryptedDataSize
```

<a id="sym-960439"></a>

## FPakFooterInfo::SetFileRegionInfo

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 123 · function

```
void FPakFooterInfo::SetFileRegionInfo(bool bInFileRegions,TArray<FFileRegion> & InAllFileRegions)
```

AST · строки 123–127

```
125 Записывает в bFileRegions значение bInFileRegions
126 Записывает в AllFileRegions значение &InAllFileRegions
```

<a id="sym-960440"></a>

## WritePakFooter

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 145 · prototype

```
void WritePakFooter(FArchive & PakHandle,FPakFooterInfo & FooterInfo)
```

[Разбор связанной реализации](symbols-0961.md#sym-960352)

Комментарий исходника

```
Write the index and other data at the end of a pak file after all the entries
```

<a id="sym-960441"></a>

## SignPakFile

Source/Developer/PakFileUtilities/Public/PakFileUtilities.h, строка 148 · prototype

```
bool SignPakFile(const FString & InPakFilename,const FRSAKeyHandle InSigningKey)
```

[Разбор связанной реализации](symbols-0961.md#sym-960264)

Комментарий исходника

```
Take an existing pak file and regenerate the signature file
```

<a id="sym-960442"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConvexDecompTool,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-960443"></a>

## FVHACDProgressCallback::FVHACDProgressCallback

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 26 · function

```
FVHACDProgressCallback::FVHACDProgressCallback(void)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-960444"></a>

## FVHACDProgressCallback::~FVHACDProgressCallback

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 27 · function

```
FVHACDProgressCallback::~FVHACDProgressCallback()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-960445"></a>

## FVHACDProgressCallback::Update

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 29 · function

```
void FVHACDProgressCallback::Update(const double overallProgress,const double stageProgress,const double operationProgress,const char * const stage,const char * const operation)
```

AST · строки 29–36

```
31 Если (IsInGameThread())
33   Объявляет — FString StatusString = FString::Printf(TEXT("Processing [%s]..."), ANSI_TO_TCHAR(stage));
34   Вызывает GWarn->StatusUpdate(stageProgress*10.f, 1000, FText::FromString(StatusString))
```

<a id="sym-960446"></a>

## FVHACDLogger::~FVHACDLogger

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 44 · function

```
FVHACDLogger::~FVHACDLogger()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-960447"></a>

## FVHACDLogger::Log

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 45 · function

```
void FVHACDLogger::Log(const char * const msg)
```

AST · строки 45–48

```
47 Вызывает UE_LOGF(LogConvexDecompTool, Log, "VHACD: %ls", ANSI_TO_TCHAR(msg))
```

<a id="sym-960448"></a>

## FVHACDProfiler::~FVHACDProfiler

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 57 · function

```
FVHACDProfiler::~FVHACDProfiler()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-960449"></a>

## FVHACDProfiler::AllocTagId

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 59 · function

```
unsigned int FVHACDProfiler::AllocTagId(const char * const tagName)
```

Возвращает результат FCpuProfilerTrace::OutputEventType с аргументами tagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FCpuProfilerTrace::OutputEventType(tagName)
```

<a id="sym-960450"></a>

## FVHACDProfiler::EnterTag

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 64 · function

```
void FVHACDProfiler::EnterTag(unsigned int tagId)
```

Передаёт управление FCpuProfilerTrace::OutputBeginEvent с аргументами tagId. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает FCpuProfilerTrace::OutputBeginEvent(tagId)
```

<a id="sym-960451"></a>

## FVHACDProfiler::ExitTag

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 69 · function

```
void FVHACDProfiler::ExitTag()
```

Передаёт управление FCpuProfilerTrace::OutputEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FCpuProfilerTrace::OutputEndEvent()
```

<a id="sym-960452"></a>

## FVHACDProfiler::Bookmark

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 74 · function

```
void FVHACDProfiler::Bookmark(const char * text)
```

AST · строки 74–77

```
76 Вызывает TRACE_BOOKMARK(TEXT("%s"), ANSI_TO_TCHAR(text))
```

<a id="sym-960453"></a>

## FVHACDTaskRunner::~FVHACDTaskRunner

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 85 · function

```
FVHACDTaskRunner::~FVHACDTaskRunner()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-960454"></a>

## FVHACDTaskRunner::StartTask

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 87 · function

```
void * FVHACDTaskRunner::StartTask(std::function<void ()> func)
```

AST · строки 87–94

```
93 Возвращает new TFuture<void>(Async(EAsyncExecution::ThreadPool, [func](){func();}))
```

<a id="sym-960455"></a>

## FVHACDTaskRunner::StartTask::__anon9066c52c0102

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 93 · function

```
FVHACDTaskRunner::StartTask::__anon9066c52c0102()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [func]
93 Вызывает func()
```

<a id="sym-960456"></a>

## FVHACDTaskRunner::JoinTask

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 96 · function

```
void FVHACDTaskRunner::JoinTask(void * Task)
```

AST · строки 96–101

```
98 Объявляет — TFuture<void>* Future = (TFuture<void>*)Task;
99 Вызывает Future->Wait()
100 Операция — delete Future
```

<a id="sym-960457"></a>

## btAlignedAllocImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 106 · function

```
void * btAlignedAllocImpl(size_t size,int32_t alignment)
```

Возвращает результат FMemory::Malloc с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FMemory::Malloc(size, alignment)
```

<a id="sym-960458"></a>

## btAlignedFreeImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 111 · function

```
void btAlignedFreeImpl(void * memblock)
```

Передаёт управление FMemory::Free с аргументами memblock. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает FMemory::Free(memblock)
```

<a id="sym-960459"></a>

## btAllocImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 116 · function

```
void * btAllocImpl(size_t size)
```

Возвращает результат FMemory::Malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FMemory::Malloc(size)
```

<a id="sym-960460"></a>

## btFreeImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 121 · function

```
void btFreeImpl(void * memblock)
```

Передаёт управление FMemory::Free с аргументами memblock. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FMemory::Free(memblock)
```

<a id="sym-960461"></a>

## InitParameters

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 126 · function

```
void InitParameters(IVHACD::Parameters & VHACD_Params,uint32 InHullCount,uint32 InMaxHullVerts,uint32 InResolution)
```

AST · строки 126–147

```
129 Вызывает btAlignedAllocSetCustom(btAllocImpl, btFreeImpl)
130 Вызывает btAlignedAllocSetCustomAligned(btAlignedAllocImpl, btAlignedFreeImpl)
132 Ветка препроцессора — #ifdef DEBUG_VHACD
133   Записывает в VHACD_Params.m_logger значение &VHACDLogger
135 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
136   Записывает в VHACD_Params.m_profiler значение &VHACDProfiler
138 Записывает в VHACD_Params.m_taskRunner значение &VHACDTaskRunner
139 Записывает в VHACD_Params.m_resolution значение FMath::Max(InResolution, (uint32)10000)
140 Записывает в VHACD_Params.m_maxNumVerticesPerCH значение FMath::Max(InMaxHullVerts, (uint32)4)
141 Записывает в VHACD_Params.m_concavity значение 0
142 Записывает в VHACD_Params.m_maxConvexHulls значение InHullCount
143 Записывает в VHACD_Params.m_oclAcceleration значение false
144 Записывает в VHACD_Params.m_minVolumePerCH значение 0.003f
145 Записывает в VHACD_Params.m_projectHullVertices значение true
146 Записывает в VHACD_Params.m_pca значение 1
```

<a id="sym-960462"></a>

## DecomposeMeshToHulls

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 149 · function

```
void DecomposeMeshToHulls(UBodySetup * InBodySetup,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,uint32 InHullCount,int32 InMaxHullVerts,uint32 InResolution)
```

AST с фрагментами · строки 149–232

```
151 Вызывает check(InBodySetup != NULL)
153 Объявляет — bool bSuccess = false;
156 Объявляет — FBox VertBox(ForceInit);
157 Перебор — for (const FVector3f& Vert : InVertices)
159   Обновляет VertBox операцией += с (FVector)Vert
163 Если (VertBox.IsValid == 0 || VertBox.GetSize().GetMax() < 1.f || VertBox.GetSize().GetMin() < 0.1f)
165   Завершает вызов без значения
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DecomposeMeshToHulls)
170 Вызывает btAlignedAllocSetCustom(btAllocImpl, btFreeImpl)
171 Вызывает btAlignedAllocSetCustomAligned(btAlignedAllocImpl, btAlignedFreeImpl)
173 Объявляет — FVHACDProgressCallback VHACD_Callback;
174 Объявляет — IVHACD::Parameters VHACD_Params;
176 Вызывает InitParameters(VHACD_Params, InHullCount, InMaxHullVerts,InResolution)
178 Записывает в VHACD_Params.m_callback значение &VHACD_Callback
180 Если (IsInGameThread())
182   Вызывает GWarn->BeginSlowTask(NSLOCTEXT("ConvexDecompTool", "BeginCreatingCollisionTask", "Creating Collision"), true, false)
185 Объявляет — IVHACD* InterfaceVHACD = CreateVHACD();
187 Объявляет — const float* const Verts = (float*)InVertices.GetData();
188 Объявляет — const unsigned int NumVerts = InVertices.Num();
189 Объявляет — const uint32_t* const Tris = (uint32_t*)InIndices.GetData();
190 Объявляет — const unsigned int NumTris = InIndices.Num() / 3;
192 Записывает в bSuccess значение InterfaceVHACD->Compute(Verts, NumVerts, Tris, NumTris, VHACD_Params)
194 Если (IsInGameThread())
196   Вызывает GWarn->EndSlowTask()
199 Если (bSuccess)
202   Вызывает InBodySetup->RemoveSimpleCollision()
205   Объявляет — int32 NumHulls = InterfaceVHACD->GetNConvexHulls();
206   Цикл — for(int32 HullIdx=0; HullIdx<NumHulls; HullIdx++)
209     Объявляет — FKConvexElem ConvexElem;
211     Объявляет — IVHACD::ConvexHull Hull;
212     Вызывает InterfaceVHACD->GetConvexHull(HullIdx, Hull)
213     Цикл — for (uint32 VertIdx = 0; VertIdx < Hull.m_nPoints; VertIdx++)
215       Объявляет — FVector V;
216       Записывает в V.X значение (float)(Hull.m_points[(VertIdx * 3) + 0])
217       Записывает в V.Y значение (float)(Hull.m_points[(VertIdx * 3) + 1])
218       Записывает в V.Z значение (float)(Hull.m_points[(VertIdx * 3) + 2])
220       Вызывает ConvexElem.VertexData.Add(V)
222     Вызывает ConvexElem.UpdateElemBox()
224     Вызывает InBodySetup->AggGeom.ConvexElems.Add(ConvexElem)
227   Вызывает InBodySetup->InvalidatePhysicsData()
230 Вызывает InterfaceVHACD->Clean()
231 Вызывает InterfaceVHACD->Release()
```

<a id="sym-960463"></a>

## FDecomposeMeshToHullsAsyncImpl::VHACDJob::VHACDJob

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 241 · function

```
FDecomposeMeshToHullsAsyncImpl::VHACDJob::VHACDJob(UBodySetup * _InBodySetup,TArray<FVector3f> && InVertices,TArray<uint32> && InIndices,uint32 InHullCount,int32 InMaxHullVerts,uint32 InResolution=DEFAULT_HACD_VOXEL_RESOLUTION)
```

AST · строки 241–254

```
247 Инициализирует — : Vertices(MoveTemp(InVertices)), // Take ownership of the buffer of vertex positions Triangles(MoveTemp(InIndices)), // Take ownership of the buffer of triangle indices InBodySetup(_InBodySetup), // Cache the UBodySetup the convex hull results are to be stored in. HullCount(InHullCount), // Save the number of convex hulls requested count MaxHullVerts(uint32(InMaxHullVerts)), // Save the maximum number of vertices per convex hull allowed Resolution(InResolution)
253 Пустое тело функции.
```

<a id="sym-960464"></a>

## FDecomposeMeshToHullsAsyncImpl::VHACDJob::StartJob

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 257 · function

```
bool FDecomposeMeshToHullsAsyncImpl::VHACDJob::StartJob(IVHACD * InVHACD,IVHACD::IUserCallback * InCallback)
```

AST · строки 257–264

```
259 Объявляет — IVHACD::Parameters VHACD_Params;
260 Вызывает InitParameters(VHACD_Params, HullCount, MaxHullVerts, Resolution)
261 Записывает в VHACD_Params.m_callback значение InCallback
262 Объявляет — bool ret = InVHACD->Compute(&Vertices[0].X, Vertices.Num(), Triangles.GetData(), Triangles.Num() / 3, VHACD_Params);
263 Возвращает ret
```

<a id="sym-960465"></a>

## FDecomposeMeshToHullsAsyncImpl::VHACDJob::GetResults

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 267 · function

```
void FDecomposeMeshToHullsAsyncImpl::VHACDJob::GetResults(IVHACD * InVHACD)
```

AST · строки 267–303

```
269 Объявляет — int32 NumHulls = InVHACD->GetNConvexHulls();
270 Если (NumHulls)
273   Вызывает InBodySetup->RemoveSimpleCollision()
275   Цикл — for (int32 HullIdx = 0; HullIdx < NumHulls; HullIdx++)
278     Объявляет — FKConvexElem ConvexElem;
279     Объявляет — IVHACD::ConvexHull Hull;
280     Вызывает InVHACD->GetConvexHull(HullIdx, Hull)
281     Цикл — for (uint32 VertIdx = 0; VertIdx < Hull.m_nPoints; VertIdx++)
283       Объявляет — FVector V;
284       Записывает в V.X значение (float)(Hull.m_points[(VertIdx * 3) + 0])
285       Записывает в V.Y значение (float)(Hull.m_points[(VertIdx * 3) + 1])
286       Записывает в V.Z значение (float)(Hull.m_points[(VertIdx * 3) + 2])
288       Вызывает ConvexElem.VertexData.Add(V)
291     Объявляет — const uint32 NumIndexEntries = Hull.m_nTriangles * 3;
292     Вызывает ConvexElem.IndexData.Reset(Hull.m_nTriangles * 3)
293     Цикл — for(uint32 Index = 0; Index < NumIndexEntries; ++Index)
295       Вызывает ConvexElem.IndexData.Add(Hull.m_triangles[Index])
298     Вызывает ConvexElem.UpdateElemBox()
299     Вызывает InBodySetup->AggGeom.ConvexElems.Add(ConvexElem)
301   Вызывает InBodySetup->InvalidatePhysicsData()
```

<a id="sym-960466"></a>

## FDecomposeMeshToHullsAsyncImpl::FDecomposeMeshToHullsAsyncImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 316 · function

```
FDecomposeMeshToHullsAsyncImpl::FDecomposeMeshToHullsAsyncImpl(void)
```

AST · строки 316–319

```
318 Записывает в InterfaceVHACD значение VHACD::CreateVHACD_ASYNC()
```

<a id="sym-960467"></a>

## FDecomposeMeshToHullsAsyncImpl::~FDecomposeMeshToHullsAsyncImpl

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 321 · function

```
FDecomposeMeshToHullsAsyncImpl::~FDecomposeMeshToHullsAsyncImpl(void)
```

AST · строки 321–330

```
323 Вызывает ReleaseVHACD()
325 Если (InterfaceVHACD)
327   Вызывает InterfaceVHACD->Clean()
328   Вызывает InterfaceVHACD->Release()
```

<a id="sym-960468"></a>

## FDecomposeMeshToHullsAsyncImpl::DecomposeMeshToHullsAsyncBegin

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 341 · function

```
bool FDecomposeMeshToHullsAsyncImpl::DecomposeMeshToHullsAsyncBegin(UBodySetup * _InBodySetup,TArray<FVector3f> && InVertices,TArray<uint32> && InIndices,uint32 InHullCount,int32 InMaxHullVerts,uint32 InResolution=DEFAULT_HACD_VOXEL_RESOLUTION)
```

AST · строки 341–381

```
343 Вызывает check(_InBodySetup != NULL)
345 Объявляет — bool bSuccess = false;
348 Объявляет — FBox VertBox(ForceInit);
349 Перебор — for (const FVector3f& Vert : InVertices)
351   Обновляет VertBox операцией += с (FVector)Vert
355 Если (VertBox.IsValid == 0 || VertBox.GetSize().GetMax() < 1.f || VertBox.GetSize().GetMin() < 0.1f)
357   Возвращает false
361 Объявляет — VHACDJob *job = new VHACDJob(_InBodySetup, MoveTemp(InVertices), MoveTemp(InIndices), InHullCount, InMaxHullVerts, InResolution);
363 Если (CurrentJob)
366   Объявляет — VHACDJob *scan = CurrentJob;
367   Цикл с условием — while (scan->mNext )
369     Записывает в scan значение scan->mNext
371   Записывает в scan->mNext значение job
372   Записывает в bSuccess значение true
374 Иначе
376   Записывает в bSuccess значение job->StartJob(InterfaceVHACD, this)
377   Записывает в CurrentJob значение job
380 Возвращает bSuccess
```

<a id="sym-960469"></a>

## FDecomposeMeshToHullsAsyncImpl::ReleaseVHACD

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 384 · function

```
void FDecomposeMeshToHullsAsyncImpl::ReleaseVHACD(void)
```

AST · строки 384–396

```
386 Записывает в CurrentStatus значение ""
388 Объявляет — VHACDJob *job = CurrentJob;
389 Цикл с условием — while (job)
391   Объявляет — VHACDJob *next = job->mNext;
392   Операция — delete job
393   Записывает в job значение next
395 Записывает в CurrentJob значение nullptr
```

<a id="sym-960470"></a>

## FDecomposeMeshToHullsAsyncImpl::IsComplete

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 398 · function

```
bool FDecomposeMeshToHullsAsyncImpl::IsComplete(void)
```

AST · строки 398–417

```
400 Объявляет — bool ret = true;
401 Если (CurrentJob)
403   Если (InterfaceVHACD->IsReady())
405     Вызывает CurrentJob->GetResults(InterfaceVHACD)
406     Объявляет — VHACDJob *next = CurrentJob->mNext;
407     Операция — delete CurrentJob
408     Записывает в CurrentJob значение next
409     Если (CurrentJob)
411       Вызывает CurrentJob->StartJob(InterfaceVHACD, this)
414   Записывает в ret значение CurrentJob ? false : true
416 Возвращает ret
```

<a id="sym-960471"></a>

## FDecomposeMeshToHullsAsyncImpl::Release

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 419 · function

```
void FDecomposeMeshToHullsAsyncImpl::Release(void)
```

AST · строки 419–422

```
421 Операция — delete this
```

<a id="sym-960472"></a>

## FDecomposeMeshToHullsAsyncImpl::Update

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 424 · function

```
void FDecomposeMeshToHullsAsyncImpl::Update(const double overallProgress,const double stageProgress,const double operationProgress,const char * const stage,const char * const operation)
```

AST · строки 424–431

```
426 Записывает в CurrentStatus значение FString::Printf(TEXT("Progress[%0.2f] [%s:%0.2f] [%s:%0.2f]"), overallProgress, ANSI_TO_TCHAR(stage), stageProgress, ANSI_TO_TCHAR(operation), operationProgress)
```

<a id="sym-960473"></a>

## FDecomposeMeshToHullsAsyncImpl::GetCurrentStatus

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 433 · function

```
const FString & FDecomposeMeshToHullsAsyncImpl::GetCurrentStatus(void) const
```

Границы Ctags · строки 433–436

```
435 Возвращает CurrentStatus
```

<a id="sym-960474"></a>

## CreateIDecomposeMeshToHullAsync

Source/Developer/PhysicsUtilities/Private/ConvexDecompTool.cpp, строка 452 · function

```
IDecomposeMeshToHullsAsync * CreateIDecomposeMeshToHullAsync(void)
```

AST · строки 452–456

```
454 Объявляет — FDecomposeMeshToHullsAsyncImpl *d = new FDecomposeMeshToHullsAsyncImpl;
455 Возвращает static_cast<IDecomposeMeshToHullsAsync *>(d)
```

<a id="sym-960475"></a>

## CreateLevelSetElement

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 15 · function

```
void CreateLevelSetElement(const FVector3d & GridOrigin,const UE::Geometry::FDenseGrid3f & Grid,float CellSize,FKLevelSetElem & LevelSetOut)
```

AST · строки 15–39

```
17 Объявляет — const UE::Geometry::FVector3i& GridDims = Grid.GetDimensions();
18 Объявляет — TArray<double> OutGridValues;
19 Вызывает OutGridValues.Init(0.0, GridDims[0] * GridDims[1] * GridDims[2])
21 Цикл — for (int I = 0; I < GridDims[0]; ++I)
23   Цикл — for (int J = 0; J < GridDims[1]; ++J)
25     Цикл — for (int K = 0; K < GridDims[2]; ++K)
28       Объявляет — const int InBufferIndex = I + GridDims[0] * (J + GridDims[1] * K);
29       Объявляет — const int OutBufferIndex = K + GridDims[2] * (J + GridDims[1] * I);
30       Записывает в OutGridValues[OutBufferIndex] значение Grid[InBufferIndex]
35 Объявляет — const FTransform3d GridTransform = FTransform(GridOrigin);
36 Объявляет — FTransform ChaosTransform = GridTransform;
37 Вызывает ChaosTransform.AddToTranslation(-0.5 * CellSize * FVector::One())
38 Вызывает LevelSetOut.BuildLevelSet(ChaosTransform, OutGridValues, FIntVector(GridDims[0], GridDims[1], GridDims[2]), CellSize)
```

<a id="sym-960476"></a>

## CreateLevelSetElement

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 41 · function

```
void CreateLevelSetElement(const FVector3d & GridOrigin,const UE::Geometry::FDenseGrid3f & Grid,float CellSize,Chaos::FLevelSetPtr & LevelSetOut)
```

AST · строки 41–69

```
43 Объявляет — const UE::Geometry::FVector3i& GridDims = Grid.GetDimensions();
44 Объявляет — TArray<double> OutGridValues;
45 Вызывает OutGridValues.Init(0.0, GridDims[0] * GridDims[1] * GridDims[2])
47 Цикл — for (int I = 0; I < GridDims[0]; ++I)
49   Цикл — for (int J = 0; J < GridDims[1]; ++J)
51     Цикл — for (int K = 0; K < GridDims[2]; ++K)
54       Объявляет — const int InBufferIndex = I + GridDims[0] * (J + GridDims[1] * K);
55       Объявляет — const int OutBufferIndex = K + GridDims[2] * (J + GridDims[1] * I);
56       Записывает в OutGridValues[OutBufferIndex] значение Grid[InBufferIndex]
61 Объявляет — const FVector3d GridMin = GridOrigin - 0.5 * CellSize * FVector::One();
62 Объявляет — const FVector3d GridMax = GridMin + CellSize * FVector3d((double)GridDims[0], (double)GridDims[1], (double)GridDims[2]);
64 Объявляет — const Chaos::TVec3<int32> ChaosLSGridDims(GridDims[0], GridDims[1], GridDims[2]);
65 Объявляет — Chaos::TUniformGrid<Chaos::FReal, 3> LevelSetGrid(GridMin, GridMax, ChaosLSGridDims);
66 Объявляет — Chaos::TArrayND<Chaos::FReal, 3> Phi(ChaosLSGridDims, OutGridValues);
68 Записывает в LevelSetOut значение Chaos::FLevelSetPtr( new Chaos::FLevelSet(MoveTemp(LevelSetGrid), MoveTemp(Phi), 0))
```

<a id="sym-960477"></a>

## CreateLevelSetForMeshInternal

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 73 · function

```
bool CreateLevelSetForMeshInternal(const UE::Geometry::FDynamicMesh3 & InMesh,int32 InLevelSetGridResolution,FLevelSetElemType & OutElement)
```

AST · строки 73–119

```
75 Объявляет — using UE::Geometry::FDynamicMesh3;
76 Объявляет — using UE::Geometry::TSweepingMeshSDF;
78 Объявляет — constexpr int32 NumNarrowBandCells = 2;
79 Объявляет — constexpr int32 NumExpandCells = 1;
83 Объявляет — const int32 LevelSetGridResolution = FMath::Max(1, InLevelSetGridResolution - 2 * (NumNarrowBandCells + NumExpandCells));
85 Объявляет — const UE::Geometry::FAxisAlignedBox3d Bounds = InMesh.GetBounds();
86 Объявляет — const double CellSize = Bounds.MaxDim() / LevelSetGridResolution;
87 Объявляет — const double ExpandBounds = NumExpandCells * CellSize;
89 Объявляет — UE::Geometry::TMeshAABBTree3<FDynamicMesh3> Spatial(&InMesh);
92 Объявляет — UE::Geometry::TFastWindingTree<FDynamicMesh3> FastWinding(&Spatial);
93 Объявляет — UE::Geometry::TImplicitSolidify<FDynamicMesh3> Solidify(&InMesh, &Spatial, &FastWinding);
94 Записывает в Solidify.ExtendBounds значение ExpandBounds
95 Записывает в Solidify.MeshCellSize значение CellSize
96 Записывает в Solidify.WindingThreshold значение 0.5
97 Записывает в Solidify.SurfaceSearchSteps значение 3
98 Записывает в Solidify.bSolidAtBoundaries значение true
100 Объявляет — const UE::Geometry::FDynamicMesh3 SolidMesh = FDynamicMesh3(&Solidify.Generate());
101 Вызывает Spatial.SetMesh(&SolidMesh, true)
103 Объявляет — TSweepingMeshSDF<FDynamicMesh3> SDF;
104 Записывает в SDF.Mesh значение &SolidMesh
105 Записывает в SDF.Spatial значение &Spatial
106 Записывает в SDF.ComputeMode значение TSweepingMeshSDF<FDynamicMesh3>::EComputeModes::FullGrid
107 Записывает в SDF.CellSize значение (float)CellSize
108 Записывает в SDF.NarrowBandMaxDistance значение NumNarrowBandCells * CellSize
109 Записывает в SDF.ExactBandWidth значение FMath::CeilToInt32(SDF.NarrowBandMaxDistance / CellSize)
110 Записывает в SDF.ExpandBounds значение FVector3d(ExpandBounds)
112 Если (SDF.Compute(Bounds))
114   Вызывает CreateLevelSetElement((FVector3d)SDF.GridOrigin, SDF.Grid, SDF.CellSize, OutElement)
115   Возвращает true
118 Возвращает false
```

<a id="sym-960478"></a>

## LevelSetHelpers::CreateLevelSetForBone

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 123 · function

```
bool LevelSetHelpers::CreateLevelSetForBone(UBodySetup * BodySetup,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,uint32 InResolution)
```

AST с фрагментами · строки 123–159

```
125 Вызывает check(BodySetup != NULL)
128 Объявляет — FBox VertBox(ForceInit);
129 Перебор — for (const FVector3f& Vert : InVertices)
131   Обновляет VertBox операцией += с (FVector)Vert
135 Если (VertBox.IsValid == 0 || VertBox.GetSize().GetMax() < 1.f || VertBox.GetSize().GetMin() < 0.1f || InIndices.Num() == 0)
137   Возвращает false
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshToLevelSet) // Clean out old hulls BodySetup->RemoveSimpleCollision()
145 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
146 Вызывает CreateDynamicMesh(InVertices, InIndices, DynamicMesh)
148 Объявляет — FKLevelSetElem LevelSetElement;
149 Объявляет — const bool bOK = CreateLevelSetForMesh(DynamicMesh, InResolution, LevelSetElement);
151 Если (!bOK)
153   Возвращает false
156 Вызывает BodySetup->AggGeom.LevelSetElems.Add(LevelSetElement)
157 Вызывает BodySetup->InvalidatePhysicsData()
158 Возвращает true
```

<a id="sym-960479"></a>

## LevelSetHelpers::CreateDynamicMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 161 · function

```
void LevelSetHelpers::CreateDynamicMesh(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,UE::Geometry::FDynamicMesh3 & OutMesh)
```

AST · строки 161–176

```
163 Вызывает OutMesh.Clear()
164 Перебор — for (const FVector3f& Vertex : InVertices)
166   Вызывает OutMesh.AppendVertex(FVector3d(Vertex))
169 Вызывает check(InIndices.Num() % 3 == 0)
170 Объявляет — const int32 NumTriangles = InIndices.Num() / 3;
171 Цикл — for (int32 TriangleID = 0; TriangleID < NumTriangles; ++TriangleID)
173   Объявляет — const UE::Geometry::FIndex3i Triangle(InIndices[3 * TriangleID], InIndices[3 * TriangleID + 1], InIndices[3 * TriangleID + 2]);
174   Вызывает OutMesh.AppendTriangle(Triangle)
```

<a id="sym-960480"></a>

## LevelSetHelpers::CreateLevelSetForMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 178 · function

```
bool LevelSetHelpers::CreateLevelSetForMesh(const UE::Geometry::FDynamicMesh3 & InMesh,int32 InLevelSetGridResolution,FKLevelSetElem & OutElement)
```

Возвращает результат CreateLevelSetForMeshInternal с аргументами InMesh, InLevelSetGridResolution, OutElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает CreateLevelSetForMeshInternal(InMesh, InLevelSetGridResolution, OutElement)
```

<a id="sym-960481"></a>

## LevelSetHelpers::CreateLevelSetForMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.cpp, строка 183 · function

```
bool LevelSetHelpers::CreateLevelSetForMesh(const UE::Geometry::FDynamicMesh3 & InMesh,int32 InLevelSetGridResolution,Chaos::FLevelSetPtr & OutElement)
```

Возвращает результат CreateLevelSetForMeshInternal с аргументами InMesh, InLevelSetGridResolution, OutElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает CreateLevelSetForMeshInternal(InMesh, InLevelSetGridResolution, OutElement)
```

<a id="sym-960482"></a>

## LevelSetHelpers::CreateLevelSetForBone

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.h, строка 17 · prototype

```
bool LevelSetHelpers::CreateLevelSetForBone(UBodySetup * BodySetup,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,uint32 InResolution)
```

[Разбор связанной реализации](symbols-0961.md#sym-960478)

<a id="sym-960483"></a>

## LevelSetHelpers::CreateDynamicMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.h, строка 18 · prototype

```
void LevelSetHelpers::CreateDynamicMesh(const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,UE::Geometry::FDynamicMesh3 & OutMesh)
```

[Разбор связанной реализации](symbols-0961.md#sym-960479)

<a id="sym-960484"></a>

## LevelSetHelpers::CreateLevelSetForMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.h, строка 19 · prototype

```
bool LevelSetHelpers::CreateLevelSetForMesh(const UE::Geometry::FDynamicMesh3 & InMesh,int32 InLevelSetGridResolution,FKLevelSetElem & OutElement)
```

[Разбор связанной реализации](symbols-0961.md#sym-960480)

<a id="sym-960485"></a>

## LevelSetHelpers::CreateLevelSetForMesh

Source/Developer/PhysicsUtilities/Private/LevelSetHelpers.h, строка 20 · prototype

```
bool LevelSetHelpers::CreateLevelSetForMesh(const UE::Geometry::FDynamicMesh3 & InMesh,int32 InLevelSetGridResolution,Chaos::FLevelSetPtr & OutElement)
```

[Разбор связанной реализации](symbols-0961.md#sym-960481)

<a id="sym-960486"></a>

## FPhysicsAssetUtils::CreateCollisionFromBoneInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 46 · prototype

```
bool FPhysicsAssetUtils::CreateCollisionFromBoneInternal(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,int32 BoneIndex,const FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const FSkinnedBoneTriangleCache & TriangleCache,const UPhysicsAsset * PhysicsAsset,TConstArrayView<int32> BoneIndicesInCreation)
```

[Разбор связанной реализации](symbols-0961.md#sym-960503)

Комментарий исходника

```
This updates the collision in BodySetup associated with BoneIndex from SkelMesh. Often this is
being done as part of a "bulk" operation, so the caller can pass in a physics asset and a list of
bones that are going to be made physical - these can be used to help identify which bones count
as being tied to BoneIndex, and thus which vertices etc from the skin to use when initialising
the collision shapes.
```

<a id="sym-960487"></a>

## FPhysicsAssetUtils::RemoveBodyFromCollisionTableInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 52 · function

```
void FPhysicsAssetUtils::RemoveBodyFromCollisionTableInternal(UPhysicsAsset * const PhysAsset,const int32 BodyIndex,const bool bDecrementFollowingIndices)
```

AST · строки 52–93

```
54 Вызывает check(PhysAsset)
56 Если (PhysAsset)
62   Объявляет — TMap<FRigidBodyIndexPair, bool> NewCDT;
63   Цикл — for (int32 i = 1; i < PhysAsset->SkeletalBodySetups.Num(); i++)
65     Цикл — for (int32 j = 0; j < i; j++)
67       Объявляет — FRigidBodyIndexPair Key(j, i);
70       Если (PhysAsset->CollisionDisableTable.Find(Key))
72         Если (i != BodyIndex && j != BodyIndex)
74           Объявляет — int32 NewI = i;
75           Объявляет — int32 NewJ = j;
77           Если (bDecrementFollowingIndices)
80             Если (NewI > BodyIndex)
80               Операция — --NewI
81             Если (NewJ > BodyIndex)
81               Операция — --NewJ
84           Объявляет — FRigidBodyIndexPair NewKey(NewJ, NewI);
85           Вызывает NewCDT.Add(NewKey, 0)
91   Записывает в PhysAsset->CollisionDisableTable значение NewCDT
```

<a id="sym-960488"></a>

## FPhysicsAssetUtils::RemoveBodyConstraintsInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 95 · function

```
void FPhysicsAssetUtils::RemoveBodyConstraintsInternal(UPhysicsAsset * const PhysAsset,const int32 BodyIndex)
```

AST · строки 95–107

```
99 Объявляет — TArray<int32> Constraints;
100 Вызывает PhysAsset->BodyFindConstraints(BodyIndex, Constraints)
102 Цикл с условием — while (Constraints.Num() > 0)
104   Вызывает DestroyConstraint(PhysAsset, Constraints[0])
105   Вызывает PhysAsset->BodyFindConstraints(BodyIndex, Constraints)
```

<a id="sym-960489"></a>

## FPhysicsAssetUtils::CreateNewBodyAtIndexInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 109 · function

```
void FPhysicsAssetUtils::CreateNewBodyAtIndexInternal(UPhysicsAsset * const PhysAsset,const FName InBodyName,const FPhysAssetCreateParams & Params,const int32 BodyIndex)
```

AST · строки 109–131

```
111 Объявляет — USkeletalBodySetup* NewBodySetup = NewObject<USkeletalBodySetup>(PhysAsset, NAME_None, RF_Transactional);
113 Записывает в NewBodySetup->CollisionTraceFlag значение CTF_UseSimpleAsComplex
115 Записывает в NewBodySetup->PhysicsType значение PhysType_Default
117 Записывает в NewBodySetup->BoneName значение InBodyName
119 Записывает в PhysAsset->SkeletalBodySetups[BodyIndex] значение NewBodySetup
121 Вызывает PhysAsset->UpdateBodySetupIndexMap()
122 Вызывает PhysAsset->UpdateBoundsBodiesArray()
124 Если (Params.bDisableCollisionsByDefault)
126   Цикл — for (int i = 0; i < PhysAsset->SkeletalBodySetups.Num(); ++i)
128     Вызывает PhysAsset->DisableCollision(i, BodyIndex)
```

<a id="sym-960490"></a>

## FPhysicsAssetUtils::GetChildIndex

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 136 · function

```
int32 FPhysicsAssetUtils::GetChildIndex(int32 BoneIndex,USkeletalMesh * SkelMesh,const TArray<FBoneVertInfo> & Infos)
```

AST · строки 136–158

```
138 Объявляет — int32 ChildIndex = INDEX_NONE;
140 Цикл — for(int32 i=0; i<SkelMesh->GetRefSkeleton().GetRawBoneNum(); i++)
142   Объявляет — int32 ParentIndex = SkelMesh->GetRefSkeleton().GetParentIndex(i);
144   Если (ParentIndex == BoneIndex && Infos[i].Positions.Num() > 0)
146     Если (ChildIndex != INDEX_NONE)
148       Возвращает INDEX_NONE
150     Иначе
152       Записывает в ChildIndex значение i
157 Возвращает ChildIndex
```

<a id="sym-960491"></a>

## FPhysicsAssetUtils::CalcBoneInfoLength

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 160 · function

```
float FPhysicsAssetUtils::CalcBoneInfoLength(const FBoneVertInfo & Info)
```

AST · строки 160–177

```
162 Объявляет — FBox BoneBox(ForceInit);
163 Цикл — for(int32 j=0; j<Info.Positions.Num(); j++)
165   Обновляет BoneBox операцией += с (FVector)Info.Positions[j]
168 Если (BoneBox.IsValid)
170   Объявляет — FVector BoxExtent = BoneBox.GetExtent();
171   Возвращает BoxExtent.Size()
173 Иначе
175   Возвращает 0.f
```

<a id="sym-960492"></a>

## FPhysicsAssetUtils::GetMaximalMinSizeBelow

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 183 · function

```
float FPhysicsAssetUtils::GetMaximalMinSizeBelow(int32 BoneIndex,USkeletalMesh * SkelMesh,const TArray<FBoneVertInfo> & Infos)
```

AST · строки 183–205

```
185 Вызывает check( Infos.Num() == SkelMesh->GetRefSkeleton().GetRawBoneNum() )
187 Вызывает UE_LOGF(LogPhysics, Log, "-------------------------------------------------")
189 Объявляет — float MaximalMinBoxSize = 0.f;
192 Цикл — for(int32 i=BoneIndex; i<SkelMesh->GetRefSkeleton().GetRawBoneNum(); i++)
194   Если ( SkelMesh->GetRefSkeleton().BoneIsChildOf(i, BoneIndex) )
196     Объявляет — float MinBoneDim = CalcBoneInfoLength( Infos[i] );
198     Вызывает UE_LOGF(LogPhysics, Log, "Parent: %ls Bone: %ls Size: %f", *SkelMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString(), *SkelMesh->GetRefSkeleton().GetBoneName(i).ToString(), MinBoneDim )
200     Записывает в MaximalMinBoxSize значение FMath::Max(MaximalMinBoxSize, MinBoneDim)
204 Возвращает MaximalMinBoxSize
```

<a id="sym-960493"></a>

## FPhysicsAssetUtils::AddInfoToParentInfo

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 207 · function

```
void FPhysicsAssetUtils::AddInfoToParentInfo(const FTransform & LocalToParentTM,const FBoneVertInfo & ChildInfo,FBoneVertInfo & ParentInfo)
```

AST · строки 207–221

```
209 Вызывает ParentInfo.Positions.Reserve(ParentInfo.Positions.Num() + ChildInfo.Positions.Num())
210 Вызывает ParentInfo.Positions.Reserve(ParentInfo.Normals.Num() + ChildInfo.Normals.Num())
212 Перебор — for(const FVector3f& Pos : ChildInfo.Positions)
214   Вызывает ParentInfo.Positions.Add((FVector3f)LocalToParentTM.TransformPosition((FVector)Pos))
217 Перебор — for (const FVector3f& Normal : ChildInfo.Normals)
219   Вызывает ParentInfo.Normals.Add((FVector3f)LocalToParentTM.TransformVectorNoScale((FVector)Normal))
```

<a id="sym-960494"></a>

## FPhysicsAssetUtils::CreateWeightedLevelSetBody

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 223 · function

```
void FPhysicsAssetUtils::CreateWeightedLevelSetBody(FSkinnedLevelSetBuilder & Builder,UBodySetup * BodySetup,UPhysicsAsset * PhysAsset,FName RootBoneName,const FPhysAssetCreateParams & Params)
```

AST · строки 223–230

```
225 Вызывает check(BodySetup->BoneName == RootBoneName)
227 Вызывает BodySetup->RemoveSimpleCollision()
228 Вызывает BodySetup->AggGeom.SkinnedLevelSetElems.Add(Builder.CreateSkinnedLevelSetElem())
229 Вызывает BodySetup->InvalidatePhysicsData()
```

<a id="sym-960495"></a>

## FPhysicsAssetUtils::CalculateCommonRootBoneIndex

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 232 · function

```
int32 FPhysicsAssetUtils::CalculateCommonRootBoneIndex(const FReferenceSkeleton & RefSkeleton,const TArray<int32> & BoneIndices)
```

AST · строки 232–301

```
237 Объявляет — int32 RootBoneIndex = 0;
240 Объявляет — TArray<TArray<int32>> PathsToRoot;
241 Вызывает PathsToRoot.Reserve(BoneIndices.Num())
243 Перебор — for (const int32 BoneIndex : BoneIndices)
245   Объявляет — TArray<int32>& Path = PathsToRoot.AddDefaulted_GetRef();
247   Объявляет — int32 CurrentBone = BoneIndex;
248   Вызывает Path.Add(CurrentBone)
250   Цикл с условием — while (CurrentBone != 0 && CurrentBone != INDEX_NONE)
252     Записывает в CurrentBone значение RefSkeleton.GetParentIndex(CurrentBone)
253     Вызывает Path.Add(CurrentBone)
258 Перебор — for (TArray<int32>& Path : PathsToRoot)
260   Вызывает Algo::Reverse(Path)
264 Объявляет — const int32 NumPaths = PathsToRoot.Num();
265 Если (NumPaths > 0)
267   Объявляет — TArray<int32>& FirstPath = PathsToRoot[0];
269   Объявляет — const int32 FirstPathSize = FirstPath.Num();
270   Цикл — for (int32 PathEntryIndex = 0; PathEntryIndex < FirstPathSize; ++PathEntryIndex)
272     Объявляет — const int32 CurrentQueryIndex = FirstPath[PathEntryIndex];
273     Объявляет — bool bValidRoot = true;
275     Цикл — for (int32 PathIndex = 1; PathIndex < NumPaths; ++PathIndex)
277       Если (!PathsToRoot[PathIndex].Contains(CurrentQueryIndex))
279         Записывает в bValidRoot значение false
280         Выходит из ближайшего цикла или switch — break;
284     Если (bValidRoot)
286       Записывает в RootBoneIndex значение CurrentQueryIndex
288     Иначе
291       Выходит из ближайшего цикла или switch — break;
295 Иначе
298   Записывает в RootBoneIndex значение 0
300 Возвращает RootBoneIndex
```

<a id="sym-960496"></a>

## FPhysicsAssetUtils::CreateFromSkeletalMeshInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 303 · function

```
bool FPhysicsAssetUtils::CreateFromSkeletalMeshInternal(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,const FPhysAssetCreateParams & Params,const FSkinnedBoneTriangleCache & TriangleCache,bool bShowProgress)
```

AST · строки 303–604

```
306 Объявляет — TArray<FBoneVertInfo> Infos;
307 Вызывает FMeshUtilitiesEngine::CalcBoneVertInfos(SkelMesh, Infos, (Params.VertWeight == EVW_DominantWeight), Params.LodIndex)
308 Вызывает check(Infos.Num() == SkelMesh->GetRefSkeleton().GetRawBoneNum())
310 Вызывает PhysicsAsset->CollisionDisableTable.Empty()
317 Объявляет — const TArray<FTransform> LocalPose = SkelMesh->GetRefSkeleton().GetRefBonePose();
318 Операция — typedef TArray<int32> FMergedBoneIndices;
320 Объявляет — TMap<int32, TPair<FMergedBoneIndices,FBoneVertInfo>> BoneToMergedBones;
321 Объявляет — const int32 NumBones = Infos.Num();
323 Объявляет — TArray<float> MergedSizes;
324 Вызывает MergedSizes.AddZeroed(NumBones)
325 Цикл — for(int32 BoneIdx = NumBones-1; BoneIdx >=0; --BoneIdx)
327   Объявляет — const float MyMergedSize = MergedSizes[BoneIdx] += CalcBoneInfoLength(Infos[BoneIdx]);
329   Если (MyMergedSize < Params.MinBoneSize && MyMergedSize >= Params.MinWeldSize)
332     Объявляет — const int32 ParentIndex = SkelMesh->GetRefSkeleton().GetParentIndex(BoneIdx);
333     Если (ParentIndex != INDEX_NONE)
335       Обновляет MergedSizes[ParentIndex] операцией += с MyMergedSize
336       Объявляет — TPair<FMergedBoneIndices,FBoneVertInfo>& ParentMergedBones = BoneToMergedBones.FindOrAdd(ParentIndex);
337       Вызывает ParentMergedBones.Get<0>().Add(BoneIdx)
339       Объявляет — const FTransform LocalTM = LocalPose[BoneIdx];
341       Вызывает AddInfoToParentInfo(LocalTM, Infos[BoneIdx], ParentMergedBones.Get<1>())
343       Если (TPair<FMergedBoneIndices, FBoneVertInfo>* MyMergedBones = BoneToMergedBones.Find(BoneIdx))
346         Вызывает ParentMergedBones.Get<0>().Append(MyMergedBones->Get<0>())
347         Вызывает AddInfoToParentInfo(LocalTM, MyMergedBones->Get<1>(), ParentMergedBones.Get<1>())
349         Вызывает BoneToMergedBones.Remove(BoneIdx)
356 Объявляет — int32 ForcedRootBoneIndex = INDEX_NONE;
357 Объявляет — int32 FirstParentBoneIndex = INDEX_NONE;
358 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
360   Если (MergedSizes[BoneIndex] > Params.MinBoneSize)
362     Объявляет — const int32 ParentBoneIndex = SkelMesh->GetRefSkeleton().GetParentIndex(BoneIndex);
363     Если (ParentBoneIndex == INDEX_NONE)
365       Выходит из ближайшего цикла или switch — break;
367     Иначе
367       Если (FirstParentBoneIndex == INDEX_NONE)
369         Записывает в FirstParentBoneIndex значение ParentBoneIndex
371       Иначе
371         Если (ParentBoneIndex == FirstParentBoneIndex)
373           Записывает в ForcedRootBoneIndex значение ParentBoneIndex
374           Выходит из ближайшего цикла или switch — break;
379 Объявляет — auto ShouldMakeBone = [&Params, &MergedSizes, ForcedRootBoneIndex](int32 BoneIndex) { // If desired - make a body for EVERY bone if (Params.bBodyForAll) { return true; } else if (MergedSizes[BoneIndex] > Params.MinBoneSize) { // If bone is big enough - create physics. return true; } else if (BoneIndex == ForcedRootBoneIndex) { // If the bone is a forced root body we must create they body no matter how small return true; } return false; };
400 Объявляет — int32 RootBoneIndex = 0;
401 Если (Params.GeomType == EFG_SkinnedLevelSet)
404   Если (!Params.bBodyForAll)
406     Объявляет — TArray<int32> MergedBones;
407     Вызывает MergedBones.Reserve(NumBones)
408     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
410       Если (ShouldMakeBone(BoneIndex))
412         Вызывает MergedBones.Add(BoneIndex)
415     Записывает в RootBoneIndex значение CalculateCommonRootBoneIndex(SkelMesh->GetRefSkeleton(), MergedBones)
419 Объявляет — FSkinnedLevelSetBuilder LatticeBuilder(*SkelMesh, TriangleCache, RootBoneIndex);
420 Если (Params.GeomType == EFG_SkinnedLevelSet)
422   Вызывает check(RootBoneIndex != INDEX_NONE)
423   Объявляет — TArray<int32> AllBoneIndices;
424   Объявляет — const int32 RawBoneNum = SkelMesh->GetRefSkeleton().GetRawBoneNum();
425   Вызывает AllBoneIndices.Reserve(RawBoneNum - RootBoneIndex)
426   Цикл — for (int32 BoneIndex = RootBoneIndex; BoneIndex < RawBoneNum; ++BoneIndex)
428     Вызывает AllBoneIndices.Emplace(BoneIndex)
430   Объявляет — TArray<uint32> OrigIndicesUnused;
431   Если (!LatticeBuilder.InitializeSkinnedLevelset(Params, AllBoneIndices, OrigIndicesUnused))
433     Возвращает false
439 Объявляет — const bool bCanCreateConstraints = CanCreateConstraints();
440 Объявляет — FScopedSlowTask SlowTask((float)NumBones * 2, FText(), bShowProgress&& IsInGameThread());
441 Если (bShowProgress && IsInGameThread())
443   Вызывает SlowTask.MakeDialog()
448 Объявляет — TArray<int32> PhysicalBoneIndices;
449 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
452   Если (ShouldMakeBone(BoneIndex))
454     Вызывает PhysicalBoneIndices.Emplace(BoneIndex)
458 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; BoneIndex++)
461   Объявляет — const bool bMakeBone = ShouldMakeBone(BoneIndex);
463   Если (bMakeBone)
466     Объявляет — FName BoneName = SkelMesh->GetRefSkeleton().GetBoneName(BoneIndex);
468     Если (bShowProgress && IsInGameThread())
470       Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(NSLOCTEXT( "PhysicsAssetEditor", "ResetCollsionStepInfo", "Generating collision for {0}"), FText::FromName(BoneName)))
475     Объявляет — FBoneVertInfo Info = Infos[BoneIndex];
476     Объявляет — FMergedBoneIndices BoneIndices;
477     Вызывает BoneIndices.Add(BoneIndex)
478     Если (const TPair<FMergedBoneIndices, FBoneVertInfo>* MergedBones = BoneToMergedBones.Find(BoneIndex))
481       Вызывает BoneIndices.Append(MergedBones->Get<0>())
482       Вызывает Info.Normals.Append(MergedBones->Get<1>().Normals)
483       Вызывает Info.Positions.Append(MergedBones->Get<1>().Positions)
486     Если (Params.GeomType == EFG_SkinnedLevelSet)
488       Вызывает LatticeBuilder.AddBoneInfluence(BoneIndex, BoneIndices)
490     Иначе
492       Объявляет — const int32 NewBodyIndex = CreateNewBody(PhysicsAsset, BoneName, Params);
493       Объявляет — UBodySetup* NewBodySetup = PhysicsAsset->SkeletalBodySetups[NewBodyIndex];
494       Вызывает check(NewBodySetup->BoneName == BoneName)
497       Объявляет — const bool bSuccess = CreateCollisionFromBoneInternal( NewBodySetup, SkelMesh, BoneIndex, Params, Info, TriangleCache, PhysicsAsset, PhysicalBoneIndices);
499       Если (bSuccess)
502         Если (Params.bCreateConstraints && bCanCreateConstraints)
504           Объявляет — int32 ParentIndex = BoneIndex;
505           Объявляет — int32 ParentBodyIndex = INDEX_NONE;
506           Объявляет — FName ParentName;
508           Тело цикла — do
511             Записывает в ParentIndex значение SkelMesh->GetRefSkeleton().GetParentIndex(ParentIndex)
512             Если (ParentIndex != INDEX_NONE)
514               Записывает в ParentName значение SkelMesh->GetRefSkeleton().GetBoneName(ParentIndex)
515               Записывает в ParentBodyIndex значение PhysicsAsset->FindBodyIndex(ParentName)
517             Иначе
520               Выходит из ближайшего цикла или switch — break;
508           Условие продолжения — (ParentBodyIndex == INDEX_NONE)
525           Если (ParentBodyIndex != INDEX_NONE)
528             Объявляет — int32 NewConstraintIndex = CreateNewConstraint(PhysicsAsset, BoneName);
529             Объявляет — UPhysicsConstraintTemplate* CS = PhysicsAsset->ConstraintSetup[NewConstraintIndex];
532             Вызывает CS->DefaultInstance.SetAngularSwing1Motion(Params.AngularConstraintMode)
533             Вызывает CS->DefaultInstance.SetAngularSwing2Motion(Params.AngularConstraintMode)
534             Вызывает CS->DefaultInstance.SetAngularTwistMotion(Params.AngularConstraintMode)
537             Записывает в CS->DefaultInstance.ConstraintBone1 значение BoneName
538             Записывает в CS->DefaultInstance.ConstraintBone2 значение ParentName
539             Вызывает CS->DefaultInstance.SnapTransformsToDefault(EConstraintTransformComponentFlags::All, PhysicsAsset)
541             Вызывает CS->SetDefaultProfile(CS->DefaultInstance)
544             Вызывает PhysicsAsset->DisableCollision(NewBodyIndex, ParentBodyIndex)
548       Иначе
550         Вызывает DestroyBody(PhysicsAsset, NewBodyIndex)
556 Если (Params.GeomType == EFG_SkinnedLevelSet)
559   Объявляет — const FName RootBoneName = SkelMesh->GetRefSkeleton().GetBoneName(RootBoneIndex);
560   Объявляет — const int32 NewBodyIndex = CreateNewBody(PhysicsAsset, RootBoneName, Params);
561   Объявляет — UBodySetup* NewBodySetup = PhysicsAsset->SkeletalBodySetups[NewBodyIndex];
562   Вызывает CreateWeightedLevelSetBody(LatticeBuilder, NewBodySetup, PhysicsAsset, RootBoneName, Params)
566 Объявляет — FPreviewScene TmpScene;
567 Объявляет — UWorld* TmpWorld = TmpScene.GetWorld();
568 Объявляет — ASkeletalMeshActor* SkeletalMeshActor = TmpWorld->SpawnActor<ASkeletalMeshActor>(ASkeletalMeshActor::StaticClass(), FTransform::Identity);
569 Вызывает SkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkelMesh)
570 Объявляет — USkeletalMeshComponent* SKC = SkeletalMeshActor->GetSkeletalMeshComponent();
571 Вызывает SKC->SetPhysicsAsset(PhysicsAsset)
572 Вызывает SkeletalMeshActor->RegisterAllComponents()
575 Объявляет — const TArray<FBodyInstance*> Bodies = SKC->Bodies;
576 Объявляет — const int32 NumBodies = Bodies.Num();
577 Цикл — for(int32 BodyIdx = 0; BodyIdx < NumBodies; ++BodyIdx)
579   Объявляет — FBodyInstance* BodyInstance = Bodies[BodyIdx];
580   Если (BodyInstance && BodyInstance->BodySetup.IsValid())
582     Если (bShowProgress && IsInGameThread())
584       Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(NSLOCTEXT("PhysicsAssetEditor", "ResetCollsionStepInfoOverlaps", "Fixing overlaps for {0}"), FText::FromName(BodyInstance->BodySetup->BoneName)))
587     Объявляет — FTransform BodyTM = BodyInstance->GetUnrealWorldTransform();
589     Цикл — for(int32 OtherBodyIdx = BodyIdx + 1; OtherBodyIdx < NumBodies; ++OtherBodyIdx)
591       Объявляет — FBodyInstance* OtherBodyInstance = Bodies[OtherBodyIdx];
592       Если (OtherBodyInstance && OtherBodyInstance->BodySetup.IsValid())
594         Если (BodyInstance->OverlapTestForBody(BodyTM.GetLocation(), BodyTM.GetRotation(), OtherBodyInstance))
596           Вызывает PhysicsAsset->DisableCollision(BodyIdx, OtherBodyIdx)
603 Возвращает NumBodies > 0
```

<a id="sym-960497"></a>

## FPhysicsAssetUtils::CreateFromSkeletalMeshInternal::__anonccc47e170102

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 380 · function

```
FPhysicsAssetUtils::CreateFromSkeletalMeshInternal::__anonccc47e170102(int32 BoneIndex)
```

Лямбда AST · строки 380–398

```
379 Захват лямбды — [&Params, &MergedSizes, ForcedRootBoneIndex]
382 Если (Params.bBodyForAll)
384   Возвращает true
386 Иначе
386   Если (MergedSizes[BoneIndex] > Params.MinBoneSize)
389     Возвращает true
391   Иначе
391     Если (BoneIndex == ForcedRootBoneIndex)
394       Возвращает true
397 Возвращает false
```

<a id="sym-960498"></a>

## FPhysicsAssetUtils::CreateFromSkeletalMesh

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 606 · function

```
bool FPhysicsAssetUtils::CreateFromSkeletalMesh(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,const FPhysAssetCreateParams & Params,FText & OutErrorMessage,bool bSetToMesh,bool bShowProgress)
```

AST · строки 606–644

```
608 Записывает в PhysicsAsset->PreviewSkeletalMesh значение SkelMesh
610 Вызывает check(SkelMesh)
611 Вызывает check(SkelMesh->GetResourceForRendering())
613 Объявляет — FSkinnedBoneTriangleCache TriangleCache(*SkelMesh, Params);
615 Если (Params.bAlwaysUseVertices || Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull || Params.GeomType == EFG_LevelSet || Params.GeomType == EFG_SkinnedLevelSet)
619   Вызывает TriangleCache.BuildCache()
622 Объявляет — bool bSuccess = CreateFromSkeletalMeshInternal(PhysicsAsset, SkelMesh, Params, TriangleCache, bShowProgress);
623 Если (!bSuccess)
626   Объявляет — FPhysAssetCreateParams LocalParams = Params;
627   Записывает в LocalParams.MinBoneSize значение 1.f
629   Записывает в bSuccess значение CreateFromSkeletalMeshInternal(PhysicsAsset, SkelMesh, LocalParams, TriangleCache, bShowProgress)
631   Если (!bSuccess)
633     Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("CreatePhysicsAsset", "CreatePhysicsAssetLinkFailed", "The bone size is too small to create Physics Asset '{0}' from Skeletal Mesh '{1}'. You will have to create physics asset manually."), FText::FromString(PhysicsAsset->GetName()), FText::FromString(SkelMesh->GetName()))
637 Если (bSuccess && bSetToMesh)
639   Вызывает SkelMesh->SetPhysicsAsset(PhysicsAsset)
640   Вызывает SkelMesh->MarkPackageDirty()
643 Возвращает bSuccess
```

<a id="sym-960499"></a>

## FPhysicsAssetUtils::ComputeViewCovarianceMatrix

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 647 · function

```
FMatrix FPhysicsAssetUtils::ComputeViewCovarianceMatrix(TArrayView<const UE::Math::TVector<RealType>,int> PointView)
```

AST · строки 647–696

```
649 Операция — using FVectorType = UE::Math::TVector<RealType>;
651 Если (PointView.Num() == 0)
653   Возвращает FMatrix::Identity
657 Объявляет — const RealType N = PointView.Num();
658 Объявляет — FVectorType U = FVectorType::ZeroVector;
660 Перебор — for(const FVectorType& Point : PointView)
662   Обновляет U операцией += с Point
665 Записывает в U значение U / N
668 Объявляет — TArray<FVectorType> Errors;
669 Вызывает Errors.AddUninitialized(N)
671 Цикл — for(int32 i = 0; i < N; ++i)
673   Записывает в Errors[i] значение PointView[i] - U
676 Объявляет — FMatrix Covariance = FMatrix::Identity;
677 Цикл — for(int32 j = 0; j < 3; ++j)
679   Объявляет — FVectorType Axis = FVectorType::ZeroVector;
680   Объявляет — RealType* Cj = &Axis.X;
681   Цикл — for(int32 k = 0; k < 3; ++k)
683     Объявляет — RealType Cjk = 0.f;
684     Цикл — for(int32 i = 0; i < N; ++i)
686       Объявляет — const RealType* Error = &Errors[i].X;
687       Обновляет Cj[k] операцией += с Error[j] * Error[k]
689     Обновляет Cj[k] операцией /= с N
692   Вызывает Covariance.SetAxis(j, UE::Math::TVector<double>(Axis))
695 Возвращает Covariance
```

<a id="sym-960500"></a>

## FPhysicsAssetUtils::ComputeCovarianceMatrix

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 698 · function

```
FMatrix FPhysicsAssetUtils::ComputeCovarianceMatrix(const TArray<FVector3f> & Verts)
```

AST · строки 698–701

```
700 Возвращает ComputeViewCovarianceMatrix(MakeArrayView(Verts))
```

<a id="sym-960501"></a>

## FPhysicsAssetUtils::ComputeEigenVector

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 703 · function

```
FVector FPhysicsAssetUtils::ComputeEigenVector(const FMatrix & A)
```

AST · строки 703–718

```
707 Объявляет — FVector Bk = FVector(0, 0, 1);
708 Цикл — for (int32 i = 0; i < 32; ++i)
710   Объявляет — float Length = Bk.Size();
711   Если (Length > 0.f)
713     Записывает в Bk значение A.TransformVector(Bk) / Length
717 Возвращает Bk.GetSafeNormal()
```

<a id="sym-960502"></a>

## FPhysicsAssetUtils::GetRelevantBoneIndices

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 727 · function

```
void FPhysicsAssetUtils::GetRelevantBoneIndices(const USkeletalMesh * SkeletalMesh,const UPhysicsAsset * PhysicsAsset,const int32 BoneIndex,TArray<int32> & OutBoneIndices,TConstArrayView<int32> BoneIndicesInCreation)
```

AST · строки 727–791

```
734 Если (!SkeletalMesh || !PhysicsAsset || BoneIndex == INDEX_NONE)
736   Завершает вызов без значения
739 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
740 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
742 Если (BoneIndex < 0 || BoneIndex >= NumBones)
744   Завершает вызов без значения
749 Объявляет — TSet<int32> PhysicalBoneIndices;
750 Перебор — for (const USkeletalBodySetup* BodySetup : PhysicsAsset->SkeletalBodySetups)
752   Если (BodySetup)
754     Объявляет — int32 BodyBoneIdx = RefSkeleton.FindBoneIndex(BodySetup->BoneName);
755     Если (BodyBoneIdx != INDEX_NONE)
757       Вызывает PhysicalBoneIndices.Add(BodyBoneIdx)
763 Вызывает PhysicalBoneIndices.Append(BoneIndicesInCreation)
768 Вызывает OutBoneIndices.Reset()
769 Объявляет — TArray<int32> Stack;
770 Вызывает Stack.Push(BoneIndex)
772 Цикл с условием — while (Stack.Num() > 0)
774   Объявляет — const int32 Current = Stack.Pop(EAllowShrinking::No);
775   Вызывает OutBoneIndices.Add(Current)
778   Цикл — for (int32 ChildIdx = 0; ChildIdx < NumBones; ++ChildIdx)
780     Если (RefSkeleton.GetParentIndex(ChildIdx) == Current)
784       Если (!PhysicalBoneIndices.Contains(ChildIdx))
786         Вызывает Stack.Push(ChildIdx)
```

<a id="sym-960503"></a>

## FPhysicsAssetUtils::CreateCollisionFromBoneInternal

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 793 · function

```
bool FPhysicsAssetUtils::CreateCollisionFromBoneInternal(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,int32 BoneIndex,const FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const FSkinnedBoneTriangleCache & TriangleCache,const UPhysicsAsset * PhysicsAsset,TConstArrayView<int32> BoneIndicesInCreation)
```

AST · строки 793–1029

```
799 Объявляет — FMatrix ElemTM = FMatrix::Identity;
801 Объявляет — const TArray<FVector3f>* VertsToUse = &Info.Positions;
802 Объявляет — TArray<FVector3f> TriangleCacheVerts;
803 Объявляет — TArray<uint32> TriangleCacheIndices;
805 Если (TriangleCache.IsBuilt())
807   Объявляет — TArray<int32> BoneIndices;
808   Если (Params.bIncludeChildBones)
810     Вызывает GetRelevantBoneIndices(SkelMesh, PhysicsAsset, BoneIndex, BoneIndices, BoneIndicesInCreation)
812   Иначе
814     Вызывает BoneIndices.Add(BoneIndex)
817   Объявляет — TArray<uint32> Unused;
818   Вызывает TriangleCache.GetVerticesAndIndicesForBones(BoneIndex, BoneIndices, TriangleCacheVerts, TriangleCacheIndices, Unused)
820   Если (TriangleCacheVerts.IsEmpty())
822     Если (BodySetup->AggGeom.GetElementCount() > 0)
826       Объявляет — FMessageLog EditorErrors("EditorErrors");
827       Объявляет — FFormatNamedArguments Arguments;
828       Вызывает Arguments.Add(TEXT("BoneName"), FText::FromName(SkelMesh->GetRefSkeleton().GetBoneName(BoneIndex)))
829       Вызывает EditorErrors.Warning(FText::Format(NSLOCTEXT("PhysicsAssetUtils", "NoVertsUpdateHull2", "Unable to update hull for {BoneName} as there are no vertices associated with the bone."), Arguments))
831       Вызывает EditorErrors.Open()
832       Возвращает false
835   Иначе
837     Записывает в VertsToUse значение &TriangleCacheVerts
844 Если (Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull)
846   Если (VertsToUse->IsEmpty())
849     Объявляет — FMessageLog EditorErrors("EditorErrors");
850     Объявляет — FFormatNamedArguments Arguments;
851     Вызывает Arguments.Add(TEXT("BoneName"), FText::FromName(SkelMesh->GetRefSkeleton().GetBoneName(BoneIndex)))
852     Если (BodySetup->AggGeom.GetElementCount() > 0)
854       Вызывает EditorErrors.Warning(FText::Format(NSLOCTEXT("PhysicsAssetUtils", "NoVertsUpdateHull1", "Unable to update hull for {BoneName} as there are no vertices associated with the bone."), Arguments))
856       Вызывает EditorErrors.Open()
857       Возвращает false
859     Вызывает EditorErrors.Warning(FText::Format(NSLOCTEXT("PhysicsAssetUtils", "NoVertsCreateShape", "Unable to create a good shape for the {BoneName} as there are no vertices associated with it."), Arguments))
861     Вызывает EditorErrors.Open()
865 Если (Params.bAutoOrientToBone)
867   Объявляет — const FMatrix CovarianceMatrix = ComputeCovarianceMatrix(*VertsToUse);
868   Объявляет — FVector ZAxis = ComputeEigenVector(CovarianceMatrix);
869   Объявляет — FVector XAxis, YAxis;
870   Вызывает ZAxis.FindBestAxisVectors(YAxis, XAxis)
871   Записывает в ElemTM значение FMatrix(XAxis, YAxis, ZAxis, FVector::ZeroVector)
875 Объявляет — FTransform ElementTransform(ElemTM);
877 Объявляет — FBox BoneBox(ForceInit);
878 Перебор — for (const FVector3f& Vert : *VertsToUse)
880   Обновляет BoneBox операцией += с ElementTransform.InverseTransformPosition(FVector(Vert))
884 Объявляет — FVector BoxCenter(0, 0, 0), BoxExtent(0, 0, 0);
885 Если (BoneBox.IsValid)
887   Вызывает BoneBox.GetCenterAndExtents(BoxCenter, BoxExtent)
889 Записывает в BoxExtent значение FVector::Max(BoxExtent, FVector(MinPrimSize, MinPrimSize, MinPrimSize))
891 Объявляет — FVector BoneOrigin = ElementTransform.TransformPosition(BoxCenter);
892 Вызывает ElementTransform.SetTranslation(BoneOrigin)
894 Если (Params.GeomType == EFG_Box)
897   Объявляет — FKBoxElem BoxElem;
899   Вызывает BoxElem.SetTransform(ElementTransform)
901   Записывает в BoxElem.X значение BoxExtent.X * 2.0f * 1.01f
902   Записывает в BoxElem.Y значение BoxExtent.Y * 2.0f * 1.01f
903   Записывает в BoxElem.Z значение BoxExtent.Z * 2.0f * 1.01f
905   Вызывает BodySetup->RemoveSimpleCollision()
906   Вызывает BodySetup->AggGeom.BoxElems.Add(BoxElem)
907   Вызывает BodySetup->InvalidatePhysicsData()
909 Иначе
909   Если (Params.GeomType == EFG_Sphere)
911     Объявляет — FKSphereElem SphereElem;
913     Записывает в SphereElem.Center значение ElementTransform.GetTranslation()
914     Записывает в SphereElem.Radius значение BoxExtent.GetMax() * 1.01f
916     Вызывает BodySetup->RemoveSimpleCollision()
917     Вызывает BodySetup->AggGeom.SphereElems.Add(SphereElem)
918     Вызывает BodySetup->InvalidatePhysicsData()
920   Иначе
920     Если (Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull)
924       Если (!TriangleCacheIndices.IsEmpty())
926         Объявляет — const int32 HullCount = Params.GeomType == EFG_SingleConvexHull ? 1 : Params.HullCount;
927         Вызывает DecomposeMeshToHulls(BodySetup, *VertsToUse, TriangleCacheIndices, HullCount, Params.MaxHullVerts)
929       Иначе
931         Объявляет — FMessageLog EditorErrors("EditorErrors");
932         Объявляет — FFormatNamedArguments Arguments;
933         Вызывает Arguments.Add(TEXT("BoneName"), FText::FromName(SkelMesh->GetRefSkeleton().GetBoneName(BoneIndex)))
934         Вызывает EditorErrors.Warning(FText::Format(NSLOCTEXT("PhysicsAssetUtils", "ConvexNoPositions", "Unable to create a convex hull for {BoneName} as there are no vertices associated with the bone."), Arguments))
936         Вызывает EditorErrors.Open()
937         Возвращает false
940     Иначе
940       Если (Params.GeomType == EFG_Sphyl)
942         Объявляет — FKSphylElem SphylElem;
944         Если (BoxExtent.X > BoxExtent.Z && BoxExtent.X > BoxExtent.Y)
947           Вызывает SphylElem.SetTransform(FTransform(FQuat(FVector(0, 1, 0), -PI * 0.5f)) * ElementTransform)
948           Записывает в SphylElem.Radius значение FMath::Max(BoxExtent.Y, BoxExtent.Z) * 1.01f
949           Записывает в SphylElem.Length значение BoxExtent.X * 1.01f
952         Иначе
952           Если (BoxExtent.Y > BoxExtent.Z && BoxExtent.Y > BoxExtent.X)
955             Вызывает SphylElem.SetTransform(FTransform(FQuat(FVector(1, 0, 0), PI * 0.5f)) * ElementTransform)
956             Записывает в SphylElem.Radius значение FMath::Max(BoxExtent.X, BoxExtent.Z) * 1.01f
957             Записывает в SphylElem.Length значение BoxExtent.Y * 1.01f
959           Иначе
962             Вызывает SphylElem.SetTransform(ElementTransform)
964             Записывает в SphylElem.Radius значение FMath::Max(BoxExtent.X, BoxExtent.Y) * 1.01f
965             Записывает в SphylElem.Length значение BoxExtent.Z * 1.01f
968         Вызывает BodySetup->RemoveSimpleCollision()
969         Вызывает BodySetup->AggGeom.SphylElems.Add(SphylElem)
970         Вызывает BodySetup->InvalidatePhysicsData()
972       Иначе
972         Если (Params.GeomType == EFG_TaperedCapsule)
974           Объявляет — FKTaperedCapsuleElem TaperedCapsuleElem;
976           Если (BoxExtent.X > BoxExtent.Z && BoxExtent.X > BoxExtent.Y)
979             Вызывает TaperedCapsuleElem.SetTransform(FTransform(FQuat(FVector(0, 1, 0), -PI * 0.5f)) * ElementTransform)
980             Записывает в TaperedCapsuleElem.Radius0 значение FMath::Max(BoxExtent.Y, BoxExtent.Z) * 1.01f
981             Записывает в TaperedCapsuleElem.Radius1 значение FMath::Max(BoxExtent.Y, BoxExtent.Z) * 1.01f
982             Записывает в TaperedCapsuleElem.Length значение BoxExtent.X * 1.01f
984           Иначе
984             Если (BoxExtent.Y > BoxExtent.Z && BoxExtent.Y > BoxExtent.X)
987               Вызывает TaperedCapsuleElem.SetTransform(FTransform(FQuat(FVector(1, 0, 0), PI * 0.5f)) * ElementTransform)
988               Записывает в TaperedCapsuleElem.Radius0 значение FMath::Max(BoxExtent.X, BoxExtent.Z) * 1.01f
989               Записывает в TaperedCapsuleElem.Radius1 значение FMath::Max(BoxExtent.X, BoxExtent.Z) * 1.01f
990               Записывает в TaperedCapsuleElem.Length значение BoxExtent.Y * 1.01f
992             Иначе
995               Вызывает TaperedCapsuleElem.SetTransform(ElementTransform)
996               Записывает в TaperedCapsuleElem.Radius0 значение FMath::Max(BoxExtent.X, BoxExtent.Y) * 1.01f
997               Записывает в TaperedCapsuleElem.Radius1 значение FMath::Max(BoxExtent.X, BoxExtent.Y) * 1.01f
998               Записывает в TaperedCapsuleElem.Length значение BoxExtent.Z * 1.01f
1001           Вызывает BodySetup->RemoveSimpleCollision()
1002           Вызывает BodySetup->AggGeom.TaperedCapsuleElems.Add(TaperedCapsuleElem)
1003           Вызывает BodySetup->InvalidatePhysicsData()
1005         Иначе
1005           Если (Params.GeomType == EFG_LevelSet)
1007             Если (!VertsToUse->IsEmpty() && !TriangleCacheIndices.IsEmpty())
1010               Объявляет — const bool bOK = LevelSetHelpers::CreateLevelSetForBone(BodySetup, *VertsToUse, TriangleCacheIndices, Params.LevelSetResolution);
1011               Если (!bOK)
1013                 Объявляет — FMessageLog EditorErrors("EditorErrors");
1014                 Вызывает EditorErrors.Warning(NSLOCTEXT("PhysicsAssetUtils", "LevelSetError", "An error occurred creating a level set for the given bone."))
1015                 Вызывает EditorErrors.Open()
1016                 Возвращает false
1019             Иначе
1021               Объявляет — FMessageLog EditorErrors("EditorErrors");
1022               Вызывает EditorErrors.Warning(NSLOCTEXT("PhysicsAssetUtils", "LevelSetNoPositions", "Unable to create a level set for the given bone as there are no vertices associated with the bone."))
1023               Вызывает EditorErrors.Open()
1024               Возвращает false
1028 Возвращает true
```

<a id="sym-960504"></a>

## FPhysicsAssetUtils::CreateCollisionFromBone

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1031 · function

```
bool FPhysicsAssetUtils::CreateCollisionFromBone(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,int32 BoneIndex,const FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const UPhysicsAsset * PhysicsAsset,TConstArrayView<int32> BoneIndicesInCreation)
```

AST · строки 1031–1048

```
1035 Вызывает check(SkelMesh)
1037 Объявляет — FSkinnedBoneTriangleCache TriangleCache(*SkelMesh, Params);
1039 Если (Params.bAlwaysUseVertices || Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull || Params.GeomType == EFG_LevelSet || Params.GeomType == EFG_SkinnedLevelSet)
1043   Вызывает TriangleCache.BuildCache()
1046 Возвращает CreateCollisionFromBoneInternal( BodySetup, SkelMesh, BoneIndex, Params, Info, TriangleCache, PhysicsAsset, BoneIndicesInCreation)
```

<a id="sym-960505"></a>

## FPhysicsAssetUtils::CreateCollisionFromBones

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1050 · function

```
bool FPhysicsAssetUtils::CreateCollisionFromBones(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,const TArray<int32> & BoneIndices,const FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const UPhysicsAsset * PhysicsAsset)
```

AST · строки 1050–1076

```
1054 Вызывает check(SkelMesh)
1056 Объявляет — FSkinnedBoneTriangleCache TriangleCache(*SkelMesh, Params);
1058 Если (Params.bAlwaysUseVertices || Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull || Params.GeomType == EFG_LevelSet || Params.GeomType == EFG_SkinnedLevelSet)
1062   Вызывает TriangleCache.BuildCache()
1065 Объявляет — bool bAllSuccessful = true;
1066 Цикл — for ( int Index = 0; Index < BoneIndices.Num(); ++Index )
1068   Если ( !CreateCollisionFromBoneInternal( BodySetup, SkelMesh, BoneIndices[Index], Params, Info, TriangleCache, PhysicsAsset, BoneIndices) )
1071     Записывает в bAllSuccessful значение false
1075 Возвращает bAllSuccessful
```

<a id="sym-960506"></a>

## FPhysicsAssetUtils::CreateCollisionsFromBones

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1078 · function

```
bool FPhysicsAssetUtils::CreateCollisionsFromBones(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,const TArray<int32> & BodyIndices,const FPhysAssetCreateParams & Params,const TArray<FBoneVertInfo> & Info,TArray<int32> & OutSuccessfulBodyIndices)
```

AST · строки 1078–1295

```
1082 Вызывает check(SkelMesh)
1083 Вызывает check(PhysicsAsset)
1085 Объявляет — FSkinnedBoneTriangleCache TriangleCache(*SkelMesh, Params);
1087 Если (Params.bAlwaysUseVertices || Params.GeomType == EFG_SingleConvexHull || Params.GeomType == EFG_MultiConvexHull || Params.GeomType == EFG_LevelSet || Params.GeomType == EFG_SkinnedLevelSet)
1091   Вызывает TriangleCache.BuildCache()
1094 Вызывает OutSuccessfulBodyIndices.Reset()
1095 Объявляет — bool bAllSuccessful = true;
1098 Объявляет — TArray<FName> BodySetupBoneNames;
1099 Вызывает BodySetupBoneNames.Reserve(BodyIndices.Num())
1100 Объявляет — TArray<FName> SubBoneNames;
1101 Цикл — for (int32 Index = 0; Index < BodyIndices.Num(); ++Index)
1103   Объявляет — const UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndices[Index]];
1104   Вызывает BodySetupBoneNames.Add(BodySetup->BoneName)
1107   Перебор — for (const FKSkinnedLevelSetElem& SkinnedLevelSetElem : BodySetup->AggGeom.SkinnedLevelSetElems)
1109     Если (const Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet>* SkinnedLevelSet = SkinnedLevelSetElem.WeightedLevelSet().GetReference())
1111       Вызывает SubBoneNames.Reserve(SubBoneNames.Num() + SkinnedLevelSet->GetUsedBones().Num())
1112       Перебор — for (const FName& SubBoneName : SkinnedLevelSet->GetUsedBones())
1114         Вызывает SubBoneNames.AddUnique(SubBoneName)
1120 Объявляет — int32 RootBoneIndex = INDEX_NONE;
1121 Объявляет — TArray<int32> AllBoneIndices;
1122 Если (Params.GeomType == EFG_SkinnedLevelSet)
1124   Вызывает AllBoneIndices.Reserve(BodySetupBoneNames.Num())
1125   Цикл — for (int32 Index = 0; Index < BodySetupBoneNames.Num(); ++Index)
1127     Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex(BodySetupBoneNames[Index]);
1128     Вызывает AllBoneIndices.Add(BoneIndex)
1130   Записывает в RootBoneIndex значение CalculateCommonRootBoneIndex(SkelMesh->GetRefSkeleton(), AllBoneIndices)
1133 Объявляет — FSkinnedLevelSetBuilder LatticeBuilder(*SkelMesh, TriangleCache, RootBoneIndex);
1134 Если (Params.GeomType == EFG_SkinnedLevelSet)
1136   Объявляет — TArray<uint32> OrigIndices;
1137   Если (!LatticeBuilder.InitializeSkinnedLevelset(Params, AllBoneIndices, OrigIndices))
1139     Возвращает false
1142   Если (Params.VertWeight == EVW_AnyWeight)
1145     Объявляет — TSet<int32> SubBoneSet;
1146     Вызывает LatticeBuilder.GetInfluencingBones(OrigIndices, SubBoneSet)
1148     Перебор — for (int32 AddedSubBone : SubBoneSet)
1150       Вызывает SubBoneNames.AddUnique(SkelMesh->GetRefSkeleton().GetBoneName(AddedSubBone))
1155 Объявляет — FScopedSlowTask SlowTask((float)BodySetupBoneNames.Num() + (float)SubBoneNames.Num());
1156 Если (IsInGameThread())
1158   Вызывает SlowTask.MakeDialog()
1161 Объявляет — TArray<FName> SuccessfulBodySetupNames;
1162 Перебор — for (const FName& BoneName : BodySetupBoneNames)
1164   Если (IsInGameThread())
1166     Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(NSLOCTEXT("PhysicsAssetEditor", "ResetCollsionStepInfo", "Generating collision for {0}"), FText::FromName(BoneName)))
1169   Объявляет — const int32 BodyIndex = PhysicsAsset->FindBodyIndex(BoneName);
1170   Вызывает check(BodyIndex != INDEX_NONE)
1172   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
1173   Вызывает BodySetup->Modify()
1174   Вызывает check(BodySetup)
1175   Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex(BodySetup->BoneName);
1176   Вызывает check(BoneIndex != INDEX_NONE)
1178   Если (Params.GeomType == EFG_SkinnedLevelSet)
1180     Если (BoneIndex != RootBoneIndex)
1183       Вызывает DestroyBody(PhysicsAsset, BodyIndex)
1186     Объявляет — TArray<int32> BoneIndexArray;
1187     Вызывает BoneIndexArray.Add(BoneIndex)
1188     Вызывает LatticeBuilder.AddBoneInfluence(BoneIndex, BoneIndexArray)
1190   Иначе
1192     Объявляет — TArray<int32> BoneIndicesInCreation;
1193     Вызывает BoneIndicesInCreation.Reserve(BodyIndices.Num())
1194     Цикл — for (int32 Index = 0; Index < BodySetupBoneNames.Num(); ++Index)
1196       Объявляет — const int32 BoneIndexInCreation = SkelMesh->GetRefSkeleton().FindBoneIndex(BodySetupBoneNames[Index]);
1197       Вызывает BoneIndicesInCreation.Add(BoneIndexInCreation)
1200     Если (CreateCollisionFromBoneInternal( BodySetup, SkelMesh, BoneIndex, Params, Info[BoneIndex], TriangleCache, PhysicsAsset, BoneIndicesInCreation))
1203       Вызывает SuccessfulBodySetupNames.AddUnique(BoneName)
1205     Иначе
1207       Записывает в bAllSuccessful значение false
1212       Если (BodySetup->AggGeom.GetElementCount() == 0)
1214         Вызывает DestroyBody(PhysicsAsset, BodyIndex)
1220 Перебор — for (const FName& BoneName : SubBoneNames)
1222   Если (IsInGameThread())
1224     Вызывает SlowTask.EnterProgressFrame(1.0f, FText::Format(NSLOCTEXT("PhysicsAssetEditor", "ResetCollsionStepInfo", "Generating collision for {0}"), FText::FromName(BoneName)))
1227   Если (BodySetupBoneNames.Find(BoneName) != INDEX_NONE)
1230     Переходит к следующей итерации — continue;
1233   Если (Params.GeomType == EFG_SkinnedLevelSet)
1235     Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex(BoneName);
1236     Объявляет — TArray<int32> BoneIndexArray;
1237     Вызывает BoneIndexArray.Add(BoneIndex)
1238     Вызывает LatticeBuilder.AddBoneInfluence(BoneIndex, BoneIndexArray)
1240   Иначе
1242     Если (PhysicsAsset->FindBodyIndex(BoneName) != INDEX_NONE)
1245       Переходит к следующей итерации — continue;
1247     Объявляет — const int32 NewBodyIndex = CreateNewBody(PhysicsAsset, BoneName, Params);
1248     Объявляет — UBodySetup* NewBodySetup = PhysicsAsset->SkeletalBodySetups[NewBodyIndex];
1249     Вызывает check(NewBodySetup->BoneName == BoneName)
1250     Объявляет — const int32 BoneIndex = SkelMesh->GetRefSkeleton().FindBoneIndex(NewBodySetup->BoneName);
1253     Объявляет — TArray<int32> BoneIndicesInCreation;
1254     Вызывает BoneIndicesInCreation.Reserve(BodyIndices.Num())
1255     Цикл — for (int32 Index = 0; Index < BodySetupBoneNames.Num(); ++Index)
1257       Объявляет — const int32 BoneIndexInCreation = SkelMesh->GetRefSkeleton().FindBoneIndex(BodySetupBoneNames[Index]);
1258       Вызывает BoneIndicesInCreation.Add(BoneIndexInCreation)
1261     Если (CreateCollisionFromBoneInternal( NewBodySetup, SkelMesh, BoneIndex, Params, Info[BoneIndex], TriangleCache, PhysicsAsset, BoneIndicesInCreation))
1264       Вызывает SuccessfulBodySetupNames.AddUnique(BoneName)
1266     Иначе
1268       Записывает в bAllSuccessful значение false
1269       Если (NewBodySetup->AggGeom.GetElementCount() == 0)
1271         Вызывает DestroyBody(PhysicsAsset, NewBodyIndex)
1277 Вызывает OutSuccessfulBodyIndices.Reserve(SuccessfulBodySetupNames.Num())
1278 Перебор — for (const FName& BoneName : SuccessfulBodySetupNames)
1280   Объявляет — const int32 BodyIndex = PhysicsAsset->FindBodyIndex(BoneName);
1281   Вызывает check(BodyIndex != INDEX_NONE)
1282   Вызывает OutSuccessfulBodyIndices.Add(BodyIndex)
1285 Если (Params.GeomType == EFG_SkinnedLevelSet)
1288   Объявляет — const FName RootBoneName = SkelMesh->GetRefSkeleton().GetBoneName(RootBoneIndex);
1289   Объявляет — const int32 BodyIndex = CreateNewBody(PhysicsAsset, RootBoneName, Params);
1290   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
1291   Вызывает CreateWeightedLevelSetBody(LatticeBuilder, BodySetup, PhysicsAsset, RootBoneName, Params)
1292   Вызывает OutSuccessfulBodyIndices.Add(BodyIndex)
1294 Возвращает bAllSuccessful
```

<a id="sym-960507"></a>

## FPhysicsAssetUtils::GenerateSkinnedTriangleMesh

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1297 · function

```
int32 FPhysicsAssetUtils::GenerateSkinnedTriangleMesh(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkeletalMesh,int32 LODIndex,const FPhysAssetCreateParams & Params,FText & OutErrorMessage,bool bShowProgress)
```

AST · строки 1297–1479

```
1299 Если (!ensure(PhysicsAsset))
1301   Записывает в OutErrorMessage значение FText(NSLOCTEXT("GenerateSkinnedTriangleMesh", "MissingPAFailure", "Failed to generate the skinned triangle mesh: missing input PhysicsAsset"))
1302   Возвращает INDEX_NONE
1304 Если (!ensure(SkeletalMesh))
1306   Записывает в OutErrorMessage значение FText(NSLOCTEXT("GenerateSkinnedTriangleMesh", "MissingSKMFailure", "Failed to generate the skinned triangle mesh: missing input Skeletal Mesh"))
1307   Возвращает INDEX_NONE
1311 Объявляет — const FSkeletalMeshRenderData* const RenderData = SkeletalMesh->GetResourceForRendering();
1312 Если (!ensure(RenderData))
1314   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("GenerateSkinnedTriangleMesh", "MissingRenderDataFailure", "Failed to generate the skinned triangle mesh: missing Render Data on Skeletal Mesh '{0}'"), FText::FromString(SkeletalMesh->GetName()))
1315   Возвращает INDEX_NONE
1317 Если (!ensure(RenderData->LODRenderData.IsValidIndex(LODIndex)))
1319   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("GenerateSkinnedTriangleMesh", "MissingLODRenderDataFailure", "Failed to generate the skinned triangle mesh: missing LOD Render Data on Skeletal Mesh '{0}' and LOD {1}"), FText::FromString(SkeletalMesh->GetName()), LODIndex)
1320   Возвращает INDEX_NONE
1323 Объявляет — const FSkeletalMeshLODRenderData& LodRenderData = RenderData->LODRenderData[LODIndex];
1324 Объявляет — const int32 NumOrigVertices = LodRenderData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
1325 Если (NumOrigVertices == 0)
1329   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("GenerateSkinnedTriangleMesh", "EmptyLODRenderDataFailure", "Failed to generate the skinned triangle mesh: empty LOD Render Data on Skeletal Mesh '{0}' at LOD {1}"), FText::FromString(SkeletalMesh->GetName()), LODIndex)
1330   Возвращает INDEX_NONE
1332 Если (!ensure(NumOrigVertices == LodRenderData.SkinWeightVertexBuffer.GetNumVertices()))
1334   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("GenerateSkinnedTriangleMesh", "InvalidLODRenderData", "Failed to generate the skinned triangle mesh: invalid LOD Render Data on Skeletal Mesh '{0}' at LOD {1}"), FText::FromString(SkeletalMesh->GetName()), LODIndex)
1335   Возвращает INDEX_NONE
1337 Если (!ensure(LodRenderData.StaticVertexBuffers.PositionVertexBuffer.GetVertexData() && LodRenderData.SkinWeightVertexBuffer.GetDataVertexBuffer() && LodRenderData.SkinWeightVertexBuffer.GetDataVertexBuffer()->GetWeightData()))
1339   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("GenerateSkinnedTriangleMesh", "MissingCPURenderDataFailure", "Failed to generate the skinned triangle mesh: missing CPU LOD Render Data on Skeletal Mesh '{0}' and LOD {1}"), FText::FromString(SkeletalMesh->GetName()), LODIndex)
1340   Возвращает INDEX_NONE
1344 Объявляет — TArray<FSkinWeightInfo> SkinWeightInfos;
1345 Вызывает LodRenderData.SkinWeightVertexBuffer.GetSkinWeights(SkinWeightInfos)
1346 Вызывает check(SkinWeightInfos.Num() == NumOrigVertices)
1348 Объявляет — TArray<int32> OrigToWeldedVertices;
1349 Объявляет — TArray<Chaos::FVec3f> WeldedPositions;
1350 Объявляет — TArray<Chaos::FWeightedInfluenceData> BoneData;
1351 Вызывает OrigToWeldedVertices.Reserve(NumOrigVertices)
1352 Вызывает WeldedPositions.Reserve(NumOrigVertices)
1353 Вызывает BoneData.Reserve(NumOrigVertices)
1354 Перебор — for (const FSkelMeshRenderSection& Section : LodRenderData.RenderSections)
1356   Объявляет — constexpr Chaos::FRealSingle ThreshSq = UE_THRESH_POINTS_ARE_SAME * UE_THRESH_POINTS_ARE_SAME;
1357   Объявляет — const int32 WeldedSectionStartIndex = WeldedPositions.Num();
1359   Цикл — for (uint32 OrigVertexIndex = Section.BaseVertexIndex; OrigVertexIndex < Section.BaseVertexIndex + Section.NumVertices; ++OrigVertexIndex)
1361     Объявляет — const Chaos::FVec3f Position(LodRenderData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(OrigVertexIndex));
1362     Объявляет — bool bIsUnique = true;
1363     Объявляет — int32 WeldedIndex = INDEX_NONE;
1364     Цикл — for (int32 WeldedVertexIndex = WeldedSectionStartIndex; WeldedVertexIndex < WeldedPositions.Num(); ++WeldedVertexIndex)
1366       Если (Chaos::FVec3f::DistSquared(Position, WeldedPositions[WeldedVertexIndex]) <= ThreshSq)
1368         Записывает в bIsUnique значение false
1369         Записывает в WeldedIndex значение WeldedVertexIndex
1370         Выходит из ближайшего цикла или switch — break;
1373     Если (bIsUnique)
1375       Записывает в WeldedIndex значение WeldedPositions.Emplace(Position)
1378       Объявляет — const FSkinWeightInfo& SkinWeightInfo = SkinWeightInfos[OrigVertexIndex];
1379       Операция — static_assert(MAX_TOTAL_INFLUENCES <= Chaos::FWeightedInfluenceData::MaxTotalInfluences);
1380       Объявляет — Chaos::FWeightedInfluenceData& NewBoneData = BoneData.AddDefaulted_GetRef();
1381       Вызывает check(NewBoneData.NumInfluences == 0)
1382       Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < MAX_TOTAL_INFLUENCES; ++InfluenceIdx)
1384         Если (SkinWeightInfo.InfluenceWeights[InfluenceIdx] > 0)
1386           Записывает в NewBoneData.BoneIndices[NewBoneData.NumInfluences] значение Section.BoneMap[SkinWeightInfo.InfluenceBones[InfluenceIdx]]
1387           Записывает в NewBoneData.BoneWeights[NewBoneData.NumInfluences] значение (float)SkinWeightInfo.InfluenceWeights[InfluenceIdx] * UE::AnimationCore::InvMaxRawBoneWeightFloat
1388           Операция — ++NewBoneData.NumInfluences
1392     Вызывает OrigToWeldedVertices.Emplace(WeldedIndex)
1395 Вызывает check(OrigToWeldedVertices.Num() == NumOrigVertices)
1398 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
1401 Объявляет — TSet<int32> UsedBoneSet;
1402 Цикл — for (int32 Idx = 0; Idx < BoneData.Num(); ++Idx)
1404   Объявляет — const Chaos::FWeightedInfluenceData& Data = BoneData[Idx];
1405   Цикл — for (uint8 InfIdx = 0; InfIdx < Data.NumInfluences; ++InfIdx)
1407     Вызывает UsedBoneSet.Add(Data.BoneIndices[InfIdx])
1410 Объявляет — const TArray<int32> UsedBoneIndices = UsedBoneSet.Array();
1412 Объявляет — const int32 RootBoneIndex = CalculateCommonRootBoneIndex(RefSkeleton, UsedBoneIndices);
1413 Объявляет — const FTransform RootRefBaseInv(FMatrix(SkeletalMesh->GetRefBasesInvMatrix()[RootBoneIndex]));
1414 Объявляет — FTransform ReferenceRootTransform = RootRefBaseInv.Inverse();
1415 Объявляет — TArray<FName> UsedBones;
1416 Объявляет — TArray<FTransform> ReferenceRelativeTransforms;
1417 Вызывает UsedBones.SetNumUninitialized(UsedBoneIndices.Num())
1418 Вызывает ReferenceRelativeTransforms.SetNumUninitialized(UsedBoneIndices.Num())
1420 Объявляет — TMap<int32, int32> UsedBoneReverseLookup;
1421 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < UsedBoneIndices.Num(); ++ArrayIdx)
1423   Записывает в UsedBones[ArrayIdx] значение RefSkeleton.GetBoneName(UsedBoneIndices[ArrayIdx])
1424   Записывает в ReferenceRelativeTransforms[ArrayIdx] значение ReferenceRootTransform * FTransform(FMatrix(SkeletalMesh->GetRefBasesInvMatrix()[UsedBoneIndices[ArrayIdx]]))
1425   Вызывает UsedBoneReverseLookup.Add(UsedBoneIndices[ArrayIdx], ArrayIdx)
1428 Цикл — for (int32 Idx = 0; Idx < BoneData.Num(); ++Idx)
1430   Объявляет — Chaos::FWeightedInfluenceData& Data = BoneData[Idx];
1431   Цикл — for (uint8 InfIdx = 0; InfIdx < Data.NumInfluences; ++InfIdx)
1433     Записывает в Data.BoneIndices[InfIdx] значение (uint16)UsedBoneReverseLookup[Data.BoneIndices[InfIdx]]
1436   Записывает в WeldedPositions[Idx] значение Chaos::FVec3f(RootRefBaseInv.TransformPosition((FVector)WeldedPositions[Idx]))
1440 Объявляет — TArray<uint32> OrigIndices;
1441 Вызывает LodRenderData.MultiSizeIndexContainer.GetIndexBuffer(OrigIndices)
1442 Вызывает check(OrigIndices.Num() % 3 == 0)
1443 Объявляет — const int32 NumTriangles = OrigIndices.Num() / 3;
1444 Объявляет — TArray<Chaos::TVec3<int32>> Elements;
1445 Вызывает Elements.Reserve(NumTriangles)
1446 Цикл — for (int32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
1448   Вызывает Elements.Emplace( OrigToWeldedVertices[OrigIndices[TriIndex * 3]], OrigToWeldedVertices[OrigIndices[TriIndex * 3 + 1]], OrigToWeldedVertices[OrigIndices[TriIndex * 3 + 2]])
1455 Объявляет — Chaos::FTriangleMesh TriangleMesh(MoveTemp(Elements), 0, WeldedPositions.Num());
1458 Объявляет — TRefCountPtr<Chaos::FSkinnedTriangleMesh> SkinnedTriangleMesh(new Chaos::FSkinnedTriangleMesh( MoveTemp(TriangleMesh), MoveTemp(WeldedPositions), MoveTemp(BoneData), MoveTemp(UsedBones), MoveTemp(ReferenceRootTransform), MoveTemp(ReferenceRelativeTransforms)));
1467 Объявляет — FKSkinnedTriangleMeshElem SkinnedTriangleMeshElem;
1468 Вызывает SkinnedTriangleMeshElem.SetSkinnedTriangleMesh(MoveTemp(SkinnedTriangleMesh))
1472 Объявляет — const FName RootBoneName = RefSkeleton.GetBoneName(RootBoneIndex);
1473 Объявляет — const int32 NewBodyIndex = CreateNewBody(PhysicsAsset, RootBoneName, Params);
1474 Объявляет — UBodySetup* NewBodySetup = PhysicsAsset->SkeletalBodySetups[NewBodyIndex];
1475 Вызывает check(NewBodySetup->BoneName == RootBoneName)
1476 Вызывает NewBodySetup->AggGeom.SkinnedTriangleMeshElems.Emplace(MoveTemp(SkinnedTriangleMeshElem))
1478 Возвращает NewBodyIndex
```

<a id="sym-960508"></a>

## FPhysicsAssetUtils::WeldBodies

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1481 · function

```
void FPhysicsAssetUtils::WeldBodies(UPhysicsAsset * PhysAsset,int32 BaseBodyIndex,int32 AddBodyIndex,USkeletalMeshComponent * SkelComp)
```

AST · строки 1481–1626

```
1483 Если (BaseBodyIndex == INDEX_NONE || AddBodyIndex == INDEX_NONE)
1484   Завершает вызов без значения
1486 Если (SkelComp == NULL || SkelComp->GetSkeletalMeshAsset() == NULL)
1488   Завершает вызов без значения
1491 Объявляет — UBodySetup* Body1 = PhysAsset->SkeletalBodySetups[BaseBodyIndex];
1492 Объявляет — int32 Bone1Index = SkelComp->GetSkeletalMeshAsset()->GetRefSkeleton().FindBoneIndex(Body1->BoneName);
1493 Вызывает check(Bone1Index != INDEX_NONE)
1494 Объявляет — FTransform Bone1TM = SkelComp->GetBoneTransform(Bone1Index);
1495 Вызывает Bone1TM.RemoveScaling()
1497 Объявляет — UBodySetup* Body2 = PhysAsset->SkeletalBodySetups[AddBodyIndex];
1498 Объявляет — int32 Bone2Index = SkelComp->GetSkeletalMeshAsset()->GetRefSkeleton().FindBoneIndex(Body2->BoneName);
1499 Вызывает check(Bone2Index != INDEX_NONE)
1500 Объявляет — FTransform Bone2TM = SkelComp->GetBoneTransform(Bone2Index);
1501 Вызывает Bone2TM.RemoveScaling()
1503 Объявляет — FTransform Bone2ToBone1TM = Bone2TM.GetRelativeTransform(Bone1TM);
1506 Цикл — for(int32 i=0; i<Body2->AggGeom.SphereElems.Num(); i++)
1508   Объявляет — int32 NewPrimIndex = Body1->AggGeom.SphereElems.Add( Body2->AggGeom.SphereElems[i] );
1509   Записывает в Body1->AggGeom.SphereElems[NewPrimIndex].Center значение Bone2ToBone1TM.TransformPosition( Body2->AggGeom.SphereElems[i].Center )
1512 Цикл — for(int32 i=0; i<Body2->AggGeom.BoxElems.Num(); i++)
1514   Объявляет — int32 NewPrimIndex = Body1->AggGeom.BoxElems.Add( Body2->AggGeom.BoxElems[i] );
1515   Вызывает Body1->AggGeom.BoxElems[NewPrimIndex].SetTransform( Body2->AggGeom.BoxElems[i].GetTransform() * Bone2ToBone1TM )
1518 Цикл — for(int32 i=0; i<Body2->AggGeom.SphylElems.Num(); i++)
1520   Объявляет — int32 NewPrimIndex = Body1->AggGeom.SphylElems.Add( Body2->AggGeom.SphylElems[i] );
1521   Вызывает Body1->AggGeom.SphylElems[NewPrimIndex].SetTransform( Body2->AggGeom.SphylElems[i].GetTransform() * Bone2ToBone1TM )
1524 Цикл — for(int32 i=0; i<Body2->AggGeom.ConvexElems.Num(); i++)
1526   Объявляет — FKConvexElem& Elem2 = Body2->AggGeom.ConvexElems[i];
1527   Объявляет — FTransform Elem2TM = Elem2.GetTransform() * Bone2TM;
1528   Объявляет — FTransform Elem2ToBone1TM = Elem2TM.GetRelativeTransform(Bone1TM);
1531   Объявляет — int32 NewPrimIndex = Body1->AggGeom.ConvexElems.Add( Body2->AggGeom.ConvexElems[i] );
1532   Объявляет — FKConvexElem* cElem= &Body1->AggGeom.ConvexElems[NewPrimIndex];
1534   Цикл — for(int32 j=0; j<cElem->VertexData.Num(); j++)
1536     Записывает в cElem->VertexData[j] значение Elem2ToBone1TM.TransformPosition( cElem->VertexData[j] )
1540   Вызывает cElem->UpdateElemBox()
1544 Вызывает Body1->InvalidatePhysicsData()
1545 Вызывает Body1->CreatePhysicsMeshes()
1550 Цикл — for(int32 i=0; i<PhysAsset->SkeletalBodySetups.Num(); i++)
1552   Если (i == AddBodyIndex)
1553     Переходит к следующей итерации — continue;
1555   Объявляет — FRigidBodyIndexPair Key(i, AddBodyIndex);
1557   Если ( PhysAsset->CollisionDisableTable.Find(Key) )
1559     Вызывает PhysAsset->CollisionDisableTable.Remove(Key)
1562     Если (i != BaseBodyIndex)
1564       Объявляет — FRigidBodyIndexPair NewKey(i, BaseBodyIndex);
1565       Вызывает PhysAsset->CollisionDisableTable.Add(NewKey, 0)
1571 Объявляет — ECollisionEnabled::Type NewCollisionEnabled = FMath::Min(Body1->DefaultInstance.GetCollisionEnabled(), Body2->DefaultInstance.GetCollisionEnabled());
1572 Вызывает Body1->DefaultInstance.SetCollisionEnabled(NewCollisionEnabled)
1575 Если (Body1->PhysicsType != Body2->PhysicsType)
1578   Записывает в Body1->PhysicsType значение FMath::Max(Body1->PhysicsType, Body2->PhysicsType)
1583 Объявляет — TArray<int32> Body2Constraints;
1584 Вызывает PhysAsset->BodyFindConstraints(AddBodyIndex, Body2Constraints)
1586 Цикл с условием — while( Body2Constraints.Num() > 0 )
1588   Объявляет — int32 ConstraintIndex = Body2Constraints[0];
1589   Объявляет — FConstraintInstance& Instance = PhysAsset->ConstraintSetup[ConstraintIndex]->DefaultInstance;
1591   Объявляет — FName OtherBodyName;
1592   Если ( Instance.ConstraintBone1 == Body2->BoneName )
1593     Записывает в OtherBodyName значение Instance.ConstraintBone2
1594   Иначе
1595     Записывает в OtherBodyName значение Instance.ConstraintBone1
1598   Если (OtherBodyName == Body1->BoneName)
1600     Вызывает DestroyConstraint(PhysAsset, ConstraintIndex)
1602   Иначе
1604     Если (Instance.ConstraintBone2 == Body2->BoneName)
1606       Записывает в Instance.ConstraintBone2 значение Body1->BoneName
1608       Объявляет — FTransform ConFrame = Instance.GetRefFrame(EConstraintFrame::Frame2);
1609       Вызывает Instance.SetRefFrame(EConstraintFrame::Frame2, ConFrame * FTransform(Bone2ToBone1TM))
1611     Иначе
1613       Записывает в Instance.ConstraintBone1 значение Body1->BoneName
1615       Объявляет — FTransform ConFrame = Instance.GetRefFrame(EConstraintFrame::Frame1);
1616       Вызывает Instance.SetRefFrame(EConstraintFrame::Frame1, ConFrame * FTransform(Bone2ToBone1TM))
1621   Вызывает PhysAsset->BodyFindConstraints(AddBodyIndex, Body2Constraints)
1625 Вызывает DestroyBody(PhysAsset, AddBodyIndex)
```

<a id="sym-960509"></a>

## FPhysicsAssetUtils::CreateNewConstraint

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1628 · function

```
int32 FPhysicsAssetUtils::CreateNewConstraint(UPhysicsAsset * PhysAsset,FName InConstraintName,UPhysicsConstraintTemplate * InConstraintSetup)
```

AST · строки 1628–1652

```
1631 Объявляет — int32 ConstraintIndex = PhysAsset->FindConstraintIndex(InConstraintName);
1632 Если (ConstraintIndex != INDEX_NONE)
1634   Возвращает ConstraintIndex
1637 Если (!ensure(CanCreateConstraints()))
1639   Возвращает INDEX_NONE
1642 Объявляет — UPhysicsConstraintTemplate* NewConstraintSetup = NewObject<UPhysicsConstraintTemplate>(PhysAsset, NAME_None, RF_Transactional);
1643 Если (InConstraintSetup)
1645   Вызывает NewConstraintSetup->DefaultInstance.CopyConstraintParamsFrom( &InConstraintSetup->DefaultInstance )
1648 Объявляет — int32 ConstraintSetupIndex = PhysAsset->ConstraintSetup.Add( NewConstraintSetup );
1649 Записывает в NewConstraintSetup->DefaultInstance.JointName значение InConstraintName
1651 Возвращает ConstraintSetupIndex
```

<a id="sym-960510"></a>

## FPhysicsAssetUtils::DestroyConstraint

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1654 · function

```
void FPhysicsAssetUtils::DestroyConstraint(UPhysicsAsset * PhysAsset,int32 ConstraintIndex)
```

AST · строки 1654–1658

```
1656 Вызывает check(PhysAsset)
1657 Вызывает PhysAsset->ConstraintSetup.RemoveAt(ConstraintIndex)
```

<a id="sym-960511"></a>

## FPhysicsAssetUtils::CreateNewBody

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1660 · function

```
int32 FPhysicsAssetUtils::CreateNewBody(UPhysicsAsset * const PhysAsset,const FName InBodyName,const FPhysAssetCreateParams & Params)
```

AST · строки 1660–1674

```
1662 Вызывает check(PhysAsset)
1664 Объявляет — int32 BodyIndex = PhysAsset->FindBodyIndex(InBodyName);
1665 Если (BodyIndex != INDEX_NONE)
1667   Возвращает BodyIndex
1670 Записывает в BodyIndex значение PhysAsset->SkeletalBodySetups.AddDefaulted()
1671 Вызывает CreateNewBodyAtIndexInternal(PhysAsset, InBodyName, Params, BodyIndex)
1673 Возвращает BodyIndex
```

<a id="sym-960512"></a>

## FPhysicsAssetUtils::RecreateBody

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1676 · function

```
void FPhysicsAssetUtils::RecreateBody(UPhysicsAsset * const PhysAsset,const FName InBodyName,const FPhysAssetCreateParams & Params,const int32 BodyIndex)
```

AST · строки 1676–1681

```
1678 Вызывает RemoveBodyFromCollisionTableInternal(PhysAsset, BodyIndex, false)
1679 Записывает в PhysAsset->SkeletalBodySetups[BodyIndex] значение TObjectPtr<USkeletalBodySetup>()
1680 Вызывает CreateNewBodyAtIndexInternal(PhysAsset, InBodyName, Params, BodyIndex)
```

<a id="sym-960513"></a>

## FPhysicsAssetUtils::DestroyBody

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1683 · function

```
void FPhysicsAssetUtils::DestroyBody(UPhysicsAsset * const PhysAsset,const int32 bodyIndex)
```

AST · строки 1683–1694

```
1685 Вызывает RemoveBodyFromCollisionTableInternal(PhysAsset, bodyIndex, true)
1686 Вызывает RemoveBodyConstraintsInternal(PhysAsset, bodyIndex)
1689 Вызывает PhysAsset->SkeletalBodySetups.RemoveAt(bodyIndex)
1691 Вызывает PhysAsset->UpdateBodySetupIndexMap()
1693 Вызывает PhysAsset->UpdateBoundsBodiesArray()
```

<a id="sym-960514"></a>

## FPhysicsAssetUtils::CanCreateConstraints

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1696 · function

```
bool FPhysicsAssetUtils::CanCreateConstraints()
```

AST · строки 1696–1705

```
1698 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
1699 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::CreateAsset);
1700 Если (UPhysicsConstraintTemplate::StaticClass() && AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
1702   Возвращает AssetClassPermissionList->PassesFilter(UPhysicsConstraintTemplate::StaticClass()->GetPathName())
1704 Возвращает true
```

<a id="sym-960515"></a>

## FPhysicsAssetUtils::SanitizeRestrictedContent

Source/Developer/PhysicsUtilities/Private/PhysicsAssetUtils.cpp, строка 1707 · function

```
void FPhysicsAssetUtils::SanitizeRestrictedContent(UPhysicsAsset * PhysAsset)
```

Передаёт управление check с аргументами PhysAsset. Сам вызов записан как отдельная инструкция.

AST · строки 1707–1710

```
1709 Вызывает check(PhysAsset)
```

<a id="sym-960516"></a>

## FSkinnedBoneTriangleCache::FSkinnedBoneTriangleCache

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 8 · function

```
FSkinnedBoneTriangleCache::FSkinnedBoneTriangleCache(const USkeletalMesh & InSkeletalMesh,const FPhysAssetCreateParams & Params)
```

AST · строки 8–19

```
9 Инициализирует — : SkeletalMesh(InSkeletalMesh), StaticLODModel(*SkeletalMesh.GetImportedModel()), RenderData(*SkeletalMesh.GetResourceForRendering()), VertexBuffer(RenderData.LODRenderData[0].StaticVertexBuffers.PositionVertexBuffer), InfluenceHeuristic(Params.VertWeight), BoneIndexToInfluencedVertices(), BoneIndexToTriangles(), LODModelIndexBufferInOrder()
17 Пустое тело функции.
```

<a id="sym-960517"></a>

## FSkinnedBoneTriangleCache::BuildCache

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 21 · function

```
void FSkinnedBoneTriangleCache::BuildCache()
```

AST · строки 21–25

```
23 Вызывает BuildInfluencedIndexSetForEachBone()
24 Вызывает BuildOwnedTrianglesSetForEachBone()
```

<a id="sym-960518"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBoneInternal

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 27 · function

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBoneInternal(const int32 TrianglesBoneIndex,const int32 TransformBoneIndex,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices,TArray<uint32> & OutLocalToSkinnedVertexIndex) const
```

AST · строки 27–62

```
29 Объявляет — const FTriangleArray* TriangleArrayPointer = BoneIndexToTriangles.Find(TrianglesBoneIndex);
30 Если ( !TriangleArrayPointer )
32   Завершает вызов без значения
35 Объявляет — const FTriangleArray& TrianglesForBone = *TriangleArrayPointer;
36 Объявляет — const FMatrix ComponentToBoneMatrix = BoneTransformMatrix(TransformBoneIndex);
38 Объявляет — TMap<FSkinnedVertexIndex, uint32> SkinnedVertIndexToOutputIndex;
40 Цикл — for ( int32 CurrentIndex = 0; CurrentIndex < TrianglesForBone.Num(); ++CurrentIndex )
42   Объявляет — const FTriangleIndex TriangleIndex = TrianglesForBone[CurrentIndex];
43   Вызывает check(BufferIndexForTri(TriangleIndex, 2) < static_cast<uint32>(LODModelIndexBufferInOrder.Num()))
45   Цикл — for ( int32 TriangleVert = 0; TriangleVert < 3; ++TriangleVert )
47     Объявляет — const uint32 BufferIndex = BufferIndexForTri(TriangleIndex, TriangleVert);
48     Объявляет — const FSkinnedVertexIndex VertIndex = LODModelIndexBufferInOrder[BufferIndex];
51     Если ( !SkinnedVertIndexToOutputIndex.Contains(VertIndex) )
53       Вызывает OutVertexPositions.Add(VertexPosition(VertIndex, ComponentToBoneMatrix))
54       Вызывает SkinnedVertIndexToOutputIndex.Add(VertIndex, static_cast<uint32>(OutVertexPositions.Num() - 1))
55       Вызывает OutLocalToSkinnedVertexIndex.Add(VertIndex)
59     Вызывает OutIndices.Add(SkinnedVertIndexToOutputIndex[VertIndex])
```

<a id="sym-960519"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 64 · function

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBone(const int32 BoneIndex,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices) const
```

AST · строки 64–70

```
66 Вызывает OutVertexPositions.Reset()
67 Вызывает OutIndices.Reset()
68 Объявляет — TArray<uint32> UnusedLocalToSkinnedVertexIndex;
69 Возвращает GetVerticesAndIndicesForBoneInternal(BoneIndex, BoneIndex, OutVertexPositions, OutIndices, UnusedLocalToSkinnedVertexIndex)
```

<a id="sym-960520"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBones

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 72 · function

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBones(const int32 PrimaryBoneIndex,const TArray<int32> & BoneIndices,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices,TArray<uint32> & OutLocalToSkinnedVertexIndex) const
```

AST · строки 72–81

```
74 Вызывает OutVertexPositions.Reset()
75 Вызывает OutIndices.Reset()
76 Вызывает OutLocalToSkinnedVertexIndex.Reset()
77 Перебор — for (const int32 BoneIndex : BoneIndices)
79   Вызывает GetVerticesAndIndicesForBoneInternal(BoneIndex, PrimaryBoneIndex, OutVertexPositions, OutIndices, OutLocalToSkinnedVertexIndex)
```

<a id="sym-960521"></a>

## FSkinnedBoneTriangleCache::BuildInfluencedIndexSetForEachBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 83 · function

```
void FSkinnedBoneTriangleCache::BuildInfluencedIndexSetForEachBone()
```

AST · строки 83–91

```
85 Объявляет — const uint32 TotalVertices = VertexBuffer.GetNumVertices();
87 Цикл — for ( FSkinnedVertexIndex VertIndex = 0; VertIndex < TotalVertices; ++VertIndex )
89   Вызывает AddIndexToInfluencerBoneSets(VertIndex)
```

<a id="sym-960522"></a>

## FSkinnedBoneTriangleCache::AddIndexToInfluencerBoneSets

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 93 · function

```
void FSkinnedBoneTriangleCache::AddIndexToInfluencerBoneSets(const FSkinnedVertexIndex VertIndex)
```

AST · строки 93–128

```
95 Объявляет — int32 SectionIndex;
96 Объявляет — int32 SoftVertIndex;
97 Вызывает RenderData.LODRenderData[0].GetSectionFromVertexIndex(VertIndex, SectionIndex, SoftVertIndex)
99 Объявляет — const FSkelMeshSection& Section = StaticLODModel.LODModels[0].Sections[SectionIndex];
100 Объявляет — const FSoftSkinVertex& SoftVert = Section.SoftVertices[SoftVertIndex];
101 Объявляет — const uint16 MaxWeight = InfluenceHeuristic == EVW_DominantWeight ? SoftVert.GetMaximumWeight() : 0;
103 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
105   Объявляет — const uint16 InfluenceWeight = SoftVert.InfluenceWeights[InfluenceIndex];
107   Если ( InfluenceHeuristic == EVW_DominantWeight )
109     Если ( InfluenceWeight < MaxWeight )
111       Переходит к следующей итерации — continue;
114   Иначе
116     Если ( InfluenceWeight < 1 )
118       Переходит к следующей итерации — continue;
122   Объявляет — const FBoneIndexType BoneMapIndex = SoftVert.InfluenceBones[InfluenceIndex];
123   Объявляет — const int32 ActualBoneIndex = Section.BoneMap[BoneMapIndex];
125   Объявляет — FInfluencedVerticesSet& InfluencedVertexIndicesForBone = BoneIndexToInfluencedVertices.FindOrAdd(ActualBoneIndex);
126   Вызывает InfluencedVertexIndicesForBone.Add(VertIndex)
```

<a id="sym-960523"></a>

## FSkinnedBoneTriangleCache::BuildOwnedTrianglesSetForEachBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 130 · function

```
void FSkinnedBoneTriangleCache::BuildOwnedTrianglesSetForEachBone()
```

AST · строки 130–144

```
132 Вызывает LODModelIndexBufferInOrder.Empty()
133 Вызывает RenderData.LODRenderData[0].MultiSizeIndexContainer.GetIndexBuffer(LODModelIndexBufferInOrder)
136 Вызывает check(LODModelIndexBufferInOrder.Num() % 3 == 0)
138 Объявляет — const uint32 TotalTriangles = LODModelIndexBufferInOrder.Num() / 3;
140 Цикл — for ( FTriangleIndex TriangleIndex = 0; TriangleIndex < TotalTriangles; ++TriangleIndex )
142   Вызывает AddTriangleIndexToOwnerBoneSets(TriangleIndex)
```

<a id="sym-960524"></a>

## FSkinnedBoneTriangleCache::AddTriangleIndexToOwnerBoneSets

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 146 · function

```
void FSkinnedBoneTriangleCache::AddTriangleIndexToOwnerBoneSets(const FTriangleIndex TriangleIndex)
```

AST · строки 146–173

```
148 Вызывает check(BufferIndexForTri(TriangleIndex, 2) < static_cast<uint32>(LODModelIndexBufferInOrder.Num()))
150 Объявляет — const FSkinnedVertexIndex TriangleVertices[3] = { LODModelIndexBufferInOrder[BufferIndexForTri(TriangleIndex, 0)], LODModelIndexBufferInOrder[BufferIndexForTri(TriangleIndex, 1)], LODModelIndexBufferInOrder[BufferIndexForTri(TriangleIndex, 2)] };
157 Цикл — for ( FBoneIndexToInfluencedVertices::TConstIterator ConstIt = BoneIndexToInfluencedVertices.CreateConstIterator(); ConstIt; ++ConstIt )
159   Объявляет — const FBoneIndex CurrentBoneIndex = ConstIt.Key();
160   Объявляет — const FInfluencedVerticesSet& InfluencedVerticesForBone = ConstIt.Value();
162   Цикл — for (int32 TriangleVert = 0; TriangleVert < 3; ++TriangleVert)
164     Если (InfluencedVerticesForBone.Contains(TriangleVertices[TriangleVert]))
166       Объявляет — FTriangleArray& TriangleArrayForBone = BoneIndexToTriangles.FindOrAdd(CurrentBoneIndex);
167       Вызывает TriangleArrayForBone.Add(TriangleIndex)
169       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-960525"></a>

## FSkinnedBoneTriangleCache::VertexPosition

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 175 · function

```
FVector3f FSkinnedBoneTriangleCache::VertexPosition(const FSkinnedVertexIndex VertIndex,const FMatrix & ComponentToBoneMatrix) const
```

AST · строки 175–179

```
177 Объявляет — const FVector3f& Position = VertexBuffer.VertexPosition(VertIndex);
178 Возвращает FVector4f(ComponentToBoneMatrix.TransformPosition((FVector)Position))
```

<a id="sym-960526"></a>

## FSkinnedBoneTriangleCache::BoneTransformMatrix

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.cpp, строка 181 · function

```
FMatrix FSkinnedBoneTriangleCache::BoneTransformMatrix(FBoneIndex BoneIndex) const
```

AST · строки 181–184

```
183 Возвращает FMatrix(SkeletalMesh.GetRefBasesInvMatrix()[BoneIndex])
```

<a id="sym-960527"></a>

## FSkinnedBoneTriangleCache::FSkinnedBoneTriangleCache

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 33 · prototype

```
FSkinnedBoneTriangleCache::FSkinnedBoneTriangleCache(const USkeletalMesh & InSkeletalMesh,const FPhysAssetCreateParams & Params)
```

[Разбор связанной реализации](symbols-0961.md#sym-960516)

<a id="sym-960528"></a>

## FSkinnedBoneTriangleCache::BuildCache

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 35 · prototype

```
void FSkinnedBoneTriangleCache::BuildCache()
```

[Разбор связанной реализации](symbols-0961.md#sym-960517)

<a id="sym-960529"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 36 · prototype

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBone(const int32 BoneIndex,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960519)

<a id="sym-960530"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBones

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 38 · prototype

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBones(const int32 PrimaryBoneIndex,const TArray<int32> & BoneIndices,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices,TArray<uint32> & OutLocalToSkinnedVertexIndex) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960520)

Комментарий исходника

```
Vertex positions will be transformed by PrimaryBoneIndex's transform matrix.
```

<a id="sym-960531"></a>

## FSkinnedBoneTriangleCache::IsBuilt

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 40 · function

```
bool FSkinnedBoneTriangleCache::IsBuilt() const
```

AST · строки 40–40

```
40 Возвращает !BoneIndexToInfluencedVertices.IsEmpty() || !BoneIndexToTriangles.IsEmpty()
```

<a id="sym-960532"></a>

## FSkinnedBoneTriangleCache::BufferIndexForTri

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 53 · function

```
uint32 FSkinnedBoneTriangleCache::BufferIndexForTri(const FTriangleIndex TriangleIndex,const int32 TriangleVertex=0)
```

AST · строки 53–56

```
55 Возвращает (3 * TriangleIndex) + TriangleVertex
```

<a id="sym-960533"></a>

## FSkinnedBoneTriangleCache::BoneTransformMatrix

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 58 · prototype

```
FMatrix FSkinnedBoneTriangleCache::BoneTransformMatrix(FBoneIndex BoneIndex) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960526)

<a id="sym-960534"></a>

## FSkinnedBoneTriangleCache::BuildInfluencedIndexSetForEachBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 66 · prototype

```
void FSkinnedBoneTriangleCache::BuildInfluencedIndexSetForEachBone()
```

[Разбор связанной реализации](symbols-0961.md#sym-960521)

Комментарий исходника

```
In order to generate a set of triangles owned by each bone, we need to build up a set
of vertices influenced by each bone. This boils down to creating set of vertex indices,
which index into the LOD model's vertex array. If a bone's set contains an index, the
corresponding vertex is influenced by that bone.
```

<a id="sym-960535"></a>

## FSkinnedBoneTriangleCache::AddIndexToInfluencerBoneSets

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 69 · prototype

```
void FSkinnedBoneTriangleCache::AddIndexToInfluencerBoneSets(const FSkinnedVertexIndex VertIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960522)

Комментарий исходника

```
Here we pass in an index to the vertex array, and determine which sets it should be added to.
```

<a id="sym-960536"></a>

## FSkinnedBoneTriangleCache::BuildOwnedTrianglesSetForEachBone

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 72 · prototype

```
void FSkinnedBoneTriangleCache::BuildOwnedTrianglesSetForEachBone()
```

[Разбор связанной реализации](symbols-0961.md#sym-960523)

Комментарий исходника

```
Once the sets of influences vertices have been computed, the sets of owned triangles can be built.
```

<a id="sym-960537"></a>

## FSkinnedBoneTriangleCache::AddTriangleIndexToOwnerBoneSets

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 75 · prototype

```
void FSkinnedBoneTriangleCache::AddTriangleIndexToOwnerBoneSets(const FTriangleIndex TriangleIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960524)

Комментарий исходника

```
Here, each triangle index is added to its appropriate sets.
```

<a id="sym-960538"></a>

## FSkinnedBoneTriangleCache::VertexPosition

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 77 · prototype

```
FVector3f FSkinnedBoneTriangleCache::VertexPosition(const FSkinnedVertexIndex VertIndex,const FMatrix & ComponentToBoneMatrix) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960525)

<a id="sym-960539"></a>

## FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBoneInternal

Source/Developer/PhysicsUtilities/Private/SkinnedBoneTriangleCache.h, строка 79 · prototype

```
void FSkinnedBoneTriangleCache::GetVerticesAndIndicesForBoneInternal(const int32 TrianglesBoneIndex,const int32 TransformBoneIndex,TArray<FVector3f> & OutVertexPositions,TArray<uint32> & OutIndices,TArray<uint32> & OutLocalToSkinnedVertexIndex) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960518)

<a id="sym-960540"></a>

## FSkinnedLevelSetBuilder::FSkinnedLevelSetBuilder

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 22 · function

```
FSkinnedLevelSetBuilder::FSkinnedLevelSetBuilder(const USkeletalMesh & InSkeletalMesh,const FSkinnedBoneTriangleCache & InTriangleCache,const int32 InRootBoneIndex)
```

AST · строки 22–31

```
23 Инициализирует — :SkeletalMesh(InSkeletalMesh) , TriangleCache(InTriangleCache) , RootBoneIndex(InRootBoneIndex) , StaticLODModel(SkeletalMesh.GetImportedModel()) , RenderData(SkeletalMesh.GetResourceForRendering())
29 Вызывает check(StaticLODModel)
30 Вызывает check(RenderData)
```

<a id="sym-960541"></a>

## FSkinnedLevelSetBuilder::InitializeSkinnedLevelset

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 33 · function

```
bool FSkinnedLevelSetBuilder::InitializeSkinnedLevelset(const FPhysAssetCreateParams & Params,const TArray<int32> & BoneIndices,TArray<uint32> & OutOrigIndices)
```

AST · строки 33–77

```
35 Вызывает check(SkeletalMesh.GetRefSkeleton().IsValidRawIndex(RootBoneIndex))
37 Объявляет — TArray<FVector3f> Positions;
38 Объявляет — TArray<uint32> Indices;
39 Если (Params.VertWeight == EVW_AnyWeight)
43   Объявляет — FPhysAssetCreateParams ParamsCopy;
44   Записывает в ParamsCopy.VertWeight значение EVW_DominantWeight
45   Объявляет — FSkinnedBoneTriangleCache DominantCache(SkeletalMesh, ParamsCopy);
46   Вызывает DominantCache.BuildCache()
47   Вызывает DominantCache.GetVerticesAndIndicesForBones(RootBoneIndex, BoneIndices, Positions, Indices, OutOrigIndices)
49 Иначе
52   Вызывает TriangleCache.GetVerticesAndIndicesForBones(RootBoneIndex, BoneIndices, Positions, Indices, OutOrigIndices)
55 Если (Positions.Num())
57   Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
58   Вызывает LevelSetHelpers::CreateDynamicMesh(Positions, Indices, DynamicMesh)
60   Объявляет — const bool bOK = LevelSetHelpers::CreateLevelSetForMesh(DynamicMesh, Params.LevelSetResolution, LevelSet);
61   Если (bOK)
63     Вызывает GenerateGrid(Params.LatticeResolution, LevelSet->BoundingBox())
65   Иначе
67     Объявляет — FMessageLog EditorErrors("EditorErrors");
68     Вызывает EditorErrors.Warning(NSLOCTEXT("PhysicsAssetUtils", "SkinnedLevelSetError", "An error occurred creating root skinned level set."))
69     Вызывает EditorErrors.Open()
71   Возвращает bOK
73 Объявляет — FMessageLog EditorErrors("EditorErrors");
74 Вызывает EditorErrors.Warning(NSLOCTEXT("PhysicsAssetUtils", "LevelSetNoPositions", "Unable to create a level set for the given bone as there are no vertices associated with the bone."))
75 Вызывает EditorErrors.Open()
76 Возвращает false
```

<a id="sym-960542"></a>

## CalculateTriangleWeight

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 79 · function

```
float CalculateTriangleWeight(const UE::Geometry::FTriangle3d & Triangle,const FVector3f & TriangleWeights,const Chaos::TVector<double,3> & Location)
```

AST · строки 79–129

```
81 Если (TriangleWeights.X == 0.f)
83   Если (TriangleWeights.Y == 0.f)
85     Вызывает check(TriangleWeights.Z != 0.f)
86     Возвращает TriangleWeights.Z
88   Иначе
88     Если (TriangleWeights.Z == 0.f)
90       Вызывает check(TriangleWeights.Y != 0.f)
91       Возвращает TriangleWeights.Y
93     Иначе
95       Объявляет — double Alpha;
96       Вызывает Chaos::FindClosestPointAndAlphaOnLineSegment(Chaos::FVec3(Triangle.V[1]), Chaos::FVec3(Triangle.V[2]), Location, Alpha)
97       Возвращает (1. - Alpha) * TriangleWeights.Y + Alpha * TriangleWeights.Z
100 Иначе
100   Если (TriangleWeights.Y == 0.f)
102     Если (TriangleWeights.Z == 0.f)
104       Вызывает check(TriangleWeights.X != 0.f)
105       Возвращает TriangleWeights.X
107     Иначе
109       Объявляет — double Alpha;
110       Вызывает Chaos::FindClosestPointAndAlphaOnLineSegment(Chaos::FVec3(Triangle.V[0]), Chaos::FVec3(Triangle.V[2]), Location, Alpha)
111       Возвращает (1. - Alpha) * TriangleWeights.X + Alpha * TriangleWeights.Z
114   Иначе
114     Если (TriangleWeights.Z == 0.f)
116       Объявляет — double Alpha;
117       Вызывает Chaos::FindClosestPointAndAlphaOnLineSegment(Chaos::FVec3(Triangle.V[0]), Chaos::FVec3(Triangle.V[1]), Location, Alpha)
118       Возвращает (1. - Alpha) * TriangleWeights.X + Alpha * TriangleWeights.Y
121     Иначе
124       Объявляет — UE::Geometry::TDistPoint3Triangle3<double> TriQuery(Location, Triangle);
125       Вызывает TriQuery.ComputeResult()
126       Возвращает TriQuery.TriangleBaryCoords.X * TriangleWeights.X + TriQuery.TriangleBaryCoords.Y * TriangleWeights.Y + TriQuery.TriangleBaryCoords.Z * TriangleWeights.Z
```

<a id="sym-960543"></a>

## FSkinnedLevelSetBuilder::AddBoneInfluence

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 131 · function

```
void FSkinnedLevelSetBuilder::AddBoneInfluence(int32 PrimaryBoneIndex,const TArray<int32> & AllBonesForInfluence)
```

AST · строки 131–288

```
137 Объявляет — TArray<FVector3f> AllVerts;
138 Объявляет — TArray<uint32> AllIndices;
139 Объявляет — TArray<uint32> AllOrigIndices;
140 Вызывает TriangleCache.GetVerticesAndIndicesForBones(RootBoneIndex, AllBonesForInfluence, AllVerts, AllIndices, AllOrigIndices)
143 Объявляет — TArray<FVector3f> Verts;
144 Вызывает Verts.Reserve(AllVerts.Num())
145 Объявляет — TArray<uint32> Indices;
146 Вызывает Indices.Reserve(AllIndices.Num())
147 Объявляет — TArray<uint32> OrigIndices;
148 Вызывает OrigIndices.Reserve(AllOrigIndices.Num())
149 Объявляет — TArray<int32> AllVertToVerts;
150 Вызывает AllVertToVerts.SetNumUninitialized(AllVerts.Num())
151 Объявляет — const double MaxInsidePhi = LevelSet->GetGrid().Dx().GetMax() * .5;
153 Цикл — for (int32 AllVertIdx = 0; AllVertIdx < AllVerts.Num(); ++AllVertIdx)
155   Если (LevelSet->SignedDistance(Chaos::FVec3(AllVerts[AllVertIdx])) < MaxInsidePhi)
157     Объявляет — const int32 VertIdx = Verts.Add(AllVerts[AllVertIdx]);
158     Вызывает OrigIndices.Add(AllOrigIndices[AllVertIdx])
159     Записывает в AllVertToVerts[AllVertIdx] значение VertIdx
161   Иначе
163     Записывает в AllVertToVerts[AllVertIdx] значение INDEX_NONE
166 Вызывает check(AllIndices.Num() % 3 == 0)
167 Объявляет — const int32 NumTriangles = AllIndices.Num() / 3;
168 Цикл — for (int32 AllTriIdx = 0; AllTriIdx < NumTriangles; ++AllTriIdx)
170   Объявляет — const int32 VertIdx0 = AllVertToVerts[AllIndices[AllTriIdx * 3]];
171   Объявляет — const int32 VertIdx1 = AllVertToVerts[AllIndices[AllTriIdx * 3 + 1]];
172   Объявляет — const int32 VertIdx2 = AllVertToVerts[AllIndices[AllTriIdx * 3 + 2]];
173   Если (VertIdx0 != INDEX_NONE && VertIdx1 != INDEX_NONE && VertIdx2 != INDEX_NONE)
175     Вызывает Indices.Add(VertIdx0)
176     Вызывает Indices.Add(VertIdx1)
177     Вызывает Indices.Add(VertIdx2)
181 Объявляет — const Chaos::TUniformGrid<double, 3>& LatticeGrid = GetGrid();
182 Объявляет — const Chaos::TUniformGrid<double, 3>& LevelsetGrid = LevelSet->GetGrid();
185 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
186 Вызывает LevelSetHelpers::CreateDynamicMesh(Verts, Indices, DynamicMesh)
187 Объявляет — UE::Geometry::TMeshAABBTree3<UE::Geometry::FDynamicMesh3> Spatial(&DynamicMesh);
188 Объявляет — UE::Geometry::TFastWindingTree<UE::Geometry::FDynamicMesh3> FastWinding(&Spatial);
189 Объявляет — UE::Geometry::TImplicitSolidify<UE::Geometry::FDynamicMesh3> Solidify(&DynamicMesh, &Spatial, &FastWinding);
190 Объявляет — constexpr int32 NumExpandCells = 1;
191 Объявляет — const double SolidifyCellSize = LevelsetGrid.Dx().Min();
192 Записывает в Solidify.ExtendBounds значение NumExpandCells * SolidifyCellSize
193 Записывает в Solidify.MeshCellSize значение SolidifyCellSize
194 Записывает в Solidify.WindingThreshold значение 0.5
195 Записывает в Solidify.SurfaceSearchSteps значение 3
196 Записывает в Solidify.bSolidAtBoundaries значение true
197 Объявляет — const UE::Geometry::FDynamicMesh3 SolidMesh(&Solidify.Generate());
198 Объявляет — UE::Geometry::TMeshAABBTree3<UE::Geometry::FDynamicMesh3> SolidSpatial(&SolidMesh);
199 Объявляет — UE::Geometry::TFastWindingTree<UE::Geometry::FDynamicMesh3> SolidFastWinding(&SolidSpatial);
200 Объявляет — constexpr int32 OuterWeightExpandCells = 4;
201 Объявляет — constexpr int32 SurfaceExpandCells = 1;
202 Объявляет — UE::Geometry::IMeshSpatial::FQueryOptions QueryOptions;
203 Записывает в QueryOptions.MaxDistance значение (double)LatticeGrid.Dx().Max() * FMath::Max(OuterWeightExpandCells, SurfaceExpandCells)
205 Объявляет — const double OuterWeightExpandDistSq = FMath::Square((double)LatticeGrid.Dx().Max() * OuterWeightExpandCells);
206 Объявляет — const double SurfaceExpandDistSq = FMath::Square((double)LatticeGrid.Dx().Max() * SurfaceExpandCells);
207 Объявляет — TSet<int32> BonesSet(AllBonesForInfluence);
209 Объявляет — UE::Geometry::FAxisAlignedBox3d SolidBBox = SolidSpatial.GetBoundingBox();
210 Объявляет — const Chaos::TVec3<int32> MinCornerCell = (LatticeGrid.Cell(SolidBBox.Min) - Chaos::TVec3<int32>(OuterWeightExpandCells)).ComponentwiseMax(Chaos::TVec3<int32>(0));
211 Объявляет — const Chaos::TVec3<int32> MaxCornerCell = (LatticeGrid.Cell(SolidBBox.Max) + Chaos::TVec3<int32>(OuterWeightExpandCells)).ComponentwiseMin(LatticeGrid.Counts() - Chaos::TVec3<int32>(1));
212 Объявляет — const Chaos::TUniformGrid<double, 3> SubGrid = LatticeGrid.SubGrid(MinCornerCell, MaxCornerCell);
214 Объявляет — TArray<int32> ConstrainedNodes;
215 Объявляет — TArray<float> ConstrainedWeights;
216 Объявляет — const Chaos::TVec3<int32> NodeCounts = SubGrid.NodeCounts();
217 Объявляет — TSet<int32> OutsideWeighted;
218 Цикл — for (int32 I = 0; I < NodeCounts.X; ++I)
220   Цикл — for (int32 J = 0; J < NodeCounts.Y; ++J)
222     Цикл — for (int32 K = 0; K < NodeCounts.Z; ++K)
224       Объявляет — const Chaos::TVector<int32, 3> Index(I, J, K);
225       Объявляет — const Chaos::TVector<double, 3> Location = SubGrid.Node(Index);
227       Объявляет — double NearestDistSq = std::numeric_limits<double>::max();
228       Объявляет — const int32 NearestSolidTriangle = SolidSpatial.FindNearestTriangle(Location, NearestDistSq, QueryOptions);
229       Если (NearestSolidTriangle == IndexConstants::InvalidID || NearestDistSq > SurfaceExpandCells)
233         Объявляет — const bool IsInside = SolidFastWinding.IsInside(Location);
234         Объявляет — const bool IsGridBoundary = I == 0 || I == NodeCounts.X - 1 || J == 0 || J == NodeCounts.Y - 1 || K == 0 || K == NodeCounts.Z - 1;
235         Если (!IsInside)
237           Объявляет — const bool IsOutsideOuterExpand = NearestSolidTriangle == IndexConstants::InvalidID || NearestDistSq > OuterWeightExpandDistSq;
238           Если (IsOutsideOuterExpand)
241             Вызывает ConstrainedNodes.Add(SubGrid.FlatIndex(Index, true))
242             Вызывает ConstrainedWeights.Add(0.f)
243             Переходит к следующей итерации — continue;
245           Иначе
245             Если (!IsGridBoundary)
247               Вызывает OutsideWeighted.Add(SubGrid.FlatIndex(Index, true))
248               Переходит к следующей итерации — continue;
251         Иначе
251           Если (!IsGridBoundary)
253             Переходит к следующей итерации — continue;
258       Объявляет — const int32 NearestTriangle = Spatial.FindNearestTriangle(Location, NearestDistSq);
259       Объявляет — const UE::Geometry::FIndex3i& TriangleIndices = DynamicMesh.GetTriangle(NearestTriangle);
260       Объявляет — const FVector3f TriangleWeights(GetWeightForIndices(BonesSet, OrigIndices[TriangleIndices.A]), GetWeightForIndices(BonesSet, OrigIndices[TriangleIndices.B]), GetWeightForIndices(BonesSet, OrigIndices[TriangleIndices.C]));
262       Объявляет — UE::Geometry::FTriangle3d Triangle;
263       Вызывает DynamicMesh.GetTriVertices(NearestTriangle, Triangle.V[0], Triangle.V[1], Triangle.V[2])
264       Объявляет — const float Weight = CalculateTriangleWeight(Triangle, TriangleWeights, Location);
265       Вызывает check(Weight != 0.f)
266       Вызывает ConstrainedNodes.Add(SubGrid.FlatIndex(Index, true))
267       Вызывает ConstrainedWeights.Add(Weight)
271 Объявляет — TArray<float> Weights;
272 Вызывает Weights.SetNumUninitialized(SubGrid.GetNumNodes())
273 Объявляет — constexpr int32 MaxIter = 10000;
274 Объявляет — constexpr float Res = 1e-4f;
275 Объявляет — constexpr bool bCheckResidual = true;
276 Объявляет — constexpr int32 MinParallelBatchSize = 10000;
277 Вызывает Chaos::PoissonSolve<float, double, true>(ConstrainedNodes, ConstrainedWeights, SubGrid, MaxIter, Res, Weights, bCheckResidual, MinParallelBatchSize)
278 Цикл — for (int32 Idx = 0; Idx < Weights.Num(); ++Idx)
280   Если (Weights[Idx] > 0)
282     Объявляет — Chaos::TVec3<int32> SubIndex;
283     Вызывает SubGrid.FlatToMultiIndex(Idx, SubIndex, true)
284     Объявляет — const int32 FullIndex = LatticeGrid.FlatIndex(SubIndex + MinCornerCell, true);
285     Вызывает AddInfluence(FullIndex, PrimaryBoneIndex, Weights[Idx], OutsideWeighted.Contains(Idx))
```

<a id="sym-960544"></a>

## FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 290 · function

```
FKSkinnedLevelSetElem FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem()
```

AST · строки 290–309

```
292 Вызывает FinalizeInfluences([this](int32 BoneIndex) { return SkeletalMesh.GetRefSkeleton().GetBoneName(BoneIndex); }, [this](int32 BoneIndex) { if (BoneIndex == INDEX_NONE) { return FTransform(FMatrix(SkeletalMesh.GetRefBasesInvMatrix()[RootBoneIndex])); } return FTransform(FMatrix(SkeletalMesh.GetRefBasesInvMatrix()[BoneIndex])); } )
305 Объявляет — TRefCountPtr<Chaos::TWeightedLatticeImplicitObject<Chaos::FLevelSet> > WeightedLevelSet = Generate(MoveTemp(LevelSet));
306 Объявляет — FKSkinnedLevelSetElem Ret;
307 Вызывает Ret.SetWeightedLevelSet(MoveTemp(WeightedLevelSet))
308 Возвращает Ret
```

<a id="sym-960545"></a>

## FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem::__anonfaa90d7a0102

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 293 · function

```
FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem::__anonfaa90d7a0102(int32 BoneIndex)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Возвращает SkeletalMesh.GetRefSkeleton().GetBoneName(BoneIndex)
```

<a id="sym-960546"></a>

## FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem::__anonfaa90d7a0202

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 297 · function

```
FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem::__anonfaa90d7a0202(int32 BoneIndex)
```

Лямбда AST · строки 297–303

```
296 Захват лямбды — [this]
298 Если (BoneIndex == INDEX_NONE)
300   Возвращает FTransform(FMatrix(SkeletalMesh.GetRefBasesInvMatrix()[RootBoneIndex]))
302 Возвращает FTransform(FMatrix(SkeletalMesh.GetRefBasesInvMatrix()[BoneIndex]))
```

<a id="sym-960547"></a>

## FSkinnedLevelSetBuilder::GetWeightForIndices

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 311 · function

```
float FSkinnedLevelSetBuilder::GetWeightForIndices(const TSet<int32> & BoneIndices,uint32 VertIndex) const
```

AST · строки 311–332

```
313 Объявляет — int32 SectionIndex;
314 Объявляет — int32 SoftVertIndex;
315 Вызывает RenderData->LODRenderData[0].GetSectionFromVertexIndex(VertIndex, SectionIndex, SoftVertIndex)
316 Объявляет — const FSkelMeshSection& Section = StaticLODModel->LODModels[0].Sections[SectionIndex];
317 Объявляет — const FSoftSkinVertex& SoftVert = Section.SoftVertices[SoftVertIndex];
319 Объявляет — float Weight = 0.f;
320 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
322   Объявляет — const FBoneIndexType BoneMapIndex = SoftVert.InfluenceBones[InfluenceIndex];
323   Объявляет — const int32 ActualBoneIndex = Section.BoneMap[BoneMapIndex];
324   Если (BoneIndices.Contains(ActualBoneIndex))
327     Записывает в Weight значение FMath::Max(Weight, (float)SoftVert.InfluenceWeights[InfluenceIndex] * UE::AnimationCore::InvMaxRawBoneWeightFloat)
331 Возвращает Weight
```

<a id="sym-960548"></a>

## FSkinnedLevelSetBuilder::GetInfluencingBones

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.cpp, строка 334 · function

```
void FSkinnedLevelSetBuilder::GetInfluencingBones(const TArray<uint32> & SkinnedVertexIndices,TSet<int32> & Bones)
```

AST · строки 334–355

```
336 Перебор — for (uint32 SkinnedVertIndex : SkinnedVertexIndices)
338   Объявляет — int32 SectionIndex;
339   Объявляет — int32 SoftVertIndex;
340   Вызывает RenderData->LODRenderData[0].GetSectionFromVertexIndex(SkinnedVertIndex, SectionIndex, SoftVertIndex)
342   Объявляет — const FSkelMeshSection& Section = StaticLODModel->LODModels[0].Sections[SectionIndex];
343   Объявляет — const FSoftSkinVertex& SoftVert = Section.SoftVertices[SoftVertIndex];
344   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
346     Объявляет — const uint16 InfluenceWeight = SoftVert.InfluenceWeights[InfluenceIndex];
347     Если (InfluenceWeight >= 1)
349       Объявляет — const FBoneIndexType BoneMapIndex = SoftVert.InfluenceBones[InfluenceIndex];
350       Объявляет — const int32 ActualBoneIndex = Section.BoneMap[BoneMapIndex];
351       Вызывает Bones.Add(ActualBoneIndex)
```

<a id="sym-960549"></a>

## FSkinnedLevelSetBuilder::FSkinnedLevelSetBuilder

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 21 · prototype

```
FSkinnedLevelSetBuilder::FSkinnedLevelSetBuilder(const USkeletalMesh & InSkeletalMesh,const FSkinnedBoneTriangleCache & InTriangleCache,const int32 InRootBoneIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960540)

<a id="sym-960550"></a>

## FSkinnedLevelSetBuilder::InitializeSkinnedLevelset

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 23 · prototype

```
bool FSkinnedLevelSetBuilder::InitializeSkinnedLevelset(const FPhysAssetCreateParams & Params,const TArray<int32> & BoneIndices,TArray<uint32> & OutOrigIndices)
```

[Разбор связанной реализации](symbols-0961.md#sym-960541)

<a id="sym-960551"></a>

## FSkinnedLevelSetBuilder::AddBoneInfluence

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 24 · prototype

```
void FSkinnedLevelSetBuilder::AddBoneInfluence(int32 PrimaryBoneIndex,const TArray<int32> & AllBonesForInfluence)
```

[Разбор связанной реализации](symbols-0961.md#sym-960543)

<a id="sym-960552"></a>

## FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 26 · prototype

```
FKSkinnedLevelSetElem FSkinnedLevelSetBuilder::CreateSkinnedLevelSetElem()
```

[Разбор связанной реализации](symbols-0961.md#sym-960544)

<a id="sym-960553"></a>

## FSkinnedLevelSetBuilder::GetInfluencingBones

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 28 · prototype

```
void FSkinnedLevelSetBuilder::GetInfluencingBones(const TArray<uint32> & SkinnedVertexIndices,TSet<int32> & Bones)
```

[Разбор связанной реализации](symbols-0961.md#sym-960548)

<a id="sym-960554"></a>

## FSkinnedLevelSetBuilder::GetWeightForIndices

Source/Developer/PhysicsUtilities/Private/SkinnedLevelSetBuilder.h, строка 43 · prototype

```
float FSkinnedLevelSetBuilder::GetWeightForIndices(const TSet<int32> & BoneIndices,uint32 VertIndex) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960547)

<a id="sym-960555"></a>

## DecomposeMeshToHulls

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 32 · prototype

```
void DecomposeMeshToHulls(UBodySetup * InBodySetup,const TArray<FVector3f> & InVertices,const TArray<uint32> & InIndices,uint32 InHullCount,int32 InMaxHullVerts,uint32 InResolution=DEFAULT_HACD_VOXEL_RESOLUTION)
```

[Разбор связанной реализации](symbols-0961.md#sym-960462)

Комментарий исходника

```
Utility for turning arbitrary mesh into convex hulls.
@output		InBodySetup			BodySetup that will have its existing hulls removed and replaced with results of decomposition.
@param		InVertices			Array of vertex positions of input mesh
@param		InIndices			Array of triangle indices for input mesh
@param		InAccuracy			Value between 0 and 1, controls how accurate hull generation is
@param		InMaxHullVerts		Number of verts allowed in a hull
```

<a id="sym-960556"></a>

## IDecomposeMeshToHullsAsync::GetCurrentStatus

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 38 · prototype

```
const FString & IDecomposeMeshToHullsAsync::GetCurrentStatus(void) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-960557"></a>

## IDecomposeMeshToHullsAsync::DecomposeMeshToHullsAsyncBegin

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 48 · prototype

```
bool IDecomposeMeshToHullsAsync::DecomposeMeshToHullsAsyncBegin(UBodySetup * InBodySetup,TArray<FVector3f> && InVertices,TArray<uint32> && InIndices,uint32 InHullCount,int32 InMaxHullVerts,uint32 InResolution=DEFAULT_HACD_VOXEL_RESOLUTION)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-960558"></a>

## IDecomposeMeshToHullsAsync::IsComplete

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 51 · prototype

```
bool IDecomposeMeshToHullsAsync::IsComplete(void)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-960559"></a>

## IDecomposeMeshToHullsAsync::Release

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 54 · prototype

```
void IDecomposeMeshToHullsAsync::Release(void)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-960560"></a>

## IDecomposeMeshToHullsAsync::~IDecomposeMeshToHullsAsync

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 56 · prototype

```
IDecomposeMeshToHullsAsync::~IDecomposeMeshToHullsAsync(void)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960561"></a>

## CreateIDecomposeMeshToHullAsync

Source/Developer/PhysicsUtilities/Public/ConvexDecompTool.h, строка 60 · prototype

```
IDecomposeMeshToHullsAsync * CreateIDecomposeMeshToHullAsync(void)
```

[Разбор связанной реализации](symbols-0961.md#sym-960474)

Комментарий исходника

```
Creates the interface to the asynchronous convex decomposition tool chain
```

<a id="sym-960562"></a>

## FPhysAssetCreateParams::FPhysAssetCreateParams

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 44 · function

```
FPhysAssetCreateParams::FPhysAssetCreateParams()
```

AST · строки 44–63

```
46 Записывает в MinBoneSize значение 20.0f
47 Записывает в MinWeldSize значение KINDA_SMALL_NUMBER
48 Записывает в GeomType значение EFG_Sphyl
49 Записывает в VertWeight значение EVW_DominantWeight
50 Записывает в bAlwaysUseVertices значение true
51 Записывает в bIncludeChildBones значение true
52 Записывает в bAutoOrientToBone значение true
53 Записывает в bCreateConstraints значение true
54 Записывает в bWalkPastSmall значение true
55 Записывает в bBodyForAll значение false
56 Записывает в bDisableCollisionsByDefault значение true
57 Записывает в AngularConstraintMode значение ACM_Limited
58 Записывает в HullCount значение 4
59 Записывает в MaxHullVerts значение 16
60 Записывает в LevelSetResolution значение 8
61 Записывает в LatticeResolution значение 8
62 Записывает в LodIndex значение 0
```

<a id="sym-960563"></a>

## FPhysicsAssetUtils::CreateFromSkeletalMesh

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 159 · prototype

```
bool FPhysicsAssetUtils::CreateFromSkeletalMesh(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,const FPhysAssetCreateParams & Params,FText & OutErrorMessage,bool bSetToMesh=true,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0961.md#sym-960498)

Комментарий исходника

```
Given a USkeletalMesh, construct a new PhysicsAsset automatically, using the vertices weighted to each bone to calculate approximate collision geometry.
Ball-and-socket joints will be created for every joint by default.

@param	PhysicsAsset		The PhysicsAsset instance to setup
@param	SkelMesh			The Skeletal Mesh to create the physics asset from
@param	Params				Additional creation parameters
@param	OutErrorMessage		Additional error information
@param	bSetToMesh			Whether or not to apply the physics asset to SkelMesh immediately
```

<a id="sym-960564"></a>

## FPhysicsAssetUtils::CreateCollisionFromBone

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 177 · prototype

```
bool FPhysicsAssetUtils::CreateCollisionFromBone(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,int32 BoneIndex,const FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const UPhysicsAsset * PhysicsAsset,TConstArrayView<int32> BoneIndicesInCreation=TConstArrayView<int32> ())
```

[Разбор связанной реализации](symbols-0961.md#sym-960504)

Комментарий исходника

```
Replaces any collision already in the BodySetup with an auto-generated one using the parameters provided.

@warning Certain physics geometry types, such as multi-convex hull, must recreate internal caches every time this function is called.
If you find you're calling this function repeatedly for different bone indices on the same mesh,
CreateFromSkeletalMesh or CreateCollisionsFromBones will provide better performance.

@param	BodySetup              BodySetup to create the collision for
@param	SkelMesh               The SkeletalMesh we create collision for
@param	BoneIndex              Index of the bone the collision is created for
@param	Params                 Additional parameters to control the creation 
@param   Info                   The vertices to create the collision for
@param   PhysicsAsset           If set, then this can/will be used to recursively find relevant child bones for collision generation
@param   BoneIndicesInCreation  If set, then this can/will be used to identify bones that will be physical (for collision generation) 
                                and should not be included in another bone's collision
@return  Returns true if successfully created collision from bone
```

<a id="sym-960565"></a>

## FPhysicsAssetUtils::CreateCollisionFromBones

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 192 · prototype

```
bool FPhysicsAssetUtils::CreateCollisionFromBones(UBodySetup * BodySetup,USkeletalMesh * SkelMesh,const TArray<int32> & BoneIndices,FPhysAssetCreateParams & Params,const FBoneVertInfo & Info,const UPhysicsAsset * PhysicsAsset)
```

Комментарий исходника

```
Replaces any collision already in the BodySetup with an auto-generated one using the parameters provided.

@param	BodySetup					BodySetup to create the collision for
@param	SkelMesh			The SkeletalMesh we create collision for
@param	BoneIndices			Indices of the bones the collisions are created for
@param	Params				Additional parameters to control the creation 
@param	Info				The vertices to create the collision for
@param   PhysicsAsset        If set, then this can/will be used to recursively find relevant child bones for collision generation
@return  Returns true if successfully created collision from all specified bones
```

<a id="sym-960566"></a>

## FPhysicsAssetUtils::CreateCollisionsFromBones

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 204 · prototype

```
bool FPhysicsAssetUtils::CreateCollisionsFromBones(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,const TArray<int32> & BodyIndices,const FPhysAssetCreateParams & Params,const TArray<FBoneVertInfo> & Infos,TArray<int32> & OutSuccessfulBodyIndices)
```

[Разбор связанной реализации](symbols-0961.md#sym-960506)

Комментарий исходника

```
Replaces any collision already in the  with an auto-generated ones using the parameters provided.

@param	PhysicsAsset		The PhysicsAsset instance to update
@param	SkelMesh			The Skeletal Mesh to create the physics asset from
@param	BodyIndices			Indices of the existing BodySetups the collisions are created for
@param	Params				Additional parameters to control the creation
@param	Infos				The vertices to create the collisions for (parallel array to BodyIndices)
@param   OutSuccessfulBodyIndices Newly created BodySetup indices.
@return  Returns true if successfully created collision from all specified bodies
```

<a id="sym-960567"></a>

## FPhysicsAssetUtils::GenerateSkinnedTriangleMesh

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 216 · prototype

```
int32 FPhysicsAssetUtils::GenerateSkinnedTriangleMesh(UPhysicsAsset * PhysicsAsset,USkeletalMesh * SkelMesh,int32 LODIndex,const FPhysAssetCreateParams & Params,FText & OutErrorMessage,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0961.md#sym-960507)

Комментарий исходника

```
Given a USkeletalMesh, generate a Skinned Triangle Mesh primitive and add it to the root body (creating a new one if needed).

@param	PhysicsAsset		The PhysicsAsset instance to update
@param	SkelMesh			The Skeletal Mesh to create the physics asset from
@param	LODIndex			SkelMesh LOD index to use.
@param	Params				Additional creation parameters
@param	OutErrorMessage		Additional error information
@return  Index of body under which the new Skinned Triangle Mesh primitive was created (or INDEX_NONE if failure)
```

<a id="sym-960568"></a>

## FPhysicsAssetUtils::WeldBodies

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 223 · prototype

```
void FPhysicsAssetUtils::WeldBodies(UPhysicsAsset * PhysAsset,int32 BaseBodyIndex,int32 AddBodyIndex,USkeletalMeshComponent * SkelComp)
```

[Разбор связанной реализации](symbols-0961.md#sym-960508)

Комментарий исходника

```
Does a few things:
- add any collision primitives from body2 into body1 (adjusting the tm of each).
- reconnect any constraints between 'add body' to 'base body', destroying any between them.
- update collision disable table for any pairs including 'add body'
```

<a id="sym-960569"></a>

## FPhysicsAssetUtils::CreateNewConstraint

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 233 · prototype

```
int32 FPhysicsAssetUtils::CreateNewConstraint(UPhysicsAsset * PhysAsset,FName InConstraintName,UPhysicsConstraintTemplate * InConstraintSetup=NULL)
```

[Разбор связанной реализации](symbols-0961.md#sym-960509)

Комментарий исходника

```
Creates a new constraint

@param	PhysAsset			The PhysicsAsset to create the constraint for
@param	InConstraintName	Name of the constraint
@param	InConstraintSetup	Optional constraint setup
@return  Returns the index of the newly created constraint.
```

<a id="sym-960570"></a>

## FPhysicsAssetUtils::DestroyConstraint

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 241 · prototype

```
void FPhysicsAssetUtils::DestroyConstraint(UPhysicsAsset * PhysAsset,int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960510)

Комментарий исходника

```
Destroys the specified constraint

@param	PhysAsset			The PhysicsAsset for which the constraint should be destroyed
@param	ConstraintIndex		The index of the constraint to destroy
```

<a id="sym-960571"></a>

## FPhysicsAssetUtils::CreateNewBody

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 250 · prototype

```
int32 FPhysicsAssetUtils::CreateNewBody(UPhysicsAsset * const PhysAsset,const FName InBodyName,const FPhysAssetCreateParams & Params)
```

[Разбор связанной реализации](symbols-0961.md#sym-960511)

Комментарий исходника

```
Create a new BodySetup and default BodyInstance if there is not one for this body already.

@param	PhysAsset			The PhysicsAsset to create the body for
@param	InBodyName			Name of the new body
@return	The Index of the newly created body.
```

<a id="sym-960572"></a>

## FPhysicsAssetUtils::DestroyBody

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 258 · prototype

```
void FPhysicsAssetUtils::DestroyBody(UPhysicsAsset * const PhysAsset,const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960513)

Комментарий исходника

```
Destroys the specified body

@param	PhysAsset			The PhysicsAsset for which the body should be destroyed
@param	BodyIndex			Index of the body to destroy
```

<a id="sym-960573"></a>

## FPhysicsAssetUtils::RecreateBody

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 268 · prototype

```
void FPhysicsAssetUtils::RecreateBody(UPhysicsAsset * const PhysAsset,const FName InBodyName,const FPhysAssetCreateParams & Params,const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960512)

Комментарий исходника

```
Initialize a new BodySetup at a specified index in the physics asset and create a default BodyInstance if there is not one for this body already.

@param	PhysAsset			The PhysicsAsset to create the body for
@param	InBodyName			Name of the new body
@param	Params				Parameters used when configuring the body
@param	BodyIndex			Index of the body to initialize in the Physics Asset
```

<a id="sym-960574"></a>

## FPhysicsAssetUtils::CanCreateConstraints

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 273 · prototype

```
bool FPhysicsAssetUtils::CanCreateConstraints()
```

[Разбор связанной реализации](symbols-0961.md#sym-960514)

Комментарий исходника

```
Whether or not Constraints are allowed to be created (due to asset list filtering)
```

<a id="sym-960575"></a>

## FPhysicsAssetUtils::SanitizeRestrictedContent

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 275 · prototype

```
void FPhysicsAssetUtils::SanitizeRestrictedContent(UPhysicsAsset * PhysAsset)
```

[Разбор связанной реализации](symbols-0961.md#sym-960515)

<a id="sym-960576"></a>

## FPhysicsAssetUtils::ComputeViewCovarianceMatrix

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 284 · prototype

```
FMatrix FPhysicsAssetUtils::ComputeViewCovarianceMatrix(TArrayView<const UE::Math::TVector<RealType>,int> PointView)
```

[Разбор связанной реализации](symbols-0961.md#sym-960499)

Комментарий исходника

```
Compute a covariance matrix describing the distribution of points in the provided set

@param PointView An array view of a vector type to calculate the covariance matrix for
@return Calculated covariance matrix
```

<a id="sym-960577"></a>

## FPhysicsAssetUtils::ComputeCovarianceMatrix

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 285 · prototype

```
FMatrix FPhysicsAssetUtils::ComputeCovarianceMatrix(const TArray<FVector3f> & Verts)
```

[Разбор связанной реализации](symbols-0961.md#sym-960500)

<a id="sym-960578"></a>

## FPhysicsAssetUtils::ComputeEigenVector

Source/Developer/PhysicsUtilities/Public/PhysicsAssetUtils.h, строка 296 · prototype

```
FVector FPhysicsAssetUtils::ComputeEigenVector(const FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-0961.md#sym-960501)

Комментарий исходника

```
Compute the dominant eigenvector of a provided matrix

@param InMatrix Matrix input
@return Domininant eigenvector of InMatrix
```

<a id="sym-960579"></a>

## MakeProfileVisualizerWindow

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 27 · function

```
TSharedRef<SDockTab> MakeProfileVisualizerWindow(TSharedPtr<FVisualizerEvent> ProfileData,const FText & WindowTitle,const FText & ProfilerType,const FText & HeaderMessageText=FText::GetEmpty (),const FLinearColor & HeaderMessageTextColor=FLinearColor::White,const bool InsertTab=true)
```

AST · строки 27–50

```
29 Объявляет — TSharedRef<SDockTab> ProfileVisualizer = SNew(SDockTab) .Label(WindowTitle) .TabRole(ETabRole::NomadTab) [ SNew(SProfileVisualizer) .ProfileData(ProfileData) .ProfilerType(ProfilerType) .HeaderMessageText(HeaderMessageText) .HeaderMessageTextColor(HeaderMessageTextColor) ];
40 Если (InsertTab)
42   Вызывает FGlobalTabmanager::Get()->InsertNewDocumentTab ( ProfileVisualizerTabId, FTabManager::ESearchPreference::RequireClosedTab, ProfileVisualizer )
49 Возвращает ProfileVisualizer
```

<a id="sym-960580"></a>

## FDelayedVisualizerSpawner::FPendingWindow::FPendingWindow

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 63 · function

```
FDelayedVisualizerSpawner::FPendingWindow::FPendingWindow(TSharedPtr<FVisualizerEvent> InData,const FText & InTitle,const FText & InType)
```

AST · строки 63–67

```
64 Инициализирует — : Title( InTitle ) , Type( InType ) , ProfileData( InData )
67 Пустое тело функции.
```

<a id="sym-960581"></a>

## FDelayedVisualizerSpawner::FDelayedVisualizerSpawner

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 70 · function

```
FDelayedVisualizerSpawner::FDelayedVisualizerSpawner()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-960582"></a>

## FDelayedVisualizerSpawner::~FDelayedVisualizerSpawner

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 74 · function

```
FDelayedVisualizerSpawner::~FDelayedVisualizerSpawner()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-960583"></a>

## FDelayedVisualizerSpawner::AddPendingData

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 78 · function

```
void FDelayedVisualizerSpawner::AddPendingData(TSharedPtr<FVisualizerEvent> InProfileData,const FText & InTitle,const FText & InType)
```

AST · строки 78–83

```
80 Объявляет — UE::TScopeLock ScopeLock(DataLock);
82 Вызывает VisualizerDataToSpawn.Add( MakeShareable( new FPendingWindow( InProfileData, InTitle, InType ) ) )
```

<a id="sym-960584"></a>

## FDelayedVisualizerSpawner::Tick

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 87 · function

```
void FDelayedVisualizerSpawner::Tick(float DeltaTime)
```

AST · строки 87–98

```
89 Объявляет — UE::TScopeLock ScopeLock(DataLock);
91 Цикл — for ( int32 Index = 0; Index < VisualizerDataToSpawn.Num(); Index++ )
93   Объявляет — TSharedPtr<FPendingWindow> Window = VisualizerDataToSpawn[ Index ];
94   Вызывает MakeProfileVisualizerWindow( Window->ProfileData, Window->Title, Window->Type )
97 Вызывает VisualizerDataToSpawn.Empty()
```

<a id="sym-960585"></a>

## FDelayedVisualizerSpawner::GetTickableTickType

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 101 · function

```
ETickableTickType FDelayedVisualizerSpawner::GetTickableTickType() const
```

AST · строки 101–104

```
103 Возвращает ETickableTickType::Always
```

<a id="sym-960586"></a>

## FDelayedVisualizerSpawner::IsTickableWhenPaused

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 107 · function

```
bool FDelayedVisualizerSpawner::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–110

```
109 Возвращает true
```

<a id="sym-960587"></a>

## FDelayedVisualizerSpawner::GetStatId

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 112 · function

```
TStatId FDelayedVisualizerSpawner::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDelayedVisualizerSpawner, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDelayedVisualizerSpawner, STATGROUP_Tickables)
```

<a id="sym-960588"></a>

## InitProfileVisualizer

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 127 · function

```
void InitProfileVisualizer()
```

AST · строки 127–134

```
129 Вызывает FProfileVisualizerStyle::Initialize()
130 Если ( GDelayedVisualizerSpawner.IsValid() == false )
132   Записывает в GDelayedVisualizerSpawner значение MakeShareable( new FDelayedVisualizerSpawner() )
```

<a id="sym-960589"></a>

## ShutdownProfileVisualizer

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 136 · function

```
void ShutdownProfileVisualizer()
```

AST · строки 136–140

```
138 Вызывает FProfileVisualizerStyle::Shutdown()
139 Вызывает GDelayedVisualizerSpawner.Reset()
```

<a id="sym-960590"></a>

## DisplayProfileVisualizer

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 144 · function

```
void DisplayProfileVisualizer(TSharedPtr<FVisualizerEvent> InProfileData,const TCHAR * InProfilerType,const FText & HeaderMessageText=FText::GetEmpty (),const FLinearColor & HeaderMessageTextColor=FLinearColor::White)
```

AST · строки 144–156

```
146 Вызывает check( IsInGameThread() )
148 Объявляет — FFormatNamedArguments Args;
149 Вызывает Args.Add( TEXT("ProfilerType"), FText::FromString( InProfilerType ) )
151 Объявляет — const FText WindowTitle = FText::Format( NSLOCTEXT("ProfileVisualizer", "WindowTitle", "{ProfilerType} Visualizer"), Args );
152 Объявляет — const FText ProfilerType = FText::Format( NSLOCTEXT("ProfileVisualizer", "ProfilerType", "{ProfilerType} Profile"), Args );
154 Вызывает MakeProfileVisualizerWindow( InProfileData, WindowTitle, ProfilerType, HeaderMessageText, HeaderMessageTextColor )
```

<a id="sym-960591"></a>

## FProfileVisualizerModule::StartupModule

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 164 · function

```
void FProfileVisualizerModule::StartupModule()
```

AST · строки 164–176

```
166 Вызывает ::InitProfileVisualizer()
168 Ветка препроцессора — #if WITH_EDITOR
169   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ProfileVisualizerTabId, FOnSpawnTab::CreateRaw(this, &FProfileVisualizerModule::SpawnProfileVisualizerTab)) .SetDisplayName(NSLOCTEXT("ProfileVisualizerModule", "TabTitle", "Profile Data Visualizer")) .SetTooltipText(NSLOCTEXT("ProfileVisualizerModule", "TooltipText", "Open the Profile Data Visualizer tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory()) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Profiler.Tab"))
```

<a id="sym-960592"></a>

## FProfileVisualizerModule::ShutdownModule

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 177 · function

```
void FProfileVisualizerModule::ShutdownModule()
```

AST · строки 177–183

```
179 Ветка препроцессора — #if WITH_EDITOR
180   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ProfileVisualizerTabId)
182 Вызывает ::ShutdownProfileVisualizer()
```

<a id="sym-960593"></a>

## FProfileVisualizerModule::DisplayProfileVisualizer

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 184 · function

```
void FProfileVisualizerModule::DisplayProfileVisualizer(TSharedPtr<FVisualizerEvent> InProfileData,const TCHAR * InProfilerType,const FText & HeaderMessageText,const FLinearColor & HeaderMessageTextColor)
```

AST · строки 184–189

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Вызывает ::DisplayProfileVisualizer( InProfileData, InProfilerType, HeaderMessageText, HeaderMessageTextColor )
```

<a id="sym-960594"></a>

## FProfileVisualizerModule::SpawnProfileVisualizerTab

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 191 · function

```
TSharedRef<SDockTab> FProfileVisualizerModule::SpawnProfileVisualizerTab(const FSpawnTabArgs & Args)
```

AST · строки 191–196

```
193 Объявляет — TSharedPtr< FVisualizerEvent > InProfileData(new FVisualizerEvent(0., 0., 0., 0, "Dummy"));
195 Возвращает MakeProfileVisualizerWindow(InProfileData, FText::GetEmpty(), FText::GetEmpty(), FText::GetEmpty(), FLinearColor::White, false)
```

<a id="sym-960595"></a>

## IMPLEMENT_MODULE

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerModule.cpp, строка 199 · prototype

```
IMPLEMENT_MODULE(FProfileVisualizerModule,ProfileVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-960596"></a>

## FProfileVisualizerStyle::FStyle::FStyle

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.cpp, строка 9 · function

```
FProfileVisualizerStyle::FStyle::FStyle()
```

Границы Ctags · строки 9–13

```
11 Пустое тело функции.
```

<a id="sym-960597"></a>

## FProfileVisualizerStyle::FStyle::Initialize

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.cpp, строка 15 · function

```
void FProfileVisualizerStyle::FStyle::Initialize()
```

Границы Ctags · строки 15–37

```
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Вызывает StyleInstance->SetContentRoot( FPaths::EngineContentDir() / TEXT("Editor/Slate") )
19   Вызывает StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
21   Вызывает StyleInstance->Set( "StatsHeader", new BOX_BRUSH( "Common/TableViewHeader", 4.f/32.f ) )
22   Вызывает StyleInstance->Set( "ProfileVisualizer.ContentAreaBrush", new BOX_BRUSH( "/Docking/TabContentArea", FMargin(4/16.0f) ) )
23   Вызывает StyleInstance->Set( "ProfileVisualizer.Background", new BOX_BRUSH( "Common/ProgressBar_Background", FMargin(5.f/12.f) ) )
24   Вызывает StyleInstance->Set( "ProfileVisualizer.Normal", new CORE_BOX_BRUSH( "Common/ProfileVisualizer_Normal", FMargin(5.f/12.f) ) )
25   Вызывает StyleInstance->Set( "ProfileVisualizer.Selected", new CORE_BOX_BRUSH( "Common/ProfileVisualizer_Selected", FMargin(5.f/12.f) ) )
26   Вызывает StyleInstance->Set( "ProfileVisualizer.Mono", new CORE_BOX_BRUSH( "Common/ProfileVisualizer_Mono", FMargin(5.f/12.f) ) )
27   Вызывает StyleInstance->Set( "ProfileVisualizer.BorderPadding", FVector2D(1,0) )
28   Вызывает StyleInstance->Set( "ProfileVisualizer.SortUp", new IMAGE_BRUSH( "Common/SortUpArrow", FVector2D(8,4) ) )
29   Вызывает StyleInstance->Set( "ProfileVisualizer.SortDown", new IMAGE_BRUSH( "Common/SortDownArrow", FVector2D(8,4) ) )
30   Вызывает StyleInstance->Set( "ProfileVisualizer.Home", new IMAGE_BRUSH( "Icons/Home16x16", FVector2D(16,16) ) )
31   Вызывает StyleInstance->Set( "ProfileVisualizer.ToParent", new IMAGE_BRUSH( "Icons/ToParent", FVector2D(16,16) ) )
32   Вызывает StyleInstance->Set( "ProfileVisualizer.ProgressBar.BorderPadding", FVector2D(1,0) )
33   Вызывает StyleInstance->Set( "ProfileVisualizer.MenuDropdown", new IMAGE_BRUSH( "Common/ComboArrow", FVector2D(8,8) ) )
35   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance.Get())
```

<a id="sym-960598"></a>

## FProfileVisualizerStyle::Initialize

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.cpp, строка 40 · function

```
void FProfileVisualizerStyle::Initialize()
```

AST · строки 40–44

```
42 Записывает в StyleInstance значение MakeShareable( new FProfileVisualizerStyle::FStyle )
43 Вызывает StyleInstance->Initialize()
```

<a id="sym-960599"></a>

## FProfileVisualizerStyle::Shutdown

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.cpp, строка 46 · function

```
void FProfileVisualizerStyle::Shutdown()
```

AST · строки 46–54

```
48 Если (StyleInstance.IsValid())
50   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance.Get())
51   Вызывает ensure(StyleInstance.IsUnique())
52   Вызывает StyleInstance.Reset()
```

<a id="sym-960600"></a>

## FProfileVisualizerStyle::Get

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.cpp, строка 56 · function

```
TSharedPtr<ISlateStyle> FProfileVisualizerStyle::Get()
```

AST · строки 56–59

```
58 Возвращает StyleInstance
```

<a id="sym-960601"></a>

## FProfileVisualizerStyle::FStyle::FStyle

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.h, строка 20 · prototype

```
FProfileVisualizerStyle::FStyle::FStyle()
```

[Разбор связанной реализации](symbols-0961.md#sym-960596)

<a id="sym-960602"></a>

## FProfileVisualizerStyle::FStyle::Initialize

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.h, строка 22 · prototype

```
void FProfileVisualizerStyle::FStyle::Initialize()
```

[Разбор связанной реализации](symbols-0961.md#sym-960597)

<a id="sym-960603"></a>

## FProfileVisualizerStyle::Initialize

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.h, строка 25 · prototype

```
void FProfileVisualizerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0961.md#sym-960598)

<a id="sym-960604"></a>

## FProfileVisualizerStyle::Shutdown

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.h, строка 27 · prototype

```
void FProfileVisualizerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0961.md#sym-960599)

<a id="sym-960605"></a>

## FProfileVisualizerStyle::Get

Source/Developer/ProfileVisualizer/Private/ProfileVisualizerStyle.h, строка 29 · prototype

```
TSharedPtr<class ISlateStyle> FProfileVisualizerStyle::Get()
```

[Разбор связанной реализации](symbols-0961.md#sym-960600)

<a id="sym-960606"></a>

## SBarVisualizer::Construct

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBarVisualizer::Construct(const FArguments & InArgs)
```

AST · строки 20–173

```
22 Записывает в ZoomSliderValue значение 0.0f
23 Записывает в ScrollbarOffset значение 0.0f
24 Записывает в ProfileData значение InArgs._ProfileData.Get()
25 Записывает в OnBarGraphSelectionChangedDelegate значение InArgs._OnBarGraphSelectionChanged
26 Записывает в OnBarGraphExpansionChangedDelegate значение InArgs._OnBarGraphExpansionChanged
27 Записывает в OnBarEventSelectionChangedDelegate значение InArgs._OnBarEventSelectionChanged
28 Записывает в OnBarGraphContextMenuDelegate значение InArgs._OnBarGraphContextMenu
29 Записывает в bSuppressBarGraphSelectionChangedDelegate значение false
31 Записывает в ViewMode значение EVisualizerViewMode::Hierarchical
32 Записывает в SelectedBarGraph значение ProfileData
33 Вызывает CreateDataView()
36 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
37 Объявляет — FMenuBuilder ViewMenuBuilder( bInShouldCloseWindowAfterMenuSelection, NULL );
39 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SBarVisualizer::SetViewMode, EVisualizerViewMode::Hierarchical ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SBarVisualizer::CheckViewMode, EVisualizerViewMode::Hierarchical ) );
43 Вызывает ViewMenuBuilder.AddMenuEntry( NSLOCTEXT("SBarVisualizer", "Hierarchical", "Hierarchical"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
47 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SBarVisualizer::SetViewMode, EVisualizerViewMode::Flat ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SBarVisualizer::CheckViewMode, EVisualizerViewMode::Flat ) );
51 Вызывает ViewMenuBuilder.AddMenuEntry( NSLOCTEXT("SBarVisualizer", "Flat", "Flat"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
54 Объявляет — const FSlateBrush* HomeButtonBrush = FProfileVisualizerStyle::Get()->GetBrush( "ProfileVisualizer.Home" );
55 Объявляет — const FSlateBrush* ToParentButtonBrush = FProfileVisualizerStyle::Get()->GetBrush( "ProfileVisualizer.ToParent" );
57 Операция — this->ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot().AutoHeight() .Padding( 2 ) .VAlign( VAlign_Fill ) [ SNew( SBorder ) .BorderImage( FProfileVisualizerStyle::Get()->GetBrush("StatsHeader") ) .ForegroundColor( FProfileVisualizerStyle::Get()->GetSlateColor("DefaultForeground") ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth() .Padding( 2 ) .HAlign( HAlign_Left ) [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ForegroundColor( FSlateColor::UseForeground() ) .ContentPadding(FMargin(0)) .Visibility( this, &SBarVisualizer::GetToParentButtonVisibility ) .OnClicked( this, &SBarVisualizer::OnToParentClicked ) [ SNew(SImage) .Image( ToParentButtonBrush ) ] ] +SHorizontalBox::Slot().AutoWidth().Padding( 2 ).HAlign( HAlign_Left ) [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor( FSlateColor::UseForeground() ) .ContentPadding(FMargin(0)) .Visibility( this, &SBarVisualizer::GetHomeButtonVisibility ) .OnClicked( this, &SBarVisualizer::OnHomeClicked ) [ SNew(SImage) .Image( HomeButtonBrush ) ] ] +SHorizontalBox::Slot() .Padding( 2 ) .FillWidth( 20 ) .HAlign( HAlign_Fill ) [ SNew( STextBlock ) .Text( this, &SBarVisualizer::GetSelectedCategoryName ) ] +SHorizontalBox::Slot().AutoWidth() .HAlign( HAlign_Right ) .Padding( FMargin(1.0f, 2.0f, 1.0f, 2.0f) ) [ SNew( SComboButton ) //.ToolTipText(NSLOCTEXT("PropertyEditor", "ResetToDefaultToolTip", "Reset to Default").ToString()) .HasDownArrow( false ) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ContentPadding(0) .ButtonContent() [ SNew(SImage) .Image( FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.MenuDropdown") ) ] .MenuContent() [ ViewMenuBuilder.MakeWidget() ] ] ] ] +SVerticalBox::Slot() .Padding( 2 ) .FillHeight( 1 ) .VAlign( VAlign_Fill ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( 2 ) .FillWidth( 1 ) .HAlign( HAlign_Fill ) [ // List of thread graphs SAssignNew( BarGraphsList, SListView< TSharedPtr< FVisualizerEvent > > ) // Tell the list view where to get its source data .ListItemsSource( &ProfileDataView ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateRow( this, &SBarVisualizer::OnGenerateWidgetForList ) // Single selection mode .SelectionMode( ESelectionMode::Single ) // Selection changed callback .OnSelectionChanged( this, &SBarVisualizer::OnBarGraphSelectionChanged ) ] ] +SVerticalBox::Slot().AutoHeight() .Padding( 2 ) .VAlign( VAlign_Fill ) [ SAssignNew( Timeline, STimeline ) .MinValue(0.0f) .MaxValue(SelectedBarGraph->DurationMs) ] +SVerticalBox::Slot().AutoHeight() .Padding( 2 ) .VAlign( VAlign_Fill ) [ SAssignNew( ScrollBar, SScrollBar ) .Orientation( Orient_Horizontal ) .OnUserScrolled( this, &SBarVisualizer::ScrollBar_OnUserScrolled ) ] +SVerticalBox::Slot().AutoHeight() .Padding( 2 ) .VAlign( VAlign_Fill ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 2 ) .FillWidth( 1 ) .HAlign( HAlign_Fill ) [ SAssignNew( ZoomLabel, STextBlock ) .Text( this, &SBarVisualizer::GetZoomLabel ) ] +SHorizontalBox::Slot() .Padding( 2 ) .FillWidth( 5 ) .HAlign( HAlign_Fill ) [ SNew( SSlider ) .Value( this, &SBarVisualizer::GetZoomValue ) .OnValueChanged( this, &SBarVisualizer::OnSetZoomValue ) ] ] ]
172 Вызывает ScrollBar->SetState(0.0f, 1.0f)
```

<a id="sym-960607"></a>

## SBarVisualizer::ScrollBar_OnUserScrolled

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 176 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SBarVisualizer::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

AST · строки 176–196

```
178 Если ( ZoomSliderValue > 0.0f )
180   Объявляет — const float MaxOffset = GetMaxScrollOffsetFraction();
181   Объявляет — const float MaxGraphOffset = GetMaxGraphOffset();
182   Записывает в InScrollOffsetFraction значение FMath::Clamp( InScrollOffsetFraction, 0.0f, MaxOffset )
183   Объявляет — float GraphOffset = -( InScrollOffsetFraction / MaxOffset ) * MaxGraphOffset;
185   Вызывает ScrollBar->SetState( InScrollOffsetFraction, 1.0f / GetZoom() )
187   Цикл — for( int32 Index = 0; Index < Graphs.Num(); Index++ )
189     Вызывает Graphs[ Index ]->SetOffset( GraphOffset )
192   Вызывает Timeline->SetOffset( GraphOffset )
194   Записывает в ScrollbarOffset значение GraphOffset
```

<a id="sym-960608"></a>

## SBarVisualizer::GetZoomLabel

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 198 · function

```
FText SBarVisualizer::GetZoomLabel() const
```

AST · строки 198–204

```
200 Объявляет — static const FNumberFormattingOptions ZoomFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
203 Возвращает FText::Format( NSLOCTEXT("ProfileVisualizer", "ZoomLabelFmt", "Zoom: {0}x"), FText::AsNumber(GetZoom(), &ZoomFormatOptions) )
```

<a id="sym-960609"></a>

## SBarVisualizer::GetZoomValue

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 206 · function

```
float SBarVisualizer::GetZoomValue() const
```

AST · строки 206–209

```
208 Возвращает ZoomSliderValue
```

<a id="sym-960610"></a>

## SBarVisualizer::OnSetZoomValue

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 211 · function

```
void SBarVisualizer::OnSetZoomValue(float NewValue)
```

AST · строки 211–250

```
213 Объявляет — const float PrevZoom = GetZoom();
214 Объявляет — const float PrevVisibleRange = 1.0f / PrevZoom;
216 Записывает в ZoomSliderValue значение NewValue
217 Объявляет — const float Zoom = GetZoom();
219 Объявляет — float GraphOffset = 0.0f;
220 Объявляет — float ScrollOffsetFraction = 0.0f;
222 Если ( Graphs.Num() )
224   Объявляет — const float MaxOffset = GetMaxScrollOffsetFraction();
225   Объявляет — const float MaxGraphOffset = GetMaxGraphOffset();
226   Объявляет — const float PrevGraphOffset = -Graphs[ 0 ]->GetOffset();
227   Записывает в GraphOffset значение FMath::Clamp( -Graphs[ 0 ]->GetOffset(), 0.0f, MaxGraphOffset )
229   Объявляет — const float VisibleRange = 1.0f / GetZoom();
230   Объявляет — const float PrevGraphCenterValue = PrevGraphOffset / PrevZoom + PrevVisibleRange * 0.5f;
231   Объявляет — const float NewGraphCenterValue = GraphOffset / Zoom + VisibleRange * 0.5f;
232   Обновляет GraphOffset операцией += с ( PrevGraphCenterValue - NewGraphCenterValue ) * Zoom
233   Записывает в GraphOffset значение FMath::Clamp( GraphOffset, 0.0f, MaxGraphOffset )
235   Записывает в ScrollOffsetFraction значение FMath::Clamp( MaxOffset * GraphOffset / MaxGraphOffset, 0.0f, MaxOffset )
238 Вызывает ScrollBar->SetState( ScrollOffsetFraction, 1.0f / Zoom )
240 Цикл — for( int32 Index = 0; Index < Graphs.Num(); Index++ )
242   Вызывает Graphs[ Index ]->SetZoom( Zoom )
243   Вызывает Graphs[ Index ]->SetOffset( -GraphOffset )
246 Вызывает Timeline->SetZoom( Zoom )
247 Вызывает Timeline->SetOffset( -GraphOffset )
249 Записывает в ScrollbarOffset значение -GraphOffset
```

<a id="sym-960611"></a>

## SBarVisualizer::OnBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 252 · function

```
void SBarVisualizer::OnBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 252–263

```
254 Если ( Selection.IsValid() )
256   Вызывает BarGraphsList->RequestListRefresh()
259 Если ( !bSuppressBarGraphSelectionChangedDelegate )
261   Вызывает OnBarGraphSelectionChangedDelegate.ExecuteIfBound( Selection )
```

<a id="sym-960612"></a>

## SBarVisualizer::ClearBarSelection

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 265 · function

```
void SBarVisualizer::ClearBarSelection(TSharedPtr<FVisualizerEvent> GraphEvents,TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 265–277

```
267 Цикл — for( int32 ChildIndex = 0; ChildIndex < GraphEvents->Children.Num(); ChildIndex++ )
270   Если ( Selection != GraphEvents->Children[ ChildIndex ] )
272     Записывает в GraphEvents->Children[ ChildIndex ]->IsSelected значение false
275   Вызывает ClearBarSelection( GraphEvents->Children[ ChildIndex ], Selection )
```

<a id="sym-960613"></a>

## SBarVisualizer::OnBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 279 · function

```
void SBarVisualizer::OnBarEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type SelectInfo,int32 BarId)
```

AST · строки 279–283

```
281 Вызывает HandleEventSelectionChanged( Selection )
282 Вызывает OnBarEventSelectionChangedDelegate.ExecuteIfBound( BarId, Selection )
```

<a id="sym-960614"></a>

## SBarVisualizer::FindSelectedEventsParent

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 285 · function

```
TSharedPtr<FVisualizerEvent> SBarVisualizer::FindSelectedEventsParent(TArray<TSharedPtr<FVisualizerEvent>> & BarGraphs,TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 285–302

```
287 Цикл — for( int32 Index = 0; Index < BarGraphs.Num(); Index++ )
289   Если ( BarGraphs[ Index ]->Children.Contains( Selection ) )
291     Возвращает BarGraphs[ Index ]
294   Объявляет — TSharedPtr< FVisualizerEvent > SelectionParent = FindSelectedEventsParent( BarGraphs[ Index ]->Children, Selection );
295   Если ( SelectionParent.IsValid() )
297     Возвращает SelectionParent
301 Возвращает TSharedPtr< FVisualizerEvent >()
```

<a id="sym-960615"></a>

## SBarVisualizer::HandleEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 304 · function

```
void SBarVisualizer::HandleEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 304–340

```
307 Объявляет — const int32 BarId = Selection.IsValid() ? Selection->Category : INDEX_NONE;
308 Объявляет — int32 BarIndex = INDEX_NONE;
310 Объявляет — TSharedPtr< FVisualizerEvent > Root = ProfileData;
311 Цикл с условием — while ( Root->ParentEvent.IsValid() )
313   Записывает в Root значение Root->ParentEvent
316 Вызывает ClearBarSelection( Root, Selection )
319 Записывает в bSuppressBarGraphSelectionChangedDelegate значение true
321 Вызывает BarGraphsList->ClearSelection()
323 Если ( Selection.IsValid() )
326   Объявляет — bool BarGraphFound = false;
327   Цикл — for( int32 Index = 0; Index < ProfileDataView.Num() && BarGraphFound == false; Index++ )
329     Объявляет — TSharedPtr< FVisualizerEvent > BarGraph = ProfileDataView[ Index ];
330     Если ( BarGraph->EventName == Selection->EventName )
332       Вызывает BarGraphsList->SetSelection( BarGraph )
333       Вызывает BarGraphsList->RequestScrollIntoView( BarGraph )
334       Записывает в BarGraphFound значение true
339 Записывает в bSuppressBarGraphSelectionChangedDelegate значение false
```

<a id="sym-960616"></a>

## SBarVisualizer::OnGenerateWidgetForList

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 343 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SBarVisualizer::OnGenerateWidgetForList(TSharedPtr<FVisualizerEvent> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 343–413

```
345 Объявляет — TSharedPtr<SGraphBar> RowGraph = SNew( SGraphBar ) .OnSelectionChanged( this, &SBarVisualizer::OnBarEventSelectionChanged, InItem->Category ) .OnGeometryChanged( this, &SBarVisualizer::OnBarGeometryChanged );
349 Объявляет — const double EventsStartTime = InItem->ParentEvent.IsValid() ? InItem->ParentEvent->Start : 0.0;
350 Объявляет — const double EventsEndTime = InItem->ParentEvent.IsValid() ? InItem->ParentEvent->Duration : 1.0;
351 Вызывает RowGraph->SetEvents( InItem->Children, EventsStartTime, EventsEndTime )
352 Вызывает Graphs.Add( RowGraph )
353 Вызывает RowGraph->SetZoom( GetZoom() )
354 Вызывает RowGraph->SetOffset( ScrollbarOffset )
356 Объявляет — TSharedPtr<SWidget> BarTitle;
358 Если ( IsExpandable( InItem ) )
360   Записывает в BarTitle значение SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .ForegroundColor( FSlateColor::UseForeground() ) .ContentPadding(FMargin(0)) .OnClicked( this, &SBarVisualizer::ExpandBar, InItem ) [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("NoBorder") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0) [ SNew(SImage) .Image( FCoreStyle::Get().GetBrush( "TreeArrow_Collapsed" ) ) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ).Text( FText::FromString(InItem->EventName) ) ]
387 Иначе
389   Записывает в BarTitle значение SNew( STextBlock ).Text( FText::FromString(InItem->EventName) )
392 Возвращает SNew( STableRow< TSharedPtr< FVisualizerEvent > >, OwnerTable ) [ SNew( SBorder ) .Padding(0) .BorderImage( FCoreStyle::Get().GetBrush("NoBorder") ) // Handle right-click event for context menu .OnMouseButtonDown( this, &SBarVisualizer::OnBarRightClicked, InItem ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ BarTitle.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ RowGraph.ToSharedRef() ] ] ]
```

<a id="sym-960617"></a>

## SBarVisualizer::IsExpandable

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 417 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SBarVisualizer::IsExpandable(TSharedPtr<FVisualizerEvent> InEvent)
```

AST · строки 417–427

```
419 Цикл — for( int32 ChildIndex = 0; ChildIndex < InEvent->Children.Num(); ChildIndex++ )
421   Если ( InEvent->Children[ ChildIndex ]->Children.Num() > 0 )
423     Возвращает true
426 Возвращает false
```

<a id="sym-960618"></a>

## SBarVisualizer::OnGetChildrenForList

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 429 · function

```
void SBarVisualizer::OnGetChildrenForList(TSharedPtr<FVisualizerEvent> InItem,TArray<TSharedPtr<FVisualizerEvent>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 429–432

```
431 Записывает в OutChildren значение InItem->Children
```

<a id="sym-960619"></a>

## SBarVisualizer::OnBarRightClicked

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 434 · function

```
FReply SBarVisualizer::OnBarRightClicked(const FGeometry & BarGeometry,const FPointerEvent & MouseEvent,TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 434–447

```
436 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
438   Если (OnBarGraphContextMenuDelegate.IsBound())
442     Возвращает FReply::Handled()
446 Возвращает FReply::Unhandled()
```

<a id="sym-960620"></a>

## SBarVisualizer::CreateFlattenedData

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 449 · function

```
void SBarVisualizer::CreateFlattenedData(TSharedPtr<FVisualizerEvent> InData,TArray<TSharedPtr<FVisualizerEvent>> & FlattenedData)
```

AST · строки 449–494

```
451 Цикл — for( int32 EventIndex = 0; EventIndex < InData->Children.Num(); EventIndex++ )
453   Объявляет — TSharedPtr< FVisualizerEvent > Event = InData->Children[ EventIndex ];
454   Объявляет — TSharedPtr< FVisualizerEvent > FlattendedDataSet;
456   Если ( Event->Category >= FlattenedData.Num() || FlattenedData[ Event->Category ].IsValid() == false )
459     Цикл — for( int32 CategoryIndex = FlattenedData.Num(); CategoryIndex <= Event->Category; CategoryIndex++ )
461       Вызывает FlattenedData.Add( TSharedPtr< FVisualizerEvent >() )
465     Записывает в FlattendedDataSet значение MakeShareable< FVisualizerEvent >( new FVisualizerEvent( 0.0, 1.0, 0.0, Event->Category, Event->EventName ) )
466     Записывает в FlattendedDataSet->Category значение Event->Category
467     Записывает в FlattenedData[ Event->Category ] значение FlattendedDataSet
470     Цикл — for( TSharedPtr< FVisualizerEvent > CategoryData = Event->ParentEvent; CategoryData.IsValid() && FlattendedDataSet->EventName.IsEmpty(); CategoryData = CategoryData->ParentEvent )
472       Если ( CategoryData->ParentEvent.IsValid() == false || CategoryData->ParentEvent->Category != Event->Category )
474         Записывает в FlattendedDataSet->EventName значение CategoryData->EventName
478   Иначе
480     Записывает в FlattendedDataSet значение FlattenedData[ Event->Category ]
484   Если ( InData->Children[ EventIndex ]->Children.Num() == 0 )
486     Вызывает FlattendedDataSet->Children.Add( InData->Children[ EventIndex ] )
490 Цикл — for( int32 ChildIndex = 0; ChildIndex < InData->Children.Num(); ChildIndex++ )
492   Вызывает CreateFlattenedData( InData->Children[ ChildIndex ], FlattenedData )
```

<a id="sym-960621"></a>

## SBarVisualizer::CreateDataView

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 496 · function

```
void SBarVisualizer::CreateDataView()
```

AST · строки 496–548

```
499 Вызывает Graphs.Empty()
501 Если ( ViewMode == EVisualizerViewMode::Flat )
503   Вызывает ProfileDataView.Empty()
504   Объявляет — TArray< TSharedPtr< FVisualizerEvent > > FlattenedBarGraphData;
507   Вызывает CreateFlattenedData( ProfileData, FlattenedBarGraphData )
509   Вызывает ProfileDataView.Append( FlattenedBarGraphData )
511 Иначе
514   Если ( SelectedBarGraph.IsValid() == false )
516     Вызывает ProfileDataView.Empty( 1 )
517     Вызывает ProfileDataView.Add( ProfileData )
519   Иначе
521     Вызывает ProfileDataView.Empty( SelectedBarGraph->Children.Num() )
524     Объявляет — TArray< TSharedPtr< FVisualizerEvent > > LeafEvents;
525     Цикл — for( int32 EventIndex = 0; EventIndex < SelectedBarGraph->Children.Num(); EventIndex++ )
527       Объявляет — TSharedPtr< FVisualizerEvent > Event = SelectedBarGraph->Children[ EventIndex ];
528       Если ( Event->Children.Num() == 0 )
530         Вызывает LeafEvents.Add( Event )
532       Иначе
534         Вызывает ProfileDataView.Add( Event )
538     Если ( LeafEvents.Num() > 0 )
540       Объявляет — TSharedPtr< FVisualizerEvent > LeafEventsBarGraph( new FVisualizerEvent( SelectedBarGraph->Start, SelectedBarGraph->Duration, SelectedBarGraph->DurationMs, SelectedBarGraph->Category, SelectedBarGraph->EventName + TEXT(" Leaf Events") ) );
541       Записывает в LeafEventsBarGraph->ParentEvent значение SelectedBarGraph
542       Записывает в LeafEventsBarGraph->Children значение LeafEvents
544       Вызывает ProfileDataView.Add( LeafEventsBarGraph )
```

<a id="sym-960622"></a>

## SBarVisualizer::SetViewMode

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 550 · function

```
void SBarVisualizer::SetViewMode(EVisualizerViewMode::Type InMode)
```

AST · строки 550–560

```
552 Записывает в ViewMode значение InMode
554 Записывает в SelectedBarGraph значение ProfileData
555 Вызывает CreateDataView()
557 Вызывает BarGraphsList->RequestListRefresh()
559 Вызывает OnBarGraphExpansionChangedDelegate.ExecuteIfBound( SelectedBarGraph )
```

<a id="sym-960623"></a>

## SBarVisualizer::OnToParentClicked

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 562 · function

```
FReply SBarVisualizer::OnToParentClicked()
```

AST · строки 562–576

```
564 Если ( SelectedBarGraph.IsValid() && SelectedBarGraph->ParentEvent.IsValid() )
566   Записывает в SelectedBarGraph значение SelectedBarGraph->ParentEvent
567   Вызывает CreateDataView()
569   Вызывает BarGraphsList->RequestListRefresh()
571   Вызывает OnBarGraphExpansionChangedDelegate.ExecuteIfBound( SelectedBarGraph )
573   Вызывает AdjustTimeline( SelectedBarGraph )
575 Возвращает FReply::Handled()
```

<a id="sym-960624"></a>

## SBarVisualizer::OnHomeClicked

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 578 · function

```
FReply SBarVisualizer::OnHomeClicked()
```

AST · строки 578–587

```
580 Записывает в SelectedBarGraph значение ProfileData
581 Вызывает CreateDataView()
582 Вызывает BarGraphsList->RequestListRefresh()
584 Вызывает OnBarGraphExpansionChangedDelegate.ExecuteIfBound( SelectedBarGraph )
585 Вызывает AdjustTimeline( SelectedBarGraph )
586 Возвращает FReply::Handled()
```

<a id="sym-960625"></a>

## SBarVisualizer::OnBarGeometryChanged

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 589 · function

```
void SBarVisualizer::OnBarGeometryChanged(FGeometry Geometry)
```

Передаёт управление Timeline->SetDrawingGeometry с аргументами  Geometry . Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает Timeline->SetDrawingGeometry( Geometry )
```

<a id="sym-960626"></a>

## SBarVisualizer::GetSelectedCategoryName

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 594 · function

```
FText SBarVisualizer::GetSelectedCategoryName() const
```

AST · строки 594–610

```
596 Если ( SelectedBarGraph.IsValid() )
598   Объявляет — FString EventName( SelectedBarGraph->EventName );
600   Цикл — for( TSharedPtr< FVisualizerEvent > BarGraph = SelectedBarGraph->ParentEvent; BarGraph.IsValid(); BarGraph = BarGraph->ParentEvent )
602     Записывает в EventName значение BarGraph->EventName + TEXT("\\") + EventName
604   Возвращает FText::FromString(EventName)
606 Иначе
608   Возвращает NSLOCTEXT("SBarVisualizer", "Frame", "Frame")
```

<a id="sym-960627"></a>

## SBarVisualizer::GetHomeButtonVisibility

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 612 · function

```
EVisibility SBarVisualizer::GetHomeButtonVisibility() const
```

AST · строки 612–622

```
614 Если ( SelectedBarGraph.IsValid() && SelectedBarGraph->ParentEvent.IsValid() && SelectedBarGraph->ParentEvent->ParentEvent.IsValid() )
616   Возвращает EVisibility::Visible
618 Иначе
620   Возвращает EVisibility::Collapsed
```

<a id="sym-960628"></a>

## SBarVisualizer::GetToParentButtonVisibility

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 624 · function

```
EVisibility SBarVisualizer::GetToParentButtonVisibility() const
```

AST · строки 624–634

```
626 Если ( SelectedBarGraph.IsValid() && SelectedBarGraph->ParentEvent.IsValid() )
628   Возвращает EVisibility::Visible
630 Иначе
632   Возвращает EVisibility::Collapsed
```

<a id="sym-960629"></a>

## SBarVisualizer::ExpandBar

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 636 · function

```
FReply SBarVisualizer::ExpandBar(TSharedPtr<FVisualizerEvent> BarGraphEvents)
```

AST · строки 636–650

```
638 Если ( BarGraphEvents.IsValid() && BarGraphEvents->Children.Num() > 0 )
640   Записывает в SelectedBarGraph значение BarGraphEvents
641   Вызывает CreateDataView()
642   Вызывает BarGraphsList->RequestListRefresh()
644   Вызывает OnBarGraphExpansionChangedDelegate.ExecuteIfBound( SelectedBarGraph )
647   Вызывает AdjustTimeline( BarGraphEvents )
649 Возвращает FReply::Handled()
```

<a id="sym-960630"></a>

## SBarVisualizer::AdjustTimeline

Source/Developer/ProfileVisualizer/Private/SBarVisualizer.cpp, строка 652 · function

```
void SBarVisualizer::AdjustTimeline(TSharedPtr<FVisualizerEvent> InEvent)
```

AST · строки 652–659

```
654 Вызывает check( InEvent.IsValid() )
656 Объявляет — const double TotalTimeMs = InEvent->DurationMs / InEvent->Duration;
657 Объявляет — const double StartMs = InEvent->Start * TotalTimeMs;
658 Вызывает Timeline->SetMinMaxValues( StartMs, StartMs + InEvent->DurationMs )
```

<a id="sym-960631"></a>

## SEventItem::Construct

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 15 · function

```
void SEventItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 15–21

```
17 Записывает в EventName значение InArgs._EventName
18 Записывает в EventDuration значение InArgs._EventDuration
20 Вызывает SMultiColumnTableRow< TSharedPtr< FVisualizerEvent > >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-960632"></a>

## SEventItem::GenerateWidgetForColumn

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 24 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SEventItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 24–53

```
26 Если ( ColumnName == SEventsTree::NAME_NameColumn )
28   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Text( FText::FromString(EventName) ) ]
42 Иначе
42   Если ( ColumnName == SEventsTree::NAME_DurationColumn )
44     Возвращает SNew( STextBlock ) .Text( this, &SEventItem::GetDurationText )
47   Иначе
49     Возвращает SNew( STextBlock ) . Text(FText::Format( LOCTEXT("UnsupportedColumnFmt", "Unsupported Column: {0}"), FText::FromName(ColumnName) ) )
```

<a id="sym-960633"></a>

## SEventsTree::Construct

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 59 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SEventsTree::Construct(const FArguments & InArgs)
```

AST · строки 59–182

```
61 Записывает в DurationUnits значение EVisualizerTimeUnits::Milliseconds
62 Записывает в ViewMode значение EVisualizerViewMode::Hierarchical
63 Записывает в bSuppressSelectionChangedEvent значение false
65 Записывает в OnEventSelectionChangedDelegate значение InArgs._OnEventSelectionChanged
66 Записывает в ProfileData значение InArgs._ProfileData.Get()
69 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
70 Объявляет — FMenuBuilder MenuBuilder( bInShouldCloseWindowAfterMenuSelection, NULL );
72 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetDurationUnits, EVisualizerTimeUnits::Microseconds ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckDurationUnits, EVisualizerTimeUnits::Microseconds ) );
76 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Microseconds", "Microseconds"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
80 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetDurationUnits, EVisualizerTimeUnits::Milliseconds ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckDurationUnits, EVisualizerTimeUnits::Milliseconds ) );
84 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Milliseconds", "Milliseconds"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
88 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetDurationUnits, EVisualizerTimeUnits::Seconds ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckDurationUnits, EVisualizerTimeUnits::Seconds ) );
92 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Seconds", "Seconds"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
96 Объявляет — FMenuBuilder NameMenuBuilder( bInShouldCloseWindowAfterMenuSelection, NULL );
98 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetViewMode, EVisualizerViewMode::Hierarchical ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckViewMode, EVisualizerViewMode::Hierarchical ) );
102 Вызывает NameMenuBuilder.AddMenuEntry( LOCTEXT("Hierarchical", "Hierarchical"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
106 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetViewMode, EVisualizerViewMode::Flat ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckViewMode, EVisualizerViewMode::Flat ) );
110 Вызывает NameMenuBuilder.AddMenuEntry( LOCTEXT("Flat", "Flat"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
114 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetViewMode, EVisualizerViewMode::Coalesced ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckViewMode, EVisualizerViewMode::Coalesced ) );
118 Вызывает NameMenuBuilder.AddMenuEntry( LOCTEXT("Coalesced", "Coalesced"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
122 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SEventsTree::SetViewMode, EVisualizerViewMode::FlatCoalesced ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEventsTree::CheckViewMode, EVisualizerViewMode::FlatCoalesced ) );
126 Вызывает NameMenuBuilder.AddMenuEntry( LOCTEXT("FlatCoalesced", "Flat Coalesced"), FText(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check )
129 Операция — this->ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot().AutoHeight().Padding( 1.0f, 0.0f, 1.0f, 2.0f ) [ SNew( SSearchBox ) .ToolTipText( NSLOCTEXT("ProfileVisualizer", "FilterSearchHint", "Type here to search events.") ) .OnTextChanged( this, &SEventsTree::OnFilterTextChanged ) .OnTextCommitted( this, &SEventsTree::OnFilterTextCommitted ) ] +SVerticalBox::Slot().Padding( 2 ).FillHeight( 1 ).VAlign( VAlign_Fill ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot().Padding( 2 ).FillWidth( 1 ).HAlign( HAlign_Fill ) [ // List of all events for the selected thread SAssignNew( EventsListView, STreeView< TSharedPtr< FVisualizerEvent > > ) // Tell the list view where to get its source data .TreeItemsSource( &SelectedEventsView ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateRow( this, &SEventsTree::OnGenerateWidgetForEventsList ) // Given some DataItem, this is how we find out if it has any children and what they are. .OnGetChildren( this, &SEventsTree::OnGetChildrenForEventsList ) // Selection mode .SelectionMode( ESelectionMode::Single ) // Selection callback .OnSelectionChanged( this, &SEventsTree::OnEventSelectionChanged ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( NAME_NameColumn ) .DefaultLabel( NSLOCTEXT("ProfileVisualizer", "ColumnName", "Name") ) .SortMode( TAttribute< EColumnSortMode::Type >::Create( TAttribute< EColumnSortMode::Type >::FGetter::CreateSP( this, &SEventsTree::GetColumnSortMode, NAME_NameColumn ) ) ) .OnSort( FOnSortModeChanged::CreateSP( this, &SEventsTree::OnColumnSortModeChanged ) ) .FillWidth( 1.0f ) .MenuContent() [ NameMenuBuilder.MakeWidget() ] + SHeaderRow::Column( NAME_DurationColumn ) .DefaultLabel( this, &SEventsTree::GetDurationColumnTitle ) .SortMode( TAttribute< EColumnSortMode::Type >::Create( TAttribute< EColumnSortMode::Type >::FGetter::CreateSP( this, &SEventsTree::GetColumnSortMode, NAME_DurationColumn ) ) ) .OnSort( FOnSortModeChanged::CreateSP( this, &SEventsTree::OnColumnSortModeChanged ) ) .FixedWidth( 128.0f ) .MenuContent() [ MenuBuilder.MakeWidget() ] ) ] ] ]
```

<a id="sym-960634"></a>

## SEventsTree::GetColumnSortMode

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 185 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EColumnSortMode::Type SEventsTree::GetColumnSortMode(const FName ColumnId)
```

AST · строки 185–193

```
187 Если ( SortByColumn != ColumnId )
189   Возвращает EColumnSortMode::None
192 Возвращает SortMode
```

<a id="sym-960635"></a>

## SEventsTree::GetDurationColumnTitle

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 195 · function

```
FText SEventsTree::GetDurationColumnTitle() const
```

AST · строки 195–200

```
197 Объявляет — static const FText Units[] = { NSLOCTEXT("ProfileVisualizer", "microseconds", "microseconds"), NSLOCTEXT("ProfileVisualizer", "milliseconds", "ms"), NSLOCTEXT("ProfileVisualizer", "seconds", "s") };
199 Возвращает FText::Format( NSLOCTEXT("ProfileVisualizer", "ColumnDurationValue", "Duration ({0})"), Units[ DurationUnits ] )
```

<a id="sym-960636"></a>

## ClearEventsSelection

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 202 · function

```
void ClearEventsSelection(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

AST · строки 202–215

```
204 Цикл — for( int32 Index = 0; Index < Events.Num(); ++Index )
206   Объявляет — TSharedPtr< FVisualizerEvent > CurrentEvent = Events[ Index ];
207   Записывает в CurrentEvent->IsSelected значение false
210   Если ( CurrentEvent->Children.Num() )
212     Вызывает ClearEventsSelection( CurrentEvent->Children )
```

<a id="sym-960637"></a>

## SEventsTree::OnEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 217 · function

```
void SEventsTree::OnEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type)
```

AST · строки 217–238

```
219 Если ( Selection.IsValid() )
221   Вызывает ClearEventsSelection( SelectedEventsView )
223   Записывает в Selection->IsSelected значение true
226   Объявляет — TSharedPtr< FVisualizerEvent > MappedSelection = ViewToEventsMap.FindChecked( Selection );
227   Записывает в MappedSelection->IsSelected значение true
229   Если ( !bSuppressSelectionChangedEvent )
231     Вызывает OnEventSelectionChangedDelegate.ExecuteIfBound( MappedSelection )
234 Иначе
234   Если ( !bSuppressSelectionChangedEvent )
236     Вызывает OnEventSelectionChangedDelegate.ExecuteIfBound( Selection )
```

<a id="sym-960638"></a>

## SEventsTree::OnGenerateWidgetForEventsList

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 240 · function

```
TSharedRef<ITableRow> SEventsTree::OnGenerateWidgetForEventsList(TSharedPtr<FVisualizerEvent> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 240–245

```
242 Возвращает SNew( SEventItem, OwnerTable ) .EventName( InItem->EventName ) .EventDuration( this, &SEventsTree::GetEventDuration, InItem->DurationMs )
```

<a id="sym-960639"></a>

## SEventsTree::GetEventDuration

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 247 · function

```
double SEventsTree::GetEventDuration(double InDurationMs) const
```

AST · строки 247–260

```
249 Выбор ветви — switch( DurationUnits )
251   Ветка EVisualizerTimeUnits::Microseconds
252     Возвращает InDurationMs * 1000.0
253   Ветка EVisualizerTimeUnits::Milliseconds
254     Возвращает InDurationMs
255   Ветка EVisualizerTimeUnits::Seconds
256     Возвращает InDurationMs * 0.001
259 Возвращает InDurationMs
```

<a id="sym-960640"></a>

## SEventsTree::SetDurationUnits

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 262 · function

```
void SEventsTree::SetDurationUnits(EVisualizerTimeUnits::Type InUnits)
```

AST · строки 262–266

```
264 Записывает в DurationUnits значение InUnits
265 Вызывает EventsListView->RequestTreeRefresh()
```

<a id="sym-960641"></a>

## SEventsTree::SetViewMode

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 268 · function

```
void SEventsTree::SetViewMode(EVisualizerViewMode::Type InMode)
```

AST · строки 268–276

```
270 Записывает в ViewMode значение InMode
272 Вызывает CreateSelectedEventsView()
273 Вызывает SortEventsList()
275 Вызывает EventsListView->RequestTreeRefresh()
```

<a id="sym-960642"></a>

## SEventsTree::OnGetChildrenForEventsList

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 278 · function

```
void SEventsTree::OnGetChildrenForEventsList(TSharedPtr<FVisualizerEvent> InItem,TArray<TSharedPtr<FVisualizerEvent>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в OutChildren значение InItem->Children
```

<a id="sym-960643"></a>

## SEventsTree::OnColumnSortModeChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 283 · function

```
void SEventsTree::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 283–289

```
285 Записывает в SortByColumn значение ColumnId
286 Записывает в SortMode значение InSortMode
288 Вызывает SortEventsList()
```

<a id="sym-960644"></a>

## SEventsTree::SortEventsList

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 291 · function

```
void SEventsTree::SortEventsList(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

AST с фрагментами · строки 291–341

```
294 Если ( SortByColumn == NAME_NameColumn )
296   Если ( SortMode == EColumnSortMode::Ascending )
298     Операция — struct FCompareEventsByName { FORCEINLINE bool operator()( const TSharedPtr<FVisualizerEvent> A, const TSharedPtr<FVisualizerEvent> B ) const { return A->EventName < B->EventName; } }
302     Вызывает Events.Sort( FCompareEventsByName() )
304   Иначе
304     Если ( SortMode == EColumnSortMode::Descending )
306       Операция — struct FCompareEventsByNameDescending { FORCEINLINE bool operator()( const TSharedPtr<FVisualizerEvent> A, const TSharedPtr<FVisualizerEvent> B ) const { return B->EventName < A->EventName; } }
310       Вызывает Events.Sort( FCompareEventsByNameDescending() )
313 Иначе
313   Если ( SortByColumn == NAME_DurationColumn )
315     Если ( SortMode == EColumnSortMode::Ascending )
317       Операция — struct FCompareEventsByDuration { FORCEINLINE bool operator()( const TSharedPtr<FVisualizerEvent> A, const TSharedPtr<FVisualizerEvent> B ) const { return A->DurationMs < B->DurationMs; } }
321       Вызывает Events.Sort( FCompareEventsByDuration() )
323     Иначе
323       Если ( SortMode == EColumnSortMode::Descending )
325         Операция — struct FCompareEventsByDurationDescending { FORCEINLINE bool operator()( const TSharedPtr<FVisualizerEvent> A, const TSharedPtr<FVisualizerEvent> B ) const { return B->DurationMs < A->DurationMs; } }
329         Вызывает Events.Sort( FCompareEventsByDurationDescending() )
334 Цикл — for( int32 Index = 0; Index < Events.Num(); Index++ )
336   Если ( Events[ Index ]->Children.Num() )
338     Вызывает SortEventsList( Events[ Index ]->Children )
```

<a id="sym-960645"></a>

## SEventsTree::SortEventsList::FCompareEventsByName::operator ()

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 300 · function

```
bool SEventsTree::SortEventsList::FCompareEventsByName::operator ()(const TSharedPtr<FVisualizerEvent> A,const TSharedPtr<FVisualizerEvent> B) const
```

Результат определяет оператор < для левого операнда A->EventName и правого операнда B->EventName.

AST · строки 300–300

```
300 Возвращает A->EventName < B->EventName
```

<a id="sym-960646"></a>

## SEventsTree::SortEventsList::FCompareEventsByNameDescending::operator ()

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 308 · function

```
bool SEventsTree::SortEventsList::FCompareEventsByNameDescending::operator ()(const TSharedPtr<FVisualizerEvent> A,const TSharedPtr<FVisualizerEvent> B) const
```

Результат определяет оператор < для левого операнда B->EventName и правого операнда A->EventName.

AST · строки 308–308

```
308 Возвращает B->EventName < A->EventName
```

<a id="sym-960647"></a>

## SEventsTree::SortEventsList::FCompareEventsByDuration::operator ()

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 319 · function

```
bool SEventsTree::SortEventsList::FCompareEventsByDuration::operator ()(const TSharedPtr<FVisualizerEvent> A,const TSharedPtr<FVisualizerEvent> B) const
```

Результат определяет оператор < для левого операнда A->DurationMs и правого операнда B->DurationMs.

AST · строки 319–319

```
319 Возвращает A->DurationMs < B->DurationMs
```

<a id="sym-960648"></a>

## SEventsTree::SortEventsList::FCompareEventsByDurationDescending::operator ()

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 327 · function

```
bool SEventsTree::SortEventsList::FCompareEventsByDurationDescending::operator ()(const TSharedPtr<FVisualizerEvent> A,const TSharedPtr<FVisualizerEvent> B) const
```

Результат определяет оператор < для левого операнда B->DurationMs и правого операнда A->DurationMs.

AST · строки 327–327

```
327 Возвращает B->DurationMs < A->DurationMs
```

<a id="sym-960649"></a>

## SEventsTree::SortEventsList

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 343 · function

```
void SEventsTree::SortEventsList(void)
```

AST · строки 343–350

```
345 Вызывает SortEventsList( SelectedEventsView )
347 Вызывает EventsListView->RequestTreeRefresh()
349 Вызывает RestoreEventSelection( SelectedEventsView )
```

<a id="sym-960650"></a>

## SEventsTree::RestoreEventSelection

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 352 · function

```
bool SEventsTree::RestoreEventSelection(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

AST · строки 352–376

```
355 Цикл — for( int32 Index = 0; Index < Events.Num(); ++Index )
357   Если ( Events[ Index ]->IsSelected )
360     Вызывает EventsListView->ClearSelection()
361     Вызывает EventsListView->RequestTreeRefresh()
362     Вызывает EventsListView->SetSelection( Events[ Index ] )
363     Вызывает EventsListView->RequestScrollIntoView( Events[ Index ] )
365     Возвращает true
369   Если ( RestoreEventSelection( Events[ Index ]->Children ) )
371     Возвращает true
375 Возвращает false
```

<a id="sym-960651"></a>

## SEventsTree::HandleBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 378 · function

```
void SEventsTree::HandleBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 378–392

```
380 Если ( Selection.IsValid() )
382   Цикл — for( int32 EventIndex = 0; EventIndex < SelectedEvents.Num(); EventIndex++ )
384     Объявляет — TSharedPtr<FVisualizerEvent> Event = SelectedEvents[ EventIndex ];
385     Если ( Selection->EventName == Event->EventName )
387       Вызывает HandleBarEventSelectionChanged( SelectedThread->Category, Event )
388       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-960652"></a>

## SEventsTree::HandleBarGraphExpansionChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 394 · function

```
void SEventsTree::HandleBarGraphExpansionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 394–408

```
396 Если ( Selection.IsValid() )
399   Записывает в bSuppressSelectionChangedEvent значение true
401   Записывает в SelectedThread значение Selection
402   Записывает в SelectedEvents значение Selection.Get()->Children
403   Вызывает CreateSelectedEventsView()
404   Вызывает SortEventsList()
406   Записывает в bSuppressSelectionChangedEvent значение false
```

<a id="sym-960653"></a>

## SEventsTree::HandleBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 410 · function

```
void SEventsTree::HandleBarEventSelectionChanged(int32 Thread,TSharedPtr<FVisualizerEvent> Selection)
```

AST · строки 410–435

```
412 Объявляет — const TSharedPtr< FVisualizerEvent >* MappedViewSelection = ViewToEventsMap.FindKey( Selection );
413 Если ( MappedViewSelection )
415   Объявляет — TSharedPtr< FVisualizerEvent > ViewSelection = *MappedViewSelection;
418   Вызывает EventsListView->ClearSelection()
419   Вызывает EventsListView->RequestTreeRefresh()
422   Цикл — for( TSharedPtr< FVisualizerEvent > ParentEvent = ViewSelection->ParentEvent; ParentEvent.IsValid(); ParentEvent = ParentEvent->ParentEvent )
424     Вызывает EventsListView->SetItemExpansion( ParentEvent, true )
427   Вызывает EventsListView->SetSelection( ViewSelection )
429   Вызывает EventsListView->RequestScrollIntoView( ViewSelection )
431 Иначе
433   Вызывает EventsListView->ClearSelection()
```

<a id="sym-960654"></a>

## SEventsTree::GetTabTitle

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 437 · function

```
FString SEventsTree::GetTabTitle() const
```

AST · строки 437–447

```
439 Если ( SelectedThread.IsValid() )
441   Возвращает SelectedThread->EventName
443 Иначе
445   Возвращает NSLOCTEXT("ProfileVisualizer", "EventsVisualizerName", "Empty Events List").ToString()
```

<a id="sym-960655"></a>

## SEventsTree::CountEvents

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 449 · function

```
int32 SEventsTree::CountEvents(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

AST · строки 449–459

```
451 Объявляет — int32 Count = Events.Num();
453 Цикл — for( int32 Index = 0; Index < Events.Num(); Index++ )
455   Обновляет Count операцией += с CountEvents( Events[ Index ]->Children )
458 Возвращает Count
```

<a id="sym-960656"></a>

## SEventsTree::CreateSelectedEventsView

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 461 · function

```
void SEventsTree::CreateSelectedEventsView()
```

AST · строки 461–503

```
463 Объявляет — const int32 EventsCount = CountEvents( SelectedEvents );
464 Вызывает ViewToEventsMap.Empty( EventsCount )
465 Вызывает SelectedEventsView.Empty( SelectedEvents.Num() )
468 Если ( ViewMode == EVisualizerViewMode::Hierarchical )
470   Вызывает SelectedEventsView.Empty( SelectedEvents.Num() )
472   Цикл — for( int32 Index = 0; Index < SelectedEvents.Num(); Index++ )
474     Если ( FilterEvent( SelectedEvents[ Index ] ) )
476       Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( CreateSelectedEventsViewRecursively( SelectedEvents[ Index ] ) );
477       Если ( EventCopy.IsValid() )
479         Вызывает SelectedEventsView.Add( EventCopy )
484 Иначе
484   Если ( ViewMode == EVisualizerViewMode::Flat )
486     Вызывает SelectedEventsView.Empty( EventsCount )
488     Цикл — for( int32 Index = 0; Index < SelectedEvents.Num(); Index++ )
490       Вызывает CreateSelectedEventsViewRecursivelyAndFlatten( SelectedEvents[ Index ] )
493   Иначе
493     Если ( ViewMode == EVisualizerViewMode::Coalesced )
495       Вызывает SelectedEventsView.Empty( SelectedEvents.Num() )
496       Вызывает CreateSelectedEventsViewRecursivelyCoalesced( SelectedEvents, SelectedEventsView, TSharedPtr< FVisualizerEvent >() )
498     Иначе
498       Если ( ViewMode == EVisualizerViewMode::FlatCoalesced )
500         Вызывает SelectedEventsView.Empty( EventsCount )
501         Вызывает CreateSelectedEventsViewRecursivelyFlatCoalesced( SelectedEvents )
```

<a id="sym-960657"></a>

## SEventsTree::CreateSelectedEventsViewRecursively

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 505 · function

```
TSharedPtr<FVisualizerEvent> SEventsTree::CreateSelectedEventsViewRecursively(TSharedPtr<FVisualizerEvent> SourceEvent)
```

AST · строки 505–534

```
507 Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( new FVisualizerEvent( *SourceEvent ) );
509 Вызывает EventCopy->Children.Empty( SourceEvent->Children.Num() )
510 Цикл — for( int32 ChildIndex = 0; ChildIndex < SourceEvent->Children.Num(); ChildIndex++ )
512   Если ( FilterEvent( SourceEvent->Children[ ChildIndex ] ) )
514     Объявляет — TSharedPtr< FVisualizerEvent > ChildCopy = CreateSelectedEventsViewRecursively( SourceEvent->Children[ ChildIndex ] );
515     Если ( ChildCopy.IsValid() )
517       Записывает в ChildCopy->ParentEvent значение EventCopy
518       Вызывает EventCopy->Children.Add( ChildCopy )
524 Если ( EventCopy->Children.Num() > 0 || SourceEvent->Children.Num() == 0 )
526   Вызывает ViewToEventsMap.Add( EventCopy, SourceEvent )
528 Иначе
530   Вызывает EventCopy.Reset()
533 Возвращает EventCopy
```

<a id="sym-960658"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyAndFlatten

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 536 · function

```
void SEventsTree::CreateSelectedEventsViewRecursivelyAndFlatten(TSharedPtr<FVisualizerEvent> SourceEvent)
```

AST · строки 536–551

```
539 Если ( FilterEvent( SourceEvent ) && SourceEvent->Children.Num() == 0 )
541   Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( new FVisualizerEvent( *SourceEvent ) );
542   Вызывает EventCopy->ParentEvent.Reset()
543   Вызывает ViewToEventsMap.Add( EventCopy, SourceEvent )
544   Вызывает SelectedEventsView.Add( EventCopy )
547 Цикл — for( int32 ChildIndex = 0; ChildIndex < SourceEvent->Children.Num(); ChildIndex++ )
549   Вызывает CreateSelectedEventsViewRecursivelyAndFlatten( SourceEvent->Children[ ChildIndex ] )
```

<a id="sym-960659"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyCoalesced

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 553 · function

```
void SEventsTree::CreateSelectedEventsViewRecursivelyCoalesced(TArray<TSharedPtr<FVisualizerEvent>> & SourceEvents,TArray<TSharedPtr<FVisualizerEvent>> & CopiedEvents,TSharedPtr<FVisualizerEvent> InParent)
```

AST · строки 553–609

```
555 Цикл — for( int32 SourceIndex = 0; SourceIndex < SourceEvents.Num(); SourceIndex++ )
557   Объявляет — TSharedPtr< FVisualizerEvent > SourceEvent = SourceEvents[ SourceIndex ];
558   Если ( FilterEvent( SourceEvent ) )
560     Если ( SourceEvent->Children.Num() == 0 )
563       Объявляет — bool bEventExists = false;
564       Цикл — for( int32 CopiedEventIndex = 0; CopiedEventIndex < CopiedEvents.Num(); CopiedEventIndex++ )
566         Если ( CopiedEvents[ CopiedEventIndex ]->EventName == SourceEvent->EventName )
568           Записывает в bEventExists значение true
569           Выходит из ближайшего цикла или switch — break;
573       Если ( !bEventExists )
575         Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( new FVisualizerEvent( *SourceEvent ) );
576         Записывает в EventCopy->ParentEvent значение InParent
578         Вызывает ViewToEventsMap.Add( EventCopy, SourceEvent )
579         Вызывает CopiedEvents.Add( EventCopy )
582         Цикл — for( int32 OtherIndex = SourceIndex + 1; OtherIndex < SourceEvents.Num(); OtherIndex++ )
584           Объявляет — TSharedPtr< FVisualizerEvent > OtherEvent = SourceEvents[ OtherIndex ];
585           Если ( OtherEvent->Children.Num() == 0 && OtherEvent->EventName == SourceEvent->EventName )
587             Обновляет EventCopy->DurationMs операцией += с OtherEvent->DurationMs
592     Иначе
594       Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( new FVisualizerEvent( *SourceEvent ) );
595       Вызывает EventCopy->Children.Empty( SourceEvent->Children.Num() )
596       Записывает в EventCopy->ParentEvent значение InParent
598       Вызывает CreateSelectedEventsViewRecursivelyCoalesced( SourceEvent->Children, EventCopy->Children, EventCopy )
601       Если ( EventCopy->Children.Num() )
603         Вызывает ViewToEventsMap.Add( EventCopy, SourceEvent )
604         Вызывает CopiedEvents.Add( EventCopy )
```

<a id="sym-960660"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyFlatCoalesced

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 611 · function

```
void SEventsTree::CreateSelectedEventsViewRecursivelyFlatCoalesced(TArray<TSharedPtr<FVisualizerEvent>> & SourceEvents)
```

AST · строки 611–656

```
613 Цикл — for( int32 SourceIndex = 0; SourceIndex < SourceEvents.Num(); SourceIndex++ )
615   Объявляет — TSharedPtr< FVisualizerEvent > SourceEvent = SourceEvents[ SourceIndex ];
616   Если ( FilterEvent( SourceEvent ) )
618     Если ( SourceEvent->Children.Num() == 0 )
621       Объявляет — bool bEventExists = false;
622       Цикл — for( int32 CopiedEventIndex = 0; CopiedEventIndex < SelectedEventsView.Num(); CopiedEventIndex++ )
624         Если ( SelectedEventsView[ CopiedEventIndex ]->EventName == SourceEvent->EventName )
626           Записывает в bEventExists значение true
627           Выходит из ближайшего цикла или switch — break;
631       Если ( !bEventExists )
633         Объявляет — TSharedPtr< FVisualizerEvent > EventCopy( new FVisualizerEvent( *SourceEvent ) );
634         Вызывает EventCopy->ParentEvent.Reset()
636         Вызывает ViewToEventsMap.Add( EventCopy, SourceEvent )
637         Вызывает SelectedEventsView.Add( EventCopy )
640         Цикл — for( int32 OtherIndex = SourceIndex + 1; OtherIndex < SourceEvents.Num(); OtherIndex++ )
642           Объявляет — TSharedPtr< FVisualizerEvent > OtherEvent = SourceEvents[ OtherIndex ];
643           Если ( OtherEvent->Children.Num() == 0 && OtherEvent->EventName == SourceEvent->EventName )
645             Обновляет EventCopy->DurationMs операцией += с OtherEvent->DurationMs
650     Иначе
652       Вызывает CreateSelectedEventsViewRecursivelyFlatCoalesced( SourceEvent->Children )
```

<a id="sym-960661"></a>

## SEventsTree::OnFilterTextChanged

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 658 · function

```
void SEventsTree::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 658–663

```
660 Записывает в FilterText значение InFilterText.ToString()
661 Вызывает CreateSelectedEventsView()
662 Вызывает EventsListView->RequestTreeRefresh()
```

<a id="sym-960662"></a>

## SEventsTree::OnFilterTextCommitted

Source/Developer/ProfileVisualizer/Private/SEventsTree.cpp, строка 665 · function

```
void SEventsTree::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type)
```

AST · строки 665–667

```
666 Пустое тело функции.
```

<a id="sym-960663"></a>

## SGraphBar::Construct

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 40 · function

```
void SGraphBar::Construct(const FArguments & InArgs)
```

AST · строки 40–54

```
42 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
43 Записывает в OnGeometryChanged значение InArgs._OnGeometryChanged
45 Записывает в BackgroundImage значение FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.Background")
46 Записывает в FillImage значение FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.Mono")
47 Записывает в SelectedImage значение FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.Selected")
49 Записывает в LastHoveredEvent значение INDEX_NONE
50 Записывает в Zoom значение 1.0f
51 Записывает в Offset значение 0.0f
52 Записывает в StartTime значение 0.0
53 Записывает в TotalTime значение 1.0
```

<a id="sym-960664"></a>

## SGraphBar::OnPaint

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 56 · function

```
int32 SGraphBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 56–101

```
59 Объявляет — int32 RetLayerId = LayerId;
61 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
62 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
64 Объявляет — const FLinearColor ColorAndOpacitySRGB = InWidgetStyle.GetColorAndOpacityTint();
65 Объявляет — static const FLinearColor SelectedBarColor(FLinearColor::White);
68 Объявляет — const FVector2D BorderPadding = FProfileVisualizerStyle::Get()->GetVector("ProfileVisualizer.ProgressBar.BorderPadding");
70 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), BackgroundImage, DrawEffects, ColorAndOpacitySRGB )
80 Цикл — for( int32 EventIndex = 0; EventIndex < Events.Num(); ++EventIndex )
82   Объявляет — TSharedPtr< FVisualizerEvent > Event = Events[ EventIndex ];
83   Объявляет — float StartX, EndX;
84   Если ( CalculateEventGeometry( Event.Get(), AllottedGeometry, StartX, EndX ) )
87     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry( FVector2f( EndX - StartX, AllottedGeometry.GetLocalSize().Y ), FSlateLayoutTransform(FVector2f( StartX, 0.0f ))), Event->IsSelected ? SelectedImage : FillImage, DrawEffects, Event->IsSelected ? SelectedBarColor : ColorPalette[Event->ColorIndex % (sizeof(ColorPalette) / sizeof(ColorPalette[0]))] )
100 Возвращает RetLayerId - 1
```

<a id="sym-960665"></a>

## SGraphBar::Tick

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 103 · function

```
void SGraphBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 103–113

```
105 Если ( OnGeometryChanged.IsBound() )
107   Если ( AllottedGeometry != this->LastGeometry )
109     Вызывает OnGeometryChanged.ExecuteIfBound( AllottedGeometry )
110     Записывает в LastGeometry значение AllottedGeometry
```

<a id="sym-960666"></a>

## SGraphBar::OnMouseButtonDown

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 115 · function

```
FReply SGraphBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–163

```
117 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
120   Объявляет — const float ClickX = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).X;
121   Объявляет — TSharedPtr< FVisualizerEvent > SelectedEvent;
124   Объявляет — int32 EventIndex = INDEX_NONE;
125   Цикл — for( EventIndex = 0; EventIndex < Events.Num(); EventIndex++ )
127     Объявляет — TSharedPtr< FVisualizerEvent > Event = Events[ EventIndex ];
128     Объявляет — float StartX, EndX;
129     Если ( CalculateEventGeometry( Event.Get(), MyGeometry, StartX, EndX ) )
131       Если ( ClickX >= StartX && ClickX < EndX )
134         Записывает в SelectedEvent значение Event
135         Записывает в Event->IsSelected значение true
136         Выходит из ближайшего цикла или switch — break;
138       Иначе
140         Записывает в Event->IsSelected значение false
146   Цикл — for( EventIndex = EventIndex + 1; EventIndex < Events.Num(); EventIndex++ )
148     Записывает в Events[ EventIndex ]->IsSelected значение false
152   Если ( OnSelectionChanged.IsBound() )
154     Вызывает OnSelectionChanged.ExecuteIfBound( SelectedEvent, ESelectInfo::OnMouseClick )
157   Возвращает FReply::Handled()
159 Иначе
161   Возвращает FReply::Unhandled()
```

<a id="sym-960667"></a>

## SGraphBar::OnMouseMove

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 174 · function

```
FReply SGraphBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 174–205

```
176 Объявляет — const float HoverX = ( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).X / MyGeometry.GetLocalSize().X ) / Zoom - Offset / Zoom;
178 Объявляет — int32 HoveredEventIndex = INDEX_NONE;
180 Цикл — for( int32 EventIndex = 0; EventIndex < Events.Num(); EventIndex++ )
182   Объявляет — TSharedPtr< FVisualizerEvent > Event = Events[ EventIndex ];
184   Если ( HoverX >= Event->Start && HoverX < ( Event->Start + Event->Duration ) )
186     Записывает в HoveredEventIndex значение EventIndex
187     Выходит из ближайшего цикла или switch — break;
191 Если ( HoveredEventIndex != LastHoveredEvent )
193   Если ( HoveredEventIndex != INDEX_NONE )
195     Вызывает this->SetToolTipText( FText::FromString(Events[HoveredEventIndex]->EventName) )
197   Иначе
199     Вызывает this->SetToolTipText( FText::GetEmpty() )
201   Записывает в LastHoveredEvent значение HoveredEventIndex
204 Возвращает SLeafWidget::OnMouseMove( MyGeometry, MouseEvent )
```

<a id="sym-960668"></a>

## SGraphBar::ComputeDesiredSize

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 207 · function

```
FVector2D SGraphBar::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами  8.0f, 16.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает FVector2D( 8.0f, 16.0f )
```

<a id="sym-960669"></a>

## SGraphBar::SetEvents

Source/Developer/ProfileVisualizer/Private/SGraphBar.cpp, строка 212 · function

```
void SGraphBar::SetEvents(const FVisualizerEventsArray & InEvents,double InStartTime,double InTotalTime)
```

AST · строки 212–217

```
214 Записывает в Events значение InEvents
215 Записывает в StartTime значение InStartTime
216 Записывает в TotalTime значение InTotalTime
```

<a id="sym-960670"></a>

## SProfileVisualizer::Construct

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 33 · function

```
void SProfileVisualizer::Construct(const FArguments & InArgs)
```

AST · строки 33–125

```
35 Записывает в ProfileData значение InArgs._ProfileData
36 Записывает в ProfilerType значение InArgs._ProfilerType
37 Записывает в HeaderMessageText значение InArgs._HeaderMessageText
38 Записывает в HeaderMessageTextColor значение InArgs._HeaderMessageTextColor
40 Объявляет — const FSlateBrush* ContentAreaBrush = FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.ContentAreaBrush");
41 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SButton) .OnClicked(this, &SProfileVisualizer::OnLoadClicked) .Content() [ SNew(STextBlock) .Text(NSLOCTEXT("ProfileVisualizer", "Load", "Load")) .ToolTipText(NSLOCTEXT("ProfileVisualizer", "Load_GPUTooltip", "Load GPU profiling data")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SButton) .OnClicked(this, &SProfileVisualizer::OnSaveClicked) .Content() [ SNew(STextBlock) .Text(NSLOCTEXT("ProfileVisualizer", "Save", "Save")) .ToolTipText(NSLOCTEXT("ProfileVisualizer", "Save_GPUTooltip", "Save the GPU profiling data")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(ContentAreaBrush) [ SNew(STextBlock) .Visibility( HeaderMessageText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible ) .Text(HeaderMessageText) .ColorAndOpacity(HeaderMessageTextColor) .AutoWrapText(true) ] ] + SVerticalBox::Slot() [ SAssignNew( MainSplitter, SSplitter ) .Orientation( Orient_Vertical ) + SSplitter::Slot() .Value(1.0f) [ SNew( SBorder ) .Visibility( EVisibility::Visible ) .BorderImage( ContentAreaBrush ) [ SAssignNew( BarVisualizer, SBarVisualizer ) .ProfileData( ProfileData ) .OnBarGraphSelectionChanged( this, &SProfileVisualizer::RouteBarGraphSelectionChanged ) .OnBarGraphExpansionChanged( this, &SProfileVisualizer::RouteBarGraphExpansionChanged ) .OnBarEventSelectionChanged( this, &SProfileVisualizer::RouteBarEventSelectionChanged ) .OnBarGraphContextMenu( this, &SProfileVisualizer::OnBarGraphContextMenu ) ] ] + SSplitter::Slot() .Value(1.0f) [ SNew( SBorder ) .Visibility( EVisibility::Visible ) .BorderImage( ContentAreaBrush ) [ SAssignNew( EventsTree, SEventsTree ) .ProfileData( ProfileData ) .OnEventSelectionChanged( this, &SProfileVisualizer::RouteEventSelectionChanged ) ] ] ] ]
124 Вызывает EventsTree->HandleBarGraphExpansionChanged( ProfileData )
```

<a id="sym-960671"></a>

## SProfileVisualizer::MakeMainMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 127 · function

```
TSharedRef<SWidget> SProfileVisualizer::MakeMainMenu()
```

AST · строки 127–154

```
129 Объявляет — FMenuBarBuilder MenuBuilder( NULL );
132 Вызывает MenuBuilder.AddPullDownMenu( NSLOCTEXT("ProfileVisualizer", "FileMenu", "File"), NSLOCTEXT("ProfileVisualizer", "FileMenu_ToolTip", "Open the file menu"), FNewMenuDelegate::CreateSP( this, &SProfileVisualizer::FillFileMenu ) )
138 Вызывает MenuBuilder.AddPullDownMenu( NSLOCTEXT("ProfileVisualizer", "AppMenu", "Window"), NSLOCTEXT("ProfileVisualizer", "AppMenu_ToolTip", "Open the summoning menu"), FNewMenuDelegate::CreateSP( this, &SProfileVisualizer::FillAppMenu ) )
144 Вызывает MenuBuilder.AddPullDownMenu( NSLOCTEXT("ProfileVisualizer", "HelpMenu", "Help"), NSLOCTEXT("ProfileVisualizer", "HelpMenu_ToolTip", "Open the help menu"), FNewMenuDelegate::CreateSP( this, &SProfileVisualizer::FillHelpMenu ) )
151 Объявляет — TSharedRef< SWidget > MenuBarWidget = MenuBuilder.MakeWidget();
153 Возвращает MenuBarWidget
```

<a id="sym-960672"></a>

## SProfileVisualizer::FillFileMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 156 · function

```
void SProfileVisualizer::FillFileMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-960673"></a>

## SProfileVisualizer::FillAppMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 160 · function

```
void SProfileVisualizer::FillAppMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-960674"></a>

## SProfileVisualizer::FillHelpMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 164 · function

```
void SProfileVisualizer::FillHelpMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-960675"></a>

## SProfileVisualizer::RouteEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 169 · function

```
void SProfileVisualizer::RouteEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

Передаёт управление BarVisualizer->HandleEventSelectionChanged с аргументами  Selection . Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает BarVisualizer->HandleEventSelectionChanged( Selection )
```

<a id="sym-960676"></a>

## SProfileVisualizer::RouteBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 174 · function

```
void SProfileVisualizer::RouteBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

Передаёт управление EventsTree->HandleBarGraphSelectionChanged с аргументами  Selection . Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает EventsTree->HandleBarGraphSelectionChanged( Selection )
```

<a id="sym-960677"></a>

## SProfileVisualizer::RouteBarGraphExpansionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 179 · function

```
void SProfileVisualizer::RouteBarGraphExpansionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

Передаёт управление EventsTree->HandleBarGraphExpansionChanged с аргументами  Selection . Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает EventsTree->HandleBarGraphExpansionChanged( Selection )
```

<a id="sym-960678"></a>

## SProfileVisualizer::RouteBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 184 · function

```
void SProfileVisualizer::RouteBarEventSelectionChanged(int32 Thread,TSharedPtr<FVisualizerEvent> Selection)
```

Передаёт управление EventsTree->HandleBarEventSelectionChanged с аргументами  Thread, Selection . Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает EventsTree->HandleBarEventSelectionChanged( Thread, Selection )
```

<a id="sym-960679"></a>

## SProfileVisualizer::OnBarGraphContextMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 189 · function

```
void SProfileVisualizer::OnBarGraphContextMenu(TSharedPtr<FVisualizerEvent> Selection,const FPointerEvent & InputEvent)
```

AST · строки 189–195

```
191 Записывает в SelectedBarGraph значение Selection
193 Объявляет — FWidgetPath WidgetPath = InputEvent.GetEventPath() != nullptr ? *InputEvent.GetEventPath() : FWidgetPath();
194 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MakeBarVisualizerContextMenu(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
```

<a id="sym-960680"></a>

## SProfileVisualizer::MakeBarVisualizerContextMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 197 · function

```
TSharedRef<SWidget> SProfileVisualizer::MakeBarVisualizerContextMenu()
```

AST · строки 197–207

```
199 Объявляет — const bool bCloseAfterSelection = true;
200 Объявляет — FMenuBuilder MenuBuilder( bCloseAfterSelection, NULL );
202 Объявляет — FUIAction Action( FExecuteAction::CreateSP( this, &SProfileVisualizer::ShowGraphBarInEventsWindow, (int32)INDEX_NONE ) );
203 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("ProfileVisualizer", "GraphBarShowInNew", "Show in New Events Window"), FText::GetEmpty(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Button )
206 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-960681"></a>

## SProfileVisualizer::ShowGraphBarInEventsWindow

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 209 · function

```
void SProfileVisualizer::ShowGraphBarInEventsWindow(int32 WindowIndex)
```

Передаёт управление EventsTree->HandleBarGraphExpansionChanged с аргументами  SelectedBarGraph . Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает EventsTree->HandleBarGraphExpansionChanged( SelectedBarGraph )
```

<a id="sym-960682"></a>

## SProfileVisualizer::OnSaveClicked

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 214 · function

```
FReply SProfileVisualizer::OnSaveClicked()
```

AST · строки 214–273

```
216 Ветка препроцессора — #if PLATFORM_DESKTOP && WITH_EDITOR
218   Объявляет — FText Message;
220   Объявляет — FString ProfileFilename = FPaths::ProjectLogDir();
221   Обновляет ProfileFilename операцией /= с TEXT("profileViz")
222   Обновляет ProfileFilename операцией /= с FString::Printf( TEXT("%s-%i-%s.profViz"), FApp::GetProjectName(), FEngineVersion::Current().GetChangelist(), *FDateTime::Now().ToString())
228   Объявляет — FArchive* ProfileFile = IFileManager::Get().CreateFileWriter(*ProfileFilename);
230   Если (ProfileFile)
232     Вызывает FVisualizerEvent::SaveVisualizerEventRecursively(ProfileFile, ProfileData)
235     Вызывает ProfileFile->Close()
236     Операция — delete ProfileFile
237     Записывает в ProfileFile значение NULL
239     Записывает в Message значение NSLOCTEXT("ProfileVisualizer", "ExportMessage", "Wrote profile data to file")
241   Иначе
243     Записывает в Message значение NSLOCTEXT("ProfileVisualizer", "FailedExportMessage", "Could not write profile data to file")
246   Операция — struct Local { static void NavigateToExportedFile(FString InGPUFilename, bool bInSuccessful) { InGPUFilename = FPaths::ConvertRelativePathToFull(InGPUFilename); if (bInSuccessful) { FPlatformProcess::LaunchFileInDefaultExternalApplication(*InGPUFilename); } else { FPlatformProcess::ExploreFolder(*FPaths::GetPath(InGPUFilename)); } } }
262   Объявляет — FNotificationInfo Info(Message);
263   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic(&Local::NavigateToExportedFile, ProfileFilename, false)
264   Записывает в Info.HyperlinkText значение FText::FromString(ProfileFilename)
265   Записывает в Info.bUseLargeFont значение false
266   Записывает в Info.bFireAndForget значение true
267   Записывает в Info.ExpireDuration значение 8.0f
268   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
271 Возвращает FReply::Handled()
```

<a id="sym-960683"></a>

## SProfileVisualizer::OnSaveClicked::Local::NavigateToExportedFile

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 248 · function

```
void SProfileVisualizer::OnSaveClicked::Local::NavigateToExportedFile(FString InGPUFilename,bool bInSuccessful)
```

AST · строки 248–259

```
250 Записывает в InGPUFilename значение FPaths::ConvertRelativePathToFull(InGPUFilename)
251 Если (bInSuccessful)
253   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*InGPUFilename)
255 Иначе
257   Вызывает FPlatformProcess::ExploreFolder(*FPaths::GetPath(InGPUFilename))
```

<a id="sym-960684"></a>

## SProfileVisualizer::OnLoadClicked

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.cpp, строка 275 · function

```
FReply SProfileVisualizer::OnLoadClicked()
```

AST · строки 275–321

```
277 Ветка препроцессора — #if PLATFORM_DESKTOP && WITH_EDITOR
279   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
280   Если (DesktopPlatform != nullptr)
282     Объявляет — TArray<FString> OpenFilenames;
283     Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("UnrealEd", "Load", "Load Profile data").ToString(), TEXT(""), TEXT(""), TEXT("Profile data (*.profViz) | *.profViz"), EFileDialogFlags::None, OpenFilenames);
292     Если (bOpened)
294       Объявляет — FArchive* ProfileFile = IFileManager::Get().CreateFileReader(*OpenFilenames[0]);
296       Если (ProfileFile)
298         Объявляет — TSharedPtr< FVisualizerEvent > InVisualizerData;
299         Записывает в InVisualizerData значение FVisualizerEvent::LoadVisualizerEvent(ProfileFile)
301         Объявляет — static FName ProfileVisualizerModule(TEXT("ProfileVisualizer"));
302         Если (FModuleManager::Get().IsModuleLoaded(ProfileVisualizerModule))
304           Объявляет — IProfileVisualizerModule& ProfileVisualizer = FModuleManager::GetModuleChecked<IProfileVisualizerModule>(ProfileVisualizerModule);
306           Объявляет — FText LoadedFileName = FText::AsCultureInvariant(ProfileFile->GetArchiveName());
307           Вызывает ProfileVisualizer.DisplayProfileVisualizer(InVisualizerData, TEXT("Profile Data"), LoadedFileName)
311         Вызывает ProfileFile->Close()
312         Операция — delete ProfileFile
313         Записывает в ProfileFile значение NULL
319 Возвращает FReply::Handled()
```

<a id="sym-960685"></a>

## SProfileVisualizer::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 20 · function

```
SProfileVisualizer::SLATE_BEGIN_ARGS(SProfileVisualizer)
```

AST · строки 20–24

```
21 Инициализирует — : _LayoutString() , _ProfileData() , _ProfilerType()
24 Пустое тело функции.
```

<a id="sym-960686"></a>

## SProfileVisualizer::SLATE_ARGUMENT

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 26 · prototype

```
SProfileVisualizer::SLATE_ARGUMENT(FString,LayoutString)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-960687"></a>

## SProfileVisualizer::MakeMainMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 49 · prototype

```
TSharedRef<SWidget> SProfileVisualizer::MakeMainMenu()
```

[Разбор связанной реализации](symbols-0961.md#sym-960671)

Комментарий исходника

```
Construct main menu
```

<a id="sym-960688"></a>

## SProfileVisualizer::FillFileMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 52 · prototype

```
void SProfileVisualizer::FillFileMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0961.md#sym-960672)

Комментарий исходника

```
Fills the contents of 'File' menu
```

<a id="sym-960689"></a>

## SProfileVisualizer::FillAppMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 55 · prototype

```
void SProfileVisualizer::FillAppMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0961.md#sym-960673)

Комментарий исходника

```
Fills the contents of 'Window' menu
```

<a id="sym-960690"></a>

## SProfileVisualizer::FillHelpMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 58 · prototype

```
void SProfileVisualizer::FillHelpMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0961.md#sym-960674)

Комментарий исходника

```
Fills the contents of 'Help' menu
```

<a id="sym-960691"></a>

## SProfileVisualizer::RouteEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 61 · prototype

```
void SProfileVisualizer::RouteEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960675)

Комментарий исходника

```
Routes events from events tree tab to bar visualizer tabs
```

<a id="sym-960692"></a>

## SProfileVisualizer::RouteBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 64 · prototype

```
void SProfileVisualizer::RouteBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960676)

Комментарий исходника

```
Routes events from bar visualizer tab to events tree tabs
```

<a id="sym-960693"></a>

## SProfileVisualizer::RouteBarGraphExpansionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 67 · prototype

```
void SProfileVisualizer::RouteBarGraphExpansionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960677)

Комментарий исходника

```
Routes events from bar visualizer tab to events tree tabs
```

<a id="sym-960694"></a>

## SProfileVisualizer::RouteBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 70 · prototype

```
void SProfileVisualizer::RouteBarEventSelectionChanged(int32 Thread,TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960678)

Комментарий исходника

```
Routes events from bar visualizer tab to events tree tabs
```

<a id="sym-960695"></a>

## SProfileVisualizer::OnBarGraphContextMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 73 · prototype

```
void SProfileVisualizer::OnBarGraphContextMenu(TSharedPtr<FVisualizerEvent> Selection,const FPointerEvent & InputEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960679)

Комментарий исходника

```
Opens a context menu when a bar is right clicked
```

<a id="sym-960696"></a>

## SProfileVisualizer::MakeBarVisualizerContextMenu

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 76 · prototype

```
TSharedRef<SWidget> SProfileVisualizer::MakeBarVisualizerContextMenu()
```

[Разбор связанной реализации](symbols-0961.md#sym-960680)

Комментарий исходника

```
Creates bar visualizer context menu for opening new events tree tabs
```

<a id="sym-960697"></a>

## SProfileVisualizer::ShowGraphBarInEventsWindow

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 79 · prototype

```
void SProfileVisualizer::ShowGraphBarInEventsWindow(int32 WindowIndex)
```

[Разбор связанной реализации](symbols-0961.md#sym-960681)

Комментарий исходника

```
Handles creating a new events tree tab from the bar visualizer context menu
```

<a id="sym-960698"></a>

## SProfileVisualizer::OnSaveClicked

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 106 · prototype

```
FReply SProfileVisualizer::OnSaveClicked()
```

[Разбор связанной реализации](symbols-0961.md#sym-960682)

Комментарий исходника

```
We just clicked the save button
```

<a id="sym-960699"></a>

## SProfileVisualizer::OnLoadClicked

Source/Developer/ProfileVisualizer/Private/SProfileVisualizer.h, строка 109 · prototype

```
FReply SProfileVisualizer::OnLoadClicked()
```

[Разбор связанной реализации](symbols-0961.md#sym-960684)

Комментарий исходника

```
We just clicked the load button
```

<a id="sym-960700"></a>

## STimeline::Construct

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 12 · function

```
void STimeline::Construct(const FArguments & InArgs)
```

AST · строки 12–22

```
14 Записывает в MinValue значение InArgs._MinValue
15 Записывает в MaxValue значение InArgs._MaxValue
16 Записывает в FixedLabelSpacing значение InArgs._FixedLabelSpacing
18 Записывает в BackgroundImage значение FProfileVisualizerStyle::Get()->GetBrush("ProfileVisualizer.Background")
20 Записывает в Zoom значение 1.0f
21 Записывает в Offset значение 0.0f
```

<a id="sym-960701"></a>

## STimeline::OnPaint

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 24 · function

```
int32 STimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 24–150

```
27 Объявляет — int32 RetLayerId = LayerId;
28 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
30 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
31 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
33 Объявляет — const FLinearColor ColorAndOpacitySRGB = InWidgetStyle.GetColorAndOpacityTint();
34 Объявляет — static const FLinearColor SelectedBarColor(FLinearColor::White);
37 Объявляет — const FVector2D BorderPadding = FProfileVisualizerStyle::Get()->GetVector("ProfileVisualizer.ProgressBar.BorderPadding");
39 Объявляет — const float OffsetX = DrawingOffsetX;
40 Объявляет — const float Width = DrawingGeometry.Size.X;
42 Объявляет — FSlateFontInfo MyFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
45 Объявляет — const float RoundedMax = FMath::CeilToInt( MaxValue );
46 Объявляет — const float RoundedMin = FMath::FloorToInt( MinValue );
47 Объявляет — const float TimeScale = MaxValue - MinValue;
48 Объявляет — const int32 NumValues = FMath::FloorToInt( AllottedGeometry.Size.X * Zoom / FixedLabelSpacing );
50 Объявляет — TArray< FVector2D > LinePoints;
51 Вызывает LinePoints.AddUninitialized( 2 )
54 Записывает в LinePoints[0] значение FVector2D( OffsetX, BorderPadding.Y + 1.0f )
55 Записывает в LinePoints[1] значение FVector2D( OffsetX + Width, BorderPadding.Y + 1.0f )
58 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
68 Объявляет — const FVector2D TextDrawSize = FontMeasureService->Measure(TEXT("0.00"), MyFont);
69 Объявляет — const float LineHeight = AllottedGeometry.Size.Y - BorderPadding.Y - TextDrawSize.Y - 2.0f;
71 Цикл — for( int32 LineIndex = 0; LineIndex <= NumValues; LineIndex++ )
73   Объявляет — const float NormalizedX = (float)LineIndex / NumValues;
74   Объявляет — const float LineX = Offset + NormalizedX * Zoom;
75   Если ( LineX < 0.0f || LineX > 1.0f )
77     Переходит к следующей итерации — continue;
80   Объявляет — const float LineXPos = OffsetX + Width * LineX;
81   Записывает в LinePoints[0] значение FVector2D( LineXPos, BorderPadding.Y )
82   Записывает в LinePoints[1] значение FVector2D( LineXPos, LineHeight )
85   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
94   Объявляет — FString ValueText( FString::Printf( TEXT("%.2f"), MinValue + NormalizedX * TimeScale ) );
95   Объявляет — FVector2D DrawSize = FontMeasureService->Measure(ValueText, MyFont);
96   Объявляет — FVector2D TextPos( LineXPos - DrawSize.X * 0.5f, LineHeight );
98   Если ( TextPos.X < 0.0f )
100     Записывает в TextPos.X значение 0.0f
102   Иначе
102     Если ( (TextPos.X + DrawSize.X) > AllottedGeometry.Size.X )
104       Записывает в TextPos.X значение OffsetX + Width - DrawSize.X
107   Вызывает FSlateDrawElement::MakeText( OutDrawElements, RetLayerId, AllottedGeometry.ToOffsetPaintGeometry( TextPos ), ValueText, MyFont, ESlateDrawEffect::None, FLinearColor::White )
120 Записывает в LinePoints[0] значение FVector2D( OffsetX, BorderPadding.Y )
121 Записывает в LinePoints[1] значение FVector2D( OffsetX, LineHeight )
124 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
135 Записывает в LinePoints[0] значение FVector2D( OffsetX + Width, BorderPadding.Y )
136 Записывает в LinePoints[1] значение FVector2D( OffsetX + Width, LineHeight )
139 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, RetLayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
149 Возвращает RetLayerId - 1
```

<a id="sym-960702"></a>

## STimeline::Tick

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 152 · function

```
void STimeline::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 152–155

```
154 Записывает в DrawingOffsetX значение DrawingGeometry.AbsolutePosition.X - AllottedGeometry.AbsolutePosition.X
```

<a id="sym-960703"></a>

## STimeline::OnMouseButtonDown

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 157 · function

```
FReply STimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SCompoundWidget::OnMouseButtonDown с аргументами  MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает SCompoundWidget::OnMouseButtonDown( MyGeometry, MouseEvent )
```

<a id="sym-960704"></a>

## STimeline::OnMouseMove

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 162 · function

```
FReply STimeline::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SCompoundWidget::OnMouseMove с аргументами  MyGeometry, MouseEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает SCompoundWidget::OnMouseMove( MyGeometry, MouseEvent )
```

<a id="sym-960705"></a>

## STimeline::ComputeDesiredSize

Source/Developer/ProfileVisualizer/Private/STimeline.cpp, строка 167 · function

```
FVector2D STimeline::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами  8.0f, 8.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает FVector2D( 8.0f, 8.0f )
```

<a id="sym-960706"></a>

## FVisualizerEvent::LoadVisualizerEventRecursively

Source/Developer/ProfileVisualizer/Private/VisualizerEvents.cpp, строка 9 · function

```
TSharedPtr<FVisualizerEvent> FVisualizerEvent::LoadVisualizerEventRecursively(FArchive * Ar,TSharedPtr<FVisualizerEvent> InParentEvent)
```

AST · строки 9–41

```
11 Объявляет — double Start;
12 Объявляет — double Duration;
13 Объявляет — double DurationMs;
14 Объявляет — int32 Category;
15 Объявляет — FString EventName;
16 Объявляет — bool IsSelected;
18 Операция — *Ar << Start
19 Операция — *Ar << Duration
20 Операция — *Ar << DurationMs
21 Операция — *Ar << Category
22 Операция — *Ar << EventName
23 Операция — *Ar << IsSelected
25 Объявляет — TSharedPtr< FVisualizerEvent > VisualizerEvent(new FVisualizerEvent(Start, Duration,DurationMs,Category,EventName));
26 Записывает в VisualizerEvent->ParentEvent значение InParentEvent
28 Объявляет — uint32 NumChildren;
30 Вызывает Ar->SerializeInt(NumChildren, MAX_uint32)
31 Вызывает VisualizerEvent->Children.Reserve(NumChildren)
33 Цикл — for (uint32 i = 0; i < NumChildren; ++i)
35   Объявляет — TSharedPtr< FVisualizerEvent > ChildEvent = LoadVisualizerEventRecursively(Ar, VisualizerEvent);
36   Вызывает VisualizerEvent->Children.Add(ChildEvent)
39 Возвращает VisualizerEvent
```

<a id="sym-960707"></a>

## FVisualizerEvent::LoadVisualizerEvent

Source/Developer/ProfileVisualizer/Private/VisualizerEvents.cpp, строка 43 · function

```
TSharedPtr<FVisualizerEvent> FVisualizerEvent::LoadVisualizerEvent(FArchive * Ar)
```

AST · строки 43–51

```
47 Объявляет — TSharedPtr< FVisualizerEvent > DummyRoot;
49 Объявляет — TSharedPtr< FVisualizerEvent > StatEvents(LoadVisualizerEventRecursively( Ar, DummyRoot));
50 Возвращает StatEvents
```

<a id="sym-960708"></a>

## FVisualizerEvent::SaveVisualizerEventRecursively

Source/Developer/ProfileVisualizer/Private/VisualizerEvents.cpp, строка 55 · function

```
void FVisualizerEvent::SaveVisualizerEventRecursively(FArchive * Ar,TSharedPtr<FVisualizerEvent> VisualizerEvent)
```

AST · строки 55–77

```
58 Операция — *Ar << VisualizerEvent->Start
59 Операция — *Ar << VisualizerEvent->Duration
60 Операция — *Ar << VisualizerEvent->DurationMs
61 Операция — *Ar << VisualizerEvent->Category
62 Операция — *Ar << VisualizerEvent->EventName
63 Операция — *Ar << VisualizerEvent->IsSelected
65 Объявляет — uint32 NumChildren;
67 Записывает в NumChildren значение VisualizerEvent->Children.Num()
68 Вызывает Ar->SerializeInt(NumChildren, MAX_uint32)
70 Цикл — for(uint32 i = 0; i < NumChildren; ++i)
72   Объявляет — TSharedPtr< FVisualizerEvent > Child;
74   Записывает в Child значение VisualizerEvent->Children[i]
75   Вызывает SaveVisualizerEventRecursively(Ar, Child)
```

<a id="sym-960709"></a>

## IProfileVisualizerModule::DisplayProfileVisualizer

Source/Developer/ProfileVisualizer/Public/ProfileVisualizerModule.h, строка 13 · prototype

```
void IProfileVisualizerModule::DisplayProfileVisualizer(TSharedPtr<FVisualizerEvent> InProfileData,const TCHAR * InProfilerType,const FText & HeaderMessageText=FText::GetEmpty (),const FLinearColor & HeaderMessageTextColor=FLinearColor::White)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-960710"></a>

## SBarVisualizer::DECLARE_DELEGATE_OneParam

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 30 · prototype

```
SBarVisualizer::DECLARE_DELEGATE_OneParam(FOnBarGraphSelectionChanged,TSharedPtr<FVisualizerEvent>)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBarGraphSelectionChanged,TSharedPtr<FVisualizerEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-960711"></a>

## SBarVisualizer::DECLARE_DELEGATE_OneParam

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 33 · prototype

```
SBarVisualizer::DECLARE_DELEGATE_OneParam(FOnBarGraphExpansionChanged,TSharedPtr<FVisualizerEvent>)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBarGraphExpansionChanged,TSharedPtr<FVisualizerEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-960712"></a>

## SBarVisualizer::DECLARE_DELEGATE_TwoParams

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 36 · prototype

```
SBarVisualizer::DECLARE_DELEGATE_TwoParams(FOnBarEventSelectionChanged,int32,TSharedPtr<FVisualizerEvent>)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBarEventSelectionChanged,int32,TSharedPtr<FVisualizerEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-960713"></a>

## SBarVisualizer::DECLARE_DELEGATE_TwoParams

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 39 · prototype

```
SBarVisualizer::DECLARE_DELEGATE_TwoParams(FOnBarGraphContextMenu,TSharedPtr<FVisualizerEvent>,const FPointerEvent &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBarGraphContextMenu,TSharedPtr<FVisualizerEvent>,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-960714"></a>

## SBarVisualizer::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 41 · function

```
SBarVisualizer::SLATE_BEGIN_ARGS(SBarVisualizer)
```

AST · строки 41–47

```
42 Инициализирует — : _ProfileData() , _OnBarGraphSelectionChanged() , _OnBarGraphExpansionChanged() , _OnBarEventSelectionChanged() , _OnBarGraphContextMenu()
47 Пустое тело функции.
```

<a id="sym-960715"></a>

## SBarVisualizer::SLATE_ATTRIBUTE

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 50 · prototype

```
SBarVisualizer::SLATE_ATTRIBUTE(TSharedPtr<FVisualizerEvent>,ProfileData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Profiler results
```

<a id="sym-960716"></a>

## SBarVisualizer::HandleEventSelectionChanged

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 78 · prototype

```
UE_API void SBarVisualizer::HandleEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960615)

Комментарий исходника

```
Handles selection change in the events tree

@param Selection selected event
```

<a id="sym-960717"></a>

## SBarVisualizer::GetMaxScrollOffsetFraction

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 87 · function

```
float SBarVisualizer::GetMaxScrollOffsetFraction() const
```

AST · строки 87–90

```
89 Возвращает 1.0f - 1.0f / GetZoom()
```

<a id="sym-960718"></a>

## SBarVisualizer::GetMaxGraphOffset

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 97 · function

```
float SBarVisualizer::GetMaxGraphOffset() const
```

AST · строки 97–100

```
99 Возвращает GetZoom() - 1.0f
```

<a id="sym-960719"></a>

## SBarVisualizer::GetZoom

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 107 · function

```
float SBarVisualizer::GetZoom() const
```

AST · строки 107–112

```
109 Объявляет — const float MinZoom = 1.0f;
110 Объявляет — const float MaxZoom = 20.0f;
111 Возвращает MinZoom + ZoomSliderValue * ( MaxZoom - MinZoom )
```

<a id="sym-960720"></a>

## SBarVisualizer::ScrollBar_OnUserScrolled

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 119 · prototype

```
UE_API void SBarVisualizer::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

Комментарий исходника

```
Callback for scrolling the horizontal scrollbar

@param InScrollOffsetFraction Scrollbar offset fraction
```

<a id="sym-960721"></a>

## SBarVisualizer::GetZoomLabel

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 126 · prototype

```
UE_API FText SBarVisualizer::GetZoomLabel() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960608)

Комментарий исходника

```
Constructs the zoom label string based on the current zoom level value.

@return Zoom label text
```

<a id="sym-960722"></a>

## SBarVisualizer::GetZoomValue

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 133 · prototype

```
UE_API float SBarVisualizer::GetZoomValue() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960609)

Комментарий исходника

```
Callback used to get the current zoom slider value.

@return Zoom slider value
```

<a id="sym-960723"></a>

## SBarVisualizer::OnSetZoomValue

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 140 · prototype

```
UE_API void SBarVisualizer::OnSetZoomValue(float NewValue)
```

[Разбор связанной реализации](symbols-0961.md#sym-960610)

Комментарий исходника

```
Callback used to handle zoom slider

@param NewValue New Zoom slider value
```

<a id="sym-960724"></a>

## SBarVisualizer::OnBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 148 · prototype

```
UE_API void SBarVisualizer::OnBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0961.md#sym-960611)

Комментарий исходника

```
Function called when the currently selected bar graph changes

@param Selection Currently selected thread events
@param SelectInfo Provides context on how the selection changed
```

<a id="sym-960725"></a>

## SBarVisualizer::OnBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 156 · prototype

```
UE_API void SBarVisualizer::OnBarEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type SelectInfo,int32 BarId)
```

[Разбор связанной реализации](symbols-0961.md#sym-960613)

Комментарий исходника

```
Function called when the user selects an event bar in the graph

@param Selection Currently selected event
@param SelectInfo Provides context on how the selection changed
```

<a id="sym-960726"></a>

## SBarVisualizer::OnGenerateWidgetForList

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 164 · prototype

```
UE_API TSharedRef<ITableRow> SBarVisualizer::OnGenerateWidgetForList(TSharedPtr<FVisualizerEvent> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Generates SGraphBar widget for the threads list

@param InItem Graph profile events
@param OwnerTable Onwer Table
```

<a id="sym-960727"></a>

## SBarVisualizer::OnGetChildrenForList

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 172 · prototype

```
UE_API void SBarVisualizer::OnGetChildrenForList(TSharedPtr<FVisualizerEvent> InItem,TArray<TSharedPtr<FVisualizerEvent>> & OutChildren)
```

[Разбор связанной реализации](symbols-0961.md#sym-960618)

Комментарий исходника

```
Generates children for the specified tree view item

@param InItem Graph profile events
@param OutChildren child graphs
```

<a id="sym-960728"></a>

## SBarVisualizer::OnBarRightClicked

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 181 · prototype

```
UE_API FReply SBarVisualizer::OnBarRightClicked(const FGeometry & BarGeometry,const FPointerEvent & MouseEvent,TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960619)

Комментарий исходника

```
Forwards right-click event to the visualizer main frame

@param BarGeometry Graph bar geometry
@param MouseEvent Current mouse event
@param Selection Selected events
```

<a id="sym-960729"></a>

## SBarVisualizer::ClearBarSelection

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 189 · prototype

```
UE_API void SBarVisualizer::ClearBarSelection(TSharedPtr<FVisualizerEvent> GraphEvents,TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960612)

Комментарий исходника

```
Recursively clears selection on all bar graphs

@param GraphEvents Bar Graph events
@param Selection Currently selected event
```

<a id="sym-960730"></a>

## SBarVisualizer::CreateDataView

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 192 · prototype

```
UE_API void SBarVisualizer::CreateDataView()
```

[Разбор связанной реализации](symbols-0961.md#sym-960621)

Комментарий исходника

```
Creates filtered data
```

<a id="sym-960731"></a>

## SBarVisualizer::CreateFlattenedData

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 195 · prototype

```
UE_API void SBarVisualizer::CreateFlattenedData(TSharedPtr<FVisualizerEvent> InData,TArray<TSharedPtr<FVisualizerEvent>> & FlattenedData)
```

[Разбор связанной реализации](symbols-0961.md#sym-960620)

Комментарий исходника

```
Creates flattened data view
```

<a id="sym-960732"></a>

## SBarVisualizer::SetViewMode

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 202 · prototype

```
UE_API void SBarVisualizer::SetViewMode(EVisualizerViewMode::Type InMode)
```

[Разбор связанной реализации](symbols-0961.md#sym-960622)

Комментарий исходника

```
Sets the current view mode 

@param InMode New view mode
```

<a id="sym-960733"></a>

## SBarVisualizer::CheckViewMode

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 209 · function

```
bool SBarVisualizer::CheckViewMode(EVisualizerViewMode::Type InMode) const
```

AST · строки 209–212

```
211 Возвращает (ViewMode == InMode)
```

<a id="sym-960734"></a>

## SBarVisualizer::OnToParentClicked

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 215 · prototype

```
UE_API FReply SBarVisualizer::OnToParentClicked()
```

[Разбор связанной реализации](symbols-0961.md#sym-960623)

Комментарий исходника

```
Handles clicking on 'Back to parent' button
```

<a id="sym-960735"></a>

## SBarVisualizer::OnHomeClicked

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 218 · prototype

```
UE_API FReply SBarVisualizer::OnHomeClicked()
```

[Разбор связанной реализации](symbols-0961.md#sym-960624)

Комментарий исходника

```
Handles clickong on 'Home' button
```

<a id="sym-960736"></a>

## SBarVisualizer::OnBarGeometryChanged

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 221 · prototype

```
UE_API void SBarVisualizer::OnBarGeometryChanged(FGeometry Geometry)
```

[Разбор связанной реализации](symbols-0961.md#sym-960625)

Комментарий исходника

```
Called when bar graph geometry (size) changes
```

<a id="sym-960737"></a>

## SBarVisualizer::GetSelectedCategoryName

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 224 · prototype

```
UE_API FText SBarVisualizer::GetSelectedCategoryName() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960626)

Комментарий исходника

```
Gets the currently displayed hierarchy node name
```

<a id="sym-960738"></a>

## SBarVisualizer::GetHomeButtonVisibility

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 227 · prototype

```
UE_API EVisibility SBarVisualizer::GetHomeButtonVisibility() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960627)

Комментарий исходника

```
Checks if home button should be visible
```

<a id="sym-960739"></a>

## SBarVisualizer::GetToParentButtonVisibility

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 230 · prototype

```
UE_API EVisibility SBarVisualizer::GetToParentButtonVisibility() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960628)

Комментарий исходника

```
Checks if 'to parent' button should be visible
```

<a id="sym-960740"></a>

## SBarVisualizer::ExpandBar

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 233 · prototype

```
UE_API FReply SBarVisualizer::ExpandBar(TSharedPtr<FVisualizerEvent> BarGraphEvents)
```

[Разбор связанной реализации](symbols-0961.md#sym-960629)

Комментарий исходника

```
Called when the user clicked bar graph's expand button
```

<a id="sym-960741"></a>

## SBarVisualizer::IsExpandable

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 236 · prototype

```
UE_API bool SBarVisualizer::IsExpandable(TSharedPtr<FVisualizerEvent> InEvent)
```

Комментарий исходника

```
Checks if the selected event has children with children
```

<a id="sym-960742"></a>

## SBarVisualizer::AdjustTimeline

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 239 · prototype

```
UE_API void SBarVisualizer::AdjustTimeline(TSharedPtr<FVisualizerEvent> InEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960630)

Комментарий исходника

```
Adjusts timeline to match the selected event's start and duration
```

<a id="sym-960743"></a>

## SBarVisualizer::FindSelectedEventsParent

Source/Developer/ProfileVisualizer/Public/SBarVisualizer.h, строка 241 · prototype

```
UE_API TSharedPtr<FVisualizerEvent> SBarVisualizer::FindSelectedEventsParent(TArray<TSharedPtr<FVisualizerEvent>> & BarGraphs,TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960614)

<a id="sym-960744"></a>

## SEventItem::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 24 · function

```
SEventItem::SLATE_BEGIN_ARGS(SEventItem)
```

AST · строки 24–27

```
25 Инициализирует — : _EventName() , _EventDuration(0.0)
27 Пустое тело функции.
```

<a id="sym-960745"></a>

## SEventItem::SLATE_ARGUMENT

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 30 · prototype

```
SEventItem::SLATE_ARGUMENT(FString,EventName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-960746"></a>

## SEventItem::Construct

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 49 · prototype

```
UE_API void SEventItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0961.md#sym-960631)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-960747"></a>

## SEventItem::GetDurationText

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 53 · function

```
FText SEventItem::GetDurationText() const
```

AST · строки 53–59

```
55 Объявляет — static const FNumberFormattingOptions DurationFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
58 Возвращает FText::AsNumber(EventDuration.Get(), &DurationFormatOptions)
```

<a id="sym-960748"></a>

## SEventsTree::DECLARE_DELEGATE_OneParam

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 74 · prototype

```
SEventsTree::DECLARE_DELEGATE_OneParam(FOnEventSelectionChanged,TSharedPtr<FVisualizerEvent>)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEventSelectionChanged,TSharedPtr<FVisualizerEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-960749"></a>

## SEventsTree::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 76 · function

```
SEventsTree::SLATE_BEGIN_ARGS(SEventsTree)
```

AST · строки 76–79

```
77 Инициализирует — : _ProfileData() , _OnEventSelectionChanged()
79 Пустое тело функции.
```

<a id="sym-960750"></a>

## SEventsTree::SLATE_ATTRIBUTE

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 82 · prototype

```
SEventsTree::SLATE_ATTRIBUTE(TSharedPtr<FVisualizerEvent>,ProfileData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Profiler data
```

<a id="sym-960751"></a>

## SEventsTree::HandleBarGraphSelectionChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 101 · prototype

```
UE_API void SEventsTree::HandleBarGraphSelectionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960651)

Комментарий исходника

```
Function called when the currently selected bar graph changes

@param Selection Currently selected bar graph
```

<a id="sym-960752"></a>

## SEventsTree::HandleBarGraphExpansionChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 108 · prototype

```
UE_API void SEventsTree::HandleBarGraphExpansionChanged(TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960652)

Комментарий исходника

```
Function called when the currently expanded bar graph changes

@param Selection Currently expanded bar graph
```

<a id="sym-960753"></a>

## SEventsTree::HandleBarEventSelectionChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 115 · prototype

```
UE_API void SEventsTree::HandleBarEventSelectionChanged(int32 Thread,TSharedPtr<FVisualizerEvent> Selection)
```

[Разбор связанной реализации](symbols-0961.md#sym-960653)

Комментарий исходника

```
Function called when the user selects an event bar in the graph

@param Selection Currently selected event
```

<a id="sym-960754"></a>

## SEventsTree::GetTabTitle

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 118 · prototype

```
UE_API FString SEventsTree::GetTabTitle() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960654)

Комментарий исходника

```
Gets a label for this events tree tab
```

<a id="sym-960755"></a>

## SEventsTree::OnEventSelectionChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 134 · prototype

```
UE_API void SEventsTree::OnEventSelectionChanged(TSharedPtr<FVisualizerEvent> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0961.md#sym-960637)

Комментарий исходника

```
Function called when the currently selected event in the list of thread events changes

@param Selection Currently selected event
@param SelectInfo Provides context on how the selection changed
```

<a id="sym-960756"></a>

## SEventsTree::OnGenerateWidgetForEventsList

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 142 · prototype

```
UE_API TSharedRef<ITableRow> SEventsTree::OnGenerateWidgetForEventsList(TSharedPtr<FVisualizerEvent> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0961.md#sym-960638)

Комментарий исходника

```
Generates SEventItem widgets for the events tree

@param InItem Event to generate SEventItem for
@param OwnerTable Owner Table
```

<a id="sym-960757"></a>

## SEventsTree::OnGetChildrenForEventsList

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 150 · prototype

```
UE_API void SEventsTree::OnGetChildrenForEventsList(TSharedPtr<FVisualizerEvent> InItem,TArray<TSharedPtr<FVisualizerEvent>> & OutChildren)
```

[Разбор связанной реализации](symbols-0961.md#sym-960642)

Комментарий исходника

```
Given a profiler event, generates children for it

@param InItem Event to generate children for
@param OutChildren Generated children
```

<a id="sym-960758"></a>

## SEventsTree::OnColumnSortModeChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 157 · prototype

```
UE_API void SEventsTree::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0961.md#sym-960643)

Комментарий исходника

```
Handles column sorting mode change

@param InSortMode New sorting mode
```

<a id="sym-960759"></a>

## SEventsTree::GetColumnSortMode

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 162 · prototype

```
UE_API EColumnSortMode::Type SEventsTree::GetColumnSortMode(const FName ColumnId)
```

Комментарий исходника

```
@return Returns the current sort mode of the specified column
```

<a id="sym-960760"></a>

## SEventsTree::SortEventsList

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 165 · prototype

```
UE_API void SEventsTree::SortEventsList(void)
```

[Разбор связанной реализации](symbols-0961.md#sym-960649)

Комментарий исходника

```
Sorts the selected events tree
```

<a id="sym-960761"></a>

## SEventsTree::SortEventsList

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 168 · prototype

```
UE_API void SEventsTree::SortEventsList(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

[Разбор связанной реализации](symbols-0961.md#sym-960644)

Комментарий исходника

```
Recursively sorts the selected events tree
```

<a id="sym-960762"></a>

## SEventsTree::RestoreEventSelection

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 171 · prototype

```
UE_API bool SEventsTree::RestoreEventSelection(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

[Разбор связанной реализации](symbols-0961.md#sym-960650)

Комментарий исходника

```
Restores event selection after changes to the tree
```

<a id="sym-960763"></a>

## SEventsTree::SetDurationUnits

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 178 · prototype

```
UE_API void SEventsTree::SetDurationUnits(EVisualizerTimeUnits::Type InUnits)
```

[Разбор связанной реализации](symbols-0961.md#sym-960640)

Комментарий исходника

```
Sets 'Duration' column time units

@param InUnits New units
```

<a id="sym-960764"></a>

## SEventsTree::CountEvents

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 181 · prototype

```
UE_API int32 SEventsTree::CountEvents(TArray<TSharedPtr<FVisualizerEvent>> & Events)
```

[Разбор связанной реализации](symbols-0961.md#sym-960655)

Комментарий исходника

```
Recursively counts all events in the tree
```

<a id="sym-960765"></a>

## SEventsTree::CreateSelectedEventsView

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 184 · prototype

```
UE_API void SEventsTree::CreateSelectedEventsView()
```

[Разбор связанной реализации](symbols-0961.md#sym-960656)

Комментарий исходника

```
Given the selected events from the bar graph creates a copy of the selection applying the current view and sorting mode
```

<a id="sym-960766"></a>

## SEventsTree::CreateSelectedEventsViewRecursively

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 187 · prototype

```
UE_API TSharedPtr<FVisualizerEvent> SEventsTree::CreateSelectedEventsViewRecursively(TSharedPtr<FVisualizerEvent> SourceEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960657)

Комментарий исходника

```
Helper function for creating a copy of the selected events in a hierarchy
```

<a id="sym-960767"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyAndFlatten

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 190 · prototype

```
UE_API void SEventsTree::CreateSelectedEventsViewRecursivelyAndFlatten(TSharedPtr<FVisualizerEvent> SourceEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960658)

Комментарий исходника

```
Helper function for creating a copy of the selected events and flattening the hierarchy
```

<a id="sym-960768"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyCoalesced

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 193 · prototype

```
UE_API void SEventsTree::CreateSelectedEventsViewRecursivelyCoalesced(TArray<TSharedPtr<FVisualizerEvent>> & SourceEvents,TArray<TSharedPtr<FVisualizerEvent>> & CopiedEvents,TSharedPtr<FVisualizerEvent> InParent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960659)

Комментарий исходника

```
Helper function for creating a copy of the selected events combining leaves with the same name
```

<a id="sym-960769"></a>

## SEventsTree::CreateSelectedEventsViewRecursivelyFlatCoalesced

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 196 · prototype

```
UE_API void SEventsTree::CreateSelectedEventsViewRecursivelyFlatCoalesced(TArray<TSharedPtr<FVisualizerEvent>> & SourceEvents)
```

[Разбор связанной реализации](symbols-0961.md#sym-960660)

Комментарий исходника

```
Helper function for creating a copy of the selected events combining leaves with the same name and flattening the hierarchy
```

<a id="sym-960770"></a>

## SEventsTree::CheckDurationUnits

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 199 · function

```
bool SEventsTree::CheckDurationUnits(EVisualizerTimeUnits::Type InUnits) const
```

AST · строки 199–202

```
201 Возвращает (InUnits == DurationUnits)
```

<a id="sym-960771"></a>

## SEventsTree::SetViewMode

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 209 · prototype

```
UE_API void SEventsTree::SetViewMode(EVisualizerViewMode::Type InMode)
```

[Разбор связанной реализации](symbols-0961.md#sym-960641)

Комментарий исходника

```
Sets the current view mode 

@param InMode New view mode
```

<a id="sym-960772"></a>

## SEventsTree::CheckViewMode

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 216 · function

```
bool SEventsTree::CheckViewMode(EVisualizerViewMode::Type InMode) const
```

AST · строки 216–219

```
218 Возвращает (ViewMode == InMode)
```

<a id="sym-960773"></a>

## SEventsTree::GetEventDuration

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 226 · prototype

```
UE_API double SEventsTree::GetEventDuration(double InDurationMs) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960639)

Комментарий исходника

```
Converts ms to currently selected time units.

@param InDurationMs duration time in ms.
```

<a id="sym-960774"></a>

## SEventsTree::OnFilterTextChanged

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 233 · prototype

```
UE_API void SEventsTree::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0961.md#sym-960661)

Комментарий исходника

```
Called by the editable text control when the filter text is changed by the user

@param	InFilterText	The new text
```

<a id="sym-960775"></a>

## SEventsTree::OnFilterTextCommitted

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 236 · prototype

```
UE_API void SEventsTree::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0961.md#sym-960662)

Комментарий исходника

```
Called by the editable text control when a user presses enter or commits their text change
```

<a id="sym-960776"></a>

## SEventsTree::FilterEvent

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 239 · function

```
bool SEventsTree::FilterEvent(TSharedPtr<FVisualizerEvent> InEvent) const
```

AST · строки 239–243

```
242 Возвращает InEvent->Children.Num() > 0 || FilterText.Len() == 0 || InEvent->EventName.StartsWith( FilterText )
```

<a id="sym-960777"></a>

## SEventsTree::GetDurationColumnTitle

Source/Developer/ProfileVisualizer/Public/SEventsTree.h, строка 246 · prototype

```
UE_API FText SEventsTree::GetDurationColumnTitle() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960635)

Комментарий исходника

```
Gets the currently selected time units text
```

<a id="sym-960778"></a>

## SGraphBar::DECLARE_DELEGATE_OneParam

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 25 · prototype

```
SGraphBar::DECLARE_DELEGATE_OneParam(FOnGeometryChanged,FGeometry)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGeometryChanged,FGeometry). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-960779"></a>

## SGraphBar::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 30 · function

```
SGraphBar::SLATE_BEGIN_ARGS(SGraphBar)
```

AST · строки 30–32

```
31 Инициализирует — : _OnSelectionChanged()
32 Пустое тело функции.
```

<a id="sym-960780"></a>

## SGraphBar::SLATE_EVENT

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 34 · prototype

```
SGraphBar::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-960781"></a>

## SGraphBar::OnPaint

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 48 · prototype

```
UE_API int32 SGraphBar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960664)

Комментарий исходника

```
SWidget interface
```

<a id="sym-960782"></a>

## SGraphBar::Tick

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 49 · prototype

```
UE_API void SGraphBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0961.md#sym-960665)

<a id="sym-960783"></a>

## SGraphBar::OnMouseButtonDown

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 50 · prototype

```
UE_API FReply SGraphBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960666)

<a id="sym-960784"></a>

## SGraphBar::OnMouseMove

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 51 · prototype

```
UE_API FReply SGraphBar::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960667)

<a id="sym-960785"></a>

## SGraphBar::ComputeDesiredSize

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 52 · prototype

```
UE_API FVector2D SGraphBar::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960668)

<a id="sym-960786"></a>

## SGraphBar::SetEvents

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 60 · prototype

```
UE_API void SGraphBar::SetEvents(const FVisualizerEventsArray & InEvents,double InStartTime,double InTotalTime)
```

[Разбор связанной реализации](symbols-0961.md#sym-960669)

Комментарий исходника

```
Adds profiler events to draw as bars

@param InEvent	Events to draw
```

<a id="sym-960787"></a>

## SGraphBar::SetZoom

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 67 · function

```
void SGraphBar::SetZoom(float InZoom)
```

AST · строки 67–70

```
69 Записывает в Zoom значение FMath::Max(InZoom, 1.0f)
```

<a id="sym-960788"></a>

## SGraphBar::SetOffset

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 77 · function

```
void SGraphBar::SetOffset(float InOffset)
```

Выполняет присваивание Offset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в Offset значение InOffset
```

<a id="sym-960789"></a>

## SGraphBar::GetOffset

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 87 · function

```
float SGraphBar::GetOffset() const
```

AST · строки 87–90

```
89 Возвращает Offset
```

<a id="sym-960790"></a>

## SGraphBar::GetEvents

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 97 · function

```
FVisualizerEventsArray & SGraphBar::GetEvents()
```

Границы Ctags · строки 97–100

```
99 Возвращает Events
```

<a id="sym-960791"></a>

## SGraphBar::CalculateEventGeometry

Source/Developer/ProfileVisualizer/Public/SGraphBar.h, строка 104 · function

```
bool SGraphBar::CalculateEventGeometry(FVisualizerEvent * InEvent,const FGeometry & InGeometry,float & OutStartX,float & OutEndX) const
```

AST · строки 104–115

```
106 Объявляет — const double SubPixelMinSize = 3.0;
107 Объявляет — const double EventStart = (InEvent->Start - StartTime) / TotalTime;
108 Объявляет — const double EventDuration = InEvent->Duration / TotalTime;
109 Объявляет — const double ClampedStart = FMath::Clamp( Offset + EventStart * Zoom, 0.0, 1.0 );
110 Объявляет — const double ClampedEnd = FMath::Clamp( Offset + (EventStart + EventDuration) * Zoom, 0.0, 1.0 );
111 Объявляет — const double ClampedSize = ClampedEnd - ClampedStart;
112 Записывает в OutStartX значение (float)( InGeometry.GetLocalSize().X * ClampedStart )
113 Записывает в OutEndX значение OutStartX + (float)FMath::Max( InGeometry.GetLocalSize().X * ClampedSize, ClampedEnd > 0.0f ? SubPixelMinSize : 0.0 )
114 Возвращает ClampedEnd > 0.0 && ClampedStart < 1.0
```

<a id="sym-960792"></a>

## STimeline::SLATE_BEGIN_ARGS

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 22 · function

```
STimeline::SLATE_BEGIN_ARGS(STimeline)
```

AST · строки 22–26

```
23 Инициализирует — : _MinValue( 0.0f ) , _MaxValue( 1.0f ) , _FixedLabelSpacing(1.0)
26 Пустое тело функции.
```

<a id="sym-960793"></a>

## STimeline::SLATE_ARGUMENT

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 29 · prototype

```
STimeline::SLATE_ARGUMENT(float,MinValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Minimum value on the timeline
```

<a id="sym-960794"></a>

## STimeline::OnPaint

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 47 · prototype

```
UE_API int32 STimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960701)

Комментарий исходника

```
SWidget interface
```

<a id="sym-960795"></a>

## STimeline::Tick

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 48 · prototype

```
UE_API void STimeline::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0961.md#sym-960702)

<a id="sym-960796"></a>

## STimeline::OnMouseButtonDown

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 49 · prototype

```
UE_API FReply STimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960703)

<a id="sym-960797"></a>

## STimeline::OnMouseMove

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 50 · prototype

```
UE_API FReply STimeline::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960704)

<a id="sym-960798"></a>

## STimeline::ComputeDesiredSize

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 51 · prototype

```
UE_API FVector2D STimeline::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960705)

<a id="sym-960799"></a>

## STimeline::SetZoom

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 59 · function

```
void STimeline::SetZoom(float InZoom)
```

AST · строки 59–62

```
61 Записывает в Zoom значение FMath::Max(InZoom, 1.0f)
```

<a id="sym-960800"></a>

## STimeline::GetZoom

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 64 · function

```
float STimeline::GetZoom()
```

AST · строки 64–67

```
66 Возвращает Zoom
```

<a id="sym-960801"></a>

## STimeline::SetOffset

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 73 · function

```
void STimeline::SetOffset(float InOffset)
```

Выполняет присваивание Offset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в Offset значение InOffset
```

<a id="sym-960802"></a>

## STimeline::GetOffset

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 83 · function

```
float STimeline::GetOffset() const
```

AST · строки 83–86

```
85 Возвращает Offset
```

<a id="sym-960803"></a>

## STimeline::SetMinMaxValues

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 94 · function

```
void STimeline::SetMinMaxValues(float InMin,float InMax)
```

AST · строки 94–98

```
96 Записывает в MinValue значение InMin
97 Записывает в MaxValue значение InMax
```

<a id="sym-960804"></a>

## STimeline::GetMinMaxValues

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 100 · function

```
void STimeline::GetMinMaxValues(float & InMin,float & InMax)
```

AST · строки 100–104

```
102 Записывает в InMin значение MinValue
103 Записывает в InMax значение MaxValue
```

<a id="sym-960805"></a>

## STimeline::SetDrawingGeometry

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 106 · function

```
void STimeline::SetDrawingGeometry(const FGeometry & Geometry)
```

Выполняет присваивание DrawingGeometry из Geometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в DrawingGeometry значение Geometry
```

<a id="sym-960806"></a>

## STimeline::GetDrawingGeometry

Source/Developer/ProfileVisualizer/Public/STimeline.h, строка 111 · function

```
FGeometry STimeline::GetDrawingGeometry() const
```

AST · строки 111–114

```
113 Возвращает DrawingGeometry
```

<a id="sym-960807"></a>

## FVisualizerEvent::FVisualizerEvent

Source/Developer/ProfileVisualizer/Public/VisualizerEvents.h, строка 75 · function

```
FVisualizerEvent::FVisualizerEvent(const double InStart,const double InDuration,const double InDurationMs,const int32 InCategory,const FString & InEventName)
```

AST · строки 75–85

```
76 Инициализирует — : Start( InStart ) , Duration( InDuration ) , DurationMs( InDurationMs ) , Category( InCategory ) , EventName( InEventName ) , IsSelected( false ) , ColorIndex( 0 )
84 Записывает в ColorIndex значение GetTypeHash( InEventName )
```

<a id="sym-960808"></a>

## FVisualizerEvent::LoadVisualizerEvent

Source/Developer/ProfileVisualizer/Public/VisualizerEvents.h, строка 87 · prototype

```
TSharedPtr<FVisualizerEvent> FVisualizerEvent::LoadVisualizerEvent(FArchive * Ar)
```

[Разбор связанной реализации](symbols-0961.md#sym-960707)

<a id="sym-960809"></a>

## FVisualizerEvent::SaveVisualizerEventRecursively

Source/Developer/ProfileVisualizer/Public/VisualizerEvents.h, строка 88 · prototype

```
void FVisualizerEvent::SaveVisualizerEventRecursively(FArchive * Ar,TSharedPtr<FVisualizerEvent> VisualizerEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960708)

<a id="sym-960810"></a>

## FVisualizerEvent::LoadVisualizerEventRecursively

Source/Developer/ProfileVisualizer/Public/VisualizerEvents.h, строка 91 · prototype

```
TSharedPtr<FVisualizerEvent> FVisualizerEvent::LoadVisualizerEventRecursively(FArchive * Ar,TSharedPtr<FVisualizerEvent> InParentEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960706)

<a id="sym-960811"></a>

## UE::FS3ClientCredentials::FS3ClientCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 25 · prototype

```
UE::FS3ClientCredentials::FS3ClientCredentials()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960812"></a>

## UE::FS3ClientCredentials::FS3ClientCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 33 · function

```
UE::FS3ClientCredentials::FS3ClientCredentials(const FString & InAccessKey,const FString & InSecretKey)
```

AST · строки 33–37

```
34 Инициализирует — : AccessKey(InAccessKey) , SecretKey(InSecretKey)
36 Пустое тело функции.
```

<a id="sym-960813"></a>

## UE::FS3ClientCredentials::FS3ClientCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 46 · function

```
UE::FS3ClientCredentials::FS3ClientCredentials(const FString & InAccessKey,const FString & InSecretKey,const FString & InSessionToken)
```

AST · строки 46–51

```
47 Инициализирует — : AccessKey(InAccessKey) , SecretKey(InSecretKey) , SessionToken(InSessionToken)
50 Пустое тело функции.
```

<a id="sym-960814"></a>

## UE::FS3ClientCredentials::FS3ClientCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 53 · prototype

```
UE::FS3ClientCredentials::FS3ClientCredentials(const FS3ClientCredentials & Other)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960815"></a>

## UE::FS3ClientCredentials::FS3ClientCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 54 · prototype

```
UE::FS3ClientCredentials::FS3ClientCredentials(FS3ClientCredentials &&)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960816"></a>

## UE::FS3ClientCredentials::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 55 · prototype

```
FS3ClientCredentials & UE::FS3ClientCredentials::operator =(const FS3ClientCredentials &)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-960817"></a>

## UE::FS3ClientCredentials::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 56 · prototype

```
FS3ClientCredentials & UE::FS3ClientCredentials::operator =(FS3ClientCredentials &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-960818"></a>

## UE::FS3ClientCredentials::IsValid

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 59 · prototype

```
bool UE::FS3ClientCredentials::IsValid() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960874)

Комментарий исходника

```
Returns whether the access and secret is is valid.
```

<a id="sym-960819"></a>

## UE::FS3ClientCredentials::GetAccessKey

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 61 · function

```
const FString & UE::FS3ClientCredentials::GetAccessKey() const
```

Границы Ctags · строки 61–61

```
61 Возвращает AccessKey
```

<a id="sym-960820"></a>

## UE::FS3ClientCredentials::GetSecretKey

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 63 · function

```
const FString & UE::FS3ClientCredentials::GetSecretKey() const
```

Границы Ctags · строки 63–63

```
63 Возвращает SecretKey
```

<a id="sym-960821"></a>

## UE::FS3ClientCredentials::GetSessionToken

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 65 · function

```
const FString & UE::FS3ClientCredentials::GetSessionToken() const
```

Границы Ctags · строки 65–65

```
65 Возвращает SessionToken
```

<a id="sym-960822"></a>

## UE::FS3CredentialsProfileStore::GetDefault

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 80 · prototype

```
UE_API FS3ClientCredentials UE::FS3CredentialsProfileStore::GetDefault() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960875)

Комментарий исходника

```
Returns the first credentials loaded into the profile store.
```

<a id="sym-960823"></a>

## UE::FS3CredentialsProfileStore::TryGetCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 82 · prototype

```
UE_API bool UE::FS3CredentialsProfileStore::TryGetCredentials(const FString & ProfileName,FS3ClientCredentials & OutCredentials) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960876)

Комментарий исходника

```
Get credentials for the specified profile name.
```

<a id="sym-960824"></a>

## UE::FS3CredentialsProfileStore::FromFile

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 84 · prototype

```
UE_API FS3CredentialsProfileStore UE::FS3CredentialsProfileStore::FromFile(const FString & FileName,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0961.md#sym-960877)

Комментарий исходника

```
Reads named credentials from an .ini file.
```

<a id="sym-960825"></a>

## UE::FS3Object::operator ==

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 102 · function

```
bool UE::FS3Object::operator ==(const FS3Object & RHS) const
```

Результат определяет оператор == для левого операнда Key и правого операнда RHS.Key.

AST · строки 102–102

```
102 Возвращает Key == RHS.Key
```

<a id="sym-960826"></a>

## UE::FS3Object::operator !=

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 103 · function

```
bool UE::FS3Object::operator !=(const FS3Object & RHS) const
```

AST · строки 103–103

```
103 Возвращает !operator==(RHS)
```

<a id="sym-960827"></a>

## UE::GetTypeHash

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 105 · function

```
uint32 UE::GetTypeHash(const FS3Object & Object)
```

Возвращает результат GetTypeHash с аргументами Object.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает GetTypeHash(Object.Key)
```

<a id="sym-960828"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 116 · prototype

```
UE::FS3Response::FS3Response()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960829"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 118 · prototype

```
UE::FS3Response::FS3Response(const FS3Response & Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960878)

<a id="sym-960830"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 119 · prototype

```
UE::FS3Response::FS3Response(FS3Response && Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960879)

<a id="sym-960831"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 121 · prototype

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,uint32 InApiStatusCode)
```

[Разбор связанной реализации](symbols-0961.md#sym-960880)

<a id="sym-960832"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 122 · prototype

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,uint32 InApiStatusCode,FSharedBuffer && InBody)
```

[Разбор связанной реализации](symbols-0961.md#sym-960881)

<a id="sym-960833"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 123 · prototype

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,FS3Response && Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960882)

<a id="sym-960834"></a>

## UE::FS3Response::~FS3Response

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 127 · prototype

```
UE::FS3Response::~FS3Response()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960835"></a>

## UE::FS3Response::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 129 · prototype

```
UE_API FS3Response & UE::FS3Response::operator =(const FS3Response & Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960883)

<a id="sym-960836"></a>

## UE::FS3Response::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 130 · prototype

```
UE_API FS3Response & UE::FS3Response::operator =(FS3Response && Other)
```

[Разбор связанной реализации](symbols-0961.md#sym-960884)

<a id="sym-960837"></a>

## UE::FS3Response::IsOk

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 133 · prototype

```
UE_API bool UE::FS3Response::IsOk() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960885)

Комментарий исходника

```
Returns whether the request is considered successful or not.
```

<a id="sym-960838"></a>

## UE::FS3Response::ToString

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 136 · prototype

```
UE_API FString UE::FS3Response::ToString() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960887)

Комментарий исходника

```
Returns the body as text.
```

<a id="sym-960839"></a>

## UE::FS3Response::GetBody

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 139 · prototype

```
UE_API FSharedBuffer UE::FS3Response::GetBody() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960886)

Комментарий исходника

```
Returns the body as a raw buffer
```

<a id="sym-960840"></a>

## UE::FS3Response::GetErrorResponse

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 146 · prototype

```
UE_API void UE::FS3Response::GetErrorResponse(FStringBuilderBase & OutErrorMsg) const
```

[Разбор связанной реализации](symbols-0961.md#sym-960888)

Комментарий исходника

```
Returns an error message comprised of the api/http status code and any error
that might have been returned as part of the response body.
If there response had no errors it the message will be "Success"
```

<a id="sym-960841"></a>

## UE::FS3Response::GetErrorStatus

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 152 · prototype

```
UE_API FString UE::FS3Response::GetErrorStatus() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960889)

Комментарий исходника

```
Returns a short error message comprised of the api/http status code
If there response had no errors it the message will be "Success"
```

<a id="sym-960842"></a>

## UE::FS3ListObjectResponse::FS3ListObjectResponse

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 223 · prototype

```
UE::FS3ListObjectResponse::FS3ListObjectResponse()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960843"></a>

## UE::FS3ListObjectResponse::FS3ListObjectResponse

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 225 · function

```
UE::FS3ListObjectResponse::FS3ListObjectResponse(FS3Response && Other)
```

AST · строки 225–227

```
226 Инициализирует — : FS3Response(MoveTemp(Other))
227 Пустое тело функции.
```

<a id="sym-960844"></a>

## UE::FS3ListObjectResponse::FS3ListObjectResponse

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 229 · function

```
UE::FS3ListObjectResponse::FS3ListObjectResponse(FS3Response && Other,FString && InBucketName,TArray<FS3Object> && InObjects,FString InNextMarker=FString (),bool bInIsTruncated=false)
```

AST · строки 229–235

```
230 Инициализирует — : FS3Response(MoveTemp(Other)) , BucketName(MoveTemp(InBucketName)) , Objects(MoveTemp(InObjects)) , NextMarker(MoveTemp(InNextMarker)) , bIsTruncated(bInIsTruncated)
235 Пустое тело функции.
```

<a id="sym-960845"></a>

## UE::FS3Client::FS3Client

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 270 · prototype

```
UE_API UE::FS3Client::FS3Client(const FS3ClientConfig & ClientConfig,const FS3ClientCredentials & BasicCredentials)
```

[Разбор связанной реализации](symbols-0961.md#sym-960922)

Комментарий исходника

```
Creates a new instance from the specified configuration and credentials.
```

<a id="sym-960846"></a>

## UE::FS3Client::FS3Client

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 271 · prototype

```
UE::FS3Client::FS3Client(const FS3Client &)
```

Явное объявление · строки 271–271

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-960847"></a>

## UE::FS3Client::FS3Client

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 272 · prototype

```
UE::FS3Client::FS3Client(FS3Client &&)
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-960848"></a>

## UE::FS3Client::~FS3Client

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 273 · prototype

```
UE_API UE::FS3Client::~FS3Client()
```

[Разбор связанной реализации](symbols-0961.md#sym-960923)

<a id="sym-960849"></a>

## UE::FS3Client::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 275 · prototype

```
FS3Client & UE::FS3Client::operator =(const FS3Client &)
```

Явное объявление · строки 275–275

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-960850"></a>

## UE::FS3Client::operator =

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 276 · prototype

```
FS3Client & UE::FS3Client::operator =(FS3Client &&)
```

Явное объявление · строки 276–276

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-960851"></a>

## UE::FS3Client::GetCredentials

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 279 · function

```
const FS3ClientCredentials & UE::FS3Client::GetCredentials() const
```

Границы Ctags · строки 279–279

```
279 Возвращает Credentials
```

<a id="sym-960852"></a>

## UE::FS3Client::GetConfig

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 281 · function

```
const FS3ClientConfig & UE::FS3Client::GetConfig() const
```

Границы Ctags · строки 281–281

```
281 Возвращает Config
```

<a id="sym-960853"></a>

## UE::FS3Client::GetObject

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 284 · prototype

```
UE_API FS3GetObjectResponse UE::FS3Client::GetObject(const FS3GetObjectRequest & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960926)

Комментарий исходника

```
Download an object associated with the specified request parameters.
```

<a id="sym-960854"></a>

## UE::FS3Client::HeadObject

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 286 · prototype

```
UE_API FS3HeadObjectResponse UE::FS3Client::HeadObject(const FS3HeadObjectRequest & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960927)

Комментарий исходника

```
Download object meta data.
```

<a id="sym-960855"></a>

## UE::FS3Client::ListObjects

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 288 · prototype

```
UE_API FS3ListObjectResponse UE::FS3Client::ListObjects(const FS3ListObjectsRequest & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960930)

Комментарий исходника

```
List all objects described by the specified request parameters.
```

<a id="sym-960856"></a>

## UE::FS3Client::PutObject

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 290 · prototype

```
UE_API FS3PutObjectResponse UE::FS3Client::PutObject(const FS3PutObjectRequest & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960928)

Комментарий исходника

```
Upload an object described by the specified request parameters.
```

<a id="sym-960857"></a>

## UE::FS3Client::TryPutObject

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 292 · prototype

```
UE_API FS3PutObjectResponse UE::FS3Client::TryPutObject(const FS3PutObjectRequest & Request,int32 MaxAttempts=3,float Delay=0.5f)
```

[Разбор связанной реализации](symbols-0961.md#sym-960929)

Комментарий исходника

```
Retries uploading an object until succeeded or max attempts has been reached.
```

<a id="sym-960858"></a>

## UE::FS3Client::DeleteObject

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 294 · prototype

```
UE_API FS3DeleteObjectResponse UE::FS3Client::DeleteObject(const FS3DeleteObjectRequest & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960932)

Комментарий исходника

```
Delete an object associated with the specified request parameters.
```

<a id="sym-960859"></a>

## UE::FS3Client::Setup

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 297 · prototype

```
UE_API void UE::FS3Client::Setup(FS3Request & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960924)

<a id="sym-960860"></a>

## UE::FS3Client::Teardown

Source/Developer/S3Client/Internal/S3/S3Client.h, строка 298 · prototype

```
UE_API void UE::FS3Client::Teardown(FS3Request & Request)
```

[Разбор связанной реализации](symbols-0961.md#sym-960925)

<a id="sym-960861"></a>

## IMPLEMENT_MODULE

Source/Developer/S3Client/Private/S3Client.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,S3Client)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-960862"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/S3Client/Private/S3Client.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogS3Client,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-960863"></a>

## UE::S3Client::DebugCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 50 · function

```
int UE::S3Client::DebugCallback(CURL * Handle,curl_infotype Type,char * Data,size_t Size,void * UserData)
```

AST · строки 50–71

```
52 Объявляет — FString Message(Size, Data);
53 Вызывает Message.TrimEndInline()
55 Выбор ветви — switch (Type)
57   Ветка CURLINFO_TEXT
58     Вызывает UE_LOGF(LogS3Client, Display, "Info: %ls", *Message)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка CURLINFO_HEADER_OUT
61     Вызывает UE_LOGF(LogS3Client, Display, "Send Header: %ls", *Message)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка CURLINFO_HEADER_IN
64     Вызывает UE_LOGF(LogS3Client, Display, "Recv Header: %ls", *Message)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка default
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает 0
```

<a id="sym-960864"></a>

## UE::S3Client::AppendUrl

Source/Developer/S3Client/Private/S3Client.cpp, строка 76 · function

```
FAnsiStringBuilderBase & UE::S3Client::AppendUrl(FAnsiStringBuilderBase & Url,const FString & Host,const FString & BucketName,const FString & Key)
```

Границы Ctags · строки 76–92

```
82 Вызывает check(!Host.IsEmpty() && !Key.IsEmpty())
84 Операция — Url << StringCast<ANSICHAR>(*Host)
85 Если (!BucketName.IsEmpty())
87   Операция — Url << "/" << StringCast<ANSICHAR>(*BucketName)
89 Операция — Url << "/" << StringCast<ANSICHAR>(*Key)
91 Возвращает Url
```

<a id="sym-960865"></a>

## UE::S3Client::FSHA256::FSHA256

Source/Developer/S3Client/Private/S3Client.cpp, строка 99 · prototype

```
UE::S3Client::FSHA256::FSHA256()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960866"></a>

## UE::S3Client::FSHA256::ToString

Source/Developer/S3Client/Private/S3Client.cpp, строка 101 · function

```
void UE::S3Client::FSHA256::ToString(FAnsiStringBuilderBase & Sb)
```

Передаёт управление UE::String::BytesToHexLower с аргументами Hash, Sb. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE::String::BytesToHexLower(Hash, Sb)
```

<a id="sym-960867"></a>

## UE::S3Client::Sha256

Source/Developer/S3Client/Private/S3Client.cpp, строка 109 · function

```
FSHA256 UE::S3Client::Sha256(const uint8 * Input,size_t InputLen)
```

AST · строки 109–114

```
111 Объявляет — FSHA256 Output;
112 Вызывает SHA256(Input, InputLen, Output.Hash)
113 Возвращает Output
```

<a id="sym-960868"></a>

## UE::S3Client::HmacSha256

Source/Developer/S3Client/Private/S3Client.cpp, строка 116 · function

```
FSHA256 UE::S3Client::HmacSha256(const uint8 * Input,size_t InputLen,const uint8 * Key,size_t KeyLen)
```

AST · строки 116–122

```
118 Объявляет — FSHA256 Output;
119 Объявляет — unsigned int OutputLen = 0;
120 Вызывает HMAC(EVP_sha256(), Key, KeyLen, (const unsigned char*)Input, InputLen, Output.Hash, &OutputLen)
121 Возвращает Output
```

<a id="sym-960869"></a>

## UE::S3Client::HmacSha256

Source/Developer/S3Client/Private/S3Client.cpp, строка 124 · function

```
FSHA256 UE::S3Client::HmacSha256(const char * Input,const uint8 * Key,size_t KeyLen)
```

AST · строки 124–127

```
126 Возвращает HmacSha256((const uint8*)Input, (size_t)FCStringAnsi::Strlen(Input), Key, KeyLen)
```

<a id="sym-960870"></a>

## UE::FCurlHandle::operator *

Source/Developer/S3Client/Private/S3Client.cpp, строка 134 · function

```
CURL * UE::FCurlHandle::operator *()
```

AST · строки 134–134

```
134 Возвращает Handle
```

<a id="sym-960871"></a>

## UE::FCurlHandle::operator CURL*

Source/Developer/S3Client/Private/S3Client.cpp, строка 135 · function

```
UE::FCurlHandle::operator CURL*()
```

Границы Ctags · строки 135–135

```
135 Возвращает Handle
```

<a id="sym-960872"></a>

## UE::UrlEncode

Source/Developer/S3Client/Private/S3Client.cpp, строка 142 · function

```
const ANSICHAR * UE::UrlEncode(FCurlHandle & Curl,FAnsiStringView String,FAnsiStringBuilderBase & Out)
```

AST · строки 142–152

```
144 Вызывает check(!String.IsEmpty())
146 Объявляет — ANSICHAR* Encoded = curl_easy_escape(Curl, *WriteToAnsiString<64>(String), String.Len());
147 Вызывает Out.Reset()
148 Вызывает Out.Append(Encoded, FCStringAnsi::Strlen(Encoded))
149 Вызывает curl_free(Encoded)
151 Возвращает Out.ToString()
```

<a id="sym-960873"></a>

## UE::GetAuthorizationHeader

Source/Developer/S3Client/Private/S3Client.cpp, строка 155 · function

```
const ANSICHAR * UE::GetAuthorizationHeader(FCurlHandle & Curl,const FS3Client & Client,const ANSICHAR * Verb,const ANSICHAR * RelativeUrl,const ANSICHAR * QueryString,const curl_slist * Headers,const ANSICHAR * Timestamp,const ANSICHAR * Digest,FAnsiStringBuilderBase & Out)
```

AST · строки 155–316

```
166 Объявляет — using namespace UE::S3Client;
172 Объявляет — const FS3ClientCredentials& Credentials = Client.GetCredentials();
173 Объявляет — const FS3ClientConfig& Config = Client.GetConfig();
176 Объявляет — TAnsiStringBuilder<128> CanonicalUrl;
177 Операция — CanonicalUrl << RelativeUrl
178 Если (const ANSICHAR* QuestionMark = FCStringAnsi::Strchr(RelativeUrl, '?'); QuestionMark != nullptr)
180   Вызывает CanonicalUrl.Reset()
181   Вызывает CanonicalUrl.Append(RelativeUrl, UE_PTRDIFF_TO_INT32(QuestionMark - RelativeUrl))
185 Объявляет — TAnsiStringBuilder<256> CanonicalHeaders;
186 Цикл — for (const curl_slist* Header = Headers; Header != nullptr; Header = Header->next)
188   Объявляет — const ANSICHAR* Colon = FCStringAnsi::Strchr(Header->data, ':');
189   Если (Colon != nullptr)
191     Цикл — for (const ANSICHAR* Char = Header->data; Char != Colon; Char++)
193       Вызывает CanonicalHeaders.AppendChar(FCharAnsi::ToLower(*Char))
195     Вызывает CanonicalHeaders.AppendChar(':')
197     Объявляет — const ANSICHAR* Value = Colon + 1;
198     Цикл с условием — while (*Value == ' ')
200       Операция — Value++
202     Цикл — for (; *Value != 0; Value++)
204       Вызывает CanonicalHeaders.AppendChar(*Value)
206     Вызывает CanonicalHeaders.AppendChar('\n')
211 Объявляет — TAnsiStringBuilder<256> SignedHeaders;
212 Цикл — for (const curl_slist* Header = Headers; Header != nullptr; Header = Header->next)
214   Объявляет — const ANSICHAR* Colon = FCStringAnsi::Strchr(Header->data, ':');
215   Если (Colon != nullptr)
217     Если (SignedHeaders.Len() > 0)
219       Вызывает SignedHeaders.AppendChar(';')
221     Цикл — for (const ANSICHAR* Char = Header->data; Char != Colon; Char++)
223       Вызывает SignedHeaders.AppendChar(FCharAnsi::ToLower(*Char))
230 Объявляет — TAnsiStringBuilder<128> CanonicalQueryString;
232 Объявляет — FAnsiStringView Query(QueryString);
233 Объявляет — bool bFirst = true;
234 Цикл с условием — while (!Query.IsEmpty())
236   Объявляет — FAnsiStringView Token = Query;
238   Объявляет — int32 Idx = MAX_int32;
239   Если (Query.FindChar(ANSICHAR('&'), Idx))
241     Вызывает Token.LeftInline(Idx)
242     Вызывает Query.RightChopInline(Idx + 1)
244   Иначе
246     Записывает в Query значение FAnsiStringView()
249   Записывает в Idx значение INDEX_NONE
250   Вызывает ensure(Token.FindChar(ANSICHAR('='), Idx))
252   Объявляет — FAnsiStringView Param = Token.Left(Idx);
253   Объявляет — FAnsiStringView Value = Token.RightChop(Idx + 1);
255   Если (!bFirst)
257     Вызывает CanonicalQueryString.AppendChar('&')
260   Объявляет — TAnsiStringBuilder<64> Tmp;
261   Вызывает CanonicalQueryString.Append(UrlEncode(Curl, Param, Tmp))
262   Вызывает CanonicalQueryString.AppendChar('=')
263   Вызывает CanonicalQueryString.Append(UrlEncode(Curl, Value, Tmp))
265   Записывает в bFirst значение false
270 Объявляет — TAnsiStringBuilder<1024> CanonicalRequest;
271 Вызывает CanonicalRequest.Append(Verb)
272 Вызывает CanonicalRequest.AppendChar('\n')
273 Вызывает CanonicalRequest.Append(CanonicalUrl)
274 Вызывает CanonicalRequest.AppendChar('\n')
275 Вызывает CanonicalRequest.Append(CanonicalQueryString)
276 Вызывает CanonicalRequest.AppendChar('\n')
277 Вызывает CanonicalRequest.Append(CanonicalHeaders)
278 Вызывает CanonicalRequest.AppendChar('\n')
279 Вызывает CanonicalRequest.Append(SignedHeaders)
280 Вызывает CanonicalRequest.AppendChar('\n')
281 Вызывает CanonicalRequest.Append(Digest)
284 Объявляет — TAnsiStringBuilder<32> DateString;
285 Цикл — for (int32 Idx = 0; Timestamp[Idx] != 0 && Timestamp[Idx] != 'T'; Idx++)
287   Вызывает DateString.AppendChar(Timestamp[Idx])
291 Объявляет — TAnsiStringBuilder<64> Key;
292 Вызывает Key.Appendf("AWS4%s", StringCast<ANSICHAR>(*Credentials.GetSecretKey()).Get())
294 Объявляет — FSHA256 DateHash = HmacSha256(*DateString, (const uint8*)*Key, Key.Len());
295 Объявляет — FSHA256 RegionHash = HmacSha256(StringCast<ANSICHAR>(*Config.Region).Get(), DateHash.Hash, sizeof(DateHash.Hash));
296 Объявляет — FSHA256 ServiceHash = HmacSha256("s3", RegionHash.Hash, sizeof(RegionHash.Hash));
297 Объявляет — FSHA256 SigningKeyHash = HmacSha256("aws4_request", ServiceHash.Hash, sizeof(ServiceHash.Hash));
300 Объявляет — TAnsiStringBuilder<64> DateRequest;
301 Вызывает DateRequest.Appendf("%s/%s/s3/aws4_request", *DateString, StringCast<ANSICHAR>(*Config.Region).Get())
303 Объявляет — TAnsiStringBuilder<32> CanonicalRequestSha256;
304 Вызывает Sha256((const uint8*)*CanonicalRequest, CanonicalRequest.Len()).ToString(CanonicalRequestSha256)
306 Объявляет — TAnsiStringBuilder<256> StringToSign;
307 Вызывает StringToSign.Appendf("AWS4-HMAC-SHA256\n%s\n%s\n%s", Timestamp, *DateRequest, *CanonicalRequestSha256)
309 Объявляет — TAnsiStringBuilder<32> Signature;
310 Вызывает HmacSha256(*StringToSign, SigningKeyHash.Hash, sizeof(SigningKeyHash.Hash)).ToString(Signature)
312 Вызывает Out.Appendf("Authorization: AWS4-HMAC-SHA256 Credential=%s/%s, SignedHeaders=%s, Signature=%s", StringCast<ANSICHAR>(*Credentials.GetAccessKey()).Get(), *DateRequest, *SignedHeaders, *Signature)
315 Возвращает Out.ToString()
```

<a id="sym-960874"></a>

## UE::FS3ClientCredentials::IsValid

Source/Developer/S3Client/Private/S3Client.cpp, строка 319 · function

```
bool UE::FS3ClientCredentials::IsValid() const
```

AST · строки 319–322

```
321 Возвращает AccessKey.Len() > 0 && SecretKey.Len() > 0
```

<a id="sym-960875"></a>

## UE::FS3CredentialsProfileStore::GetDefault

Source/Developer/S3Client/Private/S3Client.cpp, строка 325 · function

```
FS3ClientCredentials UE::FS3CredentialsProfileStore::GetDefault() const
```

AST · строки 325–333

```
327 Если (auto It = Credentials.CreateConstIterator(); It)
329   Возвращает It.Value()
332 Возвращает FS3ClientCredentials()
```

<a id="sym-960876"></a>

## UE::FS3CredentialsProfileStore::TryGetCredentials

Source/Developer/S3Client/Private/S3Client.cpp, строка 335 · function

```
bool UE::FS3CredentialsProfileStore::TryGetCredentials(const FString & ProfileName,FS3ClientCredentials & OutCredentials) const
```

AST · строки 335–344

```
337 Если (const FS3ClientCredentials* Entry = Credentials.Find(ProfileName))
339   Записывает в OutCredentials значение *Entry
340   Возвращает true
343 Возвращает false
```

<a id="sym-960877"></a>

## UE::FS3CredentialsProfileStore::FromFile

Source/Developer/S3Client/Private/S3Client.cpp, строка 346 · function

```
FS3CredentialsProfileStore UE::FS3CredentialsProfileStore::FromFile(const FString & FileName,FString * OutError)
```

AST · строки 346–376

```
348 Объявляет — FS3CredentialsProfileStore ProfileStore;
350 Объявляет — FConfigFile Config;
351 Вызывает Config.Read(FileName)
352 Перебор — for (auto KV : AsConst(Config))
354   Объявляет — const FString& ProfileName = KV.Key;
355   Объявляет — const FConfigSection& Section = KV.Value;
356   Объявляет — const FConfigValue* AccessKey = Section.Find(TEXT("aws_access_key_id"));
357   Объявляет — const FConfigValue* SecretKey = Section.Find(TEXT("aws_secret_access_key"));
359   Если (AccessKey && SecretKey)
361     Объявляет — FS3ClientCredentials Credentials;
362     Если (const FConfigValue* SessionToken = Section.Find(TEXT("aws_session_token")))
364       Записывает в Credentials значение FS3ClientCredentials(AccessKey->GetValue(), SecretKey->GetValue(), SessionToken->GetValue())
366     Иначе
368       Записывает в Credentials значение FS3ClientCredentials(AccessKey->GetValue(), SecretKey->GetValue())
371     Вызывает ProfileStore.Credentials.Add(ProfileName, MoveTemp(Credentials))
375 Возвращает ProfileStore
```

<a id="sym-960878"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Private/S3Client.cpp, строка 380 · prototype

```
UE::FS3Response::FS3Response(const FS3Response & Other)
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-960879"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Private/S3Client.cpp, строка 382 · function

```
UE::FS3Response::FS3Response(FS3Response && Other)
```

AST · строки 382–388

```
383 Инициализирует — : HttpStatusCode(Other.HttpStatusCode) , ApiStatusCode(Other.ApiStatusCode) , Body(MoveTemp(Other.Body))
386 Пустое тело функции.
```

<a id="sym-960880"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Private/S3Client.cpp, строка 390 · function

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,uint32 InApiStatusCode)
```

AST · строки 390–395

```
391 Инициализирует — : HttpStatusCode(InHttpStatusCode) , ApiStatusCode(InApiStatusCode)
393 Пустое тело функции.
```

<a id="sym-960881"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Private/S3Client.cpp, строка 397 · function

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,uint32 InApiStatusCode,FSharedBuffer && InBody)
```

AST · строки 397–403

```
398 Инициализирует — : HttpStatusCode(InHttpStatusCode) , ApiStatusCode(InApiStatusCode) , Body(MoveTemp(InBody))
401 Пустое тело функции.
```

<a id="sym-960882"></a>

## UE::FS3Response::FS3Response

Source/Developer/S3Client/Private/S3Client.cpp, строка 405 · function

```
UE::FS3Response::FS3Response(uint32 InHttpStatusCode,FS3Response && Other)
```

AST · строки 405–411

```
406 Инициализирует — : HttpStatusCode(InHttpStatusCode) , ApiStatusCode(Other.ApiStatusCode) , Body(MoveTemp(Other.Body))
409 Пустое тело функции.
```

<a id="sym-960883"></a>

## UE::FS3Response::operator =

Source/Developer/S3Client/Private/S3Client.cpp, строка 413 · prototype

```
FS3Response & UE::FS3Response::operator =(const FS3Response & Other)
```

Явное объявление · строки 413–413

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-960884"></a>

## UE::FS3Response::operator =

Source/Developer/S3Client/Private/S3Client.cpp, строка 415 · function

```
FS3Response & UE::FS3Response::operator =(FS3Response && Other)
```

Границы Ctags · строки 415–422

```
417 Записывает в HttpStatusCode значение Other.HttpStatusCode
418 Записывает в ApiStatusCode значение Other.ApiStatusCode
419 Записывает в Body значение MoveTemp(Other.Body)
421 Возвращает *this
```

<a id="sym-960885"></a>

## UE::FS3Response::IsOk

Source/Developer/S3Client/Private/S3Client.cpp, строка 424 · function

```
bool UE::FS3Response::IsOk() const
```

AST · строки 424–427

```
426 Возвращает ApiStatusCode == CURLE_OK && HttpStatusCode > 199 && HttpStatusCode < 299
```

<a id="sym-960886"></a>

## UE::FS3Response::GetBody

Source/Developer/S3Client/Private/S3Client.cpp, строка 429 · function

```
FSharedBuffer UE::FS3Response::GetBody() const
```

AST · строки 429–432

```
431 Возвращает Body
```

<a id="sym-960887"></a>

## UE::FS3Response::ToString

Source/Developer/S3Client/Private/S3Client.cpp, строка 434 · function

```
FString UE::FS3Response::ToString() const
```

AST · строки 434–439

```
436 Возвращает Body.GetSize() > 0 ? FString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(Body.GetData()), static_cast<int32>(Body.GetSize())) : FString()
```

<a id="sym-960888"></a>

## UE::FS3Response::GetErrorResponse

Source/Developer/S3Client/Private/S3Client.cpp, строка 441 · function

```
void UE::FS3Response::GetErrorResponse(FStringBuilderBase & OutErrorMsg) const
```

AST · строки 441–491

```
443 Вызывает OutErrorMsg.Reset()
445 Если (IsOk())
447   Операция — OutErrorMsg << TEXT("Successs")
448   Завершает вызов без значения
451 Если (ApiStatusCode != CURLE_OK)
453   Операция — OutErrorMsg << curl_easy_strerror(static_cast<CURLcode>(ApiStatusCode))
455 Иначе
457   Операция — OutErrorMsg << TEXT("StatusCode: ") << HttpStatusCode << TEXT("Error: ")
459   Объявляет — const FString BodyResponseString = ToString();
461   Объявляет — FXmlFile XmlFile;
462   Если (!XmlFile.LoadFile(BodyResponseString, EConstructMethod::ConstructFromBuffer))
464     Операция — OutErrorMsg << TEXT("Unknown")
465     Завершает вызов без значения
468   Объявляет — const FXmlNode* RootNode = XmlFile.GetRootNode();
469   Если (!RootNode)
471     Операция — OutErrorMsg << TEXT("Unknown")
472     Завершает вызов без значения
475   Объявляет — const FXmlNode* CodeNode = RootNode->FindChildNode(TEXT("Code"));
476   Если (!CodeNode)
478     Операция — OutErrorMsg << TEXT("Unknown")
479     Завершает вызов без значения
482   Объявляет — const FXmlNode* MessageNode = RootNode->FindChildNode(TEXT("Message"));
483   Если (!MessageNode)
485     Операция — OutErrorMsg << TEXT("Unknown")
486     Завершает вызов без значения
489   Операция — OutErrorMsg << CodeNode->GetContent() << TEXT(": ") << MessageNode->GetContent()
```

<a id="sym-960889"></a>

## UE::FS3Response::GetErrorStatus

Source/Developer/S3Client/Private/S3Client.cpp, строка 493 · function

```
FString UE::FS3Response::GetErrorStatus() const
```

AST · строки 493–511

```
495 Объявляет — TStringBuilder<256> ErrorStatus;
497 Если (IsOk())
499   Операция — ErrorStatus << TEXT("Successs")
501 Иначе
501   Если (ApiStatusCode != CURLE_OK)
503     Операция — ErrorStatus << curl_easy_strerror(static_cast<CURLcode>(ApiStatusCode))
505   Иначе
507     Операция — ErrorStatus << TEXT("StatusCode: ") << HttpStatusCode << TEXT("Error: ")
510 Возвращает FString(ErrorStatus)
```

<a id="sym-960890"></a>

## UE::FS3Client::FConnectionPool::FConnectionPool

Source/Developer/S3Client/Private/S3Client.cpp, строка 517 · prototype

```
UE::FS3Client::FConnectionPool::FConnectionPool()
```

[Разбор связанной реализации](symbols-0961.md#sym-960895)

<a id="sym-960891"></a>

## UE::FS3Client::FConnectionPool::~FConnectionPool

Source/Developer/S3Client/Private/S3Client.cpp, строка 518 · prototype

```
UE::FS3Client::FConnectionPool::~FConnectionPool()
```

[Разбор связанной реализации](symbols-0961.md#sym-960896)

<a id="sym-960892"></a>

## UE::FS3Client::FConnectionPool::Alloc

Source/Developer/S3Client/Private/S3Client.cpp, строка 520 · prototype

```
FCurlHandle UE::FS3Client::FConnectionPool::Alloc()
```

[Разбор связанной реализации](symbols-0961.md#sym-960897)

<a id="sym-960893"></a>

## UE::FS3Client::FConnectionPool::Free

Source/Developer/S3Client/Private/S3Client.cpp, строка 521 · prototype

```
void UE::FS3Client::FConnectionPool::Free(FCurlHandle Handle)
```

[Разбор связанной реализации](symbols-0961.md#sym-960898)

<a id="sym-960894"></a>

## UE::FS3Client::FConnectionPool::Empty

Source/Developer/S3Client/Private/S3Client.cpp, строка 522 · prototype

```
void UE::FS3Client::FConnectionPool::Empty()
```

[Разбор связанной реализации](symbols-0961.md#sym-960899)

<a id="sym-960895"></a>

## UE::FS3Client::FConnectionPool::FConnectionPool

Source/Developer/S3Client/Private/S3Client.cpp, строка 530 · function

```
UE::FS3Client::FConnectionPool::FConnectionPool()
```

Границы Ctags · строки 530–532

```
531 Пустое тело функции.
```

<a id="sym-960896"></a>

## UE::FS3Client::FConnectionPool::~FConnectionPool

Source/Developer/S3Client/Private/S3Client.cpp, строка 534 · function

```
UE::FS3Client::FConnectionPool::~FConnectionPool()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 534–537

```
536 Вызывает Empty()
```

<a id="sym-960897"></a>

## UE::FS3Client::FConnectionPool::Alloc

Source/Developer/S3Client/Private/S3Client.cpp, строка 539 · function

```
FCurlHandle UE::FS3Client::FConnectionPool::Alloc()
```

Границы Ctags · строки 539–557

```
541 Объявляет — FScopeLock _(&PoolCS);
543 Если (FreeList.Num() > 0)
545   Объявляет — const int32 PoolIndex = FreeList.Pop();
546   Возвращает Pool[PoolIndex]
548 Иначе
550   Объявляет — const int32 PoolIndex = Pool.Add();
551   Объявляет — FCurlHandle& CurlHandle = Pool[PoolIndex];
552   Записывает в CurlHandle.Handle значение curl_easy_init()
553   Записывает в CurlHandle.PoolIndex значение PoolIndex
555   Возвращает CurlHandle
```

<a id="sym-960898"></a>

## UE::FS3Client::FConnectionPool::Free

Source/Developer/S3Client/Private/S3Client.cpp, строка 559 · function

```
void UE::FS3Client::FConnectionPool::Free(FCurlHandle CurlHandle)
```

Границы Ctags · строки 559–566

```
561 Вызывает check(CurlHandle.Handle != nullptr)
562 Вызывает curl_easy_reset(CurlHandle.Handle)
564 Объявляет — FScopeLock _(&PoolCS);
565 Вызывает FreeList.Add(CurlHandle.PoolIndex)
```

<a id="sym-960899"></a>

## UE::FS3Client::FConnectionPool::Empty

Source/Developer/S3Client/Private/S3Client.cpp, строка 568 · function

```
void UE::FS3Client::FConnectionPool::Empty()
```

Границы Ctags · строки 568–581

```
570 Объявляет — FScopeLock _(&PoolCS);
572 Цикл — for (int32 PoolIndex = 0; PoolIndex < Pool.Num(); ++PoolIndex)
574   Объявляет — FCurlHandle& CurlHandle = Pool[PoolIndex];
575   Вызывает check(CurlHandle.Handle != nullptr)
576   Вызывает curl_easy_cleanup(CurlHandle.Handle)
579 Вызывает Pool.Empty()
580 Вызывает FreeList.Empty()
```

<a id="sym-960900"></a>

## UE::FS3Client::FS3Request::FS3Request

Source/Developer/S3Client/Private/S3Client.cpp, строка 596 · prototype

```
UE::FS3Client::FS3Request::FS3Request(FS3Client & S3Client)
```

[Разбор связанной реализации](symbols-0961.md#sym-960911)

<a id="sym-960901"></a>

## UE::FS3Client::FS3Request::~FS3Request

Source/Developer/S3Client/Private/S3Client.cpp, строка 597 · prototype

```
UE::FS3Client::FS3Request::~FS3Request()
```

[Разбор связанной реализации](symbols-0961.md#sym-960912)

<a id="sym-960902"></a>

## UE::FS3Client::FS3Request::Perform

Source/Developer/S3Client/Private/S3Client.cpp, строка 599 · prototype

```
FS3Response UE::FS3Client::FS3Request::Perform(EMethod Method,const ANSICHAR * Url,FSharedBuffer Body)
```

[Разбор связанной реализации](symbols-0961.md#sym-960913)

<a id="sym-960903"></a>

## UE::FS3Client::FS3Request::StatusCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 602 · prototype

```
int UE::FS3Client::FS3Request::StatusCallback(void * Ptr,curl_off_t TotalDownloadSize,curl_off_t CurrentDownloadSize,curl_off_t TotalUploadSize,curl_off_t CurrentUploadSize)
```

[Разбор связанной реализации](symbols-0961.md#sym-960914)

<a id="sym-960904"></a>

## UE::FS3Client::FS3Request::WriteHeadersCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 603 · prototype

```
size_t UE::FS3Client::FS3Request::WriteHeadersCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0961.md#sym-960915)

<a id="sym-960905"></a>

## UE::FS3Client::FS3Request::ReadBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 604 · prototype

```
size_t UE::FS3Client::FS3Request::ReadBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0961.md#sym-960916)

<a id="sym-960906"></a>

## UE::FS3Client::FS3Request::WriteBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 605 · prototype

```
size_t UE::FS3Client::FS3Request::WriteBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-0961.md#sym-960918)

<a id="sym-960907"></a>

## UE::FS3Client::FS3Request::SeekBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 606 · prototype

```
size_t UE::FS3Client::FS3Request::SeekBodyCallback(void * UserData,curl_off_t Offset,int Origin)
```

[Разбор связанной реализации](symbols-0961.md#sym-960917)

<a id="sym-960908"></a>

## UE::FS3Client::FS3Request::SslCertVerify

Source/Developer/S3Client/Private/S3Client.cpp, строка 607 · prototype

```
int UE::FS3Client::FS3Request::SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

[Разбор связанной реализации](symbols-0961.md#sym-960919)

<a id="sym-960909"></a>

## UE::FS3Client::FS3Request::SslContextCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 608 · prototype

```
CURLcode UE::FS3Client::FS3Request::SslContextCallback(CURL * curl,void * sslctx,void * parm)
```

[Разбор связанной реализации](symbols-0961.md#sym-960920)

<a id="sym-960910"></a>

## UE::FS3Client::FS3Request::LexToString

Source/Developer/S3Client/Private/S3Client.cpp, строка 609 · prototype

```
const ANSICHAR * UE::FS3Client::FS3Request::LexToString(EMethod Method)
```

[Разбор связанной реализации](symbols-0961.md#sym-960921)

<a id="sym-960911"></a>

## UE::FS3Client::FS3Request::FS3Request

Source/Developer/S3Client/Private/S3Client.cpp, строка 621 · function

```
UE::FS3Client::FS3Request::FS3Request(FS3Client & S3Client)
```

Передаёт управление Client.Setup с аргументами *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 621–625

```
624 Вызывает Client.Setup(*this)
```

<a id="sym-960912"></a>

## UE::FS3Client::FS3Request::~FS3Request

Source/Developer/S3Client/Private/S3Client.cpp, строка 627 · function

```
UE::FS3Client::FS3Request::~FS3Request()
```

Передаёт управление Client.Teardown с аргументами *this. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 627–630

```
629 Вызывает Client.Teardown(*this)
```

<a id="sym-960913"></a>

## UE::FS3Client::FS3Request::Perform

Source/Developer/S3Client/Private/S3Client.cpp, строка 632 · function

```
FS3Response UE::FS3Client::FS3Request::Perform(EMethod Method,const ANSICHAR * Url,FSharedBuffer Body)
```

Границы Ctags · строки 632–794

```
634 Объявляет — using namespace UE::S3Client;
636 Записывает в RequestBody значение Body
637 Объявляет — const uint64 ContentLength = Body.GetSize();
638 Вызывает check((Method == EMethod::Get || Method == EMethod::Head || Method == EMethod::Delete) || ContentLength > 0)
641 Объявляет — const ANSICHAR* ProtocolEnd = FCStringAnsi::Strchr(Url, ':');
642 Вызывает check(ProtocolEnd != nullptr && *(ProtocolEnd + 1) == '/' && *(ProtocolEnd + 2) == '/')
644 Объявляет — const ANSICHAR* UrlHost = ProtocolEnd + 3;
645 Объявляет — const ANSICHAR* UrlHostEnd = FCStringAnsi::Strchr(UrlHost, '/');
646 Вызывает check(UrlHostEnd != nullptr)
648 Вызывает Host.Append(UrlHost, UE_PTRDIFF_TO_INT32(UrlHostEnd - UrlHost))
649 Вызывает Domain.Append(Url, UE_PTRDIFF_TO_INT32(UrlHostEnd - Url))
651 Объявляет — const ANSICHAR* QueryString = "";
652 Если (const ANSICHAR* QueryStringStart = FCStringAnsi::Strchr(Url, '?'))
654   Записывает в QueryString значение QueryStringStart + 1
658 Объявляет — FDateTime Timestamp = FDateTime::UtcNow();
659 Объявляет — TAnsiStringBuilder<64> TimeString;
660 Вызывает TimeString.Appendf("%04d%02d%02dT%02d%02d%02dZ", Timestamp.GetYear(), Timestamp.GetMonth(), Timestamp.GetDay(), Timestamp.GetHour(), Timestamp.GetMinute(), Timestamp.GetSecond())
663 Объявляет — TAnsiStringBuilder<64> PayloadSha256;
664 Если (Body.GetSize() > 0)
666   Вызывает Sha256(reinterpret_cast<const uint8*>(Body.GetData()), Body.GetSize()).ToString(PayloadSha256)
668 Иначе
670   Вызывает Sha256(nullptr, 0).ToString(PayloadSha256)
674 Объявляет — TAnsiStringBuilder<1024> AuthHeader;
675 Объявляет — curl_slist* CurlHeaders = nullptr;
676 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<128>("Host: ", *Host))
677 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<128>("x-amz-content-sha256: ", *PayloadSha256))
678 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<128>("x-amz-date: ", *TimeString))
680 Если (!Client.Credentials.GetSessionToken().IsEmpty())
682   Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<512>("x-amz-security-token: ", *Client.Credentials.GetSessionToken()))
685 Объявляет — const ANSICHAR* MethodString = LexToString(Method);
686 Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, GetAuthorizationHeader(Curl, Client, MethodString, UrlHostEnd, QueryString, CurlHeaders, *TimeString, *PayloadSha256, AuthHeader))
689 Если (Method == EMethod::Put)
691   Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<32>("Content-Length: ", ContentLength))
692   Записывает в CurlHeaders значение curl_slist_append(CurlHeaders, *WriteToAnsiString<64>("Content-Type: ", "application/octet-stream"))
696 Вызывает curl_easy_reset(Curl)
698 Ветка препроцессора — #if UE_ENABLE_S3_DEBUGGING
699   Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGFUNCTION, S3Client::DebugCallback)
700   Вызывает curl_easy_setopt(Curl, CURLOPT_DEBUGDATA, nullptr)
701   Вызывает curl_easy_setopt(Curl, CURLOPT_VERBOSE, 1L)
704 Если (Method == EMethod::Get || Method == EMethod::Head)
706   Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPGET, 1L)
707   Если (Method == EMethod::Head)
709     Вызывает curl_easy_setopt(Curl, CURLOPT_NOBODY, 1L)
712 Иначе
712   Если (Method == EMethod::Put)
714     Вызывает curl_easy_setopt(Curl, CURLOPT_UPLOAD, 1L)
715     Вызывает curl_easy_setopt(Curl, CURLOPT_INFILESIZE, ContentLength)
716     Вызывает curl_easy_setopt(Curl, CURLOPT_READDATA, this)
717     Вызывает curl_easy_setopt(Curl, CURLOPT_READFUNCTION, &ReadBodyCallback)
718     Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKDATA, this)
719     Вызывает curl_easy_setopt(Curl, CURLOPT_SEEKFUNCTION, &SeekBodyCallback)
721   Иначе
723     Вызывает check(Method == EMethod::Delete)
724     Вызывает curl_easy_setopt(Curl, CURLOPT_CUSTOMREQUEST, "DELETE")
727 Вызывает curl_easy_setopt(Curl, CURLOPT_FOLLOWLOCATION, 1L)
728 Вызывает curl_easy_setopt(Curl, CURLOPT_NOSIGNAL, 1L)
729 Вызывает curl_easy_setopt(Curl, CURLOPT_URL, Url)
732 Вызывает curl_easy_setopt(Curl, CURLOPT_HTTPHEADER, CurlHeaders)
733 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, CurlHeaders)
736 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, this)
737 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERFUNCTION, &WriteHeadersCallback)
738 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEDATA, this)
739 Вызывает curl_easy_setopt(Curl, CURLOPT_WRITEFUNCTION, &WriteBodyCallback)
742 Объявляет — ANSICHAR ErrorBuffer[CURL_ERROR_SIZE] = {0};
743 Вызывает curl_easy_setopt(Curl, CURLOPT_ERRORBUFFER, ErrorBuffer)
746 Вызывает curl_easy_setopt(Curl, CURLOPT_USE_SSL, CURLUSESSL_ALL)
747 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_VERIFYPEER, 1)
748 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_VERIFYHOST, 1)
749 Вызывает curl_easy_setopt(Curl, CURLOPT_SSLCERTTYPE, "PEM")
752 Вызывает curl_easy_setopt(Curl, CURLOPT_CAINFO, nullptr)
753 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_FUNCTION, *SslContextCallback)
754 Вызывает curl_easy_setopt(Curl, CURLOPT_SSL_CTX_DATA, this)
757 Объявляет — CURLcode CurlResult = curl_easy_perform(Curl);
760 Вызывает curl_slist_free_all(CurlHeaders)
761 Вызывает curl_easy_setopt(Curl, CURLOPT_HEADERDATA, nullptr)
764 Объявляет — long ResponseCode = 0;
765 Если (CurlResult == CURLE_OK)
767   Записывает в CurlResult значение curl_easy_getinfo(Curl, CURLINFO_RESPONSE_CODE, &ResponseCode)
770 Если (CurlResult != CURLE_OK)
772   Вызывает UE_LOGF(LogS3Client, Error, "%s", ErrorBuffer)
775 Объявляет — const char* ErrorMsg = curl_easy_strerror(CurlResult);
777 Если (const uint64 Size = ResponseBody.TotalSize(); Size > 0)
779   Возвращает FS3Response { static_cast<uint32>(ResponseCode), static_cast<uint32>(CurlResult), FSharedBuffer::TakeOwnership(ResponseBody.ReleaseOwnership(), Size, FMemory::Free) }
786 Иначе
788   Возвращает FS3Response { static_cast<uint32>(ResponseCode), static_cast<uint32>(CurlResult) }
```

<a id="sym-960914"></a>

## UE::FS3Client::FS3Request::StatusCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 796 · function

```
int UE::FS3Client::FS3Request::StatusCallback(void * Ptr,curl_off_t TotalDownloadSize,curl_off_t CurrentDownloadSize,curl_off_t TotalUploadSize,curl_off_t CurrentUploadSize)
```

Границы Ctags · строки 796–799

```
798 Возвращает 0
```

<a id="sym-960915"></a>

## UE::FS3Client::FS3Request::WriteHeadersCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 801 · function

```
size_t UE::FS3Client::FS3Request::WriteHeadersCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 801–811

```
803 Объявляет — const size_t WriteSize = SizeInBlocks * BlockSizeInBytes;
804 Если (WriteSize > 0)
806   Объявляет — FS3Client::FS3Request& Request = *static_cast<FS3Client::FS3Request*>(UserData);
807   Вызывает Request.ResponseHeader.Append((const ANSICHAR*)Ptr, WriteSize)
808   Возвращает WriteSize
810 Возвращает 0
```

<a id="sym-960916"></a>

## UE::FS3Client::FS3Request::ReadBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 813 · function

```
size_t UE::FS3Client::FS3Request::ReadBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 813–829

```
815 Объявляет — FS3Client::FS3Request& Request = *static_cast<FS3Client::FS3Request*>(UserData);
816 Вызывает check(Request.RequestBody.GetSize() > 0)
818 Объявляет — const uint8* RequestBody = reinterpret_cast<const uint8*>(Request.RequestBody.GetData());
819 Объявляет — const size_t RequestBodySize = static_cast<size_t>(Request.RequestBody.GetSize());
821 Объявляет — const size_t Offset = Request.BytesSent;
822 Объявляет — const size_t ReadSize = FMath::Min(RequestBodySize - Offset, SizeInBlocks * BlockSizeInBytes);
823 Вызывает check(RequestBodySize >= Offset + ReadSize)
825 Вызывает FMemory::Memcpy(Ptr, RequestBody + Offset, ReadSize)
826 Обновляет Request.BytesSent операцией += с ReadSize
828 Возвращает ReadSize
```

<a id="sym-960917"></a>

## UE::FS3Client::FS3Request::SeekBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 831 · function

```
size_t UE::FS3Client::FS3Request::SeekBodyCallback(void * UserData,curl_off_t Offset,int Origin)
```

Границы Ctags · строки 831–853

```
833 Объявляет — auto& Request = *static_cast<FS3Client::FS3Request*>(UserData);
835 Объявляет — uint64 Size = Request.RequestBody.GetSize();
836 Объявляет — uint64 Position = Request.BytesSent;
838 Выбор ветви — switch (Origin)
840   Ветка SEEK_SET
840     Записывает в Position значение Offset
840     Выходит из ближайшего цикла или switch — break;
841   Ветка SEEK_CUR
841     Записывает в Position значение Position + Offset
841     Выходит из ближайшего цикла или switch — break;
842   Ветка SEEK_END
842     Записывает в Position значение Size + Offset
842     Выходит из ближайшего цикла или switch — break;
843   Ветка default
843     Возвращает CURL_SEEKFUNC_FAIL
846 Если (Position > Size)
848   Возвращает CURL_SEEKFUNC_FAIL
851 Записывает в Request.BytesSent значение Position
852 Возвращает CURL_SEEKFUNC_OK
```

<a id="sym-960918"></a>

## UE::FS3Client::FS3Request::WriteBodyCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 855 · function

```
size_t UE::FS3Client::FS3Request::WriteBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

Границы Ctags · строки 855–897

```
857 Объявляет — const size_t WriteSize = SizeInBlocks * BlockSizeInBytes;
858 Если (WriteSize > 0)
860   Объявляет — FS3Client::FS3Request& Request = *static_cast<FS3Client::FS3Request*>(UserData);
864   Если (Request.ResponseBody.Tell() == 0)
866     Объявляет — static const ANSICHAR Prefix[] = "Content-Length: ";
867     Объявляет — static const size_t PrefixLen = UE_ARRAY_COUNT(Prefix) - 1;
869     Цикл — for(const ANSICHAR* Header = *Request.ResponseHeader;;Header++)
872       Если (FCStringAnsi::Strnicmp(Header, Prefix, PrefixLen) == 0)
874         Объявляет — const size_t ContentLength = (size_t)atol(Header + PrefixLen);
875         Если (ContentLength > 0u)
877           Вызывает Request.ResponseBody.Reserve(ContentLength)
879         Выходит из ближайшего цикла или switch — break;
883       Записывает в Header значение FCStringAnsi::Strchr(Header, '\n')
884       Если (Header == nullptr)
886         Выходит из ближайшего цикла или switch — break;
891   Вызывает Request.ResponseBody.Serialize(Ptr, WriteSize)
893   Возвращает WriteSize
896 Возвращает 0
```

<a id="sym-960919"></a>

## UE::FS3Client::FS3Request::SslCertVerify

Source/Developer/S3Client/Private/S3Client.cpp, строка 899 · function

```
int UE::FS3Client::FS3Request::SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

Границы Ctags · строки 899–917

```
901 Если (PreverifyOk == 1)
903   Объявляет — SSL* Handle = static_cast<SSL*>(X509_STORE_CTX_get_ex_data(Context, SSL_get_ex_data_X509_STORE_CTX_idx()));
904   Вызывает check(Handle)
906   Объявляет — SSL_CTX* SslContext = SSL_get_SSL_CTX(Handle);
907   Вызывает check(SslContext)
909   Объявляет — FS3Client::FS3Request& Request = *static_cast<FS3Client::FS3Request*>(SSL_CTX_get_app_data(SslContext));
910   Если (!FSslModule::Get().GetCertificateManager().VerifySslCertificates(Context, *Request.Domain))
912     Записывает в PreverifyOk значение 0
916 Возвращает PreverifyOk
```

<a id="sym-960920"></a>

## UE::FS3Client::FS3Request::SslContextCallback

Source/Developer/S3Client/Private/S3Client.cpp, строка 919 · function

```
CURLcode UE::FS3Client::FS3Request::SslContextCallback(CURL * curl,void * sslctx,void * param)
```

Границы Ctags · строки 919–930

```
921 Объявляет — SSL_CTX* Context = static_cast<SSL_CTX*>(sslctx);
922 Объявляет — const ISslCertificateManager& CertificateManager = FSslModule::Get().GetCertificateManager();
924 Вызывает CertificateManager.AddCertificatesToSslContext(Context)
925 Вызывает SSL_CTX_set_verify(Context, SSL_CTX_get_verify_mode(Context), SslCertVerify)
926 Вызывает SSL_CTX_set_app_data(Context, param)
929 Возвращает CURLE_OK
```

<a id="sym-960921"></a>

## UE::FS3Client::FS3Request::LexToString

Source/Developer/S3Client/Private/S3Client.cpp, строка 932 · function

```
const ANSICHAR * UE::FS3Client::FS3Request::LexToString(EMethod Method)
```

Границы Ctags · строки 932–948

```
934 Выбор ветви — switch(Method)
936   Ветка EMethod::Get
937     Возвращает "GET"
938   Ветка EMethod::Put
939     Возвращает "PUT"
940   Ветка EMethod::Delete
941     Возвращает "DELETE"
942   Ветка EMethod::Head
943     Возвращает "HEAD"
944   Ветка default
945     Вызывает check(false)
946     Возвращает nullptr
```

<a id="sym-960922"></a>

## UE::FS3Client::FS3Client

Source/Developer/S3Client/Private/S3Client.cpp, строка 951 · function

```
UE::FS3Client::FS3Client(const FS3ClientConfig & ClientConfig,const FS3ClientCredentials & ClientCredentials)
```

AST · строки 951–961

```
952 Инициализирует — : Config(ClientConfig) , Credentials(ClientCredentials)
955 Записывает в ConnectionPool значение MakeUnique<FS3Client::FConnectionPool>()
957 Если (!Config.Region.IsEmpty())
959   Записывает в Config.ServiceUrl значение TEXT("https://s3.amazonaws.com")
```

<a id="sym-960923"></a>

## UE::FS3Client::~FS3Client

Source/Developer/S3Client/Private/S3Client.cpp, строка 963 · function

```
UE::FS3Client::~FS3Client()
```

AST · строки 963–965

```
964 Пустое тело функции.
```

<a id="sym-960924"></a>

## UE::FS3Client::Setup

Source/Developer/S3Client/Private/S3Client.cpp, строка 967 · function

```
void UE::FS3Client::Setup(FS3Request & Request)
```

AST · строки 967–970

```
969 Записывает в Request.Curl значение ConnectionPool->Alloc()
```

<a id="sym-960925"></a>

## UE::FS3Client::Teardown

Source/Developer/S3Client/Private/S3Client.cpp, строка 972 · function

```
void UE::FS3Client::Teardown(FS3Request & Request)
```

Передаёт управление ConnectionPool->Free с аргументами Request.Curl. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает ConnectionPool->Free(Request.Curl)
```

<a id="sym-960926"></a>

## UE::FS3Client::GetObject

Source/Developer/S3Client/Private/S3Client.cpp, строка 977 · function

```
FS3GetObjectResponse UE::FS3Client::GetObject(const FS3GetObjectRequest & GetRequest)
```

AST · строки 977–984

```
979 Объявляет — TAnsiStringBuilder<256> Url;
980 Вызывает S3Client::AppendUrl(Url, Config.ServiceUrl, GetRequest.BucketName, GetRequest.Key)
982 Объявляет — FS3Request Request(*this);
983 Возвращает Request.Perform(FS3Request::EMethod::Get, Url.ToString(), FSharedBuffer())
```

<a id="sym-960927"></a>

## UE::FS3Client::HeadObject

Source/Developer/S3Client/Private/S3Client.cpp, строка 986 · function

```
FS3HeadObjectResponse UE::FS3Client::HeadObject(const FS3HeadObjectRequest & GetRequest)
```

AST · строки 986–993

```
988 Объявляет — TAnsiStringBuilder<256> Url;
989 Вызывает S3Client::AppendUrl(Url, Config.ServiceUrl, GetRequest.BucketName, GetRequest.Key)
991 Объявляет — FS3Request Request(*this);
992 Возвращает Request.Perform(FS3Request::EMethod::Head, Url.ToString(), FSharedBuffer())
```

<a id="sym-960928"></a>

## UE::FS3Client::PutObject

Source/Developer/S3Client/Private/S3Client.cpp, строка 995 · function

```
FS3PutObjectResponse UE::FS3Client::PutObject(const FS3PutObjectRequest & PutRequest)
```

AST · строки 995–1002

```
997 Объявляет — TAnsiStringBuilder<256> Url;
998 Вызывает S3Client::AppendUrl(Url, Config.ServiceUrl, PutRequest.BucketName, PutRequest.Key)
1000 Объявляет — FS3Request Request(*this);
1001 Возвращает Request.Perform(FS3Request::EMethod::Put, Url.ToString(), FSharedBuffer::MakeView(PutRequest.ObjectData))
```

<a id="sym-960929"></a>

## UE::FS3Client::TryPutObject

Source/Developer/S3Client/Private/S3Client.cpp, строка 1004 · function

```
FS3PutObjectResponse UE::FS3Client::TryPutObject(const FS3PutObjectRequest & Request,int32 MaxAttempts,float Delay)
```

AST · строки 1004–1018

```
1006 Объявляет — FS3PutObjectResponse Response;
1007 Цикл — for (int32 Attempt = 0; Attempt < MaxAttempts; ++Attempt)
1009   Записывает в Response значение PutObject(Request)
1010   Если (Response.IsOk())
1012     Выходит из ближайшего цикла или switch — break;
1014   Вызывает FPlatformProcess::Sleep(Delay)
1017 Возвращает Response
```

<a id="sym-960930"></a>

## UE::FS3Client::ListObjects

Source/Developer/S3Client/Private/S3Client.cpp, строка 1020 · function

```
FS3ListObjectResponse UE::FS3Client::ListObjects(const FS3ListObjectsRequest & ListRequest)
```

AST · строки 1020–1131

```
1022 Объявляет — TAnsiStringBuilder<256> Url;
1023 Операция — Url << StringCast<ANSICHAR>(*Config.ServiceUrl) << "/" << StringCast<ANSICHAR>(*ListRequest.BucketName)
1025 Объявляет — char QueryParamDelim = '?';
1026 Объявляет — auto AppendQueryDelim = [&](FAnsiStringBuilderBase& Sb) -> FAnsiStringBuilderBase& { Sb << QueryParamDelim; QueryParamDelim = '&'; return Sb; };
1033 Если (ListRequest.Delimiter != 0)
1035   Операция — AppendQueryDelim(Url) << "delimiter=" << char(ListRequest.Delimiter)
1038 Если (ListRequest.Marker.IsEmpty() == false)
1040   Операция — AppendQueryDelim(Url) << "marker=" << ListRequest.Marker
1043 Если (ListRequest.MaxKeys > 0)
1045   Операция — AppendQueryDelim(Url) << "max-keys=" << ListRequest.MaxKeys
1048 Если (!ListRequest.Prefix.IsEmpty())
1050   Операция — AppendQueryDelim(Url) << "prefix=" << StringCast<ANSICHAR>(*ListRequest.Prefix)
1053 Объявляет — FS3Request Request(*this);
1054 Объявляет — FS3Response Response = Request.Perform(FS3Request::EMethod::Get, Url.ToString(), FSharedBuffer());
1055 Если (!Response.IsOk())
1057   Возвращает FS3ListObjectResponse(MoveTemp(Response))
1060 Если (Response.GetBody().GetSize() == 0)
1062   Возвращает FS3ListObjectResponse{MoveTemp(Response), FString(), TArray<FS3Object>()}
1065 Объявляет — FString Body(Response.ToString());
1067 Объявляет — FXmlFile XmlFile(Body, EConstructMethod::ConstructFromBuffer);
1068 Если (!XmlFile.IsValid())
1071   Возвращает FS3ListObjectResponse{{500, MoveTemp(Response)}}
1074 Объявляет — const FXmlNode* Root = XmlFile.GetRootNode();
1075 Если (!Root)
1078   Возвращает FS3ListObjectResponse{{500, MoveTemp(Response)}}
1081 Объявляет — FString BucketName;
1082 Объявляет — FString NextMarker;
1083 Объявляет — bool bIsTruncated = false;
1084 Объявляет — TArray<FS3Object> Objects;
1086 Объявляет — const TArray<FXmlNode*>& Children = Root->GetChildrenNodes();
1087 Перебор — for (const FXmlNode* Child : Children)
1089   Если (Child->GetTag() == TEXT("Name"))
1091     Записывает в BucketName значение Child->GetContent()
1093   Иначе
1093     Если (Child->GetTag() == TEXT("IsTruncated"))
1095       Записывает в bIsTruncated значение Child->GetContent().Contains(TEXT("True"), ESearchCase::IgnoreCase)
1097     Иначе
1097       Если (Child->GetTag() == TEXT("NextMarker"))
1099         Записывает в NextMarker значение Child->GetContent()
1101       Иначе
1101         Если (Child->GetTag() == TEXT("Contents"))
1103           Объявляет — FS3Object& S3Object = Objects.AddDefaulted_GetRef();
1105           Объявляет — const TArray<FXmlNode*>& ObjectInfoNodes = Child->GetChildrenNodes();
1106           Перебор — for (const FXmlNode* InfoNode : ObjectInfoNodes )
1108             Если (InfoNode->GetTag() == TEXT("Key"))
1110               Записывает в S3Object.Key значение InfoNode->GetContent()
1112             Иначе
1112               Если (InfoNode->GetTag() == TEXT("Size"))
1114                 Записывает в S3Object.Size значение FCString::Strtoui64(*InfoNode->GetContent(), nullptr, 10)
1116               Иначе
1116                 Если (InfoNode->GetTag() == TEXT("LastModified"))
1118                   Записывает в S3Object.LastModifiedText значение InfoNode->GetContent()
1119                   Вызывает FDateTime::ParseIso8601(*S3Object.LastModifiedText, S3Object.LastModified)
1125 Возвращает FS3ListObjectResponse{ {200, 0, FSharedBuffer()}, MoveTemp(BucketName), MoveTemp(Objects), MoveTemp(NextMarker), bIsTruncated}
```

<a id="sym-960931"></a>

## UE::FS3Client::ListObjects::__anon53519a8e0102

Source/Developer/S3Client/Private/S3Client.cpp, строка 1027 · function

```
FAnsiStringBuilderBase & UE::FS3Client::ListObjects::__anon53519a8e0102(FAnsiStringBuilderBase& Sb)
```

Лямбда AST · строки 1027–1031

```
1026 Захват лямбды — [&]
1028 Операция — Sb << QueryParamDelim
1029 Записывает в QueryParamDelim значение '&'
1030 Возвращает Sb
```

<a id="sym-960932"></a>

## UE::FS3Client::DeleteObject

Source/Developer/S3Client/Private/S3Client.cpp, строка 1133 · function

```
FS3DeleteObjectResponse UE::FS3Client::DeleteObject(const FS3DeleteObjectRequest & DeleteRequest)
```

AST · строки 1133–1140

```
1135 Объявляет — TAnsiStringBuilder<256> Url;
1136 Вызывает S3Client::AppendUrl(Url, Config.ServiceUrl, DeleteRequest.BucketName, DeleteRequest.Key)
1138 Объявляет — FS3Request Request(*this);
1139 Возвращает Request.Perform(FS3Request::EMethod::Delete, Url.ToString(), FSharedBuffer())
```

<a id="sym-960933"></a>

## FScreenComparisonModel::FScreenComparisonModel

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 11 · function

```
FScreenComparisonModel::FScreenComparisonModel(const FComparisonReport & InReport)
```

AST · строки 11–30

```
12 Инициализирует — : Report(InReport) , bComplete(false)
15 Объявляет — const FImageComparisonResult& ComparisonResult = Report.GetComparisonResult();
23 Объявляет — FString SourceImage = FPaths::Combine(Report.GetReportRootDirectory(), Report.GetComparisonResult().ReportIncomingFilePath);
24 Объявляет — FString OutputImage = FPaths::Combine(FPaths::ProjectDir(), Report.GetComparisonResult().IdealApprovedFolderPath, FPaths::GetCleanFilename(Report.GetComparisonResult().IncomingFilePath));
26 Вызывает FileImports.Add(FFileMapping(OutputImage, SourceImage))
27 Вызывает FileImports.Add(FFileMapping(FPaths::ChangeExtension(OutputImage, TEXT("json")), FPaths::ChangeExtension(SourceImage, TEXT("json"))))
29 Вызывает TryLoadMetadata()
```

<a id="sym-960934"></a>

## FScreenComparisonModel::IsComplete

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 32 · function

```
bool FScreenComparisonModel::IsComplete() const
```

AST · строки 32–35

```
34 Возвращает bComplete
```

<a id="sym-960935"></a>

## FScreenComparisonModel::Complete

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 37 · function

```
void FScreenComparisonModel::Complete(bool bWasSuccessful)
```

AST · строки 37–47

```
39 Если (bWasSuccessful)
42   Вызывает IFileManager::Get().DeleteDirectory(*Report.GetReportPath(), false, true)
45 Записывает в bComplete значение true
46 Вызывает OnComplete.Broadcast()
```

<a id="sym-960936"></a>

## FScreenComparisonModel::TryLoadMetadata

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 49 · function

```
void FScreenComparisonModel::TryLoadMetadata()
```

AST · строки 49–71

```
51 Если (!Metadata.IsSet())
53   Объявляет — const FImageComparisonResult& Comparison = Report.GetComparisonResult();
55   Объявляет — FString IncomingImage = Report.GetReportRootDirectory() / Comparison.ReportIncomingFilePath;
56   Объявляет — FString IncomingMetadata = FPaths::ChangeExtension(IncomingImage, TEXT("json"));
58   Если (!IncomingMetadata.IsEmpty())
60     Объявляет — FString Json;
61     Если (FFileHelper::LoadFileToString(Json, *IncomingMetadata))
63       Объявляет — FAutomationScreenshotMetadata LoadedMetadata;
64       Если (FJsonObjectConverter::JsonObjectStringToUStruct(Json, &LoadedMetadata, 0, 0))
66         Записывает в Metadata значение LoadedMetadata
```

<a id="sym-960937"></a>

## FScreenComparisonModel::GetMetadata

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 73 · function

```
TOptional<FAutomationScreenshotMetadata> FScreenComparisonModel::GetMetadata()
```

AST · строки 73–79

```
76 Вызывает TryLoadMetadata()
78 Возвращает Metadata
```

<a id="sym-960938"></a>

## FScreenComparisonModel::GetName

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 81 · function

```
FString FScreenComparisonModel::GetName()
```

AST · строки 81–96

```
83 Если (Name.IsEmpty())
85   Объявляет — auto LoadedMetadata = GetMetadata();
86   Если (LoadedMetadata.IsSet())
88     Объявляет — FString VariantSuffix = LoadedMetadata->VariantName.Len() > 0 ? FString::Printf(TEXT(".%s"), *LoadedMetadata->VariantName) : TEXT("");
89     Объявляет — FString NameString = FString::Printf(TEXT("%s.%s%s"), *LoadedMetadata->Context, *LoadedMetadata->ScreenShotName, *VariantSuffix);
91     Записывает в Name значение NameString
95 Возвращает Name
```

<a id="sym-960939"></a>

## FScreenComparisonModel::AddNew

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 98 · function

```
bool FScreenComparisonModel::AddNew()
```

AST · строки 98–127

```
100 Объявляет — bool bSuccess = true;
103 Объявляет — TArray<FString> SourceControlFiles;
104 Перебор — for ( const FFileMapping& Incoming : FileImports)
106   Если (IFileManager::Get().Copy(*Incoming.DestinationFile, *Incoming.SourceFile, true, true) != 0)
108     Записывает в bSuccess значение false
111   Вызывает SourceControlFiles.Add(Incoming.DestinationFile)
114 Если (bSuccess)
117   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
118   Если (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), SourceControlFiles) == ECommandResult::Failed)
124 Вызывает Complete(bSuccess)
126 Возвращает bSuccess
```

<a id="sym-960940"></a>

## FScreenComparisonModel::Replace

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 129 · function

```
bool FScreenComparisonModel::Replace()
```

AST · строки 129–168

```
134 Вызывает RemoveExistingApproved()
137 Объявляет — const FString ImportIncomingRoot = Report.GetReportPath();
139 Объявляет — TArray<FString> SourceControlFiles;
140 Перебор — for ( const FFileMapping& Incoming : FileImports)
142   Вызывает SourceControlFiles.Add(Incoming.DestinationFile)
145 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
146 Если (!USourceControlHelpers::RevertFiles(SourceControlFiles))
151 Вызывает SourceControlFiles.Reset()
154 Перебор — for (const FFileMapping& Incoming : FileImports)
156   Вызывает IFileManager::Get().Copy(*Incoming.DestinationFile, *Incoming.SourceFile, true, true)
157   Вызывает SourceControlFiles.Add(Incoming.DestinationFile)
160 Если (!USourceControlHelpers::CheckOutOrAddFiles(SourceControlFiles))
165 Вызывает Complete(true)
167 Возвращает true
```

<a id="sym-960941"></a>

## FScreenComparisonModel::RemoveExistingApproved

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 170 · function

```
bool FScreenComparisonModel::RemoveExistingApproved()
```

AST · строки 170–184

```
172 Объявляет — FString ApprovedFolder = FPaths::Combine(FPaths::ProjectDir(), Report.GetComparisonResult().ApprovedFilePath);
174 Объявляет — TArray<FString> SourceControlFiles;
176 Вызывает IFileManager::Get().FindFilesRecursive(SourceControlFiles, *FPaths::GetPath(ApprovedFolder), TEXT("*.*"), true, false, false)
178 Если (SourceControlFiles.Num())
180   Возвращает USourceControlHelpers::MarkFilesForDelete(SourceControlFiles)
183 Возвращает true
```

<a id="sym-960942"></a>

## FScreenComparisonModel::AddAlternative

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.cpp, строка 186 · function

```
bool FScreenComparisonModel::AddAlternative()
```

AST · строки 186–224

```
191 Объявляет — const FString ImportIncomingRoot = Report.GetReportPath();
193 Объявляет — TArray<FString> SourceControlFiles;
194 Перебор — for ( const FFileMapping& Import : FileImports )
196   Вызывает SourceControlFiles.Add(Import.DestinationFile)
199 Если (!USourceControlHelpers::RevertFiles(SourceControlFiles))
204 Перебор — for ( const FFileMapping& Import : FileImports )
206   Если ( IFileManager::Get().Copy(*Import.DestinationFile, *Import.SourceFile, false, true) == COPY_OK )
208     Вызывает SourceControlFiles.Add(Import.DestinationFile)
210   Иначе
216 Если (!USourceControlHelpers::CheckOutOrAddFiles(SourceControlFiles))
221 Вызывает Complete(true)
223 Возвращает true
```

<a id="sym-960943"></a>

## FScreenComparisonModel::FScreenComparisonModel

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 14 · prototype

```
FScreenComparisonModel::FScreenComparisonModel(const FComparisonReport & InReport)
```

[Разбор связанной реализации](symbols-0961.md#sym-960933)

<a id="sym-960944"></a>

## FScreenComparisonModel::DECLARE_MULTICAST_DELEGATE

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 16 · prototype

```
FScreenComparisonModel::DECLARE_MULTICAST_DELEGATE(FOnComplete)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-960945"></a>

## FScreenComparisonModel::IsComplete

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 21 · prototype

```
bool FScreenComparisonModel::IsComplete() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960934)

<a id="sym-960946"></a>

## FScreenComparisonModel::Complete

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 23 · prototype

```
void FScreenComparisonModel::Complete(bool WasSuccessful)
```

[Разбор связанной реализации](symbols-0961.md#sym-960935)

<a id="sym-960947"></a>

## FScreenComparisonModel::AddNew

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 25 · prototype

```
bool FScreenComparisonModel::AddNew()
```

[Разбор связанной реализации](symbols-0961.md#sym-960939)

<a id="sym-960948"></a>

## FScreenComparisonModel::Replace

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 26 · prototype

```
bool FScreenComparisonModel::Replace()
```

[Разбор связанной реализации](symbols-0961.md#sym-960940)

<a id="sym-960949"></a>

## FScreenComparisonModel::AddAlternative

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 27 · prototype

```
bool FScreenComparisonModel::AddAlternative()
```

[Разбор связанной реализации](symbols-0961.md#sym-960942)

<a id="sym-960950"></a>

## FScreenComparisonModel::GetMetadata

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 29 · prototype

```
TOptional<FAutomationScreenshotMetadata> FScreenComparisonModel::GetMetadata()
```

[Разбор связанной реализации](symbols-0961.md#sym-960937)

<a id="sym-960951"></a>

## FScreenComparisonModel::GetName

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 30 · prototype

```
FString FScreenComparisonModel::GetName()
```

[Разбор связанной реализации](symbols-0961.md#sym-960938)

<a id="sym-960952"></a>

## FScreenComparisonModel::RemoveExistingApproved

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 34 · prototype

```
bool FScreenComparisonModel::RemoveExistingApproved()
```

[Разбор связанной реализации](symbols-0961.md#sym-960941)

<a id="sym-960953"></a>

## FScreenComparisonModel::TryLoadMetadata

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 35 · prototype

```
void FScreenComparisonModel::TryLoadMetadata()
```

[Разбор связанной реализации](symbols-0961.md#sym-960936)

<a id="sym-960954"></a>

## FScreenComparisonModel::FFileMapping::FFileMapping

Source/Developer/ScreenShotComparison/Private/Models/ScreenComparisonModel.h, строка 45 · function

```
FScreenComparisonModel::FFileMapping::FFileMapping(const FString & InDestFile,const FString & InSourceFile)
```

AST · строки 45–49

```
46 Инициализирует — : DestinationFile(InDestFile) , SourceFile(InSourceFile)
48 Пустое тело функции.
```

<a id="sym-960955"></a>

## FScreenShotComparisonModule::CreateScreenShotComparison

Source/Developer/ScreenShotComparison/Private/ScreenShotComparisonModule.cpp, строка 23 · function

```
TSharedRef<class SWidget> FScreenShotComparisonModule::CreateScreenShotComparison(const IScreenShotManagerRef & ScreenShotManager)
```

Возвращает результат SNew с аргументами SScreenShotBrowser, ScreenShotManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SNew(SScreenShotBrowser, ScreenShotManager)
```

<a id="sym-960956"></a>

## IMPLEMENT_MODULE

Source/Developer/ScreenShotComparison/Private/ScreenShotComparisonModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FScreenShotComparisonModule,ScreenShotComparison)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-960957"></a>

## SAsyncImage::Construct

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.cpp, строка 14 · function

```
void SAsyncImage::Construct(const FArguments & InArgs)
```

AST · строки 14–52

```
16 Записывает в bLoaded значение false
18 Вызывает FModuleManager::Get().LoadModuleChecked(FName("ImageWrapper"))
20 Записывает в ImageFilePath значение InArgs._ImageFilePath
22 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(Progress, SCircularThrobber) ] + SOverlay::Slot() [ SAssignNew(Image, SImage) .Visibility(EVisibility::Collapsed) ] ]
41 Объявляет — FString ImagePath = InArgs._ImageFilePath;
42 Объявляет — TWeakPtr<SAsyncImage> TempWeakThis = SharedThis(this);
43 Записывает в TextureFuture значение Async(EAsyncExecution::ThreadPool, [TempWeakThis, ImagePath] () { if ( TempWeakThis.IsValid() ) { return SAsyncImage::LoadScreenshot(ImagePath); } return ( FSlateTextureDataPtr )nullptr; })
```

<a id="sym-960958"></a>

## SAsyncImage::Construct::__anon8c2d4f370102

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.cpp, строка 43 · function

```
SAsyncImage::Construct::__anon8c2d4f370102()
```

Лямбда AST · строки 43–51

```
43 Захват лямбды — [TempWeakThis, ImagePath]
45 Если ( TempWeakThis.IsValid() )
47   Возвращает SAsyncImage::LoadScreenshot(ImagePath)
50 Возвращает ( FSlateTextureDataPtr )nullptr
```

<a id="sym-960959"></a>

## SAsyncImage::Tick

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.cpp, строка 54 · function

```
void SAsyncImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 54–79

```
56 Если ( !bLoaded && TextureFuture.IsReady() )
58   Записывает в bLoaded значение true
60   Если ( IFileManager::Get().FileExists(*ImageFilePath) )
62     Объявляет — FSlateTextureDataPtr TextureData = TextureFuture.Get();
63     Если ( FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(*ImageFilePath, TextureData.ToSharedRef()) )
65       Записывает в DynamicBrush значение MakeShareable(new FSlateDynamicImageBrush(*ImageFilePath, FVector2D(TextureData->GetWidth(), TextureData->GetHeight())))
66       Вызывает Image->SetImage(DynamicBrush.Get())
67       Вызывает Image->SetVisibility(EVisibility::SelfHitTestInvisible)
69       Вызывает Progress->SetVisibility(EVisibility::Collapsed)
72   Иначе
74     Вызывает Image->SetImage(nullptr)
75     Вызывает Image->SetVisibility(EVisibility::SelfHitTestInvisible)
76     Вызывает Progress->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-960960"></a>

## SAsyncImage::GetDynamicBrush

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.cpp, строка 81 · function

```
TSharedPtr<FSlateDynamicImageBrush> SAsyncImage::GetDynamicBrush()
```

AST · строки 81–84

```
83 Возвращает DynamicBrush
```

<a id="sym-960961"></a>

## SAsyncImage::LoadScreenshot

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.cpp, строка 86 · function

```
FSlateTextureDataPtr SAsyncImage::LoadScreenshot(FString ImagePath)
```

AST · строки 86–113

```
88 Объявляет — TArray<uint8> RawFileData;
89 Если ( FFileHelper::LoadFileToArray(RawFileData, *ImagePath) )
91   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
92   Объявляет — TSharedPtr<IImageWrapper> ImageWrappers[3] = { ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG), ImageWrapperModule.CreateImageWrapper(EImageFormat::JPEG), ImageWrapperModule.CreateImageWrapper(EImageFormat::BMP), };
99   Перебор — for ( TSharedPtr<IImageWrapper> ImageWrapper : ImageWrappers )
101     Если ( ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()) )
103       Объявляет — TArray<uint8> RawData;
104       Если ( ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData) )
106         Возвращает MakeShareable(new FSlateTextureData(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), 4, RawData))
112 Возвращает nullptr
```

<a id="sym-960962"></a>

## SAsyncImage::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.h, строка 14 · function

```
SAsyncImage::SLATE_BEGIN_ARGS(SAsyncImage)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-960963"></a>

## SAsyncImage::SLATE_ARGUMENT

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.h, строка 15 · prototype

```
SAsyncImage::SLATE_ARGUMENT(FString,ImageFilePath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-960964"></a>

## SAsyncImage::Tick

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.h, строка 20 · prototype

```
void SAsyncImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0961.md#sym-960959)

<a id="sym-960965"></a>

## SAsyncImage::GetDynamicBrush

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.h, строка 22 · prototype

```
TSharedPtr<FSlateDynamicImageBrush> SAsyncImage::GetDynamicBrush()
```

[Разбор связанной реализации](symbols-0961.md#sym-960960)

<a id="sym-960966"></a>

## SAsyncImage::LoadScreenshot

Source/Developer/ScreenShotComparison/Private/Widgets/SAsyncImage.h, строка 32 · prototype

```
FSlateTextureDataPtr SAsyncImage::LoadScreenshot(FString ImagePath)
```

[Разбор связанной реализации](symbols-0961.md#sym-960961)

<a id="sym-960967"></a>

## SImageComparison::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 31 · function

```
SImageComparison::SLATE_BEGIN_ARGS(SImageComparison)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-960968"></a>

## SImageComparison::SLATE_ARGUMENT

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 32 · function

```
SImageComparison::SLATE_ARGUMENT(TSharedPtr<FSlateDynamicImageBrush>,BaseImage)
```

Границы Ctags · строки 32–134

```
39 Записывает в BaseImage значение InArgs._BaseImage
40 Записывает в ModifiedImage значение InArgs._ModifiedImage
41 Записывает в DeltaImage значение InArgs._DeltaImage
43 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(BaseImage.Get()) ] + SOverlay::Slot() [ SNew(SImage) .Image(ModifiedImage.Get()) .ColorAndOpacity(this, &SImageComparison::GetModifiedOpacity) ] + SOverlay::Slot() [ SNew(SImage) .Image(DeltaImage.Get()) .ColorAndOpacity(this, &SImageComparison::GetDeltaOpacity) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) // Comparison slider + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("GroundTruth", "Ground Truth")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150) [ SAssignNew(OpacitySlider, SSlider) .Value(0.5f) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Incoming", "Incoming")) ] // Delta checkbox +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(50) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) [ SAssignNew(DeltaCheckbox, SCheckBox) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ShowDelta", "Show Delta")) ] ] ]
```

<a id="sym-960969"></a>

## SImageComparison::GetModifiedOpacity

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 136 · function

```
FSlateColor SImageComparison::GetModifiedOpacity() const
```

AST · строки 136–139

```
138 Возвращает FLinearColor(1, 1, 1, OpacitySlider->GetValue())
```

<a id="sym-960970"></a>

## SImageComparison::GetDeltaOpacity

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 141 · function

```
FSlateColor SImageComparison::GetDeltaOpacity() const
```

AST · строки 141–144

```
143 Возвращает FLinearColor(1, 1, 1, DeltaCheckbox->IsChecked() ? 1 : 0)
```

<a id="sym-960971"></a>

## SNewImage::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 158 · function

```
SNewImage::SLATE_BEGIN_ARGS(SNewImage)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-960972"></a>

## SNewImage::SLATE_ARGUMENT

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 159 · function

```
SNewImage::SLATE_ARGUMENT(TSharedPtr<FSlateDynamicImageBrush>,NewBaseImage)
```

Границы Ctags · строки 159–175

```
164 Записывает в NewBaseImage значение InArgs._NewBaseImage
166 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(NewBaseImage.Get()) ] ]
```

<a id="sym-960973"></a>

## SScreenComparisonRow::Construct

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 182 · function

```
void SScreenComparisonRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 182–191

```
184 Записывает в ScreenshotManager значение InArgs._ScreenshotManager
185 Записывает в ComparisonDirectory значение InArgs._ComparisonDirectory
186 Записывает в Model значение InArgs._ComparisonResult
188 Записывает в CachedActualImageSize значение FIntPoint::NoneValue
190 Вызывает SMultiColumnTableRow<TSharedPtr<FScreenComparisonModel>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-960974"></a>

## SScreenComparisonRow::GenerateWidgetForColumn

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 193 · function

```
TSharedRef<SWidget> SScreenComparisonRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 193–336

```
195 Если ( ColumnName == "Name" )
197   Объявляет — auto ModelMetaData = Model->GetMetadata();
199   Если (ModelMetaData.IsSet())
201     Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
203     Объявляет — FSlateColor TextColor = FSlateColor::UseForeground();
205     Если (ComparisonResult.IsNew())
207       Записывает в TextColor значение FSlateColor(FLinearColor::Yellow)
209     Иначе
209       Если (!ComparisonResult.AreSimilar())
211         Записывает в TextColor значение FSlateColor(FLinearColor(FColor::Orange))
214     Возвращает SNew(STextBlock) .Text(GetName()) .ColorAndOpacity(TextColor)
218   Иначе
220     Возвращает SNew(STextBlock).Text(GetName())
223 Иначе
223   Если (ColumnName == "Date")
225     Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
226     Объявляет — const FDateTime& CreationTime = ComparisonResult.CreationTime;
227     Объявляет — FString Entry = FString::Printf(TEXT("%04d/%02d/%02d - %02d:%02d"), CreationTime.GetYear(),CreationTime.GetMonth(), CreationTime.GetDay(), CreationTime.GetHour(), CreationTime.GetMinute());
230     Возвращает SNew(STextBlock).Text(FText::FromString(Entry))
232   Иначе
232     Если (ColumnName == "Platform")
234       Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
235       Объявляет — FString Entry = FString::Printf(TEXT("%s %s"), *ComparisonResult.SourcePlatform, *ComparisonResult.SourceRHI);
236       Возвращает SNew(STextBlock).Text(FText::FromString(Entry))
238     Иначе
238       Если ( ColumnName == "Delta" )
240         Объявляет — FNumberFormattingOptions Format;
241         Записывает в Format.MinimumFractionalDigits значение 2
242         Записывает в Format.MaximumFractionalDigits значение 2
244         Объявляет — const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult();
246         Объявляет — const FText GlobalDelta = FText::AsPercent(Comparison.GlobalDifference, &Format);
247         Объявляет — const FText LocalDelta = FText::AsPercent(Comparison.MaxLocalDifference, &Format);
249         Объявляет — const FText Differences = FText::Format(LOCTEXT("LocalvGlobalDelta", "{0} | {1}"), LocalDelta, GlobalDelta);
250         Возвращает SNew(STextBlock).Text(Differences)
252       Иначе
252         Если ( ColumnName == "Preview" )
254           Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
255           Если ( ComparisonResult.IsNew() )
257             Возвращает BuildAddedView()
259           Иначе
259             Если (IsComparingAgainstPlatformFallback())
261               Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ BuildComparisonPreview() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &SScreenComparisonRow::CanAddPlatformSpecificNew) .Text(LOCTEXT("AddPlatformSpecificNew", "Add Platform-Specific New")) .OnClicked(this, &SScreenComparisonRow::AddPlatformSpecificNew) ] ]
286             Иначе
288               Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ BuildComparisonPreview() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &SScreenComparisonRow::CanReplace) .Text(LOCTEXT("Replace", "Replace")) .OnClicked(this, &SScreenComparisonRow::Replace) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(SButton) .IsEnabled(this, &SScreenComparisonRow::CanAddAsAlternative) .Text(LOCTEXT("AddAlternative", "Add As Alternative")) .OnClicked(this, &SScreenComparisonRow::AddAlternative) ] + SHorizontalBox::Slot() .Padding(10, 0, 0, 0) .AutoWidth() [ SNew(SButton) .IsEnabled(true) .Text(LOCTEXT("Delete", "Delete")) .OnClicked(this, &SScreenComparisonRow::Remove) ] ]
335 Возвращает SNullWidget::NullWidget
```

<a id="sym-960975"></a>

## SScreenComparisonRow::CanUseSourceControl

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 338 · function

```
bool SScreenComparisonRow::CanUseSourceControl() const
```

AST · строки 338–341

```
340 Возвращает ISourceControlModule::Get().IsEnabled()
```

<a id="sym-960976"></a>

## SScreenComparisonRow::GetAddNewButtonTooltip

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 343 · function

```
FText SScreenComparisonRow::GetAddNewButtonTooltip() const
```

AST · строки 343–353

```
345 Если (ISourceControlModule::Get().IsEnabled())
347   Возвращает LOCTEXT("AddNewToolTip", "Add new ground truth image to revision control.")
349 Иначе
351   Возвращает LOCTEXT("AddNewToolTip_Disabled", "Cannot add new ground truth image. Please connect to revision control.")
```

<a id="sym-960977"></a>

## SScreenComparisonRow::IsComparingAgainstPlatformFallback

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 355 · function

```
bool SScreenComparisonRow::IsComparingAgainstPlatformFallback() const
```

AST · строки 355–360

```
357 Объявляет — const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult();
358 Объявляет — bool bHasApprovedFile = !Comparison.ApprovedFilePath.IsEmpty();
359 Возвращает bHasApprovedFile && !Comparison.IsIdeal()
```

<a id="sym-960978"></a>

## SScreenComparisonRow::BuildAddedView

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 362 · function

```
TSharedRef<SWidget> SScreenComparisonRow::BuildAddedView()
```

AST · строки 362–426

```
364 Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
365 Объявляет — FString IncomingFile = FPaths::Combine(Model->Report.GetReportRootDirectory(), ComparisonResult.ReportIncomingFilePath);
367 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(100) .HAlign(HAlign_Left) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 4.0f) [ SNew(SBorder) .BorderImage(nullptr) .OnMouseButtonDown(this, &SScreenComparisonRow::OnCompareNewImage) [ SAssignNew(UnapprovedImageWidget, SAsyncImage) .ImageFilePath(IncomingFile) .ToolTipText(FText::FromString(IncomingFile)) ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .IsEnabled(this, &SScreenComparisonRow::CanUseSourceControl) .Text(LOCTEXT("AddNew", "Add New!")) .ToolTipText(this, &SScreenComparisonRow::GetAddNewButtonTooltip) .OnClicked(this, &SScreenComparisonRow::AddNew) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(SButton) .IsEnabled(true) .Text(LOCTEXT("Delete", "Delete")) .OnClicked(this, &SScreenComparisonRow::Remove) ] ]
```

<a id="sym-960979"></a>

## SScreenComparisonRow::BuildComparisonPreview

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 428 · function

```
TSharedRef<SWidget> SScreenComparisonRow::BuildComparisonPreview()
```

AST · строки 428–521

```
430 Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
432 Объявляет — FString ApprovedFile = FPaths::Combine(Model->Report.GetReportRootDirectory(), ComparisonResult.ReportApprovedFilePath);
435 Если (IFileManager::Get().FileExists(*ComparisonResult.ApprovedFilePath))
437   Записывает в ApprovedFile значение ComparisonResult.ApprovedFilePath
440 Объявляет — FString IncomingFile = FPaths::Combine(Model->Report.GetReportRootDirectory(), ComparisonResult.ReportIncomingFilePath);
441 Объявляет — FString DeltaFile = FPaths::Combine(Model->Report.GetReportRootDirectory(), ComparisonResult.ReportComparisonFilePath);
444 Возвращает SNew(SBorder) .BorderImage(nullptr) .OnMouseButtonDown(this, &SScreenComparisonRow::OnCompareImages) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(100) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 4.0f) [ SAssignNew(ApprovedImageWidget, SAsyncImage) .ImageFilePath(ApprovedFile) .ToolTipText(FText::FromString(ApprovedFile)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 4.0f) [ SAssignNew(DeltaImageWidget, SAsyncImage) .ImageFilePath(DeltaFile) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 4.0f) [ SAssignNew(UnapprovedImageWidget, SAsyncImage) .ImageFilePath(IncomingFile) .ToolTipText(FText::FromString(IncomingFile)) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT( "GroundTruth", "Ground Truth" )) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Difference", "Difference")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Incoming", "Incoming")) ] ] ]
```

<a id="sym-960980"></a>

## SScreenComparisonRow::CanAddNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 523 · function

```
bool SScreenComparisonRow::CanAddNew() const
```

Возвращает результат CanUseSourceControl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает CanUseSourceControl()
```

<a id="sym-960981"></a>

## SScreenComparisonRow::AddNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 528 · function

```
FReply SScreenComparisonRow::AddNew()
```

AST · строки 528–533

```
530 Вызывает Model->AddNew()
532 Возвращает FReply::Handled()
```

<a id="sym-960982"></a>

## SScreenComparisonRow::CanAddPlatformSpecificNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 535 · function

```
bool SScreenComparisonRow::CanAddPlatformSpecificNew() const
```

AST · строки 535–538

```
537 Возвращает CanUseSourceControl() && IsComparingAgainstPlatformFallback()
```

<a id="sym-960983"></a>

## SScreenComparisonRow::AddPlatformSpecificNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 540 · function

```
FReply SScreenComparisonRow::AddPlatformSpecificNew()
```

AST · строки 540–545

```
542 Вызывает Model->AddNew()
544 Возвращает FReply::Handled()
```

<a id="sym-960984"></a>

## SScreenComparisonRow::CanReplace

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 547 · function

```
bool SScreenComparisonRow::CanReplace() const
```

AST · строки 547–550

```
549 Возвращает CanUseSourceControl() && !IsComparingAgainstPlatformFallback()
```

<a id="sym-960985"></a>

## SScreenComparisonRow::Replace

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 552 · function

```
FReply SScreenComparisonRow::Replace()
```

AST · строки 552–556

```
554 Вызывает Model->Replace()
555 Возвращает FReply::Handled()
```

<a id="sym-960986"></a>

## SScreenComparisonRow::CanAddAsAlternative

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 558 · function

```
bool SScreenComparisonRow::CanAddAsAlternative() const
```

AST · строки 558–565

```
560 Объявляет — const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult();
561 Возвращает CanUseSourceControl() && !Comparison.AreSimilar() && (Comparison.IncomingFilePath != Comparison.ApprovedFilePath) && !IsComparingAgainstPlatformFallback()
```

<a id="sym-960987"></a>

## SScreenComparisonRow::AddAlternative

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 567 · function

```
FReply SScreenComparisonRow::AddAlternative()
```

AST · строки 567–571

```
569 Вызывает Model->AddAlternative()
570 Возвращает FReply::Handled()
```

<a id="sym-960988"></a>

## SScreenComparisonRow::Remove

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 573 · function

```
FReply SScreenComparisonRow::Remove()
```

AST · строки 573–578

```
575 Вызывает Model->Complete(true)
577 Возвращает FReply::Handled()
```

<a id="sym-960989"></a>

## SScreenComparisonRow::OnCompareImages

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 580 · function

```
FReply SScreenComparisonRow::OnCompareImages(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

AST · строки 580–612

```
582 Объявляет — TSharedPtr<FSlateDynamicImageBrush> ApprovedImage = ApprovedImageWidget->GetDynamicBrush();
583 Объявляет — TSharedPtr<FSlateDynamicImageBrush> UnapprovedImage = UnapprovedImageWidget->GetDynamicBrush();
584 Объявляет — TSharedPtr<FSlateDynamicImageBrush> DeltaImage = DeltaImageWidget->GetDynamicBrush();
586 Если ( ApprovedImage.IsValid() && UnapprovedImage.IsValid() && DeltaImage.IsValid() )
588   Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()).ToSharedRef();
591   Объявляет — TSharedRef<SWindow> PopupWindow = SNew(SWindow) .IsPopupWindow(false) .ClientSize(FVector2D(1280, 720)) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMaximize(true) .SupportsMinimize(true) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::Always) .Content() [ SNew(SImageComparison) .BaseImage(ApprovedImage) .ModifiedImage(UnapprovedImage) .DeltaImage(DeltaImage) ];
608   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(PopupWindow, ParentWindow, true)
611 Возвращает FReply::Handled()
```

<a id="sym-960990"></a>

## SScreenComparisonRow::OnCompareNewImage

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 614 · function

```
FReply SScreenComparisonRow::OnCompareNewImage(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

AST · строки 614–645

```
617 Объявляет — const FImageComparisonResult& ComparisonResult = Model->Report.GetComparisonResult();
618 Объявляет — FString IncomingFilePath = FPaths::Combine(Model->Report.GetReportRootDirectory(), ComparisonResult.ReportIncomingFilePath);
620 Объявляет — TSharedPtr<FSlateDynamicImageBrush> UnapprovedImage = UnapprovedImageWidget->GetDynamicBrush();
622 Если (UnapprovedImage.IsValid())
624   Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()).ToSharedRef();
626   Объявляет — TSharedRef<SWindow> PopupWindow = SNew(SWindow) .IsPopupWindow(false) .ClientSize(FVector2D(1280,720)) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMaximize(true) .SupportsMinimize(true) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::Always) .Content() [ SNew(SNewImage) .NewBaseImage(UnapprovedImage) ];
641   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(PopupWindow, ParentWindow, true)
644 Возвращает FReply::Handled()
```

<a id="sym-960991"></a>

## SScreenComparisonRow::OnImageClicked

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 647 · function

```
FReply SScreenComparisonRow::OnImageClicked(const FGeometry & InGeometry,const FPointerEvent & InEvent,TSharedPtr<FSlateDynamicImageBrush> Image)
```

AST · строки 647–671

```
649 Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()).ToSharedRef();
652 Объявляет — TSharedRef<SWindow> PopupWindow = SNew(SWindow) .IsPopupWindow(false) .SizingRule(ESizingRule::UserSized) .ClientSize(Image->ImageSize) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMaximize(true) .SupportsMinimize(true) .FocusWhenFirstShown(true) .ActivationPolicy(EWindowActivationPolicy::Always) .Content() [ SNew(SScreenShotImagePopup) .ImageBrush(Image) .ImageSize(Image->ImageSize.IntPoint()) ];
668 Вызывает FSlateApplication::Get().AddWindowAsNativeChild(PopupWindow, ParentWindow, true)
670 Возвращает FReply::Handled()
```

<a id="sym-960992"></a>

## SScreenComparisonRow::GetName

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.cpp, строка 673 · function

```
FText SScreenComparisonRow::GetName() const
```

AST · строки 673–689

```
675 Если (!Name.IsSet())
677   Объявляет — FString ModelName = Model->GetName();
678   Если (!ModelName.IsEmpty())
680     Записывает в Name значение FText::FromString(ModelName)
682   Иначе
684     Записывает в Name значение LOCTEXT("Unknown", "Unknown Test, no metadata discovered.")
688 Возвращает Name.GetValue()
```

<a id="sym-960993"></a>

## SScreenComparisonRow::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 27 · function

```
SScreenComparisonRow::SLATE_BEGIN_ARGS(SScreenComparisonRow)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-960994"></a>

## SScreenComparisonRow::SLATE_ARGUMENT

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 30 · prototype

```
SScreenComparisonRow::SLATE_ARGUMENT(IScreenShotManagerPtr,ScreenshotManager)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-960995"></a>

## SScreenComparisonRow::GenerateWidgetForColumn

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 44 · prototype

```
TSharedRef<SWidget> SScreenComparisonRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0961.md#sym-960974)

<a id="sym-960996"></a>

## SScreenComparisonRow::GetName

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 52 · prototype

```
FText SScreenComparisonRow::GetName() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960992)

Комментарий исходника

```
Get content of the Name column.

@return FText object corresponding to the current object's content of the Name column.
```

<a id="sym-960997"></a>

## SScreenComparisonRow::CanUseSourceControl

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 55 · prototype

```
bool SScreenComparisonRow::CanUseSourceControl() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960975)

<a id="sym-960998"></a>

## SScreenComparisonRow::IsComparingAgainstPlatformFallback

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 56 · prototype

```
bool SScreenComparisonRow::IsComparingAgainstPlatformFallback() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960977)

<a id="sym-960999"></a>

## SScreenComparisonRow::BuildAddedView

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 58 · prototype

```
TSharedRef<SWidget> SScreenComparisonRow::BuildAddedView()
```

[Разбор связанной реализации](symbols-0961.md#sym-960978)

<a id="sym-961000"></a>

## SScreenComparisonRow::BuildComparisonPreview

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 59 · prototype

```
TSharedRef<SWidget> SScreenComparisonRow::BuildComparisonPreview()
```

[Разбор связанной реализации](symbols-0961.md#sym-960979)

