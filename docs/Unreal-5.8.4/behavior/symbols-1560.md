# Записи 1559001–1560000

[По модулям](README.md) · [Предыдущий том](symbols-1559.md) · [Следующий том](symbols-1561.md)

<a id="sym-1559001"></a>

## FSlateEditableTextLayout::HandleCarriageReturn

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1688 · function

```
bool FSlateEditableTextLayout::HandleCarriageReturn(bool isRepeat,int32 UserIndex)
```

AST · строки 1688–1739

```
1690 Если (OwnerWidget->IsTextReadOnly())
1692   Возвращает false
1695 Если (OwnerWidget->IsMultiLineTextEdit() && OwnerWidget->CanInsertCarriageReturn())
1697   Вызывает InsertNewLineAtCursorImpl()
1699 Иначе
1699   Если (isRepeat)
1702     Возвращает false
1704   Иначе
1707     Вызывает ClearUndoStates()
1710     Вызывает UpdateTextChangedByVirtualKeyboard()
1712     Объявляет — const FText EditedText = GetEditableText();
1715     Вызывает OwnerWidget->OnTextCommitted(EditedText, ETextCommit::OnEnter)
1719     Вызывает LoadText()
1722     Если (OwnerWidget->ShouldSelectAllTextOnCommit())
1724       Вызывает SelectAllText()
1728     Если (OwnerWidget->ShouldClearKeyboardFocusOnCommit())
1730       Объявляет — TSharedPtr<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidgetPtr();
1731       Если (OwnerSlateWidget && OwnerSlateWidget->HasUserFocus(UserIndex))
1733         Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
1738 Возвращает true
```

<a id="sym-1559002"></a>

## FSlateEditableTextLayout::CanExecuteDelete

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1741 · function

```
bool FSlateEditableTextLayout::CanExecuteDelete() const
```

AST · строки 1741–1758

```
1743 Объявляет — bool bCanExecute = true;
1746 Если (OwnerWidget->IsTextReadOnly())
1748   Записывает в bCanExecute значение false
1752 Если (!AnyTextSelected())
1754   Записывает в bCanExecute значение false
1757 Возвращает bCanExecute
```

<a id="sym-1559003"></a>

## FSlateEditableTextLayout::DeleteSelectedText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1760 · function

```
void FSlateEditableTextLayout::DeleteSelectedText()
```

AST · строки 1760–1824

```
1762 Если (OwnerWidget->IsTextReadOnly())
1764   Завершает вызов без значения
1767 Если (AnyTextSelected())
1769   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1770   Объявляет — FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
1771   Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
1773   Объявляет — int32 SelectionBeginningLineIndex = Selection.GetBeginning().GetLineIndex();
1774   Объявляет — int32 SelectionBeginningLineOffset = Selection.GetBeginning().GetOffset();
1776   Объявляет — int32 SelectionEndLineIndex = Selection.GetEnd().GetLineIndex();
1777   Объявляет — int32 SelectionEndLineOffset = Selection.GetEnd().GetOffset();
1779   Если (SelectionBeginningLineIndex == SelectionEndLineIndex)
1781     Вызывает TextLayout->RemoveAt(FTextLocation(SelectionBeginningLineIndex, SelectionBeginningLineOffset), SelectionEndLineOffset - SelectionBeginningLineOffset)
1784   Иначе
1786     Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
1787     Объявляет — const FTextLayout::FLineModel& EndLine = Lines[SelectionEndLineIndex];
1789     Если (EndLine.Text->Len() == SelectionEndLineOffset)
1791       Вызывает TextLayout->RemoveLine(SelectionEndLineIndex)
1793     Иначе
1795       Вызывает TextLayout->RemoveAt(FTextLocation(SelectionEndLineIndex, 0), SelectionEndLineOffset)
1798     Цикл — for (int32 LineIndex = SelectionEndLineIndex - 1; LineIndex > SelectionBeginningLineIndex; LineIndex--)
1800       Вызывает TextLayout->RemoveLine(LineIndex)
1803     Объявляет — const FTextLayout::FLineModel& BeginLine = Lines[SelectionBeginningLineIndex];
1804     Вызывает TextLayout->RemoveAt(FTextLocation(SelectionBeginningLineIndex, SelectionBeginningLineOffset), BeginLine.Text->Len() - SelectionBeginningLineOffset)
1806     Вызывает TextLayout->JoinLineWithNextLine(SelectionBeginningLineIndex)
1808     Если (Lines.Num() == 0)
1810       Объявляет — TSharedRef< FString > EmptyText = MakeShared<FString>();
1811       Объявляет — TArray< TSharedRef< IRun > > Runs;
1812       Вызывает Runs.Add(CreateTextOrPasswordRun(FRunInfo(), EmptyText, TextStyle))
1814       Вызывает TextLayout->AddLine(FTextLayout::FNewLineData(MoveTemp(EmptyText), MoveTemp(Runs)))
1819   Вызывает ClearSelection()
1820   Объявляет — const FTextLocation FinalCursorLocation = FTextLocation(SelectionBeginningLineIndex, SelectionBeginningLineOffset);
1821   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FinalCursorLocation)
1822   Вызывает UpdateCursorHighlight()
```

<a id="sym-1559004"></a>

## FSlateEditableTextLayout::AnyTextSelected

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1826 · function

```
bool FSlateEditableTextLayout::AnyTextSelected() const
```

AST · строки 1826–1831

```
1828 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1829 Объявляет — const FTextLocation SelectionPosition = SelectionStart.Get(CursorInteractionPosition);
1830 Возвращает SelectionPosition != CursorInteractionPosition
```

<a id="sym-1559005"></a>

## FSlateEditableTextLayout::IsTextSelectedAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1833 · function

```
bool FSlateEditableTextLayout::IsTextSelectedAt(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & ScreenSpacePosition) const
```

AST · строки 1833–1837

```
1835 Объявляет — const FVector2f LocalPosition = MyGeometry.AbsoluteToLocal(ScreenSpacePosition);
1836 Возвращает IsTextSelectedAt(LocalPosition * MyGeometry.Scale)
```

<a id="sym-1559006"></a>

## FSlateEditableTextLayout::IsTextSelectedAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1839 · function

```
bool FSlateEditableTextLayout::IsTextSelectedAt(const UE::Slate::FDeprecateVector2DParameter & InLocalPosition) const
```

AST · строки 1839–1879

```
1841 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1842 Объявляет — const FTextLocation SelectionPosition = SelectionStart.Get(CursorInteractionPosition);
1844 Если (SelectionPosition == CursorInteractionPosition)
1846   Возвращает false
1849 Объявляет — const FTextLocation ClickedPosition = TextLayout->GetTextLocationAt(FVector2D(InLocalPosition));
1851 Объявляет — FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
1852 Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
1854 Объявляет — int32 SelectionBeginningLineIndex = Selection.GetBeginning().GetLineIndex();
1855 Объявляет — int32 SelectionBeginningLineOffset = Selection.GetBeginning().GetOffset();
1857 Объявляет — int32 SelectionEndLineIndex = Selection.GetEnd().GetLineIndex();
1858 Объявляет — int32 SelectionEndLineOffset = Selection.GetEnd().GetOffset();
1860 Если (SelectionBeginningLineIndex == SelectionEndLineIndex)
1862   Возвращает ClickedPosition.GetLineIndex() == SelectionBeginningLineIndex && SelectionBeginningLineOffset <= ClickedPosition.GetOffset() && SelectionEndLineOffset >= ClickedPosition.GetOffset()
1867 Если (SelectionBeginningLineIndex == ClickedPosition.GetLineIndex())
1869   Возвращает SelectionBeginningLineOffset <= ClickedPosition.GetOffset()
1872 Если (SelectionEndLineIndex == ClickedPosition.GetLineIndex())
1874   Возвращает SelectionEndLineOffset >= ClickedPosition.GetOffset()
1877 Возвращает SelectionBeginningLineIndex < ClickedPosition.GetLineIndex() && SelectionEndLineIndex > ClickedPosition.GetLineIndex()
```

<a id="sym-1559007"></a>

## FSlateEditableTextLayout::CanExecuteSelectAll

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1881 · function

```
bool FSlateEditableTextLayout::CanExecuteSelectAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1881–1884

```
1883 Возвращает true
```

<a id="sym-1559008"></a>

## FSlateEditableTextLayout::SelectAllText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1886 · function

```
void FSlateEditableTextLayout::SelectAllText()
```

AST · строки 1886–1901

```
1888 Если (TextLayout->IsEmpty())
1890   Завершает вызов без значения
1893 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
1894 Объявляет — const int32 NumberOfLines = Lines.Num();
1896 Записывает в SelectionStart значение FTextLocation(0, 0)
1897 Объявляет — const FTextLocation NewCursorPosition = FTextLocation(NumberOfLines - 1, Lines[NumberOfLines - 1].Text->Len());
1898 Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
1899 Вызывает UpdateCursorHighlight()
1900 Вызывает OwnerWidget->GetSlateWidget()->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1559009"></a>

## FSlateEditableTextLayout::SelectWordAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1903 · function

```
void FSlateEditableTextLayout::SelectWordAt(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & ScreenSpacePosition)
```

AST · строки 1903–1907

```
1905 Объявляет — const FVector2f LocalPosition = MyGeometry.AbsoluteToLocal(ScreenSpacePosition);
1906 Вызывает SelectWordAt(LocalPosition * MyGeometry.Scale)
```

<a id="sym-1559010"></a>

## FSlateEditableTextLayout::SelectWordAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1909 · function

```
void FSlateEditableTextLayout::SelectWordAt(const UE::Slate::FDeprecateVector2DParameter & InLocalPosition)
```

AST · строки 1909–1931

```
1911 Объявляет — FTextLocation InitialLocation = TextLayout->GetTextLocationAt(FVector2d(InLocalPosition));
1912 Объявляет — FTextSelection WordSelection = TextLayout->GetWordAt(InitialLocation);
1914 Объявляет — FTextLocation WordStart = WordSelection.GetBeginning();
1915 Объявляет — FTextLocation WordEnd = WordSelection.GetEnd();
1917 Если (WordStart.IsValid() && WordEnd.IsValid())
1920   Вызывает ClearSelection()
1922   Если (WordStart != WordEnd)
1924     Записывает в SelectionStart значение WordStart
1927   Объявляет — const FTextLocation NewCursorPosition = WordEnd;
1928   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
1929   Вызывает UpdateCursorHighlight()
```

<a id="sym-1559011"></a>

## FSlateEditableTextLayout::SelectText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1933 · function

```
void FSlateEditableTextLayout::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

AST · строки 1933–1953

```
1935 Если (TextLayout->IsEmpty())
1937   Завершает вызов без значения
1940 Объявляет — const FTextLocation NewCursorPosition = InCursorLocation;
1941 Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
1943 Если (InSelectionStart != InCursorLocation)
1945   Записывает в SelectionStart значение InSelectionStart
1947 Иначе
1949   Вызывает SelectionStart.Reset()
1952 Вызывает UpdateCursorHighlight()
```

<a id="sym-1559012"></a>

## FSlateEditableTextLayout::ClearSelection

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1955 · function

```
void FSlateEditableTextLayout::ClearSelection()
```

AST · строки 1955–1958

```
1957 Записывает в SelectionStart значение TOptional<FTextLocation>()
```

<a id="sym-1559013"></a>

## FSlateEditableTextLayout::CanExecuteCut

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1960 · function

```
bool FSlateEditableTextLayout::CanExecuteCut() const
```

AST · строки 1960–1983

```
1962 Объявляет — bool bCanExecute = true;
1965 Если (OwnerWidget->IsTextReadOnly())
1967   Записывает в bCanExecute значение false
1971 Если (OwnerWidget->IsTextPassword())
1973   Записывает в bCanExecute значение false
1977 Если (!AnyTextSelected())
1979   Записывает в bCanExecute значение false
1982 Возвращает bCanExecute
```

<a id="sym-1559014"></a>

## FSlateEditableTextLayout::CutSelectedTextToClipboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 1985 · function

```
void FSlateEditableTextLayout::CutSelectedTextToClipboard()
```

AST · строки 1985–2011

```
1987 Если (OwnerWidget->IsTextReadOnly() || OwnerWidget->IsTextPassword())
1989   Завершает вызов без значения
1992 Если (AnyTextSelected())
1994   Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
1996   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
1997   Объявляет — FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
1998   Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
2001   Объявляет — FString SelectedText;
2002   Вызывает TextLayout->GetSelectionAsText(SelectedText, Selection)
2005   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedText)
2007   Вызывает DeleteSelectedText()
2009   Вызывает UpdateCursorHighlight()
```

<a id="sym-1559015"></a>

## FSlateEditableTextLayout::CanExecuteCopy

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2013 · function

```
bool FSlateEditableTextLayout::CanExecuteCopy() const
```

AST · строки 2013–2030

```
2015 Объявляет — bool bCanExecute = true;
2018 Если (OwnerWidget->IsTextPassword())
2020   Записывает в bCanExecute значение false
2024 Если (!AnyTextSelected())
2026   Записывает в bCanExecute значение false
2029 Возвращает bCanExecute
```

<a id="sym-1559016"></a>

## FSlateEditableTextLayout::CopySelectedTextToClipboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2032 · function

```
void FSlateEditableTextLayout::CopySelectedTextToClipboard()
```

AST · строки 2032–2052

```
2034 Если (OwnerWidget->IsTextPassword())
2036   Завершает вызов без значения
2039 Если (AnyTextSelected())
2041   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2042   Объявляет — FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
2043   Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
2046   Объявляет — FString SelectedText;
2047   Вызывает TextLayout->GetSelectionAsText(SelectedText, Selection)
2050   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedText)
```

<a id="sym-1559017"></a>

## FSlateEditableTextLayout::CanExecutePaste

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2054 · function

```
bool FSlateEditableTextLayout::CanExecutePaste() const
```

AST · строки 2054–2073

```
2056 Объявляет — bool bCanExecute = true;
2059 Если (OwnerWidget->IsTextReadOnly())
2061   Записывает в bCanExecute значение false
2065 Объявляет — FString ClipboardContent;
2066 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2067 Если (ClipboardContent.IsEmpty())
2069   Записывает в bCanExecute значение false
2072 Возвращает bCanExecute
```

<a id="sym-1559018"></a>

## FSlateEditableTextLayout::PasteTextFromClipboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2075 · function

```
void FSlateEditableTextLayout::PasteTextFromClipboard()
```

AST · строки 2075–2095

```
2077 Если (OwnerWidget->IsTextReadOnly())
2079   Завершает вызов без значения
2082 Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
2084 Вызывает DeleteSelectedText()
2087 Объявляет — FString PastedText;
2088 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2090 Если (PastedText.Len() > 0)
2092   Вызывает InsertTextAtCursorImpl(PastedText)
2093   Вызывает TextLayout->UpdateIfNeeded()
```

<a id="sym-1559019"></a>

## FSlateEditableTextLayout::InsertTextAtCursor

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2097 · function

```
void FSlateEditableTextLayout::InsertTextAtCursor(const FString & InString)
```

AST · строки 2097–2113

```
2099 Если (OwnerWidget->IsTextReadOnly())
2101   Завершает вызов без значения
2104 Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
2106 Вызывает DeleteSelectedText()
2108 Если (InString.Len() > 0)
2110   Вызывает InsertTextAtCursorImpl(InString)
2111   Вызывает TextLayout->UpdateIfNeeded()
```

<a id="sym-1559020"></a>

## FSlateEditableTextLayout::InsertTextAtCursorImpl

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2115 · function

```
void FSlateEditableTextLayout::InsertTextAtCursorImpl(const FString & InString)
```

AST · строки 2115–2181

```
2117 Если (OwnerWidget->IsTextReadOnly() || InString.Len() == 0)
2119   Завершает вызов без значения
2123 Объявляет — FString SanitizedString = InString;
2125 Объявляет — const bool bIsMultiLine = OwnerWidget->IsMultiLineTextEdit();
2126 Вызывает SanitizedString.GetCharArray().RemoveAll([&](const TCHAR InChar) -> bool { if (InChar != 0) { const bool bIsCharAllowed = IsCharAllowed(InChar) || (bIsMultiLine && FChar::IsLinebreak(InChar)); return !bIsCharAllowed; } return false; })
2138 Объявляет — TArray<FTextRange> LineRanges;
2139 Вызывает FTextRange::CalculateLineRangesFromString(SanitizedString, LineRanges)
2141 Если (AnyTextSelected())
2144   Вызывает DeleteSelectedText()
2149 Объявляет — bool bIsFirstLine = true;
2150 Перебор — for (const FTextRange& LineRange : LineRanges)
2152   Если (!bIsFirstLine)
2154     Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2155     Если (TextLayout->SplitLineAt(CursorInteractionPosition))
2158       Объявляет — const FTextLocation NewCursorPosition = FTextLocation(CursorInteractionPosition.GetLineIndex() + 1, 0);
2159       Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2162   Записывает в bIsFirstLine значение false
2164   Объявляет — const FString NewLineText = FString(SanitizedString.Mid(LineRange.BeginIndex, LineRange.Len()));
2166   Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2167   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2168   Объявляет — const FTextLayout::FLineModel& Line = Lines[CursorInteractionPosition.GetLineIndex()];
2171   Вызывает TextLayout->InsertAt(CursorInteractionPosition, NewLineText)
2174   Вызывает ClearSelection()
2175   Объявляет — const FTextLocation NewCursorPosition = FTextLocation(CursorInteractionPosition.GetLineIndex(), FMath::Min(CursorInteractionPosition.GetOffset() + NewLineText.Len(), Line.Text->Len()));
2176   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2179 Вызывает UpdateCursorHighlight()
```

<a id="sym-1559021"></a>

## FSlateEditableTextLayout::InsertTextAtCursorImpl::__anonec8c49ab0402

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2127 · function

```
bool FSlateEditableTextLayout::InsertTextAtCursorImpl::__anonec8c49ab0402(const TCHAR InChar)
```

Лямбда AST · строки 2127–2134

```
2126 Захват лямбды — [&]
2128 Если (InChar != 0)
2130   Объявляет — const bool bIsCharAllowed = IsCharAllowed(InChar) || (bIsMultiLine && FChar::IsLinebreak(InChar));
2131   Возвращает !bIsCharAllowed
2133 Возвращает false
```

<a id="sym-1559022"></a>

## FSlateEditableTextLayout::InsertNewLineAtCursorImpl

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2183 · function

```
void FSlateEditableTextLayout::InsertNewLineAtCursorImpl()
```

AST · строки 2183–2203

```
2185 Вызывает check(OwnerWidget->IsMultiLineTextEdit())
2187 Если (AnyTextSelected())
2190   Вызывает DeleteSelectedText()
2193 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2194 Если (TextLayout->SplitLineAt(CursorInteractionPosition))
2197   Объявляет — const FTextLocation NewCursorPosition = FTextLocation(CursorInteractionPosition.GetLineIndex() + 1, 0);
2198   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2201 Вызывает ClearSelection()
2202 Вызывает UpdateCursorHighlight()
```

<a id="sym-1559023"></a>

## FSlateEditableTextLayout::CreateTextOrPasswordRun

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2205 · function

```
TSharedRef<IRun> FSlateEditableTextLayout::CreateTextOrPasswordRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle)
```

AST · строки 2205–2212

```
2207 Если (OwnerWidget->IsTextPassword())
2209   Возвращает FSlatePasswordRun::Create(InRunInfo, InText, InStyle)
2211 Возвращает FSlateTextRun::Create(InRunInfo, InText, InStyle)
```

<a id="sym-1559024"></a>

## FSlateEditableTextLayout::OnContextMenuClosed

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2214 · function

```
void FSlateEditableTextLayout::OnContextMenuClosed(TSharedRef<IMenu> Menu)
```

AST · строки 2214–2225

```
2220 Объявляет — TSharedPtr<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidgetPtr();
2221 Если (OwnerSlateWidget.IsValid())
2223   Вызывает FSlateApplication::Get().SetKeyboardFocus(OwnerSlateWidget, EFocusCause::OtherWidgetLostFocus)
```

<a id="sym-1559025"></a>

## FSlateEditableTextLayout::InsertRunAtCursor

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2227 · function

```
void FSlateEditableTextLayout::InsertRunAtCursor(TSharedRef<IRun> InRun)
```

AST · строки 2227–2251

```
2229 Если (OwnerWidget->IsTextReadOnly())
2231   Завершает вызов без значения
2234 Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
2236 Вызывает DeleteSelectedText()
2238 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2239 Вызывает TextLayout->InsertAt(CursorInteractionPosition, InRun, true)
2242 Объявляет — FString InRunText;
2243 Вызывает InRun->AppendTextTo(InRunText)
2245 Объявляет — const TArray<FTextLayout::FLineModel>& Lines = TextLayout->GetLineModels();
2246 Объявляет — const FTextLayout::FLineModel& Line = Lines[CursorInteractionPosition.GetLineIndex()];
2247 Объявляет — const FTextLocation FinalCursorLocation = FTextLocation(CursorInteractionPosition.GetLineIndex(), FMath::Min(CursorInteractionPosition.GetOffset() + InRunText.Len(), Line.Text->Len()));
2249 Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, FinalCursorLocation)
2250 Вызывает UpdateCursorHighlight()
```

<a id="sym-1559026"></a>

## FSlateEditableTextLayout::MoveCursor

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2253 · function

```
bool FSlateEditableTextLayout::MoveCursor(const FMoveCursor & InArgs)
```

AST · строки 2253–2399

```
2256 Если (!FSlateApplication::Get().AllowMoveCursor() || (TextInputMethodContext->IsComposing() && InArgs.GetMoveMethod() != ECursorMoveMethod::ScreenPosition))
2260   Возвращает true
2263 Объявляет — bool bAllowMoveCursor = true;
2264 Объявляет — FTextLocation NewCursorPosition;
2265 Объявляет — FTextLocation CursorPosition = CursorInfo.GetCursorInteractionLocation();
2273 Если (InArgs.GetAction() == ECursorAction::MoveCursor && InArgs.GetMoveMethod() != ECursorMoveMethod::ScreenPosition && AnyTextSelected())
2275   Если (InArgs.IsHorizontalMovement())
2279     Записывает в bAllowMoveCursor значение false
2283   Объявляет — bool bSnapToSelectionStart = InArgs.GetMoveMethod() == ECursorMoveMethod::Cardinal && (InArgs.GetMoveDirection().X < 0.0f || InArgs.GetMoveDirection().Y < 0.0f);
2289   Объявляет — const FTextSelection Selection(SelectionStart.GetValue(), CursorPosition);
2290   Записывает в CursorPosition значение bSnapToSelectionStart ? Selection.GetBeginning() : Selection.GetEnd()
2291   Записывает в NewCursorPosition значение CursorPosition
2294   Если (InArgs.GetGranularity() == ECursorMoveGranularity::Word && IsAtWordStart(NewCursorPosition))
2296     Записывает в bAllowMoveCursor значение false
2300 Объявляет — TOptional<SlateEditableTextTypes::ECursorAlignment> NewCursorAlignment;
2301 Объявляет — bool bUpdatePreferredCursorScreenOffsetInLine = false;
2302 Если (bAllowMoveCursor)
2304   Если (InArgs.GetMoveMethod() == ECursorMoveMethod::Cardinal)
2306     Если (InArgs.GetGranularity() == ECursorMoveGranularity::Character)
2308       Если (InArgs.IsHorizontalMovement())
2310         Записывает в NewCursorPosition значение TranslatedLocation(CursorPosition, InArgs.GetMoveDirection().X)
2311         Записывает в bUpdatePreferredCursorScreenOffsetInLine значение true
2313       Иначе
2313         Если (OwnerWidget->IsMultiLineTextEdit())
2315           Вызывает TranslateLocationVertical(CursorPosition, InArgs.GetMoveDirection().Y, InArgs.GetGeometryScale(), NewCursorPosition, NewCursorAlignment)
2317         Иначе
2320           Возвращает false
2323     Иначе
2325       Вызывает checkSlow(InArgs.IsHorizontalMovement())
2326       Вызывает checkSlow(InArgs.GetGranularity() == ECursorMoveGranularity::Word)
2327       Вызывает checkSlow(InArgs.GetMoveDirection().X != 0)
2328       Записывает в NewCursorPosition значение ScanForWordBoundary(CursorPosition, InArgs.GetMoveDirection().X)
2329       Записывает в bUpdatePreferredCursorScreenOffsetInLine значение true
2332   Иначе
2332     Если (InArgs.GetMoveMethod() == ECursorMoveMethod::ScreenPosition)
2334       Объявляет — ETextHitPoint HitPoint = ETextHitPoint::WithinText;
2335       Записывает в NewCursorPosition значение TextLayout->GetTextLocationAt(InArgs.GetLocalPosition() * InArgs.GetGeometryScale(), &HitPoint)
2336       Записывает в bUpdatePreferredCursorScreenOffsetInLine значение true
2341       Если (HitPoint == ETextHitPoint::RightGutter)
2343         Записывает в NewCursorPosition значение FTextLocation(NewCursorPosition, -1)
2344         Записывает в NewCursorAlignment значение SlateEditableTextTypes::ECursorAlignment::Right
2347     Иначе
2349       Вызывает checkfSlow(false, TEXT("Unknown ECursorMoveMethod value"))
2353 Если (InArgs.GetAction() == ECursorAction::SelectText)
2357   Если (!SelectionStart.IsSet())
2359     Записывает в SelectionStart значение CursorPosition
2362 Иначе
2365   Вызывает ClearSelection()
2368 Если (NewCursorAlignment.IsSet())
2370   Вызывает CursorInfo.SetCursorLocationAndAlignment(*TextLayout, NewCursorPosition, NewCursorAlignment.GetValue())
2372 Иначе
2374   Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2377 Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2379 Если (bUpdatePreferredCursorScreenOffsetInLine)
2381   Вызывает UpdatePreferredCursorScreenOffsetInLine()
2384 Вызывает UpdateCursorHighlight()
2388 Если (TextInputMethodContext->IsComposing())
2390   Объявляет — ITextInputMethodSystem* const TextInputMethodSystem = FSlateApplication::Get().GetTextInputMethodSystem();
2391   Если (TextInputMethodSystem && bHasRegisteredTextInputMethodContext)
2393     Вызывает TextInputMethodSystem->DeactivateContext(TextInputMethodContext.ToSharedRef())
2394     Вызывает TextInputMethodSystem->ActivateContext(TextInputMethodContext.ToSharedRef())
2398 Возвращает true
```

<a id="sym-1559027"></a>

## FSlateEditableTextLayout::GoTo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2401 · function

```
void FSlateEditableTextLayout::GoTo(const FTextLocation & NewLocation)
```

AST · строки 2401–2417

```
2403 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2404 Если (Lines.IsValidIndex(NewLocation.GetLineIndex()))
2406   Объявляет — const FTextLayout::FLineModel& Line = Lines[NewLocation.GetLineIndex()];
2407   Если (NewLocation.GetOffset() <= Line.Text->Len())
2409     Вызывает ClearSelection()
2411     Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewLocation)
2412     Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2413     Вызывает UpdatePreferredCursorScreenOffsetInLine()
2414     Вызывает UpdateCursorHighlight()
```

<a id="sym-1559028"></a>

## FSlateEditableTextLayout::GoTo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2419 · function

```
void FSlateEditableTextLayout::GoTo(ETextLocation NewLocation)
```

Передаёт управление JumpTo с аргументами NewLocation, ECursorAction::MoveCursor. Сам вызов записан как отдельная инструкция.

AST · строки 2419–2422

```
2421 Вызывает JumpTo(NewLocation, ECursorAction::MoveCursor)
```

<a id="sym-1559029"></a>

## FSlateEditableTextLayout::JumpTo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2424 · function

```
void FSlateEditableTextLayout::JumpTo(ETextLocation JumpLocation,ECursorAction Action)
```

AST · строки 2424–2688

```
2428 Объявляет — auto CountVisibleLines = [](const TArray<FTextLayout::FLineView>& LineViews, const float VisibleHeight) -> int32 { int32 LinesInView = 0; for (const auto& LineView : LineViews) { // The line view is scrolled such that lines above the top of the text area have negative offsets if (LineView.Offset.Y >= 0.0f) { const float EndOffsetY = LineView.Offset.Y + LineView.Size.Y; if (EndOffsetY <= VisibleHeight) { // Line is completely in view ++LinesInView; } else { // Line extends beyond the bottom of the text area - we've finished finding visible lines break; } } } return LinesInView; };
2452 Выбор ветви — switch (JumpLocation)
2454   Ветка ETextLocation::BeginningOfLine
2456     Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2457     Объявляет — const TArray< FTextLayout::FLineView >& LineViews = TextLayout->GetLineViews();
2458     Объявляет — const int32 CurrentLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInteractionPosition, CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2460     Если (LineViews.IsValidIndex(CurrentLineViewIndex))
2462       Объявляет — const FTextLayout::FLineView& CurrentLineView = LineViews[CurrentLineViewIndex];
2464       Объявляет — const FTextLocation OldCursorPosition = CursorInteractionPosition;
2465       Объявляет — const FTextLocation NewCursorPosition = FTextLocation(OldCursorPosition.GetLineIndex(), CurrentLineView.Range.BeginIndex);
2467       Если (Action == ECursorAction::SelectText)
2469         Если (!SelectionStart.IsSet())
2471           Записывает в this->SelectionStart значение OldCursorPosition
2474       Иначе
2476         Вызывает ClearSelection()
2479       Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2480       Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2481       Вызывает UpdatePreferredCursorScreenOffsetInLine()
2482       Вызывает UpdateCursorHighlight()
2485     Выходит из ближайшего цикла или switch — break;
2487   Ветка ETextLocation::BeginningOfDocument
2489     Объявляет — const FTextLocation OldCursorPosition = CursorInfo.GetCursorInteractionLocation();
2490     Объявляет — const FTextLocation NewCursorPosition = FTextLocation(0, 0);
2492     Если (Action == ECursorAction::SelectText)
2494       Если (!SelectionStart.IsSet())
2496         Записывает в this->SelectionStart значение OldCursorPosition
2499     Иначе
2501       Вызывает ClearSelection()
2504     Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2505     Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2506     Вызывает UpdatePreferredCursorScreenOffsetInLine()
2507     Вызывает UpdateCursorHighlight()
2509     Выходит из ближайшего цикла или switch — break;
2511   Ветка ETextLocation::EndOfLine
2513     Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2514     Объявляет — const TArray< FTextLayout::FLineView >& LineViews = TextLayout->GetLineViews();
2515     Объявляет — const int32 CurrentLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInteractionPosition, CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2517     Если (LineViews.IsValidIndex(CurrentLineViewIndex))
2519       Объявляет — const FTextLayout::FLineView& CurrentLineView = LineViews[CurrentLineViewIndex];
2521       Объявляет — const FTextLocation OldCursorPosition = CursorInteractionPosition;
2522       Объявляет — const FTextLocation NewCursorPosition = FTextLocation(OldCursorPosition.GetLineIndex(), FMath::Max(0, CurrentLineView.Range.EndIndex - 1));
2524       Если (Action == ECursorAction::SelectText)
2526         Если (!SelectionStart.IsSet())
2528           Записывает в this->SelectionStart значение OldCursorPosition
2531       Иначе
2533         Вызывает ClearSelection()
2536       Вызывает CursorInfo.SetCursorLocationAndAlignment(*TextLayout, NewCursorPosition, SlateEditableTextTypes::ECursorAlignment::Right)
2537       Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2538       Вызывает UpdatePreferredCursorScreenOffsetInLine()
2539       Вызывает UpdateCursorHighlight()
2542     Выходит из ближайшего цикла или switch — break;
2544   Ветка ETextLocation::EndOfDocument
2546     Если (!TextLayout->IsEmpty())
2548       Объявляет — const FTextLocation OldCursorPosition = CursorInfo.GetCursorInteractionLocation();
2549       Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2551       Объявляет — const int32 LastLineIndex = Lines.Num() - 1;
2552       Объявляет — const FTextLocation NewCursorPosition = FTextLocation(LastLineIndex, Lines[LastLineIndex].Text->Len());
2554       Если (Action == ECursorAction::SelectText)
2556         Если (!SelectionStart.IsSet())
2558           Записывает в this->SelectionStart значение OldCursorPosition
2561       Иначе
2563         Вызывает ClearSelection()
2566       Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2567       Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2568       Вызывает UpdatePreferredCursorScreenOffsetInLine()
2569       Вызывает UpdateCursorHighlight()
2572     Выходит из ближайшего цикла или switch — break;
2574   Ветка ETextLocation::PreviousPage
2576     Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2577     Объявляет — const TArray< FTextLayout::FLineView >& LineViews = TextLayout->GetLineViews();
2578     Объявляет — const int32 CurrentLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInteractionPosition, CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2580     Если (LineViews.IsValidIndex(CurrentLineViewIndex))
2582       Объявляет — const FTextLayout::FLineView& CurrentLineView = LineViews[CurrentLineViewIndex];
2584       Объявляет — const FTextLocation OldCursorPosition = CursorInteractionPosition;
2586       Объявляет — FTextLocation NewCursorPosition;
2587       Объявляет — TOptional<SlateEditableTextTypes::ECursorAlignment> NewCursorAlignment;
2588       Объявляет — const int32 NumLinesToMove = FMath::Max(1, CountVisibleLines(LineViews, CachedSize.Y));
2589       Вызывает TranslateLocationVertical(OldCursorPosition, -NumLinesToMove, TextLayout->GetScale(), NewCursorPosition, NewCursorAlignment)
2591       Если (Action == ECursorAction::SelectText)
2593         Если (!SelectionStart.IsSet())
2595           Записывает в this->SelectionStart значение OldCursorPosition
2598       Иначе
2600         Вызывает ClearSelection()
2603       Если (NewCursorAlignment.IsSet())
2605         Вызывает CursorInfo.SetCursorLocationAndAlignment(*TextLayout, NewCursorPosition, NewCursorAlignment.GetValue())
2607       Иначе
2609         Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2611       Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2612       Вызывает UpdatePreferredCursorScreenOffsetInLine()
2613       Вызывает UpdateCursorHighlight()
2617       Объявляет — const int32 NewLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInfo.GetCursorInteractionLocation(), CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2618       Если (LineViews.IsValidIndex(NewLineViewIndex))
2620         Объявляет — const FTextLayout::FLineView& NewLineView = LineViews[NewLineViewIndex];
2621         Объявляет — const float DeltaScrollY = (NewLineView.Offset.Y - CurrentLineView.Offset.Y) / TextLayout->GetScale();
2622         Записывает в ScrollOffset.Y значение FMath::Max(0.0f, ScrollOffset.Y + DeltaScrollY)
2625         Вызывает PositionToScrollIntoView.Reset()
2629     Выходит из ближайшего цикла или switch — break;
2631   Ветка ETextLocation::NextPage
2633     Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2634     Объявляет — const TArray< FTextLayout::FLineView >& LineViews = TextLayout->GetLineViews();
2635     Объявляет — const int32 CurrentLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInteractionPosition, CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2637     Если (LineViews.IsValidIndex(CurrentLineViewIndex))
2639       Объявляет — const FTextLayout::FLineView& CurrentLineView = LineViews[CurrentLineViewIndex];
2641       Объявляет — const FTextLocation OldCursorPosition = CursorInteractionPosition;
2643       Объявляет — FTextLocation NewCursorPosition;
2644       Объявляет — TOptional<SlateEditableTextTypes::ECursorAlignment> NewCursorAlignment;
2645       Объявляет — const int32 NumLinesToMove = FMath::Max(1, CountVisibleLines(LineViews, CachedSize.Y));
2646       Вызывает TranslateLocationVertical(OldCursorPosition, NumLinesToMove, TextLayout->GetScale(), NewCursorPosition, NewCursorAlignment)
2648       Если (Action == ECursorAction::SelectText)
2650         Если (!SelectionStart.IsSet())
2652           Записывает в this->SelectionStart значение OldCursorPosition
2655       Иначе
2657         Вызывает ClearSelection()
2660       Если (NewCursorAlignment.IsSet())
2662         Вызывает CursorInfo.SetCursorLocationAndAlignment(*TextLayout, NewCursorPosition, NewCursorAlignment.GetValue())
2664       Иначе
2666         Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, NewCursorPosition)
2668       Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
2669       Вызывает UpdatePreferredCursorScreenOffsetInLine()
2670       Вызывает UpdateCursorHighlight()
2674       Объявляет — const int32 NewLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, CursorInfo.GetCursorInteractionLocation(), CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
2675       Если (LineViews.IsValidIndex(NewLineViewIndex))
2677         Объявляет — const FTextLayout::FLineView& NewLineView = LineViews[NewLineViewIndex];
2678         Объявляет — const float DeltaScrollY = (NewLineView.Offset.Y - CurrentLineView.Offset.Y) / TextLayout->GetScale();
2679         Записывает в ScrollOffset.Y значение FMath::Min(TextLayout->GetSize().Y - CachedSize.Y, ScrollOffset.Y + DeltaScrollY)
2682         Вызывает PositionToScrollIntoView.Reset()
2686     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1559030"></a>

## FSlateEditableTextLayout::JumpTo::__anonec8c49ab0502

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2429 · function

```
int32 FSlateEditableTextLayout::JumpTo::__anonec8c49ab0502(const TArray<FTextLayout::FLineView>& LineViews, const float VisibleHeight)
```

Лямбда AST · строки 2429–2450

```
2428 Захват лямбды — []
2430 Объявляет — int32 LinesInView = 0;
2431 Перебор — for (const auto& LineView : LineViews)
2434   Если (LineView.Offset.Y >= 0.0f)
2436     Объявляет — const float EndOffsetY = LineView.Offset.Y + LineView.Size.Y;
2437     Если (EndOffsetY <= VisibleHeight)
2440       Операция — ++LinesInView
2442     Иначе
2445       Выходит из ближайшего цикла или switch — break;
2449 Возвращает LinesInView
```

<a id="sym-1559031"></a>

## FSlateEditableTextLayout::ScrollTo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2690 · function

```
void FSlateEditableTextLayout::ScrollTo(const FTextLocation & NewLocation)
```

AST · строки 2690–2702

```
2692 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2693 Если (Lines.IsValidIndex(NewLocation.GetLineIndex()))
2695   Объявляет — const FTextLayout::FLineModel& Line = Lines[NewLocation.GetLineIndex()];
2696   Если (NewLocation.GetOffset() <= Line.Text->Len())
2698     Записывает в PositionToScrollIntoView значение SlateEditableTextTypes::FScrollInfo(NewLocation, SlateEditableTextTypes::ECursorAlignment::Left)
2699     Вызывает OwnerWidget->EnsureActiveTick()
```

<a id="sym-1559032"></a>

## FSlateEditableTextLayout::ScrollTo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2704 · function

```
void FSlateEditableTextLayout::ScrollTo(const ETextLocation NewLocation)
```

AST · строки 2704–2725

```
2706 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2708 Объявляет — FTextLocation ResolvedTextLocation;
2709 Выбор ветви — switch (NewLocation)
2711   Ветка ETextLocation::BeginningOfDocument
2712     Записывает в ResolvedTextLocation значение FTextLocation(0)
2713     Выходит из ближайшего цикла или switch — break;
2715   Ветка ETextLocation::EndOfDocument
2716     Записывает в ResolvedTextLocation значение FTextLocation(FMath::Max(0, Lines.Num() - 1))
2717     Выходит из ближайшего цикла или switch — break;
2719   Ветка default
2720     Вызывает checkf(false, TEXT("Unsupported ETextLocation mode passed to ScrollTo!"))
2721     Выходит из ближайшего цикла или switch — break;
2724 Вызывает ScrollTo(ResolvedTextLocation)
```

<a id="sym-1559033"></a>

## FSlateEditableTextLayout::UpdateCursorHighlight

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2727 · function

```
void FSlateEditableTextLayout::UpdateCursorHighlight()
```

AST · строки 2727–2866

```
2729 Записывает в PositionToScrollIntoView значение SlateEditableTextTypes::FScrollInfo(CursorInfo.GetCursorInteractionLocation(), CursorInfo.GetCursorAlignment())
2730 Вызывает OwnerWidget->EnsureActiveTick()
2732 Вызывает RemoveCursorHighlight()
2734 Объявляет — static const int32 SelectionHighlightZOrder = -10;
2735 Объявляет — static const int32 SearchHighlightZOrder = -9;
2736 Объявляет — static const int32 CompositionRangeZOrder = 10;
2737 Объявляет — static const int32 CursorZOrder = 11;
2739 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2740 Объявляет — const FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
2742 Объявляет — const bool bHasKeyboardFocus = OwnerWidget->GetSlateWidget()->HasAnyUserFocus().IsSet();
2743 Объявляет — const bool bIsComposing = TextInputMethodContext->IsComposing();
2744 Объявляет — const bool bHasSelection = SelectionLocation != CursorInteractionPosition;
2745 Объявляет — const bool bHasSearch = !SearchText.IsEmpty();
2747 Если (bHasSearch)
2749   Объявляет — const FString& SearchTextString = SearchText.ToString();
2750   Объявляет — const int32 SearchTextLength = SearchTextString.Len();
2752   Объявляет — int32 SearchResultIndex = 0;
2753   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2754   Цикл — for (int32 LineIndex = 0; LineIndex < Lines.Num(); ++LineIndex)
2756     Объявляет — const FTextLayout::FLineModel& Line = Lines[LineIndex];
2758     Объявляет — int32 FindBegin = 0;
2759     Объявляет — int32 CurrentSearchBegin = 0;
2760     Объявляет — const int32 TextLength = Line.Text->Len();
2761     Цикл с условием — while (FindBegin < TextLength && (CurrentSearchBegin = Line.Text->Find(SearchTextString, SearchCase, ESearchDir::FromStart, FindBegin)) != INDEX_NONE)
2763       Записывает в FindBegin значение CurrentSearchBegin + SearchTextLength
2764       Вызывает ActiveLineHighlights.Add(FTextLineHighlight(LineIndex, FTextRange(CurrentSearchBegin, FindBegin), SearchHighlightZOrder, SearchSelectionHighlighter.ToSharedRef()))
2769       Операция — SearchResultIndex++
2770       Вызывает SearchResultToIndexMap.Add(FTextLocation(LineIndex, CurrentSearchBegin), SearchResultIndex)
2774   Вызывает SearchSelectionHighlighter->SetHasKeyboardFocus(bHasKeyboardFocus)
2777 Если (bIsComposing)
2779   Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
2782   Вызывает TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
2784   Объявляет — const FTextRange CompositionRange = TextInputMethodContext->GetCompositionRange();
2785   Объявляет — const FTextLocation CompositionBeginLocation = OffsetLocations.OffsetToTextLocation(CompositionRange.BeginIndex);
2786   Объявляет — const FTextLocation CompositionEndLocation = OffsetLocations.OffsetToTextLocation(CompositionRange.EndIndex);
2789   Если (CompositionBeginLocation.GetLineIndex() == CompositionEndLocation.GetLineIndex())
2791     Объявляет — const FTextRange Range(CompositionBeginLocation.GetOffset(), CompositionEndLocation.GetOffset());
2794     Объявляет — const bool bCursorInRange = (CompositionBeginLocation.GetLineIndex() == CursorInteractionPosition.GetLineIndex() && Range.InclusiveContains(CursorInteractionPosition.GetOffset()));
2795     Если (!Range.IsEmpty() && bCursorInRange)
2797       Вызывает ActiveLineHighlights.Add(FTextLineHighlight(CompositionBeginLocation.GetLineIndex(), Range, CompositionRangeZOrder, TextCompositionHighlighter.ToSharedRef()))
2802 Если (bHasSelection)
2804   Объявляет — const FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
2806   Объявляет — const int32 SelectionBeginningLineIndex = Selection.GetBeginning().GetLineIndex();
2807   Объявляет — const int32 SelectionBeginningLineOffset = Selection.GetBeginning().GetOffset();
2809   Объявляет — const int32 SelectionEndLineIndex = Selection.GetEnd().GetLineIndex();
2810   Объявляет — const int32 SelectionEndLineOffset = Selection.GetEnd().GetOffset();
2812   Вызывает TextSelectionHighlighter->SetHasKeyboardFocus(bHasKeyboardFocus)
2814   Если (SelectionBeginningLineIndex == SelectionEndLineIndex)
2816     Объявляет — const FTextRange Range(SelectionBeginningLineOffset, SelectionEndLineOffset);
2817     Вызывает ActiveLineHighlights.Add(FTextLineHighlight(SelectionBeginningLineIndex, Range, SelectionHighlightZOrder, TextSelectionHighlighter.ToSharedRef()))
2819   Иначе
2821     Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2823     Цикл — for (int32 LineIndex = SelectionBeginningLineIndex; LineIndex <= SelectionEndLineIndex; ++LineIndex)
2825       Если (LineIndex == SelectionBeginningLineIndex)
2827         Объявляет — const FTextRange Range(SelectionBeginningLineOffset, Lines[LineIndex].Text->Len());
2828         Вызывает ActiveLineHighlights.Add(FTextLineHighlight(LineIndex, Range, SelectionHighlightZOrder, TextSelectionHighlighter.ToSharedRef()))
2830       Иначе
2830         Если (LineIndex == SelectionEndLineIndex)
2832           Объявляет — const FTextRange Range(0, SelectionEndLineOffset);
2833           Вызывает ActiveLineHighlights.Add(FTextLineHighlight(LineIndex, Range, SelectionHighlightZOrder, TextSelectionHighlighter.ToSharedRef()))
2835         Иначе
2837           Объявляет — const FTextRange Range(0, Lines[LineIndex].Text->Len());
2838           Вызывает ActiveLineHighlights.Add(FTextLineHighlight(LineIndex, Range, SelectionHighlightZOrder, TextSelectionHighlighter.ToSharedRef()))
2844 Если (bHasKeyboardFocus)
2847   Объявляет — const FTextLocation CursorPosition = CursorInfo.GetCursorLocation();
2849   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2850   Если (Lines.IsValidIndex(CursorPosition.GetLineIndex()))
2854     Объявляет — const FTextSelection CursorSelection = TextLayout->GetGraphemeAt(CursorPosition);
2855     Вызывает ActiveLineHighlights.Add(FTextLineHighlight(CursorPosition.GetLineIndex(), FTextRange(CursorSelection.GetBeginning().GetOffset(), CursorSelection.GetEnd().GetOffset()), CursorZOrder, CursorLineHighlighter.ToSharedRef()))
2860 Перебор — for (const FTextLineHighlight& LineHighlight : ActiveLineHighlights)
2862   Вызывает TextLayout->AddLineHighlight(LineHighlight)
2865 Вызывает VirtualKeyboardEntry->OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-1559034"></a>

## FSlateEditableTextLayout::RemoveCursorHighlight

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2868 · function

```
void FSlateEditableTextLayout::RemoveCursorHighlight()
```

AST · строки 2868–2882

```
2870 Объявляет — const TArray<FTextLayout::FLineModel>& Lines = TextLayout->GetLineModels();
2872 Перебор — for (const FTextLineHighlight& LineHighlight : ActiveLineHighlights)
2874   Если (Lines.IsValidIndex(LineHighlight.LineIndex))
2876     Вызывает TextLayout->RemoveLineHighlight(LineHighlight)
2880 Вызывает ActiveLineHighlights.Empty()
2881 Вызывает SearchResultToIndexMap.Reset()
```

<a id="sym-1559035"></a>

## FSlateEditableTextLayout::UpdatePreferredCursorScreenOffsetInLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2884 · function

```
void FSlateEditableTextLayout::UpdatePreferredCursorScreenOffsetInLine()
```

AST · строки 2884–2887

```
2886 Записывает в PreferredCursorScreenOffsetInLine значение TextLayout->GetLocationAt(CursorInfo.GetCursorInteractionLocation(), CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right).X
```

<a id="sym-1559036"></a>

## FSlateEditableTextLayout::ApplyToSelection

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2889 · function

```
void FSlateEditableTextLayout::ApplyToSelection(const FRunInfo & InRunInfo,const FTextBlockStyle & InStyle)
```

AST · строки 2889–2974

```
2891 Если (OwnerWidget->IsTextReadOnly())
2893   Завершает вызов без значения
2896 Объявляет — FScopedEditableTextTransaction TextTransaction(*this);
2898 Объявляет — const FTextLocation CursorInteractionPosition = CursorInfo.GetCursorInteractionLocation();
2899 Объявляет — const FTextLocation SelectionLocation = SelectionStart.Get(CursorInteractionPosition);
2900 Объявляет — const FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
2902 Объявляет — const int32 SelectionBeginningLineIndex = Selection.GetBeginning().GetLineIndex();
2903 Объявляет — const int32 SelectionBeginningLineOffset = Selection.GetBeginning().GetOffset();
2905 Объявляет — const int32 SelectionEndLineIndex = Selection.GetEnd().GetLineIndex();
2906 Объявляет — const int32 SelectionEndLineOffset = Selection.GetEnd().GetOffset();
2908 Если (SelectionBeginningLineIndex == SelectionEndLineIndex)
2910   Объявляет — TSharedRef<FString> SelectedText = MakeShareable(new FString);
2911   Вызывает TextLayout->GetSelectionAsText(*SelectedText, Selection)
2913   Вызывает TextLayout->RemoveAt(Selection.GetBeginning(), SelectionEndLineOffset - SelectionBeginningLineOffset)
2915   Объявляет — TSharedRef<IRun> StyledRun = CreateTextOrPasswordRun(InRunInfo, SelectedText, InStyle);
2916   Вызывает TextLayout->InsertAt(Selection.GetBeginning(), StyledRun)
2918 Иначе
2920   Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
2923   Объявляет — const FTextLayout::FLineModel& Line = Lines[SelectionBeginningLineIndex];
2925   Объявляет — const FTextLocation LineStartLocation(SelectionBeginningLineIndex, SelectionBeginningLineOffset);
2926   Объявляет — const FTextLocation LineEndLocation(SelectionBeginningLineIndex, Line.Text->Len());
2928   Объявляет — TSharedRef<FString> SelectedText = MakeShareable(new FString);
2929   Вызывает TextLayout->GetSelectionAsText(*SelectedText, FTextSelection(LineStartLocation, LineEndLocation))
2931   Вызывает TextLayout->RemoveAt(LineStartLocation, LineEndLocation.GetOffset() - LineStartLocation.GetOffset())
2933   Объявляет — TSharedRef<IRun> StyledRun = CreateTextOrPasswordRun(InRunInfo, SelectedText, InStyle);
2934   Вызывает TextLayout->InsertAt(LineStartLocation, StyledRun)
2937   Цикл — for (int32 LineIndex = SelectionBeginningLineIndex + 1; LineIndex < SelectionEndLineIndex; ++LineIndex)
2939     Объявляет — const FTextLayout::FLineModel& Line = Lines[LineIndex];
2941     Объявляет — const FTextLocation LineStartLocation(LineIndex, 0);
2942     Объявляет — const FTextLocation LineEndLocation(LineIndex, Line.Text->Len());
2944     Объявляет — TSharedRef<FString> SelectedText = MakeShareable(new FString);
2945     Вызывает TextLayout->GetSelectionAsText(*SelectedText, FTextSelection(LineStartLocation, LineEndLocation))
2947     Вызывает TextLayout->RemoveAt(LineStartLocation, LineEndLocation.GetOffset() - LineStartLocation.GetOffset())
2949     Объявляет — TSharedRef<IRun> StyledRun = CreateTextOrPasswordRun(InRunInfo, SelectedText, InStyle);
2950     Вызывает TextLayout->InsertAt(LineStartLocation, StyledRun)
2954   Объявляет — const FTextLayout::FLineModel& Line = Lines[SelectionEndLineIndex];
2956   Объявляет — const FTextLocation LineStartLocation(SelectionEndLineIndex, 0);
2957   Объявляет — const FTextLocation LineEndLocation(SelectionEndLineIndex, SelectionEndLineOffset);
2959   Объявляет — TSharedRef<FString> SelectedText = MakeShareable(new FString);
2960   Вызывает TextLayout->GetSelectionAsText(*SelectedText, FTextSelection(LineStartLocation, LineEndLocation))
2962   Вызывает TextLayout->RemoveAt(LineStartLocation, LineEndLocation.GetOffset() - LineStartLocation.GetOffset())
2964   Объявляет — TSharedRef<IRun> StyledRun = CreateTextOrPasswordRun(InRunInfo, SelectedText, InStyle);
2965   Вызывает TextLayout->InsertAt(LineStartLocation, StyledRun)
2969 Записывает в SelectionStart значение SelectionLocation
2970 Вызывает CursorInfo.SetCursorLocationAndCalculateAlignment(*TextLayout, CursorInteractionPosition)
2972 Вызывает UpdatePreferredCursorScreenOffsetInLine()
2973 Вызывает UpdateCursorHighlight()
```

<a id="sym-1559037"></a>

## FSlateEditableTextLayout::GetRunUnderCursor

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 2976 · function

```
TSharedPtr<const IRun> FSlateEditableTextLayout::GetRunUnderCursor() const
```

AST · строки 2976–2998

```
2978 Объявляет — const TArray<FTextLayout::FLineModel>& Lines = TextLayout->GetLineModels();
2980 Объявляет — const FTextLocation CursorInteractionLocation = CursorInfo.GetCursorInteractionLocation();
2981 Если (Lines.IsValidIndex(CursorInteractionLocation.GetLineIndex()))
2983   Объявляет — const FTextLayout::FLineModel& LineModel = Lines[CursorInteractionLocation.GetLineIndex()];
2984   Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); ++RunIndex)
2986     Объявляет — const FTextLayout::FRunModel& RunModel = LineModel.Runs[RunIndex];
2987     Объявляет — const FTextRange RunRange = RunModel.GetTextRange();
2989     Объявляет — const bool bIsLastRun = RunIndex == LineModel.Runs.Num() - 1;
2990     Если (RunRange.Contains(CursorInteractionLocation.GetOffset()) || bIsLastRun)
2992       Возвращает RunModel.GetRun()
2997 Возвращает nullptr
```

<a id="sym-1559038"></a>

## FSlateEditableTextLayout::GetSelectedRuns

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3000 · function

```
TArray<TSharedRef<const IRun>> FSlateEditableTextLayout::GetSelectedRuns() const
```

AST · строки 3000–3068

```
3002 Объявляет — TArray<TSharedRef<const IRun>> Runs;
3004 Если (AnyTextSelected())
3006   Объявляет — const TArray<FTextLayout::FLineModel>& Lines = TextLayout->GetLineModels();
3007   Объявляет — const FTextLocation CursorInteractionLocation = CursorInfo.GetCursorInteractionLocation();
3008   Если (Lines.IsValidIndex(SelectionStart.GetValue().GetLineIndex()) && Lines.IsValidIndex(CursorInteractionLocation.GetLineIndex()))
3010     Объявляет — const FTextSelection Selection(SelectionStart.GetValue(), CursorInteractionLocation);
3011     Объявляет — const int32 StartLine = Selection.GetBeginning().GetLineIndex();
3012     Объявляет — const int32 EndLine = Selection.GetEnd().GetLineIndex();
3015     Цикл — for (int32 LineIndex = StartLine; LineIndex <= EndLine; LineIndex++)
3017       Объявляет — const bool bIsFirstLine = LineIndex == StartLine;
3018       Объявляет — const bool bIsLastLine = LineIndex == EndLine;
3020       Объявляет — const FTextLayout::FLineModel& LineModel = Lines[LineIndex];
3021       Цикл — for (int32 RunIndex = 0; RunIndex < LineModel.Runs.Num(); ++RunIndex)
3023         Объявляет — const FTextLayout::FRunModel& RunModel = LineModel.Runs[RunIndex];
3026         Если (!bIsFirstLine && !bIsLastLine)
3029           Вызывает Runs.Add(RunModel.GetRun())
3031         Иначе
3033           Объявляет — const FTextRange RunRange = RunModel.GetTextRange();
3034           Если (bIsFirstLine && !bIsLastLine)
3037             Объявляет — const FTextRange IntersectedRange = RunRange.Intersect(FTextRange(Selection.GetBeginning().GetOffset(), LineModel.Text->Len()));
3038             Если (!IntersectedRange.IsEmpty())
3040               Вызывает Runs.Add(RunModel.GetRun())
3043           Иначе
3043             Если (!bIsFirstLine && bIsLastLine)
3046               Объявляет — const FTextRange IntersectedRange = RunRange.Intersect(FTextRange(0, Selection.GetEnd().GetOffset()));
3047               Если (!IntersectedRange.IsEmpty())
3049                 Вызывает Runs.Add(RunModel.GetRun())
3052             Иначе
3055               Объявляет — const FTextRange IntersectedRange = RunRange.Intersect(FTextRange(Selection.GetBeginning().GetOffset(), Selection.GetEnd().GetOffset()));
3056               Если (!IntersectedRange.IsEmpty())
3058                 Вызывает Runs.Add(RunModel.GetRun())
3067 Возвращает Runs
```

<a id="sym-1559039"></a>

## FSlateEditableTextLayout::GetCursorLocation

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3070 · function

```
FTextLocation FSlateEditableTextLayout::GetCursorLocation() const
```

Возвращает результат CursorInfo.GetCursorInteractionLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3070–3073

```
3072 Возвращает CursorInfo.GetCursorInteractionLocation()
```

<a id="sym-1559040"></a>

## FSlateEditableTextLayout::TranslatedLocation

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3075 · function

```
FTextLocation FSlateEditableTextLayout::TranslatedLocation(const FTextLocation & Location,int8 Direction) const
```

AST · строки 3075–3111

```
3077 Вызывает check(Direction != 0)
3079 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3082 Вызывает GraphemeBreakIterator->SetStringRef(&Lines[Location.GetLineIndex()].Text.Get())
3083 Объявляет — const int32 NewOffsetInLine = (Direction > 0) ? GraphemeBreakIterator->MoveToCandidateAfter(Location.GetOffset()) : GraphemeBreakIterator->MoveToCandidateBefore(Location.GetOffset());
3084 Вызывает GraphemeBreakIterator->ClearString()
3087 Если (NewOffsetInLine == INDEX_NONE)
3089   Если (Direction > 0)
3092     Если (Location.GetLineIndex() < Lines.Num() - 1)
3094       Возвращает FTextLocation(Location.GetLineIndex() + 1, 0)
3097   Иначе
3097     Если (Location.GetLineIndex() > 0)
3100       Объявляет — const int32 NewLineIndex = Location.GetLineIndex() - 1;
3101       Возвращает FTextLocation(NewLineIndex, Lines[NewLineIndex].Text->Len())
3105   Возвращает Location
3109 Вызывает check(NewOffsetInLine >= 0 && NewOffsetInLine <= Lines[Location.GetLineIndex()].Text->Len())
3110 Возвращает FTextLocation(Location.GetLineIndex(), NewOffsetInLine)
```

<a id="sym-1559041"></a>

## FSlateEditableTextLayout::TranslateLocationVertical

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3113 · function

```
void FSlateEditableTextLayout::TranslateLocationVertical(const FTextLocation & Location,int32 NumLinesToMove,float GeometryScale,FTextLocation & OutCursorPosition,TOptional<SlateEditableTextTypes::ECursorAlignment> & OutCursorAlignment) const
```

AST · строки 3113–3137

```
3115 Объявляет — const TArray< FTextLayout::FLineView >& LineViews = TextLayout->GetLineViews();
3116 Объявляет — const int32 NumberOfLineViews = LineViews.Num();
3118 Объявляет — const int32 CurrentLineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, Location, CursorInfo.GetCursorAlignment() == SlateEditableTextTypes::ECursorAlignment::Right);
3119 Вызывает ensure(CurrentLineViewIndex != INDEX_NONE)
3120 Объявляет — const FTextLayout::FLineView& CurrentLineView = LineViews[CurrentLineViewIndex];
3122 Объявляет — const int32 NewLineViewIndex = FMath::Clamp(CurrentLineViewIndex + NumLinesToMove, 0, NumberOfLineViews - 1);
3123 Объявляет — const FTextLayout::FLineView& NewLineView = LineViews[NewLineViewIndex];
3126 Объявляет — ETextHitPoint HitPoint = ETextHitPoint::WithinText;
3127 Записывает в OutCursorPosition значение TextLayout->GetTextLocationAt(NewLineView, FVector2D(PreferredCursorScreenOffsetInLine, NewLineView.Offset.Y) * GeometryScale, &HitPoint)
3132 Если (HitPoint == ETextHitPoint::RightGutter)
3134   Записывает в OutCursorPosition значение FTextLocation(OutCursorPosition, -1)
3135   Записывает в OutCursorAlignment значение SlateEditableTextTypes::ECursorAlignment::Right
```

<a id="sym-1559042"></a>

## FSlateEditableTextLayout::ScanForWordBoundary

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3139 · function

```
FTextLocation FSlateEditableTextLayout::ScanForWordBoundary(const FTextLocation & CurrentLocation,int8 Direction) const
```

AST · строки 3139–3149

```
3141 Объявляет — FTextLocation Location = TranslatedLocation(CurrentLocation, Direction);
3143 Цикл с условием — while (!IsAtBeginningOfDocument(Location) && !IsAtBeginningOfLine(Location) && !IsAtEndOfDocument(Location) && !IsAtEndOfLine(Location) && !IsAtWordStart(Location))
3145   Записывает в Location значение TranslatedLocation(Location, Direction)
3148 Возвращает Location
```

<a id="sym-1559043"></a>

## FSlateEditableTextLayout::GetCharacterAt

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3151 · function

```
TCHAR FSlateEditableTextLayout::GetCharacterAt(const FTextLocation & Location) const
```

AST · строки 3151–3159

```
3153 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3155 Объявляет — const bool bIsLineEmpty = Lines[Location.GetLineIndex()].Text->IsEmpty();
3156 Возвращает (bIsLineEmpty) ? '\n' : (*Lines[Location.GetLineIndex()].Text)[Location.GetOffset()]
```

<a id="sym-1559044"></a>

## FSlateEditableTextLayout::IsAtBeginningOfDocument

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3161 · function

```
bool FSlateEditableTextLayout::IsAtBeginningOfDocument(const FTextLocation & Location) const
```

AST · строки 3161–3164

```
3163 Возвращает Location.GetLineIndex() == 0 && Location.GetOffset() == 0
```

<a id="sym-1559045"></a>

## FSlateEditableTextLayout::IsAtEndOfDocument

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3166 · function

```
bool FSlateEditableTextLayout::IsAtEndOfDocument(const FTextLocation & Location) const
```

AST · строки 3166–3172

```
3168 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3169 Объявляет — const int32 NumberOfLines = Lines.Num();
3171 Возвращает NumberOfLines == 0 || (NumberOfLines - 1 == Location.GetLineIndex() && Lines[Location.GetLineIndex()].Text->Len() == Location.GetOffset())
```

<a id="sym-1559046"></a>

## FSlateEditableTextLayout::IsAtBeginningOfLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3174 · function

```
bool FSlateEditableTextLayout::IsAtBeginningOfLine(const FTextLocation & Location) const
```

AST · строки 3174–3177

```
3176 Возвращает Location.GetOffset() == 0
```

<a id="sym-1559047"></a>

## FSlateEditableTextLayout::IsAtEndOfLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3179 · function

```
bool FSlateEditableTextLayout::IsAtEndOfLine(const FTextLocation & Location) const
```

AST · строки 3179–3183

```
3181 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3182 Возвращает Lines[Location.GetLineIndex()].Text->Len() == Location.GetOffset()
```

<a id="sym-1559048"></a>

## FSlateEditableTextLayout::IsAtWordStart

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3185 · function

```
bool FSlateEditableTextLayout::IsAtWordStart(const FTextLocation & Location) const
```

AST · строки 3185–3191

```
3187 Объявляет — const FTextSelection WordUnderCursor = TextLayout->GetWordAt(Location);
3188 Объявляет — const FTextLocation WordStart = WordUnderCursor.GetBeginning();
3190 Возвращает WordStart.IsValid() && WordStart == Location
```

<a id="sym-1559049"></a>

## FSlateEditableTextLayout::RestoreOriginalText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3193 · function

```
void FSlateEditableTextLayout::RestoreOriginalText()
```

AST · строки 3193–3203

```
3195 Если (HasTextChangedFromOriginal())
3197   Вызывает SetEditableText(OriginalText.Text)
3198   Вызывает TextLayout->UpdateIfNeeded()
3201   Вызывает OwnerWidget->OnTextCommitted(OriginalText.Text, ETextCommit::OnCleared)
```

<a id="sym-1559050"></a>

## FSlateEditableTextLayout::HasTextChangedFromOriginal

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3205 · function

```
bool FSlateEditableTextLayout::HasTextChangedFromOriginal() const
```

AST · строки 3205–3214

```
3207 Объявляет — bool bHasChanged = false;
3208 Если (!OwnerWidget->IsTextReadOnly())
3210   Объявляет — const FText EditedText = GetEditableText();
3211   Записывает в bHasChanged значение !EditedText.ToString().Equals(OriginalText.Text.ToString(), ESearchCase::CaseSensitive)
3213 Возвращает bHasChanged
```

<a id="sym-1559051"></a>

## FSlateEditableTextLayout::BeginEditTransaction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3216 · function

```
void FSlateEditableTextLayout::BeginEditTransaction()
```

AST · строки 3216–3232

```
3218 Обновляет NumTransactionsOpened операцией += с 1
3220 Если (NumTransactionsOpened > 1 || OwnerWidget->IsTextReadOnly())
3225   Завершает вызов без значения
3230 Записывает в StateBeforeChangingText значение SlateEditableTextTypes::FUndoState()
3231 Вызывает MakeUndoState(StateBeforeChangingText.GetValue())
```

<a id="sym-1559052"></a>

## FSlateEditableTextLayout::EndEditTransaction

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3234 · function

```
void FSlateEditableTextLayout::EndEditTransaction()
```

AST · строки 3234–3319

```
3236 Обновляет NumTransactionsOpened операцией -= с 1
3238 Вызывает check(NumTransactionsOpened >= 0)
3240 Если (NumTransactionsOpened > 0)
3245   Завершает вызов без значения
3248 Если (!StateBeforeChangingText.IsSet())
3253   Завершает вызов без значения
3257 Объявляет — const FText EditedText = GetEditableText();
3260 Объявляет — const bool bHasTextChanged = !EditedText.ToString().Equals(StateBeforeChangingText.GetValue().Text.ToString(), ESearchCase::CaseSensitive);
3261 Если (bHasTextChanged)
3264   Вызывает SaveText(EditedText)
3266   Если (TextInputMethodChangeNotifier.IsValid() && TextInputMethodContext.IsValid())
3272     Если (!TextInputMethodContext->IsComposing())
3278       Объявляет — FString OldString = StateBeforeChangingText.GetValue().Text.ToString();
3279       Вызывает OldString.ReplaceInline(TEXT("\r\n"), TEXT("\n"), ESearchCase::CaseSensitive)
3280       Объявляет — FString NewString;
3281       Вызывает TextLayout->GetAsTextAndOffsets(&NewString, nullptr, GIMETSFLineTerminator)
3286       Объявляет — int32 ChangedBeginIndex = 0;
3287       Объявляет — int32 ChangedOldLength = 0;
3288       Объявляет — int32 ChangedNewLength = 0;
3289       Если (SlateEditableTextLayoutIME::ComputeMinimalChangedRange(OldString, NewString, ChangedBeginIndex, ChangedOldLength, ChangedNewLength))
3291         Вызывает TextInputMethodChangeNotifier->NotifyTextChanged(ChangedBeginIndex, ChangedOldLength, ChangedNewLength)
3297   Вызывает PushUndoState(StateBeforeChangingText.GetValue())
3299   Вызывает TextLayout->UpdateIfNeeded()
3302   Вызывает BroadcastOnTextChanged(EditedText)
3304   Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
3307   Вызывает UpdatePreferredCursorScreenOffsetInLine()
3311   Если (Marshaller->RequiresLiveUpdate())
3313     Вызывает ForceRefreshTextLayout(EditedText)
3318 Вызывает StateBeforeChangingText.Reset()
```

<a id="sym-1559053"></a>

## FSlateEditableTextLayout::PushUndoState

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3321 · function

```
void FSlateEditableTextLayout::PushUndoState(const SlateEditableTextTypes::FUndoState & InUndoState)
```

AST · строки 3321–3341

```
3325 Если (CurrentUndoLevel != INDEX_NONE)
3327   Вызывает UndoStates.RemoveAt(CurrentUndoLevel, UndoStates.Num() - CurrentUndoLevel)
3330   Записывает в CurrentUndoLevel значение INDEX_NONE
3334 Вызывает UndoStates.Add(InUndoState)
3337 Если (UndoStates.Num() > EditableTextDefs::MaxUndoLevels)
3339   Вызывает UndoStates.RemoveAt(0)
```

<a id="sym-1559054"></a>

## FSlateEditableTextLayout::ClearUndoStates

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3343 · function

```
void FSlateEditableTextLayout::ClearUndoStates()
```

AST · строки 3343–3347

```
3345 Записывает в CurrentUndoLevel значение INDEX_NONE
3346 Вызывает UndoStates.Empty()
```

<a id="sym-1559055"></a>

## FSlateEditableTextLayout::MakeUndoState

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3349 · function

```
void FSlateEditableTextLayout::MakeUndoState(SlateEditableTextTypes::FUndoState & OutUndoState)
```

AST · строки 3349–3357

```
3352 Объявляет — const FText EditedText = GetEditableText();
3354 Записывает в OutUndoState.Text значение EditedText
3355 Записывает в OutUndoState.CursorInfo значение CursorInfo
3356 Записывает в OutUndoState.SelectionStart значение SelectionStart
```

<a id="sym-1559056"></a>

## FSlateEditableTextLayout::CanExecuteUndo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3359 · function

```
bool FSlateEditableTextLayout::CanExecuteUndo() const
```

AST · строки 3359–3367

```
3366 Возвращает !OwnerWidget->IsTextReadOnly()/* && UndoStates.Num() > 0*/ && !TextInputMethodContext->IsComposing()
```

<a id="sym-1559057"></a>

## FSlateEditableTextLayout::Undo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3369 · function

```
void FSlateEditableTextLayout::Undo()
```

AST · строки 3369–3417

```
3371 Если (!OwnerWidget->IsTextReadOnly() && UndoStates.Num() > 0 && !TextInputMethodContext->IsComposing())
3374   Объявляет — int32 UndoStateIndex;
3375   Если (CurrentUndoLevel == INDEX_NONE)
3378     Записывает в UndoStateIndex значение UndoStates.Num() - 1
3381     Объявляет — SlateEditableTextTypes::FUndoState NewUndoState;
3382     Вызывает MakeUndoState(NewUndoState)
3383     Вызывает PushUndoState(NewUndoState)
3385   Иначе
3388     Записывает в UndoStateIndex значение CurrentUndoLevel - 1
3392   Если (UndoStateIndex >= 0)
3396     Объявляет — const SlateEditableTextTypes::FUndoState& UndoState = UndoStates[UndoStateIndex];
3398     Вызывает SaveText(UndoState.Text)
3400     Если (SetEditableText(UndoState.Text))
3403       Вызывает BroadcastOnTextChanged(UndoState.Text)
3406     Записывает в CursorInfo значение UndoState.CursorInfo.CreateUndo()
3407     Записывает в SelectionStart значение UndoState.SelectionStart
3409     Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
3411     Вызывает UpdateCursorHighlight()
3414     Записывает в CurrentUndoLevel значение UndoStateIndex
```

<a id="sym-1559058"></a>

## FSlateEditableTextLayout::CanExecuteRedo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3419 · function

```
bool FSlateEditableTextLayout::CanExecuteRedo() const
```

AST · строки 3419–3423

```
3422 Возвращает !OwnerWidget->IsTextReadOnly() /*&& CurrentUndoLevel != INDEX_NONE*/ && !TextInputMethodContext->IsComposing()
```

<a id="sym-1559059"></a>

## FSlateEditableTextLayout::Redo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3425 · function

```
void FSlateEditableTextLayout::Redo()
```

AST · строки 3425–3467

```
3429 Если (!OwnerWidget->IsTextReadOnly() && CurrentUndoLevel != INDEX_NONE && !TextInputMethodContext->IsComposing())
3431   Объявляет — const int32 NextUndoLevel = CurrentUndoLevel + 1;
3432   Если (UndoStates.Num() > NextUndoLevel)
3437     Объявляет — const SlateEditableTextTypes::FUndoState& UndoState = UndoStates[NextUndoLevel];
3439     Вызывает SaveText(UndoState.Text)
3441     Если (SetEditableText(UndoState.Text))
3444       Вызывает BroadcastOnTextChanged(UndoState.Text)
3447     Вызывает CursorInfo.RestoreFromUndo(UndoState.CursorInfo)
3448     Записывает в SelectionStart значение UndoState.SelectionStart
3450     Вызывает OwnerWidget->OnCursorMoved(CursorInfo.GetCursorInteractionLocation())
3452     Вызывает UpdateCursorHighlight()
3455     Записывает в CurrentUndoLevel значение NextUndoLevel
3457     Если (UndoStates.Num() <= CurrentUndoLevel + 1)
3460       Записывает в CurrentUndoLevel значение INDEX_NONE
3463       Вызывает UndoStates.RemoveAt(UndoStates.Num() - 1)
```

<a id="sym-1559060"></a>

## FSlateEditableTextLayout::SaveText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3469 · function

```
void FSlateEditableTextLayout::SaveText(const FText & TextToSave)
```

AST · строки 3469–3479

```
3471 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidget();
3475 Если (!BoundText.IsBound(OwnerSlateWidget.Get()))
3477   Вызывает BoundText.Assign(OwnerSlateWidget.Get(), TextToSave)
```

<a id="sym-1559061"></a>

## FSlateEditableTextLayout::LoadText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3481 · function

```
void FSlateEditableTextLayout::LoadText()
```

AST · строки 3481–3498

```
3483 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerWidget->GetSlateWidget();
3486 Если (BoundText.IsBound(OwnerSlateWidget.Get()))
3488   Записывает в bForceBoundTextReview значение true
3489   Вызывает BoundText.UpdateNow(OwnerSlateWidget.Get())
3490   Если (bForceBoundTextReview)
3494     Вызывает OnBoundTextChanged()
3496   Вызывает TextLayout->UpdateIfNeeded()
```

<a id="sym-1559062"></a>

## FSlateEditableTextLayout::ComputeVolatility

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3500 · function

```
bool FSlateEditableTextLayout::ComputeVolatility() const
```

AST · строки 3500–3503

```
3502 Возвращает OwnerWidget->GetSlateWidget()->HasAnyUserFocus().IsSet() && CursorLineHighlighter->GetDrawCursor()
```

<a id="sym-1559063"></a>

## FSlateEditableTextLayout::UpdateTextChangedByVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3505 · function

```
void FSlateEditableTextLayout::UpdateTextChangedByVirtualKeyboard()
```

AST · строки 3505–3515

```
3507 Если (bTextChangedByVirtualKeyboard)
3509   Вызывает SetEditableText(VirtualKeyboardText)
3510   Вызывает TextLayout->UpdateIfNeeded()
3512   Вызывает BroadcastOnTextChanged(GetEditableText())
3513   Записывает в bTextChangedByVirtualKeyboard значение false
```

<a id="sym-1559064"></a>

## FSlateEditableTextLayout::Tick

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3517 · function

```
void FSlateEditableTextLayout::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 3517–3662

```
3519 Вызывает check(IsInGameThread())
3521 Объявляет — const bool bTextChangedByVKThisTick = bTextChangedByVirtualKeyboard;
3523 Вызывает UpdateTextChangedByVirtualKeyboard()
3525 Если (bTextCommittedByVirtualKeyboard)
3528   Вызывает OwnerWidget->OnTextCommitted(GetEditableText(), VirtualKeyboardTextCommitType)
3529   Записывает в bTextCommittedByVirtualKeyboard значение false
3532 Если (TextInputMethodChangeNotifier.IsValid() && TextInputMethodContext.IsValid() && TextInputMethodContext->UpdateCachedGeometry(AllottedGeometry))
3534   Вызывает TextInputMethodChangeNotifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Changed)
3538 Объявляет — const bool bShouldAppearFocused = FSlateApplication::Get().AllowMoveCursor() && (OwnerWidget->GetSlateWidget()->HasAnyUserFocus().IsSet() || HasActiveContextMenu());
3540 Если (bShouldAppearFocused)
3543   Вызывает TextLayout->SetTextOverflowPolicy(ETextOverflowPolicy::Clip)
3545   Вызывает RefreshImpl(nullptr)
3547 Иначе
3549   Вызывает TextLayout->SetTextOverflowPolicy(OverflowPolicyOverride)
3552   Вызывает Refresh()
3556 Если (bSelectionChangedExternally && bTextChangedByVKThisTick)
3558   Записывает в bSelectionChangedExternally значение false
3559   Если (TextInputMethodContext.IsValid())
3561     Если (ExternalSelectionStart <= ExternalSelectionEnd)
3563       Вызывает TextInputMethodContext->SetSelectionRange(ExternalSelectionStart, ExternalSelectionEnd - ExternalSelectionStart, ITextInputMethodContext::ECaretPosition::Beginning)
3565     Иначе
3567       Вызывает TextInputMethodContext->SetSelectionRange(ExternalSelectionEnd, ExternalSelectionStart - ExternalSelectionEnd, ITextInputMethodContext::ECaretPosition::Ending)
3574 Объявляет — const FText& SearchTextToSet = BoundSearchText.Get();
3575 Если (!BoundSearchTextLastTick.IdenticalTo(SearchTextToSet))
3578   Если (!BoundSearchTextLastTick.IsDisplayStringEqualTo(SearchTextToSet))
3580     Вызывает BeginSearch(SearchTextToSet)
3584   Записывает в BoundSearchTextLastTick значение FTextSnapshot(SearchTextToSet)
3588 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(TextStyle.Font);
3589 Объявляет — const float CaretWidth = FTextEditHelper::CalculateCaretWidth(FontMaxCharHeight);
3594 Объявляет — const EVisibility ScrollBarVisibilityOverride = ((AutoWrapText.Get() && CachedSize.IsZero()) || !OwnerWidget->IsMultiLineTextEdit()) ? EVisibility::Collapsed : EVisibility::Visible;
3598 Если (PositionToScrollIntoView.IsSet() && !bTextChangedByVKThisTick)
3600   Объявляет — const SlateEditableTextTypes::FScrollInfo& ScrollInfo = PositionToScrollIntoView.GetValue();
3602   Объявляет — const TArray<FTextLayout::FLineView>& LineViews = TextLayout->GetLineViews();
3603   Объявляет — const int32 LineViewIndex = TextLayout->GetLineViewIndexForTextLocation(LineViews, ScrollInfo.Position, ScrollInfo.Alignment == SlateEditableTextTypes::ECursorAlignment::Right);
3604   Если (LineViews.IsValidIndex(LineViewIndex))
3606     Объявляет — const FTextLayout::FLineView& LineView = LineViews[LineViewIndex];
3607     Объявляет — const FSlateRect LocalLineViewRect(LineView.Offset / TextLayout->GetScale(), (LineView.Offset + LineView.Size) / TextLayout->GetScale());
3609     Объявляет — const FVector2D LocalCursorLocation = TextLayout->GetLocationAt(ScrollInfo.Position, ScrollInfo.Alignment == SlateEditableTextTypes::ECursorAlignment::Right) / TextLayout->GetScale();
3610     Объявляет — const FSlateRect LocalCursorRect(LocalCursorLocation, FVector2f(LocalCursorLocation.X + CaretWidth, LocalCursorLocation.Y + FontMaxCharHeight));
3612     Если (LocalCursorRect.Left < 0.0f)
3614       Обновляет ScrollOffset.X операцией += с LocalCursorRect.Left
3616     Иначе
3616       Если (LocalCursorRect.Right > AllottedGeometry.GetLocalSize().X)
3618         Обновляет ScrollOffset.X операцией += с (LocalCursorRect.Right - AllottedGeometry.GetLocalSize().X)
3621     Если (LocalLineViewRect.Top < 0.0f)
3623       Обновляет ScrollOffset.Y операцией += с LocalLineViewRect.Top
3625     Иначе
3625       Если (LocalLineViewRect.Bottom > AllottedGeometry.GetLocalSize().Y)
3627         Обновляет ScrollOffset.Y операцией += с (LocalLineViewRect.Bottom - AllottedGeometry.GetLocalSize().Y)
3631   Вызывает PositionToScrollIntoView.Reset()
3636 Объявляет — const float ContentSize = TextLayout->GetSize().X;
3637 Объявляет — const float VisibleSize = AllottedGeometry.GetLocalSize().X;
3640 Объявляет — const float ViewFraction = (VisibleSize > 0.0f && ContentSize > 0.0f) ? VisibleSize / ContentSize : 1;
3641 Объявляет — const float ViewOffset = (ContentSize > 0.0f && ViewFraction < 1.0f) ? FMath::Clamp<float>(ScrollOffset.X / ContentSize, 0.0f, 1.0f - ViewFraction) : 0.0f;
3644 Записывает в ScrollOffset.X значение ViewOffset * ContentSize
3645 Записывает в ScrollOffset.X значение OwnerWidget->UpdateAndClampHorizontalScrollBar(ViewOffset, ViewFraction, ScrollBarVisibilityOverride)
3649 Объявляет — const float ContentSize = TextLayout->GetSize().Y;
3650 Объявляет — const float VisibleSize = AllottedGeometry.GetLocalSize().Y;
3653 Объявляет — const float ViewFraction = (VisibleSize > 0.0f && ContentSize > 0.0f) ? VisibleSize / ContentSize : 1;
3654 Объявляет — const float ViewOffset = (ContentSize > 0.0f && ViewFraction < 1.0f) ? FMath::Clamp<float>(ScrollOffset.Y / ContentSize, 0.0f, 1.0f - ViewFraction) : 0.0f;
3657 Записывает в ScrollOffset.Y значение ViewOffset * ContentSize
3658 Записывает в ScrollOffset.Y значение OwnerWidget->UpdateAndClampVerticalScrollBar(ViewOffset, ViewFraction, ScrollBarVisibilityOverride)
3661 Вызывает TextLayout->SetVisibleRegion(AllottedGeometry.Size, FVector2D(ScrollOffset) * TextLayout->GetScale())
```

<a id="sym-1559065"></a>

## FSlateEditableTextLayout::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3664 · function

```
int32 FSlateEditableTextLayout::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 3664–3693

```
3668 Объявляет — const FVector2f PreviousCachedSize = CachedSize;
3669 Записывает в CachedSize значение FVector2f(AllottedGeometry.GetLocalSize())
3672 Если (PreviousCachedSize == FVector2f::Zero())
3674   Вызывает TextLayout->SetVisibleRegion(FVector2D(CachedSize), FVector2D(ScrollOffset) * TextLayout->GetScale())
3675   Вызывает TextLayout->UpdateIfNeeded()
3679 Если (TextLayout->IsEmpty() && HintTextLayout.IsValid())
3682   Объявляет — FLinearColor ThisColorAndOpacity = TextStyle.ColorAndOpacity.GetColor(InWidgetStyle);
3683   Записывает в ThisColorAndOpacity.A значение GetHintTextOpacity()
3684   Записывает в HintTextStyle.ColorAndOpacity значение ThisColorAndOpacity
3685   Вызывает HintTextLayout->OverrideTextStyle(HintTextStyle)
3687   Записывает в LayerId значение HintTextLayout->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
3690 Записывает в LayerId значение TextLayout->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
3692 Возвращает LayerId
```

<a id="sym-1559066"></a>

## FSlateEditableTextLayout::SetCachedSize

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3695 · function

```
void FSlateEditableTextLayout::SetCachedSize(const FGeometry & AllottedGeometry)
```

AST · строки 3695–3698

```
3697 Записывает в CachedSize значение FVector2f(AllottedGeometry.GetLocalSize())
```

<a id="sym-1559067"></a>

## FSlateEditableTextLayout::CacheDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3700 · function

```
void FSlateEditableTextLayout::CacheDesiredSize(float LayoutScaleMultiplier)
```

AST · строки 3700–3729

```
3702 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(TextStyle.Font);
3703 Объявляет — const float CaretWidth = FTextEditHelper::CalculateCaretWidth(FontMaxCharHeight);
3706 Объявляет — float WrappingWidth = WrapTextAt.Get();
3710 Если (AutoWrapText.Get() && CachedSize.X >= 1.0f)
3712   Записывает в WrappingWidth значение (WrappingWidth >= 1.0f) ? FMath::Min(WrappingWidth, CachedSize.X) : CachedSize.X
3716 Объявляет — FMargin MarginValue = Margin.Get();
3717 Обновляет MarginValue.Left операцией += с CaretWidth
3718 Обновляет MarginValue.Right операцией += с CaretWidth
3720 Вызывает TextLayout->SetScale(LayoutScaleMultiplier)
3721 Вызывает TextLayout->SetWrappingWidth(WrappingWidth)
3722 Вызывает TextLayout->SetWrappingPolicy(WrappingPolicy.Get())
3723 Вызывает TextLayout->SetMargin(MarginValue)
3724 Вызывает TextLayout->SetLineHeightPercentage(LineHeightPercentage.Get())
3725 Вызывает TextLayout->SetApplyLineHeightToBottomLine(ApplyLineHeightToBottomLine.Get())
3726 Вызывает TextLayout->SetJustification(Justification.Get())
3727 Вызывает TextLayout->SetVisibleRegion(FVector2D(CachedSize), FVector2D(ScrollOffset) * TextLayout->GetScale())
3728 Вызывает TextLayout->UpdateIfNeeded()
```

<a id="sym-1559068"></a>

## FSlateEditableTextLayout::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3731 · function

```
FVector2D FSlateEditableTextLayout::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 3731–3780

```
3733 Вызывает check(IsInGameThread())
3735 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(TextStyle.Font);
3736 Объявляет — const float CaretWidth = FTextEditHelper::CalculateCaretWidth(FontMaxCharHeight);
3738 Объявляет — const float WrappingWidth = WrapTextAt.Get();
3739 Объявляет — float DesiredWidth = 0.0f;
3740 Объявляет — float DesiredHeight = 0.0f;
3743 Если (TextLayout->IsEmpty() && HintTextLayout.IsValid())
3746   Объявляет — FMargin MarginValue = Margin.Get();
3747   Обновляет MarginValue.Left операцией += с CaretWidth
3748   Обновляет MarginValue.Right операцией += с CaretWidth
3750   Объявляет — const FVector2D HintTextSize = HintTextLayout->ComputeDesiredSize( FSlateTextBlockLayout::FWidgetDesiredSizeArgs(HintText.Get(), FText::GetEmpty(), WrappingWidth, AutoWrapText.Get(), WrappingPolicy.Get(), ETextTransformPolicy::None, MarginValue, LineHeightPercentage.Get(), ApplyLineHeightToBottomLine.Get(), Justification.Get()), LayoutScaleMultiplier, HintTextStyle );
3756   Записывает в DesiredWidth значение WrappingWidth > 0 ? WrappingWidth : HintTextSize.X
3757   Записывает в DesiredHeight значение HintTextSize.Y
3759 Иначе
3763   Объявляет — FVector2D TextLayoutSize = TextLayout->GetSize();
3764   Если (WrappingWidth > 0 && TextLayoutSize.X > WrappingWidth)
3766     Записывает в TextLayoutSize значение TextLayout->GetWrappedSize()
3769   Записывает в DesiredWidth значение TextLayoutSize.X
3770   Записывает в DesiredHeight значение TextLayoutSize.Y
3774 Объявляет — const FMargin TextLayoutMargin = TextLayout->GetMargin();
3775 Записывает в DesiredWidth значение FMath::Max(TextLayoutMargin.GetTotalSpaceAlong<Orient_Horizontal>(), DesiredWidth)
3776 Записывает в DesiredHeight значение FMath::Max(TextLayoutMargin.GetTotalSpaceAlong<Orient_Vertical>(), DesiredHeight)
3777 Записывает в DesiredHeight значение FMath::Max(FontMaxCharHeight, DesiredHeight)
3779 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-1559069"></a>

## FSlateEditableTextLayout::GetChildren

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3782 · function

```
FChildren * FSlateEditableTextLayout::GetChildren()
```

AST · строки 3782–3788

```
3785 Возвращает (TextLayout->IsEmpty() && HintTextLayout.IsValid()) ? HintTextLayout->GetChildren() : TextLayout->GetChildren()
```

<a id="sym-1559070"></a>

## FSlateEditableTextLayout::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3790 · function

```
void FSlateEditableTextLayout::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 3790–3801

```
3793 Если (TextLayout->IsEmpty() && HintTextLayout.IsValid())
3795   Вызывает HintTextLayout->ArrangeChildren(AllottedGeometry, ArrangedChildren)
3797 Иначе
3799   Вызывает TextLayout->ArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1559071"></a>

## FSlateEditableTextLayout::GetSize

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3803 · function

```
UE::Slate::FDeprecateVector2DResult FSlateEditableTextLayout::GetSize() const
```

AST · строки 3803–3806

```
3805 Возвращает UE::Slate::CastToVector2f(TextLayout->GetSize())
```

<a id="sym-1559072"></a>

## FSlateEditableTextLayout::BuildDefaultContextMenu

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3808 · function

```
TSharedRef<SWidget> FSlateEditableTextLayout::BuildDefaultContextMenu(const TSharedPtr<FExtender> & InMenuExtender) const
```

AST · строки 3808–3852

```
3810 Операция — #define LOCTEXT_NAMESPACE "EditableTextContextMenu"
3812 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
3816 Объявляет — bool bCloseSelfOnly = true;
3817 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList, InMenuExtender, bCloseSelfOnly, &FCoreStyle::Get());
3819 Вызывает MenuBuilder.BeginSection("EditText", LOCTEXT("Heading", "Modify Text"))
3822 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Undo)
3824 Вызывает MenuBuilder.EndSection()
3826 Вызывает MenuBuilder.BeginSection("EditableTextModify2")
3829 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
3832 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
3835 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
3838 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
3840 Вызывает MenuBuilder.EndSection()
3842 Вызывает MenuBuilder.BeginSection("EditableTextModify3")
3845 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().SelectAll)
3847 Вызывает MenuBuilder.EndSection()
3850 Возвращает MenuBuilder.MakeWidget()
3851 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-1559073"></a>

## FSlateEditableTextLayout::HasActiveContextMenu

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3854 · function

```
bool FSlateEditableTextLayout::HasActiveContextMenu() const
```

Возвращает результат ActiveContextMenu.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3854–3857

```
3856 Возвращает ActiveContextMenu.IsValid()
```

<a id="sym-1559074"></a>

## FSlateEditableTextLayout::GetCurrentTextLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3859 · function

```
void FSlateEditableTextLayout::GetCurrentTextLine(FString & OutTextLine) const
```

AST · строки 3859–3868

```
3862 Объявляет — const int32 LineIdx = CursorInfo.GetCursorLocation().GetLineIndex();
3863 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3864 Если (Lines.IsValidIndex(LineIdx))
3866   Записывает в OutTextLine значение *Lines[LineIdx].Text
```

<a id="sym-1559075"></a>

## FSlateEditableTextLayout::GetTextLine

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3870 · function

```
void FSlateEditableTextLayout::GetTextLine(const int32 InLineIndex,FString & OutTextLine) const
```

AST · строки 3870–3877

```
3872 Объявляет — const TArray< FTextLayout::FLineModel >& Lines = TextLayout->GetLineModels();
3873 Если (Lines.IsValidIndex(InLineIndex))
3875   Записывает в OutTextLine значение *Lines[InLineIndex].Text
```

<a id="sym-1559076"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3879 · function

```
TSharedRef<FSlateEditableTextLayout::FVirtualKeyboardEntry> FSlateEditableTextLayout::FVirtualKeyboardEntry::Create(FSlateEditableTextLayout & InOwnerLayout)
```

Границы Ctags · строки 3879–3882

```
3881 Возвращает MakeShareable(new FVirtualKeyboardEntry(InOwnerLayout))
```

<a id="sym-1559077"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::FVirtualKeyboardEntry

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3884 · function

```
FSlateEditableTextLayout::FVirtualKeyboardEntry::FVirtualKeyboardEntry(FSlateEditableTextLayout & InOwnerLayout)
```

Границы Ctags · строки 3884–3887

```
3886 Пустое тело функции.
```

<a id="sym-1559078"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::SetTextFromVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3889 · function

```
void FSlateEditableTextLayout::FVirtualKeyboardEntry::SetTextFromVirtualKeyboard(const FText & InNewText,ETextEntryType TextEntryType)
```

Границы Ctags · строки 3889–3925

```
3891 Вызывает check(IsInGameThread())
3893 Объявляет — const TSharedRef<SWidget> OwnerSlateWidget = OwnerLayout->OwnerWidget->GetSlateWidget();
3897 Если (!OwnerLayout->BoundText.IsBound(OwnerSlateWidget.Get()))
3899   Вызывает OwnerLayout->BoundText.Assign(OwnerSlateWidget.Get(), InNewText)
3906 Записывает в OwnerLayout->VirtualKeyboardText значение InNewText
3907 Записывает в OwnerLayout->bTextChangedByVirtualKeyboard значение true
3908 Если (TextEntryType == ETextEntryType::TextEntryAccepted)
3910   Если (OwnerLayout->OwnerWidget->GetVirtualKeyboardDismissAction() == EVirtualKeyboardDismissAction::TextCommitOnAccept || OwnerLayout->OwnerWidget->GetVirtualKeyboardDismissAction() == EVirtualKeyboardDismissAction::TextCommitOnDismiss)
3913     Записывает в OwnerLayout->VirtualKeyboardTextCommitType значение ETextCommit::OnEnter
3914     Записывает в OwnerLayout->bTextCommittedByVirtualKeyboard значение true
3917 Иначе
3917   Если (TextEntryType == ETextEntryType::TextEntryCanceled)
3919     Если (OwnerLayout->OwnerWidget->GetVirtualKeyboardDismissAction() == EVirtualKeyboardDismissAction::TextCommitOnDismiss)
3921       Записывает в OwnerLayout->VirtualKeyboardTextCommitType значение ETextCommit::Default
3922       Записывает в OwnerLayout->bTextCommittedByVirtualKeyboard значение true
```

<a id="sym-1559079"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3927 · function

```
void FSlateEditableTextLayout::FVirtualKeyboardEntry::SetSelectionFromVirtualKeyboard(int InSelStart,int InSelEnd)
```

Границы Ctags · строки 3927–3938

```
3929 Вызывает check(IsInGameThread())
3935 Записывает в OwnerLayout->bSelectionChangedExternally значение true
3936 Записывает в OwnerLayout->ExternalSelectionStart значение InSelStart
3937 Записывает в OwnerLayout->ExternalSelectionEnd значение InSelEnd
```

<a id="sym-1559080"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3940 · function

```
FText FSlateEditableTextLayout::FVirtualKeyboardEntry::GetText() const
```

Границы Ctags · строки 3940–3945

```
3942 Вызывает check(IsInGameThread())
3944 Возвращает OwnerLayout->GetText()
```

<a id="sym-1559081"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetSelection

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3947 · function

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::GetSelection(int & OutSelStart,int & OutSelEnd)
```

Границы Ctags · строки 3947–3958

```
3949 Вызывает check(IsInGameThread())
3951 Объявляет — const FTextLocation CursorInteractionPosition = OwnerLayout->CursorInfo.GetCursorInteractionLocation();
3952 Объявляет — FTextLocation SelectionLocation = OwnerLayout->SelectionStart.Get(CursorInteractionPosition);
3953 Объявляет — FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
3955 Записывает в OutSelStart значение Selection.GetBeginning().GetOffset()
3956 Записывает в OutSelEnd значение Selection.GetEnd().GetOffset()
3957 Возвращает true
```

<a id="sym-1559082"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetHintText

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3960 · function

```
FText FSlateEditableTextLayout::FVirtualKeyboardEntry::GetHintText() const
```

Границы Ctags · строки 3960–3965

```
3962 Вызывает check(IsInGameThread())
3964 Возвращает OwnerLayout->GetHintText()
```

<a id="sym-1559083"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardType

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3967 · function

```
EKeyboardType FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardType() const
```

Границы Ctags · строки 3967–3972

```
3969 Вызывает check(IsInGameThread())
3971 Возвращает (OwnerLayout->OwnerWidget->IsTextPassword()) ? Keyboard_Password : OwnerLayout->OwnerWidget->GetVirtualKeyboardType()
```

<a id="sym-1559084"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardOptions

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3974 · function

```
FVirtualKeyboardOptions FSlateEditableTextLayout::FVirtualKeyboardEntry::GetVirtualKeyboardOptions() const
```

Границы Ctags · строки 3974–3979

```
3976 Вызывает check(IsInGameThread())
3978 Возвращает OwnerLayout->OwnerWidget->GetVirtualKeyboardOptions()
```

<a id="sym-1559085"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::IsMultilineEntry

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3981 · function

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::IsMultilineEntry() const
```

Границы Ctags · строки 3981–3986

```
3983 Вызывает check(IsInGameThread())
3985 Возвращает OwnerLayout->OwnerWidget->IsMultiLineTextEdit()
```

<a id="sym-1559086"></a>

## FSlateEditableTextLayout::FVirtualKeyboardEntry::IsIntegratedKeyboardEnabled

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3988 · function

```
bool FSlateEditableTextLayout::FVirtualKeyboardEntry::IsIntegratedKeyboardEnabled() const
```

Границы Ctags · строки 3988–3993

```
3990 Вызывает check(IsInGameThread())
3992 Возвращает OwnerLayout->OwnerWidget->IsIntegratedKeyboardEnabled()
```

<a id="sym-1559087"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 3996 · function

```
TSharedRef<FSlateEditableTextLayout::FTextInputMethodContext> FSlateEditableTextLayout::FTextInputMethodContext::Create(FSlateEditableTextLayout & InOwnerLayout)
```

Границы Ctags · строки 3996–3999

```
3998 Возвращает MakeShareable(new FTextInputMethodContext(InOwnerLayout))
```

<a id="sym-1559088"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::FTextInputMethodContext

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4001 · function

```
FSlateEditableTextLayout::FTextInputMethodContext::FTextInputMethodContext(FSlateEditableTextLayout & InOwnerLayout)
```

Границы Ctags · строки 4001–4007

```
4006 Пустое тело функции.
```

<a id="sym-1559089"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::IsComposing

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4009 · function

```
bool FSlateEditableTextLayout::FTextInputMethodContext::IsComposing()
```

Границы Ctags · строки 4009–4012

```
4011 Возвращает OwnerLayout && bIsComposing
```

<a id="sym-1559090"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::IsReadOnly

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4014 · function

```
bool FSlateEditableTextLayout::FTextInputMethodContext::IsReadOnly()
```

Границы Ctags · строки 4014–4017

```
4016 Возвращает !OwnerLayout || OwnerLayout->OwnerWidget->IsTextReadOnly()
```

<a id="sym-1559091"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextLength

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4019 · function

```
uint32 FSlateEditableTextLayout::FTextInputMethodContext::GetTextLength()
```

Границы Ctags · строки 4019–4029

```
4021 Если (!OwnerLayout)
4023   Возвращает 0
4026 Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
4027 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
4028 Возвращает OffsetLocations.GetTextLength()
```

<a id="sym-1559092"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetSelectionRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4031 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetSelectionRange(uint32 & BeginIndex,uint32 & Length,ECaretPosition & OutCaretPosition)
```

Границы Ctags · строки 4031–4075

```
4033 Если (!OwnerLayout)
4035   Записывает в BeginIndex значение 0
4036   Записывает в Length значение 0
4037   Записывает в OutCaretPosition значение ITextInputMethodContext::ECaretPosition::Beginning
4038   Завершает вызов без значения
4041 Объявляет — const FTextLocation CursorInteractionPosition = OwnerLayout->CursorInfo.GetCursorInteractionLocation();
4042 Объявляет — const FTextLocation SelectionLocation = OwnerLayout->SelectionStart.Get(CursorInteractionPosition);
4044 Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
4045 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
4047 Объявляет — const bool bHasSelection = SelectionLocation != CursorInteractionPosition;
4048 Если (bHasSelection)
4051   Объявляет — const FTextSelection Selection(SelectionLocation, CursorInteractionPosition);
4053   Объявляет — const FTextLocation& BeginningOfSelectionInDocumentSpace = Selection.GetBeginning();
4054   Объявляет — const int32 BeginningOfSelectionInEditableTextSpace = OffsetLocations.TextLocationToOffset(BeginningOfSelectionInDocumentSpace);
4056   Объявляет — const FTextLocation& EndOfSelectionInDocumentSpace = Selection.GetEnd();
4057   Объявляет — const int32 EndOfSelectionInEditableTextSpace = OffsetLocations.TextLocationToOffset(EndOfSelectionInDocumentSpace);
4059   Записывает в BeginIndex значение BeginningOfSelectionInEditableTextSpace
4060   Записывает в Length значение EndOfSelectionInEditableTextSpace - BeginningOfSelectionInEditableTextSpace
4062   Объявляет — const bool bCursorIsBeforeSelection = CursorInteractionPosition < SelectionLocation;
4063   Записывает в OutCaretPosition значение (bCursorIsBeforeSelection) ? ITextInputMethodContext::ECaretPosition::Beginning : ITextInputMethodContext::ECaretPosition::Ending
4065 Иначе
4068   Объявляет — const int32 CursorInteractionPositionInEditableTextSpace = OffsetLocations.TextLocationToOffset(CursorInteractionPosition);
4070   Записывает в BeginIndex значение CursorInteractionPositionInEditableTextSpace
4071   Записывает в Length значение 0
4073   Записывает в OutCaretPosition значение ITextInputMethodContext::ECaretPosition::Beginning
```

<a id="sym-1559093"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::SetSelectionRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4077 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::SetSelectionRange(const uint32 BeginIndex,const uint32 Length,const ECaretPosition InCaretPosition)
```

Границы Ctags · строки 4077–4117

```
4079 Если (!OwnerLayout)
4081   Завершает вызов без значения
4084 Объявляет — const uint32 TextLength = GetTextLength();
4086 Объявляет — const uint32 MinIndex = FMath::Min(BeginIndex, TextLength);
4087 Объявляет — const uint32 MaxIndex = FMath::Min(MinIndex + Length, TextLength);
4089 Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
4090 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
4093 Объявляет — const FTextLocation MinTextLocation = OffsetLocations.OffsetToTextLocation(MinIndex);
4094 Объявляет — const FTextLocation MaxTextLocation = OffsetLocations.OffsetToTextLocation(MaxIndex);
4096 Вызывает OwnerLayout->ClearSelection()
4098 Выбор ветви — switch (InCaretPosition)
4100   Ветка ITextInputMethodContext::ECaretPosition::Beginning
4102     Вызывает OwnerLayout->CursorInfo.SetCursorLocationAndCalculateAlignment(*OwnerLayout->TextLayout, MinTextLocation)
4103     Записывает в OwnerLayout->SelectionStart значение MaxTextLocation
4105     Выходит из ближайшего цикла или switch — break;
4107   Ветка ITextInputMethodContext::ECaretPosition::Ending
4109     Записывает в OwnerLayout->SelectionStart значение MinTextLocation
4110     Вызывает OwnerLayout->CursorInfo.SetCursorLocationAndCalculateAlignment(*OwnerLayout->TextLayout, MaxTextLocation)
4112     Выходит из ближайшего цикла или switch — break;
4115 Вызывает OwnerLayout->OwnerWidget->OnCursorMoved(OwnerLayout->CursorInfo.GetCursorInteractionLocation())
4116 Вызывает OwnerLayout->UpdateCursorHighlight()
```

<a id="sym-1559094"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextInRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4119 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetTextInRange(const uint32 BeginIndex,const uint32 Length,FString & OutString)
```

Границы Ctags · строки 4119–4132

```
4121 Если (!OwnerLayout)
4123   Вызывает OutString.Reset()
4124   Завершает вызов без значения
4129 Объявляет — FString FullText;
4130 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(&FullText, nullptr, GIMETSFLineTerminator)
4131 Записывает в OutString значение FullText.Mid(BeginIndex, Length)
```

<a id="sym-1559095"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::SetTextInRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4134 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::SetTextInRange(const uint32 BeginIndex,const uint32 Length,const FString & InString)
```

Границы Ctags · строки 4134–4159

```
4136 Если (!OwnerLayout)
4138   Завершает вызов без значения
4143 Объявляет — const FText OldEditedText = OwnerLayout->GetEditableText();
4146 Вызывает SetSelectionRange(BeginIndex, Length, ITextInputMethodContext::ECaretPosition::Beginning)
4147 Вызывает OwnerLayout->DeleteSelectedText()
4148 Вызывает OwnerLayout->InsertTextAtCursorImpl(InString)
4151 Объявляет — const FText EditedText = OwnerLayout->GetEditableText();
4152 Объявляет — const bool HasTextChanged = !EditedText.ToString().Equals(OldEditedText.ToString(), ESearchCase::CaseSensitive);
4153 Если (HasTextChanged)
4155   Вызывает OwnerLayout->SaveText(EditedText)
4156   Вызывает OwnerLayout->TextLayout->UpdateIfNeeded()
4157   Вызывает OwnerLayout->BroadcastOnTextChanged(EditedText)
```

<a id="sym-1559096"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetCharacterIndexFromPoint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4161 · function

```
int32 FSlateEditableTextLayout::FTextInputMethodContext::GetCharacterIndexFromPoint(const FVector2D & Point)
```

Границы Ctags · строки 4161–4174

```
4163 Если (!OwnerLayout)
4165   Возвращает INDEX_NONE
4168 Объявляет — const FTextLocation CharacterPosition = OwnerLayout->TextLayout->GetTextLocationAt(Point * OwnerLayout->TextLayout->GetScale());
4170 Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
4171 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
4173 Возвращает OffsetLocations.TextLocationToOffset(CharacterPosition)
```

<a id="sym-1559097"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetTextBounds

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4176 · function

```
bool FSlateEditableTextLayout::FTextInputMethodContext::GetTextBounds(const uint32 BeginIndex,const uint32 Length,FVector2D & Position,FVector2D & Size)
```

Границы Ctags · строки 4176–4220

```
4178 Если (!OwnerLayout)
4180   Записывает в Position значение FVector2D::ZeroVector
4181   Записывает в Size значение FVector2D::ZeroVector
4182   Возвращает false
4185 Объявляет — FTextLayout::FTextOffsetLocations OffsetLocations;
4186 Вызывает OwnerLayout->TextLayout->GetAsTextAndOffsets(nullptr, &OffsetLocations, GIMETSFLineTerminator)
4188 Объявляет — const FTextLocation BeginLocation = OffsetLocations.OffsetToTextLocation(BeginIndex);
4189 Объявляет — const FTextLocation EndLocation = OffsetLocations.OffsetToTextLocation(BeginIndex + Length);
4191 Объявляет — const FVector2D BeginPosition = OwnerLayout->TextLayout->GetLocationAt(BeginLocation, false);
4192 Объявляет — const FVector2D EndPosition = OwnerLayout->TextLayout->GetLocationAt(EndLocation, false);
4194 Объявляет — const TArray< FTextLayout::FLineView >& LineViews = OwnerLayout->TextLayout->GetLineViews();
4195 Объявляет — int32 LineViewIndex = OwnerLayout->TextLayout->GetLineViewIndexForTextLocation(LineViews, BeginLocation, false);
4196 Объявляет — double BeginLineHeight{};
4197 Если (LineViewIndex != INDEX_NONE)
4199   Записывает в BeginLineHeight значение LineViews[LineViewIndex].Size.Y
4202 Если (BeginPosition.Y == EndPosition.Y)
4205   Записывает в Position значение FVector2D(BeginPosition.X, BeginPosition.Y - BeginLineHeight)
4206   Записывает в Size значение EndPosition - Position
4208 Иначе
4211   Записывает в Position значение FVector2D(0.0f, BeginPosition.Y - BeginLineHeight)
4212   Записывает в Size значение FVector2D(OwnerLayout->TextLayout->GetDrawSize().X, EndPosition.Y - Position.Y)
4217 Обновляет Position операцией += с FVector2D(CachedGeometry.AbsolutePosition)
4219 Возвращает false
```

<a id="sym-1559098"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetScreenBounds

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4222 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::GetScreenBounds(FVector2D & Position,FVector2D & Size)
```

Границы Ctags · строки 4222–4233

```
4224 Если (!OwnerLayout)
4226   Записывает в Position значение FVector2D::ZeroVector
4227   Записывает в Size значение FVector2D::ZeroVector
4228   Завершает вызов без значения
4231 Записывает в Position значение FVector2D(CachedGeometry.AbsolutePosition)
4232 Записывает в Size значение CachedGeometry.GetDrawSize()
```

<a id="sym-1559099"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::CacheWindow

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4235 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::CacheWindow()
```

Границы Ctags · строки 4235–4244

```
4237 Если (!OwnerLayout)
4239   Завершает вызов без значения
4242 Объявляет — const TSharedRef<const SWidget> OwningSlateWidgetPtr = OwnerLayout->OwnerWidget->GetSlateWidget();
4243 Записывает в CachedParentWindow значение FSlateApplication::Get().FindWidgetWindow(OwningSlateWidgetPtr)
```

<a id="sym-1559100"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::GetWindow

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4246 · function

```
TSharedPtr<FGenericWindow> FSlateEditableTextLayout::FTextInputMethodContext::GetWindow()
```

Границы Ctags · строки 4246–4255

```
4248 Если (!OwnerLayout)
4250   Возвращает nullptr
4253 Объявляет — const TSharedPtr<SWindow> SlateWindow = CachedParentWindow.Pin();
4254 Возвращает SlateWindow.IsValid() ? SlateWindow->GetNativeWindow() : nullptr
```

<a id="sym-1559101"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::BeginComposition

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4257 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::BeginComposition()
```

Границы Ctags · строки 4257–4271

```
4259 Если (!OwnerLayout)
4261   Завершает вызов без значения
4264 Если (!bIsComposing)
4266   Записывает в bIsComposing значение true
4268   Вызывает OwnerLayout->BeginEditTransaction()
4269   Вызывает OwnerLayout->UpdateCursorHighlight()
```

<a id="sym-1559102"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::UpdateCompositionRange

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4273 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::UpdateCompositionRange(const int32 InBeginIndex,const uint32 InLength)
```

Границы Ctags · строки 4273–4287

```
4275 Если (!OwnerLayout)
4277   Завершает вызов без значения
4280 Если (bIsComposing)
4282   Записывает в CompositionBeginIndex значение InBeginIndex
4283   Записывает в CompositionLength значение InLength
4285   Вызывает OwnerLayout->UpdateCursorHighlight()
```

<a id="sym-1559103"></a>

## FSlateEditableTextLayout::FTextInputMethodContext::EndComposition

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4289 · function

```
void FSlateEditableTextLayout::FTextInputMethodContext::EndComposition()
```

Границы Ctags · строки 4289–4303

```
4291 Если (!OwnerLayout)
4293   Завершает вызов без значения
4296 Если (bIsComposing)
4298   Вызывает OwnerLayout->EndEditTransaction()
4299   Вызывает OwnerLayout->UpdateCursorHighlight()
4301   Записывает в bIsComposing значение false
```

<a id="sym-1559104"></a>

## FSlateEditableTextLayout::ToggleVirtualKeyboard

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4305 · function

```
void FSlateEditableTextLayout::ToggleVirtualKeyboard(bool bShow,const int32 UserIndex)
```

AST · строки 4305–4311

```
4307 Если (FSlateApplication::IsInitialized() && FPlatformApplicationMisc::RequiresVirtualKeyboard())
4309   Вызывает FSlateApplication::Get().ShowVirtualKeyboard(bShow, UserIndex, VirtualKeyboardEntry)
```

<a id="sym-1559105"></a>

## FSlateEditableTextLayout::SetOnAllFontFacesFinishLoadingDelegate

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4313 · function

```
void FSlateEditableTextLayout::SetOnAllFontFacesFinishLoadingDelegate(const FSimpleDelegate & InAllFontFacesFinishLoadingDelegate)
```

AST · строки 4313–4319

```
4315 Если (TextLayout)
4317   Вызывает TextLayout->SetOnAllFontFacesFinishLoading(InAllFontFacesFinishLoadingDelegate)
```

<a id="sym-1559106"></a>

## FSlateEditableTextLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4321 · function

```
void FSlateEditableTextLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 4321–4327

```
4323 Если (TextLayout)
4325   Вызывает TextLayout->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1559107"></a>

## FSlateEditableTextLayout::BroadcastOnTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4329 · function

```
void FSlateEditableTextLayout::BroadcastOnTextChanged(const FText & InText)
```

AST · строки 4329–4335

```
4333 Записывает в PreviousText значение InText
4334 Вызывает OwnerWidget->OnTextChanged(InText)
```

<a id="sym-1559108"></a>

## FSlateEditableTextLayout::OnBoundTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4337 · function

```
void FSlateEditableTextLayout::OnBoundTextChanged()
```

AST · строки 4337–4377

```
4339 Объявляет — const TSharedRef<SWidget> Widget = OwnerWidget->GetSlateWidget();
4343 Если (!OwnerWidget->IsWidgetConstructed() || (Widget->HasAnyUserFocus().IsSet() && !bForceBoundTextReview))
4345   Записывает в bForceBoundTextReview значение false
4346   Завершает вызов без значения
4349 Объявляет — const FText NewBoundText = BoundText.Get();
4353 Объявляет — const FText EditableText = GetEditableText();
4354 Объявляет — const bool bForceRefresh = !EditableText.ToString().Equals(NewBoundText.ToString(), ESearchCase::CaseSensitive);
4357 Объявляет — const bool bHasTextChanged = Widget->HasAnyUserFocus().IsSet() ? !NewBoundText.ToString().Equals(EditableText.ToString(), ESearchCase::CaseSensitive) : !NewBoundText.ToString().Equals(PreviousText.ToString(), ESearchCase::CaseSensitive);
4361 Если (RefreshImpl(&NewBoundText, bForceRefresh))
4364   Если (bForceBoundTextReview && Widget->HasAnyUserFocus().IsSet() && !bWasFocusedByLastMouseDown)
4366     Вызывает JumpTo(ETextLocation::EndOfDocument, ECursorAction::MoveCursor)
4370   Если (bHasTextChanged)
4372     Вызывает BroadcastOnTextChanged(NewBoundText)
4376 Записывает в bForceBoundTextReview значение false
```

<a id="sym-1559109"></a>

## FSlateEditableTextLayout::OnBoundSearchTextChanged

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4379 · function

```
void FSlateEditableTextLayout::OnBoundSearchTextChanged(SWidget & Widget,FSlateEditableTextLayout & SlateTextLayout)
```

AST · строки 4379–4384

```
4381 Объявляет — const FText& SearchTextToSet = SlateTextLayout.BoundSearchText.Get();
4382 Записывает в SlateTextLayout.BoundSearchTextLastTick значение FTextSnapshot(SearchTextToSet)
4383 Вызывает SlateTextLayout.BeginSearch(SearchTextToSet)
```

<a id="sym-1559110"></a>

## FSlateEditableTextLayout::OnIsReadOnlyChanged

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextLayout.cpp, строка 4386 · function

```
void FSlateEditableTextLayout::OnIsReadOnlyChanged(SWidget & Widget,FSlateEditableTextLayout & SlateTextLayout)
```

AST · строки 4386–4389

```
4388 Вызывает SlateTextLayout.CursorLineHighlighter->SetDrawCursor(!SlateTextLayout.bIsReadOnlyAttribute.Get())
```

<a id="sym-1559111"></a>

## SlateEditableTextTypes::FCursorInfo::UpdateLastCursorInteractionTime

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 14 · function

```
void SlateEditableTextTypes::FCursorInfo::UpdateLastCursorInteractionTime()
```

AST · строки 14–17

```
16 Записывает в LastCursorInteractionTime значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1559112"></a>

## SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndCalculateAlignment

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 19 · function

```
void SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndCalculateAlignment(const FTextLayout & InTextLayout,const FTextLocation & InCursorPosition)
```

AST · строки 19–44

```
21 Объявляет — FTextLocation NewCursorPosition = InCursorPosition;
22 Объявляет — ECursorAlignment NewAlignment = ECursorAlignment::Left;
25 Объявляет — const int32 CursorLineIndex = InCursorPosition.GetLineIndex();
26 Объявляет — const int32 CursorOffset = InCursorPosition.GetOffset();
29 Если (CursorOffset > 0)
31   Объявляет — const TArray<FTextLayout::FLineModel>& Lines = InTextLayout.GetLineModels();
32   Объявляет — const FTextLayout::FLineModel& Line = Lines[CursorLineIndex];
33   Если (Line.Text->Len() == CursorOffset)
37     Записывает в NewCursorPosition значение FTextLocation(NewCursorPosition, -1)
38     Записывает в NewAlignment значение ECursorAlignment::Right
43 Вызывает SetCursorLocationAndAlignment(InTextLayout, NewCursorPosition, NewAlignment)
```

<a id="sym-1559113"></a>

## SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndAlignment

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 46 · function

```
void SlateEditableTextTypes::FCursorInfo::SetCursorLocationAndAlignment(const FTextLayout & InTextLayout,const FTextLocation & InCursorPosition,const ECursorAlignment InCursorAlignment)
```

AST · строки 46–74

```
48 Записывает в CursorPosition значение InCursorPosition
49 Записывает в CursorAlignment значение InCursorAlignment
50 Записывает в CursorTextDirection значение TextBiDi::ETextDirection::LeftToRight
54 Объявляет — const TArray<FTextLayout::FLineView>& LineViews = InTextLayout.GetLineViews();
55 Объявляет — const int32 LineViewIndex = InTextLayout.GetLineViewIndexForTextLocation(LineViews, InCursorPosition, InCursorAlignment == ECursorAlignment::Right);
56 Если (LineViews.IsValidIndex(LineViewIndex))
58   Объявляет — const FTextLayout::FLineView& LineView = LineViews[LineViewIndex];
59   Объявляет — const int32 CursorOffset = InCursorPosition.GetOffset();
61   Перебор — for (const auto& Block : LineView.Blocks)
63     Объявляет — const FTextRange BlockTextRange = Block->GetTextRange();
64     Если (BlockTextRange.Contains(CursorOffset))
66       Записывает в CursorTextDirection значение Block->GetTextContext().TextDirection
67       Выходит из ближайшего цикла или switch — break;
73 Вызывает UpdateLastCursorInteractionTime()
```

<a id="sym-1559114"></a>

## SlateEditableTextTypes::FCursorInfo::CreateUndo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 76 · function

```
FCursorInfo SlateEditableTextTypes::FCursorInfo::CreateUndo() const
```

AST · строки 76–83

```
78 Объявляет — FCursorInfo UndoData;
79 Записывает в UndoData.CursorPosition значение CursorPosition
80 Записывает в UndoData.CursorAlignment значение CursorAlignment
81 Записывает в UndoData.CursorTextDirection значение CursorTextDirection
82 Возвращает UndoData
```

<a id="sym-1559115"></a>

## SlateEditableTextTypes::FCursorInfo::RestoreFromUndo

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 85 · function

```
void SlateEditableTextTypes::FCursorInfo::RestoreFromUndo(const FCursorInfo & UndoData)
```

AST · строки 85–92

```
87 Записывает в CursorPosition значение UndoData.CursorPosition
88 Записывает в CursorAlignment значение UndoData.CursorAlignment
89 Записывает в CursorTextDirection значение UndoData.CursorTextDirection
91 Вызывает UpdateLastCursorInteractionTime()
```

<a id="sym-1559116"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::FCursorLineHighlighter

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 94 · function

```
SlateEditableTextTypes::FCursorLineHighlighter::FCursorLineHighlighter(const FCursorInfo * InCursorInfo)
```

AST · строки 94–99

```
95 Инициализирует — : CursorInfo(InCursorInfo)
97 Вызывает check(CursorInfo)
98 Записывает в CursorBrush значение FCoreStyle::Get().GetBrush("EditableText.SelectionBackground")
```

<a id="sym-1559117"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::SetCursorBrush

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 101 · function

```
void SlateEditableTextTypes::FCursorLineHighlighter::SetCursorBrush(const TAttribute<const FSlateBrush * > & InCursorBrush)
```

Выполняет присваивание CursorBrush из InCursorBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в CursorBrush значение InCursorBrush
```

<a id="sym-1559118"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 106 · function

```
int32 SlateEditableTextTypes::FCursorLineHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 106–153

```
108 Если (!bDrawCursor)
110   Возвращает LayerId
113 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
114 Объявляет — const FVector2D Size(Width, Line.TextHeight);
116 Объявляет — FLinearColor CursorColorAndOpacity = InWidgetStyle.GetForegroundColor();
118 Объявляет — const float FontMaxCharHeight = FTextEditHelper::GetFontHeight(DefaultStyle.Font);
119 Объявляет — const float CursorWidth = FTextEditHelper::CalculateCaretWidth(FontMaxCharHeight);
120 Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
123 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
126 Объявляет — const double TimeSinceLastInteraction = CurrentTime - CursorInfo->GetLastCursorInteractionTime();
127 Объявляет — const bool bForceCursorVisible = TimeSinceLastInteraction < EditableTextDefs::CaretBlinkPauseTime;
128 Объявляет — float CursorOpacity = (bForceCursorVisible) ? 1.0f : FMath::RoundToFloat(FMath::MakePulsatingValue(TimeSinceLastInteraction, EditableTextDefs::BlinksPerSecond));
132 Обновляет CursorOpacity операцией *= с CursorOpacity
133 Записывает в CursorColorAndOpacity.A значение CursorOpacity
135 Объявляет — ECursorAlignment VisualCursorAlignment = CursorInfo->GetCursorAlignment();
136 Если (CursorInfo->GetCursorTextDirection() == TextBiDi::ETextDirection::RightToLeft)
139   Записывает в VisualCursorAlignment значение VisualCursorAlignment == ECursorAlignment::Left ? ECursorAlignment::Right : ECursorAlignment::Left
141 Объявляет — const FVector2D OptionalWidth = VisualCursorAlignment == ECursorAlignment::Right ? FVector2D(Size.X, 0) : FVector2D::ZeroVector;
143 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(FMath::Max(CursorWidth * AllottedGeometry.Scale, 1.0f), Size.Y)), FSlateLayoutTransform(TransformPoint(InverseScale, Location + OptionalWidth))), CursorBrush.Get(), bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, CursorColorAndOpacity*InWidgetStyle.GetColorAndOpacityTint() )
152 Возвращает LayerId
```

<a id="sym-1559119"></a>

## SlateEditableTextTypes::FCursorLineHighlighter::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 155 · function

```
TSharedRef<FCursorLineHighlighter> SlateEditableTextTypes::FCursorLineHighlighter::Create(const FCursorInfo * InCursorInfo)
```

AST · строки 155–158

```
157 Возвращает MakeShareable(new FCursorLineHighlighter(InCursorInfo))
```

<a id="sym-1559120"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::FTextCompositionHighlighter

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 160 · function

```
SlateEditableTextTypes::FTextCompositionHighlighter::FTextCompositionHighlighter()
```

AST · строки 160–163

```
162 Записывает в CompositionBrush значение FCoreStyle::Get().GetBrush("EditableText.CompositionBackground")
```

<a id="sym-1559121"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::SetCompositionBrush

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 165 · function

```
void SlateEditableTextTypes::FTextCompositionHighlighter::SetCompositionBrush(const TAttribute<const FSlateBrush * > & InCompositionBrush)
```

Выполняет присваивание CompositionBrush из InCompositionBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в CompositionBrush значение InCompositionBrush
```

<a id="sym-1559122"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 170 · function

```
int32 SlateEditableTextTypes::FTextCompositionHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 170–194

```
172 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
173 Объявляет — const FVector2D Size(Width, Line.TextHeight);
176 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
178 Если (Size.X)
180   Объявляет — const FLinearColor LineColorAndOpacity = InWidgetStyle.GetForegroundColor();
183   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, Size), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), CompositionBrush.Get(), bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, LineColorAndOpacity * InWidgetStyle.GetColorAndOpacityTint() )
193 Возвращает LayerId
```

<a id="sym-1559123"></a>

## SlateEditableTextTypes::FTextCompositionHighlighter::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 196 · function

```
TSharedRef<FTextCompositionHighlighter> SlateEditableTextTypes::FTextCompositionHighlighter::Create()
```

AST · строки 196–199

```
198 Возвращает MakeShareable(new FTextCompositionHighlighter())
```

<a id="sym-1559124"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::FTextSelectionHighlighter

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 201 · function

```
SlateEditableTextTypes::FTextSelectionHighlighter::FTextSelectionHighlighter()
```

AST · строки 201–203

```
202 Пустое тело функции.
```

<a id="sym-1559125"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 205 · function

```
int32 SlateEditableTextTypes::FTextSelectionHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 205–234

```
207 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
210 Объявляет — const FLinearColor SelectionBackgroundColorAndOpacity = DefaultStyle.SelectedBackgroundColor.IsColorSpecified() ? DefaultStyle.SelectedBackgroundColor.GetSpecifiedColor() * InWidgetStyle.GetColorAndOpacityTint() : ((FLinearColor::White - DefaultStyle.SelectedBackgroundColor.GetColor(InWidgetStyle))*0.5f + FLinearColor(-0.2f, -0.05f, 0.15f)) * InWidgetStyle.GetColorAndOpacityTint();
215 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
218 Объявляет — const float MinHighlightWidth = (Line.Range.IsEmpty()) ? 4.0f * AllottedGeometry.Scale : 0.0f;
219 Объявляет — const float HighlightWidth = FMath::Max(Width, MinHighlightWidth);
220 Если (HighlightWidth > 0.0f)
223   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(HighlightWidth, FMath::Max(Line.Size.Y, Line.TextHeight))), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), &DefaultStyle.HighlightShape, bParentEnabled && bHasKeyboardFocus ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, SelectionBackgroundColorAndOpacity )
233 Возвращает LayerId
```

<a id="sym-1559126"></a>

## SlateEditableTextTypes::FTextSelectionHighlighter::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 236 · function

```
TSharedRef<FTextSelectionHighlighter> SlateEditableTextTypes::FTextSelectionHighlighter::Create()
```

AST · строки 236–239

```
238 Возвращает MakeShareable(new FTextSelectionHighlighter())
```

<a id="sym-1559127"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::FTextSearchHighlighter

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 241 · function

```
SlateEditableTextTypes::FTextSearchHighlighter::FTextSearchHighlighter()
```

AST · строки 241–243

```
242 Пустое тело функции.
```

<a id="sym-1559128"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 245 · function

```
int32 SlateEditableTextTypes::FTextSearchHighlighter::OnPaint(const FPaintArgs & Args,const FTextLayout::FLineView & Line,const FVector2D Offset,const float Width,const FTextBlockStyle & DefaultStyle,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 245–270

```
247 Объявляет — const FVector2D Location(Line.Offset.X + Offset.X, Line.Offset.Y + Offset.Y);
250 Объявляет — FLinearColor SelectionBackgroundColorAndOpacity = DefaultStyle.HighlightColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
251 Обновляет SelectionBackgroundColorAndOpacity.A операцией *= с 0.2f
254 Объявляет — const float InverseScale = Inverse(AllottedGeometry.Scale);
256 Если (Width > 0.0f)
259   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(TransformVector(InverseScale, FVector2D(Width, FMath::Max(Line.Size.Y, Line.TextHeight))), FSlateLayoutTransform(TransformPoint(InverseScale, Location))), &DefaultStyle.HighlightShape, bParentEnabled && bHasKeyboardFocus ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, SelectionBackgroundColorAndOpacity )
269 Возвращает LayerId
```

<a id="sym-1559129"></a>

## SlateEditableTextTypes::FTextSearchHighlighter::Create

Source/Runtime/Slate/Private/Widgets/Text/SlateEditableTextTypes.cpp, строка 272 · function

```
TSharedRef<FTextSearchHighlighter> SlateEditableTextTypes::FTextSearchHighlighter::Create()
```

AST · строки 272–275

```
274 Возвращает MakeShareable(new FTextSearchHighlighter())
```

<a id="sym-1559130"></a>

## FSlateTextBlockLayout::FSlateTextBlockLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 7 · function

```
FSlateTextBlockLayout::FSlateTextBlockLayout(SWidget * InOwner,FTextBlockStyle InDefaultTextStyle,const TOptional<ETextShapingMethod> InTextShapingMethod,const TOptional<ETextFlowDirection> InTextFlowDirection,const FCreateSlateTextLayout & InCreateSlateTextLayout,TSharedRef<ITextLayoutMarshaller> InMarshaller,TSharedPtr<IBreakIterator> InLineBreakPolicy)
```

AST · строки 7–26

```
8 Инициализирует — : TextLayout((InCreateSlateTextLayout.IsBound()) ? InCreateSlateTextLayout.Execute(InOwner, MoveTemp(InDefaultTextStyle)) : FSlateTextLayout::Create(InOwner, MoveTemp(InDefaultTextStyle))) , Marshaller(MoveTemp(InMarshaller)) , TextHighlighter(FSlateTextHighlightRunRenderer::Create()) , CachedSize(ForceInitToZero) , CachedWrapTextAt(0) , bCachedAutoWrapText(false)
15 Если (InTextShapingMethod.IsSet())
17   Вызывает TextLayout->SetTextShapingMethod(InTextShapingMethod.GetValue())
20 Если (InTextFlowDirection.IsSet())
22   Вызывает TextLayout->SetTextFlowDirection(InTextFlowDirection.GetValue())
25 Вызывает TextLayout->SetLineBreakIterator(MoveTemp(InLineBreakPolicy))
```

<a id="sym-1559131"></a>

## FSlateTextBlockLayout::ConditionallyUpdateTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 28 · function

```
void FSlateTextBlockLayout::ConditionallyUpdateTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 28–35

```
31 Если (!IsStyleUpToDate(InTextStyle))
33   Вызывает UpdateTextStyle(InTextStyle)
```

<a id="sym-1559132"></a>

## FSlateTextBlockLayout::ConditionallyUpdateTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 37 · function

```
void FSlateTextBlockLayout::ConditionallyUpdateTextStyle(const FTextBlockStyle::CompareParams & InNewStyleParams)
```

AST · строки 37–44

```
40 Если (!IsStyleUpToDate(InNewStyleParams))
42   Вызывает UpdateTextStyle(InNewStyleParams)
```

<a id="sym-1559133"></a>

## FSlateTextBlockLayout::UpdateTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 46 · function

```
void FSlateTextBlockLayout::UpdateTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 46–50

```
48 Вызывает TextLayout->SetDefaultTextStyle(InTextStyle)
49 Вызывает Marshaller->MakeDirty()
```

<a id="sym-1559134"></a>

## FSlateTextBlockLayout::UpdateTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 52 · function

```
void FSlateTextBlockLayout::UpdateTextStyle(const FTextBlockStyle::CompareParams & InNewStyleParams)
```

AST · строки 52–70

```
54 Объявляет — FTextBlockStyle ComputedStyle = InNewStyleParams.StyleBase;
55 Вызывает ComputedStyle.SetFont(InNewStyleParams.Font)
56 Если (InNewStyleParams.StrikeBrush)
58   Вызывает ComputedStyle.SetStrikeBrush(*InNewStyleParams.StrikeBrush)
60 Вызывает ComputedStyle.SetColorAndOpacity(InNewStyleParams.ColorAndOpacity)
61 Вызывает ComputedStyle.SetShadowOffset(InNewStyleParams.ShadowOffset)
62 Вызывает ComputedStyle.SetShadowColorAndOpacity(InNewStyleParams.ShadowColorAndOpacity)
63 Вызывает ComputedStyle.SetHighlightColor(InNewStyleParams.HighlightColor)
64 Если (InNewStyleParams.HighlightShape)
66   Вызывает ComputedStyle.SetHighlightShape(*InNewStyleParams.HighlightShape)
69 Вызывает UpdateTextStyle(ComputedStyle)
```

<a id="sym-1559135"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 73 · function

```
FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetDesiredSizeArgs & InWidgetArgs,const float InScale)
```

AST · строки 73–138

```
76 Записывает в CachedWrapTextAt значение InWidgetArgs.WrapTextAt
77 Записывает в bCachedAutoWrapText значение InWidgetArgs.AutoWrapText
79 Объявляет — const ETextTransformPolicy PreviousTransformPolicy = TextLayout->GetTransformPolicy();
82 Вызывает TextLayout->SetScale(InScale)
83 Вызывает TextLayout->SetWrappingWidth(CalculateWrappingWidth())
84 Вызывает TextLayout->SetWrappingPolicy(InWidgetArgs.WrappingPolicy)
85 Вызывает TextLayout->SetTransformPolicy(InWidgetArgs.TransformPolicy)
86 Вызывает TextLayout->SetMargin(InWidgetArgs.Margin)
87 Вызывает TextLayout->SetJustification(InWidgetArgs.Justification)
88 Вызывает TextLayout->SetLineHeightPercentage(InWidgetArgs.LineHeightPercentage)
89 Вызывает TextLayout->SetApplyLineHeightToBottomLine(InWidgetArgs.ApplyLineHeightToBottomLine)
92 Если (PreviousTransformPolicy != TextLayout->GetTransformPolicy())
94   Вызывает Marshaller->MakeDirty()
98 Объявляет — bool bRequiresTextUpdate = false;
99 Объявляет — const FText& TextToSet = InWidgetArgs.Text;
100 Если (!TextLastUpdate.IdenticalTo(TextToSet))
103   Если (!TextLastUpdate.IsDisplayStringEqualTo(TextToSet))
106     Записывает в bRequiresTextUpdate значение true
110   Записывает в TextLastUpdate значение FTextSnapshot(TextToSet)
113 Если (bRequiresTextUpdate || Marshaller->IsDirty())
115   Вызывает UpdateTextLayout(TextToSet)
120 Объявляет — const FText& HighlightTextToSet = InWidgetArgs.HighlightText;
121 Если (!HighlightTextLastUpdate.IdenticalTo(HighlightTextToSet))
124   Если (!HighlightTextLastUpdate.IsDisplayStringEqualTo(HighlightTextToSet))
126     Вызывает UpdateTextHighlights(HighlightTextToSet)
130   Записывает в HighlightTextLastUpdate значение FTextSnapshot(HighlightTextToSet)
135 Вызывает TextLayout->UpdateIfNeeded()
137 Возвращает TextLayout->GetSize()
```

<a id="sym-1559136"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 140 · function

```
FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetDesiredSizeArgs & InWidgetArgs,const float InScale,const FTextBlockStyle & InTextStyle)
```

AST · строки 140–144

```
142 Вызывает ConditionallyUpdateTextStyle(InTextStyle)
143 Возвращает ComputeDesiredSize(InWidgetArgs, InScale)
```

<a id="sym-1559137"></a>

## FSlateTextBlockLayout::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 147 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D FSlateTextBlockLayout::ComputeDesiredSize(const FWidgetArgs & InWidgetArgs,const float InScale,const FTextBlockStyle & InTextStyle)
```

AST · строки 147–219

```
150 Записывает в CachedWrapTextAt значение InWidgetArgs.WrapTextAt.Get(0.0f)
151 Записывает в bCachedAutoWrapText значение InWidgetArgs.AutoWrapText.Get(false)
153 Объявляет — const ETextTransformPolicy PreviousTransformPolicy = TextLayout->GetTransformPolicy();
156 Вызывает TextLayout->SetScale(InScale)
157 Вызывает TextLayout->SetWrappingWidth(CalculateWrappingWidth())
158 Вызывает TextLayout->SetWrappingPolicy(InWidgetArgs.WrappingPolicy.Get())
159 Вызывает TextLayout->SetTransformPolicy(InWidgetArgs.TransformPolicy.Get())
160 Вызывает TextLayout->SetMargin(InWidgetArgs.Margin.Get())
161 Вызывает TextLayout->SetJustification(InWidgetArgs.Justification.Get())
162 Вызывает TextLayout->SetLineHeightPercentage(InWidgetArgs.LineHeightPercentage.Get())
163 Вызывает TextLayout->SetApplyLineHeightToBottomLine(true)
166 Если (PreviousTransformPolicy != TextLayout->GetTransformPolicy())
168   Вызывает Marshaller->MakeDirty()
172 Если (!IsStyleUpToDate(InTextStyle))
174   Вызывает TextLayout->SetDefaultTextStyle(InTextStyle)
175   Вызывает Marshaller->MakeDirty()
179 Объявляет — bool bRequiresTextUpdate = false;
180 Объявляет — const FText& TextToSet = InWidgetArgs.Text.Get(FText::GetEmpty());
181 Если (!TextLastUpdate.IdenticalTo(TextToSet))
184   Если (!TextLastUpdate.IsDisplayStringEqualTo(TextToSet))
187     Записывает в bRequiresTextUpdate значение true
191   Записывает в TextLastUpdate значение FTextSnapshot(TextToSet)
194 Если (bRequiresTextUpdate || Marshaller->IsDirty())
196   Вызывает UpdateTextLayout(TextToSet)
201 Объявляет — const FText& HighlightTextToSet = InWidgetArgs.HighlightText.Get(FText::GetEmpty());
202 Если (!HighlightTextLastUpdate.IdenticalTo(HighlightTextToSet))
205   Если (!HighlightTextLastUpdate.IsDisplayStringEqualTo(HighlightTextToSet))
207     Вызывает UpdateTextHighlights(HighlightTextToSet)
211   Записывает в HighlightTextLastUpdate значение FTextSnapshot(HighlightTextToSet)
216 Вызывает TextLayout->UpdateIfNeeded()
218 Возвращает TextLayout->GetSize()
```

<a id="sym-1559138"></a>

## FSlateTextBlockLayout::GetDesiredSize

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 222 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FVector2D FSlateTextBlockLayout::GetDesiredSize() const
```

Возвращает результат TextLayout->GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает TextLayout->GetSize()
```

<a id="sym-1559139"></a>

## FSlateTextBlockLayout::GetLayoutScale

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 227 · function

```
float FSlateTextBlockLayout::GetLayoutScale() const
```

Возвращает результат TextLayout->GetScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает TextLayout->GetScale()
```

<a id="sym-1559140"></a>

## FSlateTextBlockLayout::OnPaint

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 232 · function

```
int32 FSlateTextBlockLayout::OnPaint(const FPaintArgs & InPaintArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled)
```

AST · строки 232–275

```
234 Если (!TextLayout || TextLayout->IsEmpty())
236   Возвращает LayerId
240 Записывает в CachedSize значение FVector2f(InAllottedGeometry.GetLocalSize())
243 Вызывает TextLayout->SetWrappingWidth(CalculateWrappingWidth())
247 Объявляет — const ETextJustify::Type VisualJustification = TextLayout->GetVisualJustification();
248 Объявляет — FVector2D AutoScrollValue = FVector2D::ZeroVector;
249 Если (VisualJustification != ETextJustify::Left)
251   Объявляет — const float ActualWidth = TextLayout->GetSize().X;
252   Объявляет — const float VisibleWidth = CachedSize.X;
253   Если (VisibleWidth < ActualWidth)
255     Выбор ветви — switch(VisualJustification)
257       Ветка ETextJustify::Center
258         Записывает в AutoScrollValue.X значение (ActualWidth - VisibleWidth) * 0.5f
259         Выходит из ближайшего цикла или switch — break;
261       Ветка ETextJustify::Right
262         Записывает в AutoScrollValue.X значение (ActualWidth - VisibleWidth)
263         Выходит из ближайшего цикла или switch — break;
265       Ветка default
266         Выходит из ближайшего цикла или switch — break;
271 Вызывает TextLayout->SetVisibleRegion(FVector2D(CachedSize), AutoScrollValue * TextLayout->GetScale())
272 Вызывает TextLayout->UpdateIfNeeded()
274 Возвращает TextLayout->OnPaint(InPaintArgs, InAllottedGeometry, InClippingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1559141"></a>

## FSlateTextBlockLayout::DirtyLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 277 · function

```
void FSlateTextBlockLayout::DirtyLayout()
```

Передаёт управление TextLayout->DirtyLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает TextLayout->DirtyLayout()
```

<a id="sym-1559142"></a>

## FSlateTextBlockLayout::DirtyContent

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 282 · function

```
void FSlateTextBlockLayout::DirtyContent()
```

AST · строки 282–286

```
284 Вызывает DirtyLayout()
285 Вызывает Marshaller->MakeDirty()
```

<a id="sym-1559143"></a>

## FSlateTextBlockLayout::OverrideTextStyle

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 288 · function

```
void FSlateTextBlockLayout::OverrideTextStyle(const FTextBlockStyle & InTextStyle)
```

AST · строки 288–299

```
291 Если (!IsStyleUpToDate(InTextStyle))
293   Вызывает TextLayout->SetDefaultTextStyle(InTextStyle)
295   Объявляет — FString CurrentText;
296   Вызывает Marshaller->GetText(CurrentText, *TextLayout)
297   Вызывает UpdateTextLayout(CurrentText)
```

<a id="sym-1559144"></a>

## FSlateTextBlockLayout::SetTextShapingMethod

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 301 · function

```
void FSlateTextBlockLayout::SetTextShapingMethod(const TOptional<ETextShapingMethod> & InTextShapingMethod)
```

AST · строки 301–304

```
303 Вызывает TextLayout->SetTextShapingMethod((InTextShapingMethod.IsSet()) ? InTextShapingMethod.GetValue() : GetDefaultTextShapingMethod())
```

<a id="sym-1559145"></a>

## FSlateTextBlockLayout::SetTextFlowDirection

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 306 · function

```
void FSlateTextBlockLayout::SetTextFlowDirection(const TOptional<ETextFlowDirection> & InTextFlowDirection)
```

AST · строки 306–309

```
308 Вызывает TextLayout->SetTextFlowDirection((InTextFlowDirection.IsSet()) ? InTextFlowDirection.GetValue() : GetDefaultTextFlowDirection())
```

<a id="sym-1559146"></a>

## FSlateTextBlockLayout::SetTextOverflowPolicy

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 311 · function

```
void FSlateTextBlockLayout::SetTextOverflowPolicy(const TOptional<ETextOverflowPolicy> InTextOverflowPolicy)
```

Передаёт управление TextLayout->SetTextOverflowPolicy с аргументами InTextOverflowPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает TextLayout->SetTextOverflowPolicy(InTextOverflowPolicy)
```

<a id="sym-1559147"></a>

## FSlateTextBlockLayout::SetDebugSourceInfo

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 316 · function

```
void FSlateTextBlockLayout::SetDebugSourceInfo(const TAttribute<FString> & InDebugSourceInfo)
```

Передаёт управление TextLayout->SetDebugSourceInfo с аргументами InDebugSourceInfo. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает TextLayout->SetDebugSourceInfo(InDebugSourceInfo)
```

<a id="sym-1559148"></a>

## FSlateTextBlockLayout::GetChildren

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 321 · function

```
FChildren * FSlateTextBlockLayout::GetChildren()
```

Возвращает результат TextLayout->GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает TextLayout->GetChildren()
```

<a id="sym-1559149"></a>

## FSlateTextBlockLayout::ArrangeChildren

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 326 · function

```
void FSlateTextBlockLayout::ArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление TextLayout->ArrangeChildren с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает TextLayout->ArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1559150"></a>

## FSlateTextBlockLayout::UpdateTextLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 331 · function

```
void FSlateTextBlockLayout::UpdateTextLayout(const FText & InText)
```

AST · строки 331–334

```
333 Вызывает UpdateTextLayout(InText.ToString())
```

<a id="sym-1559151"></a>

## FSlateTextBlockLayout::UpdateTextLayout

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 336 · function

```
void FSlateTextBlockLayout::UpdateTextLayout(const FString & InText)
```

AST · строки 336–347

```
338 Вызывает Marshaller->ClearDirty()
339 Вызывает TextLayout->ClearLines()
341 Вызывает TextLayout->ClearLineHighlights()
342 Вызывает TextLayout->ClearRunRenderers()
344 Вызывает Marshaller->SetText(InText, *TextLayout)
346 Записывает в HighlightTextLastUpdate значение FTextSnapshot()
```

<a id="sym-1559152"></a>

## FSlateTextBlockLayout::UpdateTextHighlights

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 349 · function

```
void FSlateTextBlockLayout::UpdateTextHighlights(const FText & InHighlightText)
```

AST · строки 349–383

```
351 Объявляет — const FString& HighlightTextString = InHighlightText.ToString();
352 Объявляет — const int32 HighlightTextLength = HighlightTextString.Len();
354 Объявляет — const TArray< FTextLayout::FLineModel >& LineModels = TextLayout->GetLineModels();
356 Объявляет — TArray<FTextRunRenderer> TextHighlights;
357 Если (HighlightTextString.Len() > 0)
359   Цикл — for(int32 LineIndex = 0; LineIndex < LineModels.Num(); ++LineIndex)
361     Объявляет — const FTextLayout::FLineModel& LineModel = LineModels[LineIndex];
363     Объявляет — int32 FindBegin = 0;
364     Объявляет — int32 CurrentHighlightBegin;
365     Объявляет — const int32 TextLength = LineModel.Text->Len();
366     Цикл с условием — while(FindBegin < TextLength && (CurrentHighlightBegin = LineModel.Text->Find(HighlightTextString, ESearchCase::IgnoreCase, ESearchDir::FromStart, FindBegin)) != INDEX_NONE)
368       Записывает в FindBegin значение CurrentHighlightBegin + HighlightTextLength
370       Если (TextHighlights.Num() > 0 && TextHighlights.Last().LineIndex == LineIndex && TextHighlights.Last().Range.EndIndex == CurrentHighlightBegin)
372         Записывает в TextHighlights[TextHighlights.Num() - 1] значение FTextRunRenderer(LineIndex, FTextRange(TextHighlights.Last().Range.BeginIndex, FindBegin), TextHighlighter.ToSharedRef())
374       Иначе
376         Вызывает TextHighlights.Add(FTextRunRenderer(LineIndex, FTextRange(CurrentHighlightBegin, FindBegin), TextHighlighter.ToSharedRef()))
382 Вызывает TextLayout->SetRunRenderers(TextHighlights)
```

<a id="sym-1559153"></a>

## FSlateTextBlockLayout::IsStyleUpToDate

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 385 · function

```
bool FSlateTextBlockLayout::IsStyleUpToDate(const FTextBlockStyle & NewStyle) const
```

AST · строки 385–389

```
387 Объявляет — const FTextBlockStyle& CurrentStyle = TextLayout->GetDefaultTextStyle();
388 Возвращает CurrentStyle.IsIdenticalTo(NewStyle)
```

<a id="sym-1559154"></a>

## FSlateTextBlockLayout::IsStyleUpToDate

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 391 · function

```
bool FSlateTextBlockLayout::IsStyleUpToDate(const FTextBlockStyle::CompareParams & InNewStyleParams) const
```

AST · строки 391–395

```
393 Объявляет — const FTextBlockStyle& CurrentStyle = TextLayout->GetDefaultTextStyle();
394 Возвращает CurrentStyle.IsIdenticalTo(InNewStyleParams)
```

<a id="sym-1559155"></a>

## FSlateTextBlockLayout::CalculateWrappingWidth

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 397 · function

```
float FSlateTextBlockLayout::CalculateWrappingWidth() const
```

AST · строки 397–408

```
401 Объявляет — float WrappingWidth = CachedWrapTextAt;
402 Если (bCachedAutoWrapText && CachedSize.X >= 1.0f)
404   Записывает в WrappingWidth значение (WrappingWidth >= 1.0f) ? FMath::Min(WrappingWidth, CachedSize.X) : CachedSize.X
407 Возвращает FMath::Max(0.0f, WrappingWidth)
```

<a id="sym-1559156"></a>

## FSlateTextBlockLayout::SetOnAllFontFacesFinishLoading

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 410 · function

```
void FSlateTextBlockLayout::SetOnAllFontFacesFinishLoading(const FSimpleDelegate & InAllFontFacesFinishLoading)
```

AST · строки 410–416

```
412 Если (TextLayout)
414   Вызывает TextLayout->SetOnAllFontFacesFinishLoading(InAllFontFacesFinishLoading)
```

<a id="sym-1559157"></a>

## FSlateTextBlockLayout::SetFontFacesLoadingPaintPolicy

Source/Runtime/Slate/Private/Widgets/Text/SlateTextBlockLayout.cpp, строка 418 · function

```
void FSlateTextBlockLayout::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

AST · строки 418–424

```
420 Если (TextLayout)
422   Вызывает TextLayout->SetFontFacesLoadingPaintPolicy(InFontFacesLoadingPaintPolicy)
```

<a id="sym-1559158"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 9 · function

```
SLATE_IMPLEMENT_WIDGET(SExpanderArrow)
```

Границы Ctags · строки 9–15

```
12 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShouldDrawWires, EInvalidateWidgetReason::Paint)
13 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BaseIndentLevelAttribute, EInvalidateWidgetReason::Layout)
14 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, IndentAmountAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1559159"></a>

## SExpanderArrow::SExpanderArrow

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 17 · function

```
SExpanderArrow::SExpanderArrow()
```

AST · строки 17–24

```
18 Инициализирует — : StyleSet(nullptr) , ShouldDrawWires(*this, false) , IndentAmountAttribute(*this, 10.0f) , BaseIndentLevelAttribute(*this, 0)
22 Пустое тело функции.
```

<a id="sym-1559160"></a>

## SExpanderArrow::~SExpanderArrow

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 26 · prototype

```
SExpanderArrow::~SExpanderArrow()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559161"></a>

## SExpanderArrow::Construct

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 28 · function

```
void SExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<class ITableRow> & TableRow)
```

AST · строки 28–55

```
30 Записывает в OwnerRowPtr значение TableRow
31 Записывает в StyleSet значение InArgs._StyleSet
32 Вызывает SetIndentAmount(InArgs._IndentAmount)
33 Вызывает SetBaseIndentLevel(InArgs._BaseIndentLevel)
34 Вызывает ShouldDrawWires.Assign(*this, InArgs._ShouldDrawWires)
36 Операция — this->ChildSlot .Padding( TAttribute<FMargin>( this, &SExpanderArrow::GetExpanderPadding ) ) [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Visibility( this, &SExpanderArrow::GetExpanderVisibility ) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked( this, &SExpanderArrow::OnArrowClicked ) .ContentPadding(0.f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew(SImage) .Image( this, &SExpanderArrow::GetExpanderImage ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) ] ]
```

<a id="sym-1559162"></a>

## SExpanderArrow::OnPaint

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 58 · function

```
int32 SExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 58–158

```
61 Объявляет — static const float WireThickness = 2.0f;
62 Объявляет — static const float HalfWireThickness = WireThickness / 2.0f;
77 Объявляет — static const FName NAME_VerticalBarBrush = "WhiteBrush";
78 Объявляет — const float Indent = IndentAmountAttribute.Get();
79 Объявляет — const FSlateBrush* VerticalBarBrush = (StyleSet == nullptr) ? nullptr : StyleSet->GetBrush(NAME_VerticalBarBrush);
81 Если (ShouldDrawWires.Get() == true && VerticalBarBrush != nullptr)
83   Объявляет — const TSharedPtr<ITableRow> OwnerRow = OwnerRowPtr.Pin();
84   Объявляет — FLinearColor WireTint = InWidgetStyle.GetForegroundColor();
85   Записывает в WireTint.A значение 0.15f
88   Объявляет — const TBitArray<>& NeedsWireByLevel = OwnerRow->GetWiresNeededByDepth();
89   Объявляет — const int32 NumLevels = NeedsWireByLevel.Num();
90   Цикл — for (int32 Level = 0; Level < NumLevels; ++Level)
92     Объявляет — const float CurrentIndent = Indent * Level;
94     Если (NeedsWireByLevel[Level])
96       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
107   Объявляет — const float HalfCellHeight = 0.5f * AllottedGeometry.Size.Y;
110   Если (const bool bIsLastChild = OwnerRow->IsLastChild())
112     Объявляет — const float CurrentIndent = Indent * (NumLevels-1);
113     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight + HalfWireThickness), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
124   Если ( const bool bItemAppearsExpanded = OwnerRow->IsItemExpanded() && OwnerRow->DoesItemHaveChildren())
126     Объявляет — const float CurrentIndent = Indent * NumLevels;
127     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight+ HalfWireThickness), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, HalfCellHeight- HalfWireThickness))), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
138   Если (NumLevels > 1)
140     Объявляет — float LeafDepth = OwnerRow->DoesItemHaveChildren() ? 10.f : 0.0f;
141     Объявляет — const float HorizontalWireStart = (NumLevels - 1)*Indent;
142     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.Size.X - HorizontalWireStart - WireThickness - LeafDepth, WireThickness), FSlateLayoutTransform(FVector2D(HorizontalWireStart + WireThickness - 3.f, 0.5f*(AllottedGeometry.Size.Y - WireThickness))) ), VerticalBarBrush, ESlateDrawEffect::None, WireTint )
156 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
157 Возвращает LayerId
```

<a id="sym-1559163"></a>

## SExpanderArrow::OnArrowClicked

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 161 · function

```
FReply SExpanderArrow::OnArrowClicked()
```

AST · строки 161–175

```
164 Объявляет — const FModifierKeysState ModKeyState = FSlateApplication::Get().GetModifierKeys();
165 Если (ModKeyState.IsShiftDown())
167   Вызывает OwnerRowPtr.Pin()->Private_OnExpanderArrowShiftClicked()
169 Иначе
171   Вызывает OwnerRowPtr.Pin()->ToggleExpansion()
174 Возвращает FReply::Handled()
```

<a id="sym-1559164"></a>

## SExpanderArrow::SetIndentAmount

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 177 · function

```
void SExpanderArrow::SetIndentAmount(TAttribute<float> InIndentAmount)
```

AST · строки 177–180

```
179 Вызывает IndentAmountAttribute.Assign(*this, MoveTemp(InIndentAmount))
```

<a id="sym-1559165"></a>

## SExpanderArrow::SetBaseIndentLevel

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 182 · function

```
void SExpanderArrow::SetBaseIndentLevel(TAttribute<int32> InBaseIndentLevel)
```

AST · строки 182–185

```
184 Вызывает BaseIndentLevelAttribute.Assign(*this, MoveTemp(InBaseIndentLevel))
```

<a id="sym-1559166"></a>

## SExpanderArrow::GetExpanderVisibility

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 188 · function

```
EVisibility SExpanderArrow::GetExpanderVisibility() const
```

AST · строки 188–191

```
190 Возвращает OwnerRowPtr.Pin()->DoesItemHaveChildren() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1559167"></a>

## SExpanderArrow::GetExpanderPadding

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 194 · function

```
FMargin SExpanderArrow::GetExpanderPadding() const
```

AST · строки 194–199

```
196 Объявляет — const int32 NestingDepth = FMath::Max(0, OwnerRowPtr.Pin()->GetIndentLevel() - BaseIndentLevelAttribute.Get());
197 Объявляет — const float Indent = IndentAmountAttribute.Get();
198 Возвращает FMargin( NestingDepth * Indent, 0,0,0 )
```

<a id="sym-1559168"></a>

## SExpanderArrow::GetExpanderImage

Source/Runtime/Slate/Private/Widgets/Views/SExpanderArrow.cpp, строка 202 · function

```
const FSlateBrush * SExpanderArrow::GetExpanderImage() const
```

AST · строки 202–235

```
204 Объявляет — const bool bIsItemExpanded = OwnerRowPtr.Pin()->IsItemExpanded();
206 Объявляет — FName ResourceName;
207 Если (bIsItemExpanded)
209   Если ( ExpanderArrow->IsHovered() )
211     Объявляет — static FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
212     Записывает в ResourceName значение ExpandedHoveredName
214   Иначе
216     Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
217     Записывает в ResourceName значение ExpandedName
220 Иначе
222   Если ( ExpanderArrow->IsHovered() )
224     Объявляет — static FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
225     Записывает в ResourceName значение CollapsedHoveredName
227   Иначе
229     Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
230     Записывает в ResourceName значение CollapsedName
234 Возвращает StyleSet->GetBrush(ResourceName)
```

<a id="sym-1559169"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 27 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1559170"></a>

## STableColumnHeader::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 34 · function

```
STableColumnHeader::SLATE_BEGIN_ARGS(STableColumnHeader)
```

AST · строки 34–36

```
35 Инициализирует — : _Style( &FAppStyle::Get().GetWidgetStyle<FTableColumnHeaderStyle>("TableView.Header.Column") )
36 Пустое тело функции.
```

<a id="sym-1559171"></a>

## STableColumnHeader::SLATE_STYLE_ARGUMENT

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 37 · function

```
STableColumnHeader::SLATE_STYLE_ARGUMENT(FTableColumnHeaderStyle,Style)
```

Границы Ctags · строки 37–53

```
51 Пустое тело функции.
```

<a id="sym-1559172"></a>

## STableColumnHeader::Construct

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 60 · function

```
void STableColumnHeader::Construct(const STableColumnHeader::FArguments & InArgs,const SHeaderRow::FColumn & Column,const TSharedRef<SWidget> & OverrideHeaderMenuContent,const FMargin DefaultHeaderContentPadding)
```

AST · строки 60–263

```
62 Вызывает check(InArgs._Style)
64 Записывает в Style значение InArgs._Style
65 Записывает в ColumnId значение Column.ColumnId
66 Записывает в InitialSortMode значение Column.InitialSortMode
67 Записывает в SortMode значение Column.SortMode
68 Записывает в SortPriority значение Column.SortPriority
69 Записывает в IsSorting значение Column.IsSorting
70 Записывает в CanManuallySort значение Column.CanManuallySort
72 Записывает в OnSortModeChanged значение Column.OnSortModeChanged
73 Записывает в ContextMenuContent значение OverrideHeaderMenuContent
75 Записывает в ComboVisibility значение Column.HeaderComboVisibility
77 Записывает в bHasBeenManuallySorted значение false
79 Объявляет — TAttribute< FText > LabelText = Column.DefaultText;
80 Если (Column.HeaderContent.Widget == SNullWidget::NullWidget)
82   Если (!Column.DefaultText.IsSet())
84     Записывает в LabelText значение FText::FromString( Column.ColumnId.ToString() + TEXT("[LabelMissing]") )
88 Объявляет — TSharedPtr< SHorizontalBox > Box;
89 Объявляет — TSharedRef< SOverlay > Overlay = SNew( SOverlay );
91 Операция — Overlay->AddSlot( 0 ) [ SAssignNew( Box, SHorizontalBox ) ]
96 Объявляет — TSharedRef< SWidget > PrimaryContent = Column.HeaderContent.Widget;
97 Если ( PrimaryContent == SNullWidget::NullWidget )
99   Записывает в PrimaryContent значение SNew( SBox ) .HeightOverride( 24.0f ) .Padding( 0.0f ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .TextStyle( FAppStyle::Get(), "NormalText" ) .Text( LabelText ) .OverflowPolicy(Column.OverflowPolicy) ]
112 Если ( OnSortModeChanged.IsBound() )
114   Объявляет — TSharedRef<SWidget> SortedHeaderContent = SNew(SBox) .HAlign(Column.HeaderHAlignment) .VAlign(Column.HeaderVAlignment) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f)) [ PrimaryContent ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &STableColumnHeader::GetSortingBrush) .Visibility(this, &STableColumnHeader::GetSortModeVisibility) ] + SOverlay::Slot() [ SNew(SCircularThrobber) .Radius(10.0f) .PieceImage(FAppStyle::Get().GetBrush("Throbber.CircleChunk.Small")) .Visibility(this, &STableColumnHeader::GetSortProcessingVisibility) ] ] ];
149   Если (CanManuallySort.Get())
152     Операция — Box->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .OnClicked(this, &STableColumnHeader::OnTitleClicked) .ContentPadding(0.0f) [ SortedHeaderContent ] ]
166   Иначе
169     Операция — Box->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SortedHeaderContent ]
175     Вызывает ApplySortMode()
180 Иначе
182   Операция — Box->AddSlot() .FillWidth( 1.0f ) .HAlign( Column.HeaderHAlignment ) .VAlign( Column.HeaderVAlignment ) [ PrimaryContent ]
191 Если ( ComboVisibility != EHeaderComboVisibility::Never && (Column.HeaderMenuContent.Widget != SNullWidget::NullWidget || Column.OnGetMenuContent.IsBound()))
196   Операция — Box->AddSlot() .AutoWidth() [ SAssignNew( MenuOverlay, SOverlay ) .Visibility( this, &STableColumnHeader::GetMenuOverlayVisibility ) +SOverlay::Slot() [ SNew( SBorder ) .Padding( FMargin( 0.0f ) ) .BorderImage( this, &STableColumnHeader::GetComboButtonBorderBrush ) [ SAssignNew( ComboButton, SComboButton ) .HasDownArrow(false) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding( FMargin(0) ) .ButtonContent() [ SNew( SSpacer ) .Size( FVector2D( 14.0f, 0 ) ) ] ] ] +SOverlay::Slot() .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) [ SNew( SBox ) .HeightOverride( 18.0f ) .Padding( FMargin( 0.0f, -2.0f ) ) [ SNew( SImage ) .Image( &Style->MenuDropdownImage ) .ColorAndOpacity( this, &STableColumnHeader::GetComboButtonTint ) .Visibility( EVisibility::HitTestInvisible ) ] ] ]
236   Если (Column.HeaderMenuContent.Widget != SNullWidget::NullWidget)
238     Вызывает ComboButton->SetMenuContent( ContextMenuContent )
240   Иначе
240     Если (Column.OnGetMenuContent.IsBound())
242       Вызывает ComboButton->SetOnGetMenuContent( Column.OnGetMenuContent )
246 Операция — this->ChildSlot [ SNew( SBorder ) .BorderImage( this, &STableColumnHeader::GetHeaderBackgroundBrush ) .HAlign( HAlign_Fill ) .VAlign( VAlign_Fill ) .ToolTip( Column.ToolTip ) .ToolTipText( Column.ToolTip.IsSet() ? TAttribute<FText>() : Column.DefaultTooltip.IsSet() ? Column.DefaultTooltip : Column.HeaderContent.Widget == SNullWidget::NullWidget ? LabelText : TAttribute<FText>() ) .Padding( Column.HeaderContentPadding.Get( DefaultHeaderContentPadding ) ) .Clipping( EWidgetClipping::ClipToBounds ) [ Overlay ] ]
```

<a id="sym-1559173"></a>

## STableColumnHeader::GetInitialSortMode

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 266 · function

```
EColumnSortMode::Type STableColumnHeader::GetInitialSortMode() const
```

Возвращает результат InitialSortMode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает InitialSortMode.Get()
```

<a id="sym-1559174"></a>

## STableColumnHeader::SetInitialSortMode

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 272 · function

```
void STableColumnHeader::SetInitialSortMode(EColumnSortMode::Type NewMode)
```

Выполняет присваивание InitialSortMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в InitialSortMode значение NewMode
```

<a id="sym-1559175"></a>

## STableColumnHeader::GetSortMode

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 278 · function

```
EColumnSortMode::Type STableColumnHeader::GetSortMode() const
```

AST · строки 278–288

```
280 Если (SortMode.Get() == EColumnSortMode::None && !CanManuallySort.Get() )
282   Возвращает GetInitialSortMode()
284 Иначе
286   Возвращает SortMode.Get()
```

<a id="sym-1559176"></a>

## STableColumnHeader::SetSortMode

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 291 · function

```
void STableColumnHeader::SetSortMode(EColumnSortMode::Type NewMode)
```

Выполняет присваивание SortMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в SortMode значение NewMode
```

<a id="sym-1559177"></a>

## STableColumnHeader::GetSortPriority

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 297 · function

```
EColumnSortPriority::Type STableColumnHeader::GetSortPriority() const
```

Возвращает результат SortPriority.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает SortPriority.Get()
```

<a id="sym-1559178"></a>

## STableColumnHeader::SetSortPriority

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 303 · function

```
void STableColumnHeader::SetSortPriority(EColumnSortPriority::Type NewPriority)
```

Выполняет присваивание SortPriority из NewPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в SortPriority значение NewPriority
```

<a id="sym-1559179"></a>

## STableColumnHeader::GetColumnId

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 309 · function

```
FName STableColumnHeader::GetColumnId() const
```

AST · строки 309–312

```
311 Возвращает ColumnId
```

<a id="sym-1559180"></a>

## STableColumnHeader::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 314 · function

```
FReply STableColumnHeader::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 314–323

```
316 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && ContextMenuContent != SNullWidget::NullWidget )
318   Вызывает OpenContextMenu( MouseEvent )
319   Возвращает FReply::Handled()
322 Возвращает FReply::Unhandled()
```

<a id="sym-1559181"></a>

## STableColumnHeader::GetMenuOverlayVisibility

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 325 · function

```
EVisibility STableColumnHeader::GetMenuOverlayVisibility() const
```

AST · строки 325–341

```
327 Если (ComboVisibility == EHeaderComboVisibility::OnHover)
329   Если (!ComboButton.IsValid() || !(IsHovered() || ComboButton->IsOpen()))
331     Возвращает EVisibility::Collapsed
335 Если (ComboVisibility == EHeaderComboVisibility::Never)
337   Возвращает EVisibility::Collapsed
340 Возвращает EVisibility::Visible
```

<a id="sym-1559182"></a>

## STableColumnHeader::GetMenuOverlaySize

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 343 · function

```
UE::Slate::FDeprecateVector2DResult STableColumnHeader::GetMenuOverlaySize() const
```

AST · строки 343–346

```
345 Возвращает MenuOverlay.IsValid() ? MenuOverlay->GetDesiredSize() : FVector2f::ZeroVector
```

<a id="sym-1559183"></a>

## STableColumnHeader::GetHeaderBackgroundBrush

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 351 · function

```
const FSlateBrush * STableColumnHeader::GetHeaderBackgroundBrush() const
```

AST · строки 351–359

```
353 Если ( IsHovered() && SortMode.IsBound() )
355   Возвращает &Style->HoveredBrush
358 Возвращает &Style->NormalBrush
```

<a id="sym-1559184"></a>

## STableColumnHeader::GetComboButtonBorderBrush

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 361 · function

```
const FSlateBrush * STableColumnHeader::GetComboButtonBorderBrush() const
```

AST · строки 361–377

```
363 Если (ComboVisibility != EHeaderComboVisibility::Never)
365   Если ( ComboButton.IsValid() && ( ComboButton->IsHovered() || ComboButton->IsOpen() ) )
367     Возвращает &Style->MenuDropdownHoveredBorderBrush
370   Если ( IsHovered() || ComboVisibility == EHeaderComboVisibility::Always )
372     Возвращает &Style->MenuDropdownNormalBorderBrush
376 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1559185"></a>

## STableColumnHeader::GetComboButtonTint

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 379 · function

```
FSlateColor STableColumnHeader::GetComboButtonTint() const
```

AST · строки 379–420

```
381 Если (!ComboButton.IsValid())
383   Возвращает FLinearColor::White
386 Выбор ветви — switch (ComboVisibility)
388   Ветка EHeaderComboVisibility::Always
390     Возвращает FLinearColor::White
393   Ветка EHeaderComboVisibility::Ghosted
394     Если ( ComboButton->IsHovered() || ComboButton->IsOpen() )
396       Возвращает FLinearColor::White
398     Иначе
400       Возвращает FLinearColor::White.CopyWithNewOpacity(0.5f)
403   Ветка EHeaderComboVisibility::OnHover
404     Если ( IsHovered() || ComboButton->IsHovered() || ComboButton->IsOpen() )
406       Возвращает FLinearColor::White
408     Выходит из ближайшего цикла или switch — break;
410   Ветка EHeaderComboVisibility::Never
412     Возвращает FLinearColor::White
415   Ветка default
416     Выходит из ближайшего цикла или switch — break;
419 Возвращает FLinearColor::Transparent
```

<a id="sym-1559186"></a>

## STableColumnHeader::GetSortingBrush

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 423 · function

```
const FSlateBrush * STableColumnHeader::GetSortingBrush() const
```

AST · строки 423–430

```
425 Объявляет — EColumnSortPriority::Type ColumnSortPriority = SortPriority.Get();
427 Возвращает (GetSortMode() == EColumnSortMode::Ascending ? (ColumnSortPriority == EColumnSortPriority::Secondary ? &Style->SortSecondaryAscendingImage : &Style->SortPrimaryAscendingImage) : (ColumnSortPriority == EColumnSortPriority::Secondary ? &Style->SortSecondaryDescendingImage : &Style->SortPrimaryDescendingImage) )
```

<a id="sym-1559187"></a>

## STableColumnHeader::GetSortModeVisibility

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 433 · function

```
EVisibility STableColumnHeader::GetSortModeVisibility() const
```

AST · строки 433–438

```
435 Объявляет — EColumnSortMode::Type ColumnSortMode = GetSortMode();
436 Объявляет — const bool bShow = ColumnSortMode != EColumnSortMode::None && bHasBeenManuallySorted && !IsSorting.Get();
437 Возвращает bShow ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1559188"></a>

## STableColumnHeader::GetSortProcessingVisibility

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 441 · function

```
EVisibility STableColumnHeader::GetSortProcessingVisibility() const
```

AST · строки 441–444

```
443 Возвращает IsSorting.Get() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1559189"></a>

## STableColumnHeader::OnTitleClicked

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 447 · function

```
FReply STableColumnHeader::OnTitleClicked()
```

AST · строки 447–452

```
449 Записывает в bHasBeenManuallySorted значение true
450 Вызывает ApplySortMode()
451 Возвращает FReply::Handled()
```

<a id="sym-1559190"></a>

## STableColumnHeader::ApplySortMode

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 454 · function

```
void STableColumnHeader::ApplySortMode()
```

AST · строки 454–495

```
456 Если (OnSortModeChanged.IsBound())
458   Вызывает FSlateApplication::Get().CloseToolTip()
460   Объявляет — const bool bIsShiftClicked = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
461   Объявляет — EColumnSortPriority::Type ColumnSortPriority = SortPriority.Get();
462   Объявляет — EColumnSortMode::Type ColumnSortMode = GetSortMode();
463   Если (ColumnSortMode == EColumnSortMode::None)
465     Если (bIsShiftClicked && SortPriority.IsBound())
467       Записывает в ColumnSortPriority значение EColumnSortPriority::Secondary
469     Иначе
471       Записывает в ColumnSortPriority значение EColumnSortPriority::Primary
474     Записывает в ColumnSortMode значение InitialSortMode.Get()
476   Иначе
478     Если (!bIsShiftClicked && ColumnSortPriority == EColumnSortPriority::Secondary)
480       Записывает в ColumnSortPriority значение EColumnSortPriority::Primary
483     Если (ColumnSortMode == EColumnSortMode::Descending)
485       Записывает в ColumnSortMode значение EColumnSortMode::Ascending
487     Иначе
489       Записывает в ColumnSortMode значение EColumnSortMode::Descending
493   Вызывает OnSortModeChanged.Execute(ColumnSortPriority, ColumnId, ColumnSortMode)
```

<a id="sym-1559191"></a>

## STableColumnHeader::OpenContextMenu

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 497 · function

```
void STableColumnHeader::OpenContextMenu(const FPointerEvent & MouseEvent)
```

AST · строки 497–507

```
499 Если ( ContextMenuContent != SNullWidget::NullWidget )
501   Объявляет — FVector2f SummonLocation = MouseEvent.GetScreenSpacePosition();
502   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
504   Вызывает FSlateApplication::Get().CloseToolTip()
505   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, ContextMenuContent, SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1559192"></a>

## SHeaderRow::Construct

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 546 · function

```
void SHeaderRow::Construct(const FArguments & InArgs)
```

AST · строки 546–584

```
548 Вызывает check(InArgs._Style)
550 Записывает в ScrollBarThickness значение FVector2f::ZeroVector
551 Записывает в ScrollBarVisibility значение EVisibility::Collapsed
552 Записывает в Style значение InArgs._Style
553 Записывает в OnGetMaxRowSizeForColumn значение InArgs._OnGetMaxRowSizeForColumn
554 Записывает в ResizeMode значение InArgs._ResizeMode
556 Записывает в SplitterHandleSize значение Style->SplitterHandleSize
557 Если (InArgs._SplitterHandleSize.IsSet())
559   Записывает в SplitterHandleSize значение InArgs._SplitterHandleSize.GetValue()
561 Записывает в bCanSelectGeneratedColumn значение InArgs._CanSelectGeneratedColumn
562 Записывает в OnHiddenColumnsListChanged значение InArgs._OnHiddenColumnsListChanged
564 Если ( InArgs._OnColumnsChanged.IsBound() )
566   Вызывает ColumnsChanged.Add( InArgs._OnColumnsChanged )
569 Вызывает SBorder::Construct( SBorder::FArguments() .Padding( 0.f ) .BorderImage( &Style->BackgroundBrush ) .ForegroundColor( Style->ForegroundColor ) )
576 Перебор — for ( FColumn* const Column : InArgs.Slots )
578   Вызывает Columns.Add( Column )
579   Записывает в Column->bIsVisible значение !InArgs._HiddenColumnsList.Contains(Column->ColumnId)
583 Вызывает RegenerateWidgets()
```

<a id="sym-1559193"></a>

## SHeaderRow::ResetColumnWidths

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 586 · function

```
void SHeaderRow::ResetColumnWidths()
```

AST · строки 586–593

```
588 Цикл — for ( int32 iColumn = 0; iColumn < Columns.Num(); iColumn++ )
590   Объявляет — FColumn& Column = Columns[iColumn];
591   Вызывает Column.SetWidth( Column.DefaultWidth )
```

<a id="sym-1559194"></a>

## SHeaderRow::GetColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 595 · function

```
const TIndirectArray<SHeaderRow::FColumn> & SHeaderRow::GetColumns() const
```

Границы Ctags · строки 595–598

```
597 Возвращает Columns
```

<a id="sym-1559195"></a>

## SHeaderRow::FindColumnIndex

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 600 · function

```
int32 SHeaderRow::FindColumnIndex(const FName & InColumnId) const
```

AST · строки 600–611

```
602 Цикл — for (int32 iColumn = 0; iColumn < Columns.Num(); iColumn++ )
604   Объявляет — const FColumn& Column = Columns[iColumn];
605   Если (Column.ColumnId == InColumnId)
607     Возвращает iColumn
610 Возвращает INDEX_NONE
```

<a id="sym-1559196"></a>

## SHeaderRow::AddColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 613 · function

```
void SHeaderRow::AddColumn(const FColumn::FArguments & NewColumnArgs)
```

AST · строки 613–617

```
615 Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn( NewColumnArgs );
616 Вызывает AddColumn( *NewColumn )
```

<a id="sym-1559197"></a>

## SHeaderRow::AddColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 619 · function

```
void SHeaderRow::AddColumns(TConstArrayView<FColumn::FArguments> NewColumnArgsArray)
```

AST · строки 619–637

```
621 Вызывает Columns.Reserve(Columns.Num() + NewColumnArgsArray.Num())
623 Объявляет — const bool bHasFillerColumn = (Columns.Num() > 0 && Columns[Columns.Num() - 1].ColumnId == NAME_None);
625 Перебор — for (FColumn::FArguments const& NewColumnArgs : NewColumnArgsArray)
627   Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(NewColumnArgs);
628   Вызывает check(NewColumn->ColumnId != NAME_None)
630   Объявляет — const int32 InsertIndex = bHasFillerColumn ? Columns.Num() - 1 : Columns.Num();
631   Вызывает Columns.Insert(NewColumn, InsertIndex)
634 Вызывает ColumnsChanged.Broadcast(SharedThis(this))
636 Вызывает RegenerateWidgets()
```

<a id="sym-1559198"></a>

## SHeaderRow::AddColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 639 · function

```
void SHeaderRow::AddColumn(SHeaderRow::FColumn & NewColumn)
```

AST · строки 639–643

```
641 Объявляет — int32 InsertIdx = Columns.Num();
642 Вызывает InsertColumn( NewColumn, InsertIdx )
```

<a id="sym-1559199"></a>

## SHeaderRow::InsertColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 645 · function

```
void SHeaderRow::InsertColumn(const FColumn::FArguments & NewColumnArgs,int32 InsertIdx)
```

AST · строки 645–649

```
647 Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn( NewColumnArgs );
648 Вызывает InsertColumn( *NewColumn, InsertIdx )
```

<a id="sym-1559200"></a>

## SHeaderRow::InsertColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 651 · function

```
void SHeaderRow::InsertColumn(FColumn & NewColumn,int32 InsertIdx)
```

AST · строки 651–665

```
653 Вызывает check(NewColumn.ColumnId != NAME_None)
655 Если ( Columns.Num() > 0 && Columns[Columns.Num() - 1].ColumnId == NAME_None )
658   Операция — InsertIdx--
661 Вызывает Columns.Insert( &NewColumn, InsertIdx )
662 Вызывает ColumnsChanged.Broadcast( SharedThis( this ) )
664 Вызывает RegenerateWidgets()
```

<a id="sym-1559201"></a>

## SHeaderRow::RemoveColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 667 · function

```
void SHeaderRow::RemoveColumn(const FName & InColumnId)
```

AST · строки 667–682

```
669 Вызывает check(InColumnId != NAME_None)
671 Цикл — for ( int32 SlotIndex=Columns.Num() - 1; SlotIndex >= 0; --SlotIndex )
673   Объявляет — FColumn& Column = Columns[SlotIndex];
674   Если ( Column.ColumnId == InColumnId )
676     Вызывает Columns.RemoveAt(SlotIndex)
680 Вызывает ColumnsChanged.Broadcast( SharedThis( this ) )
681 Вызывает RegenerateWidgets()
```

<a id="sym-1559202"></a>

## SHeaderRow::RemoveColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 684 · function

```
void SHeaderRow::RemoveColumns(const int32 StartIdx,const int32 Count)
```

AST · строки 684–690

```
686 Вызывает Columns.RemoveAt(StartIdx, Count)
688 Вызывает ColumnsChanged.Broadcast( SharedThis( this ) )
689 Вызывает RegenerateWidgets()
```

<a id="sym-1559203"></a>

## SHeaderRow::SwapColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 692 · function

```
void SHeaderRow::SwapColumns(const int32 FirstColumnIdx,const int32 SecondColumnIdx)
```

AST · строки 692–701

```
694 Если (Columns.IsValidIndex(FirstColumnIdx) && Columns.IsValidIndex(SecondColumnIdx) && FirstColumnIdx != SecondColumnIdx)
696   Вызывает Columns.Swap(FirstColumnIdx, SecondColumnIdx)
698   Вызывает ColumnsChanged.Broadcast( SharedThis( this ) )
699   Вызывает RegenerateWidgets()
```

<a id="sym-1559204"></a>

## SHeaderRow::RefreshColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 703 · function

```
void SHeaderRow::RefreshColumns()
```

Передаёт управление RegenerateWidgets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает RegenerateWidgets()
```

<a id="sym-1559205"></a>

## SHeaderRow::ClearColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 708 · function

```
void SHeaderRow::ClearColumns()
```

AST · строки 708–718

```
710 Объявляет — const bool bHadColumnsItems = Columns.Num() > 0;
711 Вызывает Columns.Empty()
712 Если (bHadColumnsItems)
714   Вызывает ColumnsChanged.Broadcast( SharedThis( this ) )
717 Вызывает RegenerateWidgets()
```

<a id="sym-1559206"></a>

## SHeaderRow::SetAssociatedVerticalScrollBar

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 720 · function

```
void SHeaderRow::SetAssociatedVerticalScrollBar(const TSharedRef<SScrollBar> & ScrollBar,const float ScrollBarSize)
```

AST · строки 720–725

```
722 Записывает в ScrollBarThickness.X значение ScrollBarSize
723 Вызывает ScrollBarVisibility.Bind( TAttribute< EVisibility >::FGetter::CreateSP( ScrollBar, &SScrollBar::ShouldBeVisible ) )
724 Вызывает RegenerateWidgets()
```

<a id="sym-1559207"></a>

## SHeaderRow::SetColumnWidth

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 727 · function

```
void SHeaderRow::SetColumnWidth(const FName & InColumnId,float InWidth)
```

AST · строки 727–739

```
729 Вызывает check(InColumnId != NAME_None)
731 Цикл — for ( int32 SlotIndex=Columns.Num() - 1; SlotIndex >= 0; --SlotIndex )
733   Объявляет — FColumn& Column = Columns[SlotIndex];
734   Если ( Column.ColumnId == InColumnId )
736     Вызывает Column.SetWidth( InWidth )
```

<a id="sym-1559208"></a>

## SHeaderRow::GetRowSizeForSlotIndex

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 741 · function

```
FVector2D SHeaderRow::GetRowSizeForSlotIndex(int32 SlotIndex) const
```

AST · строки 741–765

```
743 Если (Columns.IsValidIndex(SlotIndex))
745   Объявляет — const TSharedPtr<STableColumnHeader>& HeaderWidget = HeaderWidgets[SlotIndex];
746   Объявляет — const FColumn& Column = Columns[SlotIndex];
748   Объявляет — FVector2D HeaderSize = FVector2D(HeaderWidget->GetDesiredSize());
750   Если (Column.HeaderMenuContent.Widget != SNullWidget::NullWidget && HeaderWidget->GetMenuOverlayVisibility() != EVisibility::Visible)
752     Обновляет HeaderSize операцией += с HeaderWidget->GetMenuOverlaySize()
755   Если (OnGetMaxRowSizeForColumn.IsBound())
758     Объявляет — FVector2D MaxChildColumnSize = OnGetMaxRowSizeForColumn.Execute(Column.ColumnId, EOrientation::Orient_Horizontal);
760     Возвращает MaxChildColumnSize.Component(EOrientation::Orient_Horizontal) < HeaderSize.Component(EOrientation::Orient_Horizontal) ? HeaderSize : MaxChildColumnSize
764 Возвращает FVector2D::ZeroVector
```

<a id="sym-1559209"></a>

## SHeaderRow::GetHiddenColumnIds

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 767 · function

```
TArray<FName> SHeaderRow::GetHiddenColumnIds() const
```

AST · строки 767–779

```
769 Объявляет — TArray<FName> Result;
770 Вызывает Result.Reserve(Columns.Num())
771 Перебор — for (const FColumn& SomeColumn : Columns)
773   Если (!SomeColumn.bIsVisible)
775     Вызывает Result.Add(SomeColumn.ColumnId)
778 Возвращает Result
```

<a id="sym-1559210"></a>

## SHeaderRow::ShouldGeneratedColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 781 · function

```
bool SHeaderRow::ShouldGeneratedColumn(const FName & InColumnId) const
```

AST · строки 781–791

```
783 Перебор — for (const FColumn& SomeColumn : Columns)
785   Если (SomeColumn.ColumnId == InColumnId)
787     Возвращает SomeColumn.ShouldGenerateWidget.Get(true) && SomeColumn.bIsVisible
790 Возвращает false
```

<a id="sym-1559211"></a>

## SHeaderRow::ShouldGenerateEmptyColumnForSpacing

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 793 · function

```
bool SHeaderRow::ShouldGenerateEmptyColumnForSpacing(const FName & InColumnId) const
```

AST · строки 793–803

```
795 Перебор — for (const FColumn& SomeColumn : Columns)
797   Если (SomeColumn.ColumnId == InColumnId)
799     Возвращает SomeColumn.ShouldGenerateWidget.Get(true) && SomeColumn.ShouldGenerateEmptyWidgetForSpacing.Get(true) && SomeColumn.bIsVisible
802 Возвращает false
```

<a id="sym-1559212"></a>

## SHeaderRow::IsColumnGenerated

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 805 · function

```
bool SHeaderRow::IsColumnGenerated(const FName & InColumnId) const
```

AST · строки 805–815

```
807 Перебор — for (const TSharedPtr<STableColumnHeader>& ColumnHeader : HeaderWidgets)
809   Если (ColumnHeader->GetColumnId() == InColumnId)
811     Возвращает true
814 Возвращает false
```

<a id="sym-1559213"></a>

## SHeaderRow::IsColumnVisible

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 817 · function

```
bool SHeaderRow::IsColumnVisible(const FName & InColumnId) const
```

AST · строки 817–827

```
819 Перебор — for (const FColumn& SomeColumn : Columns)
821   Если (SomeColumn.ColumnId == InColumnId)
823     Возвращает SomeColumn.bIsVisible
826 Возвращает false
```

<a id="sym-1559214"></a>

## SHeaderRow::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 829 · function

```
FReply SHeaderRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 829–846

```
831 Если (bCanSelectGeneratedColumn && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
833   Объявляет — FVector2f SummonLocation = MouseEvent.GetScreenSpacePosition();
834   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
836   Объявляет — const bool CloseAfterSelection = true;
837   Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, nullptr);
838   Вызывает OnGenerateSelectColumnsSubMenu(MenuBuilder)
840   Вызывает FSlateApplication::Get().CloseToolTip()
841   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
842   Возвращает FReply::Handled()
845 Возвращает FReply::Unhandled()
```

<a id="sym-1559215"></a>

## SHeaderRow::RegenerateWidgets

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 848 · function

```
void SHeaderRow::RegenerateWidgets()
```

AST · строки 848–1109

```
850 Объявляет — const float SplitterHandleDetectionSize = SplitterHandleSize > 0.0f ? SplitterHandleSize + 4.0f : 5.0f;
851 Вызывает HeaderWidgets.Empty()
853 Объявляет — TSharedPtr<SSplitter> Splitter;
855 Объявляет — TSharedRef< SHorizontalBox > HeaderContent = SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth( 1.0f ) [ SAssignNew(Splitter, SSplitter) .Style( &Style->ColumnSplitterStyle ) .ResizeMode(ResizeMode) .PhysicalSplitterHandleSize( SplitterHandleSize ) .HitDetectionSplitterHandleSize( SplitterHandleDetectionSize ) .OnGetMaxSlotSize(this, &SHeaderRow::GetRowSizeForSlotIndex) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 0 ) [ SNew( SSpacer ) .Size( ScrollBarThickness ) .Visibility( ScrollBarVisibility ) ];
879 Объявляет — const float HalfSplitterDetectionSize = ( SplitterHandleDetectionSize + 2 ) / 2;
881 Объявляет — int32 LastSlotIndex = Columns.Num() - 1;
882 Цикл — for ( ; LastSlotIndex >= 0; --LastSlotIndex )
884   Объявляет — const FColumn& SomeColumn = Columns[LastSlotIndex];
885   Если ( SomeColumn.ShouldGenerateWidget.Get(true) && SomeColumn.bIsVisible )
887     Выходит из ближайшего цикла или switch — break;
892 Объявляет — TSharedPtr<STableColumnHeader> NewlyMadeHeader;
893 Цикл — for ( int32 SlotIndex=0; SlotIndex < Columns.Num(); ++SlotIndex )
895   Объявляет — FColumn& SomeColumn = Columns[SlotIndex];
897   Если ( SomeColumn.ShouldGenerateWidget.Get(true) && SomeColumn.bIsVisible )
900     Объявляет — TSharedPtr<STableColumnHeader> PrecedingHeader = NewlyMadeHeader;
901     Вызывает NewlyMadeHeader.Reset()
903     Объявляет — FMargin DefaultPadding = FMargin(HalfSplitterDetectionSize, 0, HalfSplitterDetectionSize, 0);
905     Объявляет — TSharedRef<SWidget> HeaderMenuContent = SomeColumn.HeaderMenuContent.Widget;
906     Если ( bCanSelectGeneratedColumn && HeaderMenuContent != SNullWidget::NullWidget )
908       Объявляет — static constexpr bool bCloseAfterSelection = true;
909       Объявляет — static constexpr bool bNoIndent = true;
911       Объявляет — FMenuEntryStyleParams StyleParams;
912       Записывает в StyleParams.bNoIndent значение bNoIndent
914       Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
915       Вызывает MenuBuilder.AddWidget(SomeColumn.HeaderMenuContent.Widget, FText::GetEmpty(), StyleParams)
916       Вызывает MenuBuilder.AddMenuSeparator()
917       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SelectColumns", "Select Columns"), LOCTEXT("SelectColumns_Tooltip", "Show/hide columns"), FNewMenuDelegate::CreateSP(this, &SHeaderRow::OnGenerateSelectColumnsSubMenu) )
922       Записывает в HeaderMenuContent значение MenuBuilder.MakeWidget()
925     Объявляет — TSharedRef<STableColumnHeader> NewHeader = SAssignNew(NewlyMadeHeader, STableColumnHeader, SomeColumn, HeaderMenuContent, DefaultPadding) .Style((SlotIndex == LastSlotIndex) ? &Style->LastColumnStyle : &Style->ColumnStyle);
929     Вызывает HeaderWidgets.Add(NewlyMadeHeader)
931     Выбор ветви — switch (SomeColumn.SizeRule)
933       Ветка EColumnSizeMode::Fill
935         Объявляет — TAttribute<float> WidthBinding;
936         Вызывает WidthBinding.BindRaw(&SomeColumn, &FColumn::GetWidth)
939         Операция — Splitter->AddSlot() .Value(WidthBinding) .SizeRule(SSplitter::FractionOfParent) .OnSlotResized(SSplitter::FOnSlotResized::CreateRaw(&SomeColumn, &FColumn::SetWidth)) .MinSize(SomeColumn.MinSize) [ NewHeader ]
948         Выходит из ближайшего цикла или switch — break;
950       Ветка EColumnSizeMode::Fixed
953         Операция — Splitter->AddSlot() .SizeRule(SSplitter::SizeToContent) [ SNew(SBox) .WidthOverride(SomeColumn.GetWidth() - SplitterHandleSize) [ NewHeader ] ]
963         Выходит из ближайшего цикла или switch — break;
965       Ветка EColumnSizeMode::Manual
968         Объявляет — const float GripSize = SplitterHandleSize > 0.0f ? SplitterHandleSize + 4.0f : 5.0f;
969         Объявляет — TSharedRef<SBorder> SizingGrip = SNew(SBorder) .Padding(0.0f) .BorderImage( nullptr ) .Cursor(EMouseCursor::ResizeLeftRight) .Content() [ SNew(SSpacer) .Size(FVector2D(GripSize, GripSize)) ];
979         Объявляет — TWeakPtr<SBorder> WeakSizingGrip = SizingGrip;
980         Объявляет — auto SizingGrip_OnMouseButtonDown = [&SomeColumn, WeakSizingGrip](const FGeometry&, const FPointerEvent&) -> FReply { TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin(); if (SizingGripPtr.IsValid()) { return FReply::Handled().CaptureMouse(SizingGripPtr.ToSharedRef()); } return FReply::Unhandled(); };
990         Объявляет — auto SizingGrip_OnMouseButtonUp = [&SomeColumn, WeakSizingGrip](const FGeometry&, const FPointerEvent&) -> FReply { TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin(); if (SizingGripPtr.IsValid() && SizingGripPtr->HasMouseCapture()) { return FReply::Handled().ReleaseMouseCapture(); } return FReply::Unhandled(); };
1000         Объявляет — auto SizingGrip_OnMouseMove = [&SomeColumn, WeakSizingGrip](const FGeometry&, const FPointerEvent& InPointerEvent) -> FReply { TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin(); if (SizingGripPtr.IsValid() && SizingGripPtr->HasMouseCapture()) { // The sizing grip has been moved, so update our columns size from the movement delta const float NewWidth = SomeColumn.GetWidth() + InPointerEvent.GetCursorDelta().X; SomeColumn.SetWidth(FMath::Max(20.0f, NewWidth)); return FReply::Handled(); } return FReply::Unhandled(); };
1014         Вызывает SizingGrip->SetOnMouseButtonDown(FPointerEventHandler::CreateLambda(SizingGrip_OnMouseButtonDown))
1015         Вызывает SizingGrip->SetOnMouseButtonUp(FPointerEventHandler::CreateLambda(SizingGrip_OnMouseButtonUp))
1016         Вызывает SizingGrip->SetOnMouseMove(FPointerEventHandler::CreateLambda(SizingGrip_OnMouseMove))
1017         Вызывает SizingGrip->SetOnMouseDoubleClick(SomeColumn.OnColumnSplitterDoubleClick)
1019         Объявляет — auto GetColumnWidthAsOptionalSize = [&SomeColumn, SplitterHandleSizeCopy = SplitterHandleSize]() -> FOptionalSize { // Subtract SplitterHandleSize to compensate for SSplitter adding a handle between items. const float DesiredWidth = SomeColumn.GetWidth() - SplitterHandleSizeCopy; return FOptionalSize(DesiredWidth); };
1026         Объявляет — TAttribute<FOptionalSize> WidthBinding;
1027         Вызывает WidthBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateLambda(GetColumnWidthAsOptionalSize))
1030         Операция — Splitter->AddSlot() .SizeRule(SSplitter::SizeToContent) .Resizable(false) .MinSize(SomeColumn.MinSize) [ SNew(SBox) .WidthOverride(WidthBinding) [ SNew(SOverlay) + SOverlay::Slot() [ NewHeader ] + SOverlay::Slot() .HAlign(HAlign_Right) [ SizingGrip ] ] ]
1051         Выходит из ближайшего цикла или switch — break;
1053       Ветка EColumnSizeMode::FillSized
1056         Объявляет — auto GetColumnWidthAsOptionalSize = [&SomeColumn]() -> FOptionalSize { const float DesiredWidth = SomeColumn.GetWidth(); return FOptionalSize(DesiredWidth); };
1062         Объявляет — TAttribute<FOptionalSize> WidthBinding;
1063         Вызывает WidthBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateLambda(GetColumnWidthAsOptionalSize))
1065         Операция — Splitter->AddSlot() .SizeRule(SSplitter::SizeToContent) .Resizable(true) .OnSlotResized(SSplitter::FOnSlotResized::CreateRaw(&SomeColumn, &FColumn::SetWidth)) .MinSize(SomeColumn.MinSize) [ SNew(SBox) .WidthOverride(WidthBinding) [ NewHeader ] ]
1078         Выходит из ближайшего цикла или switch — break;
1080       Ветка default
1081         Вызывает ensure(false)
1082         Выходит из ближайшего цикла или switch — break;
1088 Если (Style->HorizontalSeparatorBrush.GetDrawType() != ESlateBrushDrawType::NoDrawType && Style->HorizontalSeparatorThickness > 0)
1091   Вызывает SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() [ HeaderContent ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(Style->HorizontalSeparatorThickness) .SeparatorImage(&Style->HorizontalSeparatorBrush) ])
1105 Иначе
1107   Вызывает SetContent(HeaderContent)
```

<a id="sym-1559216"></a>

## SHeaderRow::RegenerateWidgets::__anon2f91d1520102

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 981 · function

```
FReply SHeaderRow::RegenerateWidgets::__anon2f91d1520102(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 981–988

```
980 Захват лямбды — [&SomeColumn, WeakSizingGrip]
982 Объявляет — TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin();
983 Если (SizingGripPtr.IsValid())
985   Возвращает FReply::Handled().CaptureMouse(SizingGripPtr.ToSharedRef())
987 Возвращает FReply::Unhandled()
```

<a id="sym-1559217"></a>

## SHeaderRow::RegenerateWidgets::__anon2f91d1520202

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 991 · function

```
FReply SHeaderRow::RegenerateWidgets::__anon2f91d1520202(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 991–998

```
990 Захват лямбды — [&SomeColumn, WeakSizingGrip]
992 Объявляет — TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin();
993 Если (SizingGripPtr.IsValid() && SizingGripPtr->HasMouseCapture())
995   Возвращает FReply::Handled().ReleaseMouseCapture()
997 Возвращает FReply::Unhandled()
```

<a id="sym-1559218"></a>

## SHeaderRow::RegenerateWidgets::__anon2f91d1520302

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1001 · function

```
FReply SHeaderRow::RegenerateWidgets::__anon2f91d1520302(const FGeometry&, const FPointerEvent& InPointerEvent)
```

Лямбда AST · строки 1001–1011

```
1000 Захват лямбды — [&SomeColumn, WeakSizingGrip]
1002 Объявляет — TSharedPtr<SBorder> SizingGripPtr = WeakSizingGrip.Pin();
1003 Если (SizingGripPtr.IsValid() && SizingGripPtr->HasMouseCapture())
1006   Объявляет — const float NewWidth = SomeColumn.GetWidth() + InPointerEvent.GetCursorDelta().X;
1007   Вызывает SomeColumn.SetWidth(FMath::Max(20.0f, NewWidth))
1008   Возвращает FReply::Handled()
1010 Возвращает FReply::Unhandled()
```

<a id="sym-1559219"></a>

## SHeaderRow::RegenerateWidgets::__anon2f91d1520402

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1020 · function

```
FOptionalSize SHeaderRow::RegenerateWidgets::__anon2f91d1520402()
```

Лямбда AST · строки 1020–1024

```
1019 Захват лямбды — [&SomeColumn, SplitterHandleSizeCopy = SplitterHandleSize]
1022 Объявляет — const float DesiredWidth = SomeColumn.GetWidth() - SplitterHandleSizeCopy;
1023 Возвращает FOptionalSize(DesiredWidth)
```

<a id="sym-1559220"></a>

## SHeaderRow::RegenerateWidgets::__anon2f91d1520502

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1057 · function

```
FOptionalSize SHeaderRow::RegenerateWidgets::__anon2f91d1520502()
```

Лямбда AST · строки 1057–1060

```
1056 Захват лямбды — [&SomeColumn]
1058 Объявляет — const float DesiredWidth = SomeColumn.GetWidth();
1059 Возвращает FOptionalSize(DesiredWidth)
```

<a id="sym-1559221"></a>

## SHeaderRow::ToggleAllColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1111 · function

```
void SHeaderRow::ToggleAllColumns()
```

AST · строки 1111–1127

```
1113 Объявляет — ECheckBoxState CurrentState = GetSelectAllColumnsCheckState();
1114 Объявляет — bool bShouldSelectAll = CurrentState == ECheckBoxState::Unchecked || CurrentState == ECheckBoxState::Undetermined;
1116 Перебор — for (FColumn& SomeColumn : Columns)
1118   Если (!SomeColumn.ShouldGenerateWidget.IsSet())
1120     Записывает в SomeColumn.bIsVisible значение bShouldSelectAll
1124 Вызывает RefreshColumns()
1125 Вызывает ColumnsChanged.Broadcast(SharedThis(this))
1126 Вызывает OnHiddenColumnsListChanged.ExecuteIfBound()
```

<a id="sym-1559222"></a>

## SHeaderRow::CanToggleAllColumns

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1129 · function

```
bool SHeaderRow::CanToggleAllColumns() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1129–1132

```
1131 Возвращает true
```

<a id="sym-1559223"></a>

## SHeaderRow::GetSelectAllColumnsCheckState

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1134 · function

```
ECheckBoxState SHeaderRow::GetSelectAllColumnsCheckState() const
```

AST · строки 1134–1164

```
1136 Объявляет — bool bAnyColumnsVisible = false;
1137 Объявляет — bool bAnyColumnsInvisible = false;
1138 Перебор — for (const FColumn& SomeColumn : Columns)
1140   Если (!SomeColumn.ShouldGenerateWidget.IsSet())
1142     Если (SomeColumn.bIsVisible)
1144       Записывает в bAnyColumnsVisible значение true
1146     Иначе
1148       Записывает в bAnyColumnsInvisible значение true
1153 Если (bAnyColumnsVisible && bAnyColumnsInvisible)
1155   Возвращает ECheckBoxState::Undetermined
1158 Если (bAnyColumnsVisible)
1160   Возвращает ECheckBoxState::Checked
1163 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1559224"></a>

## SHeaderRow::GetToggleAllColumnsText

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1166 · function

```
FText SHeaderRow::GetToggleAllColumnsText() const
```

AST · строки 1166–1179

```
1168 Объявляет — ECheckBoxState CurrentState = GetSelectAllColumnsCheckState();
1169 Если (CurrentState == ECheckBoxState::Checked)
1171   Возвращает LOCTEXT("DeselectAllColumns", "Select: None")
1173 Иначе
1173   Если (CurrentState == ECheckBoxState::Unchecked || CurrentState == ECheckBoxState::Undetermined)
1175     Возвращает LOCTEXT("SelectAllColumns", "Select: All")
1178 Возвращает FText::GetEmpty()
```

<a id="sym-1559225"></a>

## SHeaderRow::OnGenerateSelectColumnsSubMenu

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1181 · function

```
void SHeaderRow::OnGenerateSelectColumnsSubMenu(FMenuBuilder & InSubMenuBuilder)
```

AST · строки 1181–1212

```
1183 Вызывает InSubMenuBuilder.AddMenuEntry( TAttribute<FText>::CreateSP(this, &SHeaderRow::GetToggleAllColumnsText), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SHeaderRow::ToggleAllColumns), FCanExecuteAction::CreateSP(this, &SHeaderRow::CanToggleAllColumns), FGetActionCheckState::CreateSP(this, &SHeaderRow::GetSelectAllColumnsCheckState) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1195 Перебор — for (const FColumn& SomeColumn : Columns)
1197   Объявляет — const bool bCanExecuteAction = !SomeColumn.ShouldGenerateWidget.IsSet();
1198   Объявляет — const FName ColumnId = SomeColumn.ColumnId;
1200   Вызывает InSubMenuBuilder.AddMenuEntry( SomeColumn.DefaultText, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SHeaderRow::ToggleGeneratedColumn, ColumnId), FCanExecuteAction::CreateLambda([bCanExecuteAction] () { return bCanExecuteAction; }), FGetActionCheckState::CreateSP(this, &SHeaderRow::GetGeneratedColumnCheckedState, ColumnId) ), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1559226"></a>

## SHeaderRow::OnGenerateSelectColumnsSubMenu::__anon2f91d1520602

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1206 · function

```
SHeaderRow::OnGenerateSelectColumnsSubMenu::__anon2f91d1520602()
```

Лямбда AST · строки 1206–1206

```
1206 Захват лямбды — [bCanExecuteAction]
1206 Возвращает bCanExecuteAction
```

<a id="sym-1559227"></a>

## SHeaderRow::ToggleGeneratedColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1214 · function

```
void SHeaderRow::ToggleGeneratedColumn(FName ColumnId)
```

AST · строки 1214–1232

```
1217 Перебор — for (FColumn& SomeColumn : Columns)
1219   Если (SomeColumn.ColumnId == ColumnId)
1221     Если (!SomeColumn.ShouldGenerateWidget.IsSet())
1223       Записывает в SomeColumn.bIsVisible значение !SomeColumn.bIsVisible
1225       Вызывает RefreshColumns()
1226       Вызывает ColumnsChanged.Broadcast(SharedThis(this))
1227       Вызывает OnHiddenColumnsListChanged.ExecuteIfBound()
1229     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1559228"></a>

## SHeaderRow::GetGeneratedColumnCheckedState

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1234 · function

```
ECheckBoxState SHeaderRow::GetGeneratedColumnCheckedState(FName ColumnId) const
```

AST · строки 1234–1237

```
1236 Возвращает IsColumnGenerated(ColumnId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1559229"></a>

## SHeaderRow::SetShowGeneratedColumn

Source/Runtime/Slate/Private/Widgets/Views/SHeaderRow.cpp, строка 1239 · function

```
void SHeaderRow::SetShowGeneratedColumn(const FName & ColumnId,bool InShow)
```

AST · строки 1239–1260

```
1242 Перебор — for (FColumn& SomeColumn : Columns)
1244   Если (SomeColumn.ColumnId == ColumnId)
1246     Если (!SomeColumn.ShouldGenerateWidget.IsSet())
1248       Если (SomeColumn.bIsVisible != InShow)
1250         Записывает в SomeColumn.bIsVisible значение !SomeColumn.bIsVisible
1252         Вызывает RefreshColumns()
1253         Вызывает ColumnsChanged.Broadcast(SharedThis(this))
1254         Вызывает OnHiddenColumnsListChanged.ExecuteIfBound()
1257     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1559230"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 10 · function

```
SLATE_IMPLEMENT_WIDGET(SListPanel)
```

Границы Ctags · строки 10–20

```
13 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
14 Вызывает FSlot::RegisterAttributes(Initializer)
16 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ItemWidth", ItemWidthAttribute, EInvalidateWidgetReason::Layout)
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ItemHeight", ItemHeightAttribute, EInvalidateWidgetReason::Layout)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "NumDesiredItems", NumDesiredItemsAttribute, EInvalidateWidgetReason::Layout)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ItemAlignment", ItemAlignmentAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1559231"></a>

## SListPanel::SListPanel

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 22 · function

```
SListPanel::SListPanel()
```

AST · строки 22–29

```
23 Инициализирует — : Children(this) , ItemAlignmentAttribute(*this) , ItemWidthAttribute(*this, 16.0f) , ItemHeightAttribute(*this, 0.0f) , NumDesiredItemsAttribute(*this, 0)
28 Пустое тело функции.
```

<a id="sym-1559232"></a>

## SListPanel::~SListPanel

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 31 · prototype

```
SListPanel::~SListPanel()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559233"></a>

## SListPanel::Construct

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 33 · function

```
void SListPanel::Construct(const FArguments & InArgs)
```

AST · строки 33–41

```
35 Вызывает ItemWidthAttribute.Assign(*this, InArgs._ItemWidth)
36 Вызывает ItemHeightAttribute.Assign(*this, InArgs._ItemHeight)
37 Вызывает NumDesiredItemsAttribute.Assign(*this, InArgs._NumDesiredItems)
38 Вызывает ItemAlignmentAttribute.Assign(*this, InArgs._ItemAlignment)
39 Записывает в Orientation значение InArgs._ListOrientation
40 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<FSlot::FSlotArguments>&>(InArgs._Slots)))
```

<a id="sym-1559234"></a>

## SListPanel::Slot

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 43 · function

```
SListPanel::FSlot::FSlotArguments SListPanel::Slot()
```

AST · строки 43–46

```
45 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-1559235"></a>

## SListPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 48 · function

```
SListPanel::FScopedWidgetSlotArguments SListPanel::AddSlot(int32 InsertAtIndex)
```

AST · строки 48–51

```
50 Возвращает FScopedWidgetSlotArguments{ MakeUnique<FSlot>(), Children, InsertAtIndex }
```

<a id="sym-1559236"></a>

## SListPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 53 · function

```
void SListPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 53–143

```
55 Если (Children.Num() > 0)
57   Объявляет — const FTableViewDimensions AllottedDimensions(Orientation, AllottedGeometry.GetLocalSize());
58   Объявляет — FTableViewDimensions DimensionsSoFar(Orientation);
60   Если (ShouldArrangeAsTiles())
63     Объявляет — const EListItemAlignment ListItemAlignment = ItemAlignmentAttribute.Get();
64     Объявляет — const float ItemPadding = GetItemPadding(AllottedGeometry, ListItemAlignment);
65     Объявляет — const float HalfItemPadding = ItemPadding * 0.5f;
67     Объявляет — const FTableViewDimensions LocalItemSize = GetItemSize(AllottedGeometry, ListItemAlignment);
68     Записывает в DimensionsSoFar.ScrollAxis значение -FMath::FloorToInt(FirstLineScrollOffset * LocalItemSize.ScrollAxis) - OverscrollAmount
70     Объявляет — bool bIsNewLine = true;
71     Цикл — for (int32 ItemIndex = 0; ItemIndex < Children.Num(); ++ItemIndex)
73       Если (bIsNewLine)
75         Если (ListItemAlignment == EListItemAlignment::RightAligned || ListItemAlignment == EListItemAlignment::CenterAligned)
77           Объявляет — const float LinePadding = GetLinePadding(AllottedGeometry, ItemIndex);
78           Объявляет — const bool IsVisible = Children[ItemIndex].GetWidget()->GetVisibility().IsVisible();
79           Если (ListItemAlignment == EListItemAlignment::RightAligned)
81             Обновляет DimensionsSoFar.LineAxis операцией += с IsVisible ? LinePadding : 0
83           Иначе
85             Объявляет — const float HalfLinePadding = LinePadding * 0.5f;
86             Обновляет DimensionsSoFar.LineAxis операцией += с IsVisible ? HalfLinePadding : 0
90         Записывает в bIsNewLine значение false
93       Объявляет — FTableViewDimensions ChildOffset = DimensionsSoFar;
94       Обновляет ChildOffset.LineAxis операцией += с HalfItemPadding
95       Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(Children[ItemIndex].GetWidget(), ChildOffset.ToVector2D(), LocalItemSize.ToVector2D()))
97       Обновляет DimensionsSoFar.LineAxis операцией += с LocalItemSize.LineAxis + ItemPadding
98       Если (DimensionsSoFar.LineAxis + LocalItemSize.LineAxis + ItemPadding > AllottedDimensions.LineAxis)
100         Записывает в DimensionsSoFar.LineAxis значение 0
101         Обновляет DimensionsSoFar.ScrollAxis операцией += с LocalItemSize.ScrollAxis
102         Записывает в bIsNewLine значение true
106   Иначе
109     Объявляет — float ScrollAxisOffset = 0.0f;
110     Объявляет — const int32 NumWholeWidgetsOffset = FMath::Min(FMath::Floor(FirstLineScrollOffset), Children.Num());
111     Цикл — for (int32 ItemIndex = 0; ItemIndex < NumWholeWidgetsOffset; ++ItemIndex)
113       Объявляет — const FTableViewDimensions CurrentChildDimensions(Orientation, Children[ItemIndex].GetWidget()->GetDesiredSize());
114       Обновляет ScrollAxisOffset операцией += с CurrentChildDimensions.ScrollAxis
117     Объявляет — const int32 FractionalWidgetIndex = NumWholeWidgetsOffset;
118     Если (Children.IsValidIndex(FractionalWidgetIndex))
120       Объявляет — const FTableViewDimensions OffsetFractionChildDimensions(Orientation, Children[FractionalWidgetIndex].GetWidget()->GetDesiredSize());
121       Обновляет ScrollAxisOffset операцией += с FMath::Frac(FirstLineScrollOffset) * OffsetFractionChildDimensions.ScrollAxis
124     Записывает в DimensionsSoFar.ScrollAxis значение -FMath::FloorToInt(ScrollAxisOffset) - OverscrollAmount
126     Цикл — for (int32 ItemIndex = 0; ItemIndex < Children.Num(); ++ItemIndex)
128       Объявляет — const FTableViewDimensions WidgetDesiredDimensions(Orientation, Children[ItemIndex].GetWidget()->GetDesiredSize());
129       Объявляет — const bool bIsVisible = Children[ItemIndex].GetWidget()->GetVisibility().IsVisible();
131       Объявляет — FTableViewDimensions FinalWidgetDimensions(Orientation);
132       Записывает в FinalWidgetDimensions.ScrollAxis значение bIsVisible ? WidgetDesiredDimensions.ScrollAxis : 0.f
133       Записывает в FinalWidgetDimensions.LineAxis значение AllottedDimensions.LineAxis
135       Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(Children[ItemIndex].GetWidget(), DimensionsSoFar.ToVector2D(), FinalWidgetDimensions.ToVector2D()) )
139       Обновляет DimensionsSoFar.ScrollAxis операцией += с FinalWidgetDimensions.ScrollAxis
```

<a id="sym-1559237"></a>

## SListPanel::Tick

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 145 · function

```
void SListPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 145–179

```
147 Объявляет — int32 OldPreferredNumLines = PreferredNumLines;
149 Если (ShouldArrangeAsTiles())
151   Объявляет — const FTableViewDimensions AllottedDimensions(Orientation, AllottedGeometry.GetLocalSize());
153   Объявляет — const EListItemAlignment ListItemAlignment = ItemAlignmentAttribute.Get();
154   Объявляет — const float ItemPadding = GetItemPadding(AllottedGeometry, ListItemAlignment);
155   Объявляет — FTableViewDimensions ItemDimensions = GetItemSize(AllottedGeometry, ListItemAlignment);
156   Обновляет ItemDimensions.LineAxis операцией += с ItemPadding
158   Объявляет — const int32 NumChildren = NumDesiredItemsAttribute.Get();
160   Если (ItemDimensions.LineAxis > 0.0f && NumChildren > 0)
162     Объявляет — const int32 NumItemsPerLine = FMath::Clamp(FMath::CeilToInt(AllottedDimensions.LineAxis / ItemDimensions.LineAxis) - 1, 1, NumChildren);
163     Записывает в PreferredNumLines значение FMath::CeilToInt(NumChildren / (float)NumItemsPerLine)
165   Иначе
167     Записывает в PreferredNumLines значение 1
170 Иначе
172   Записывает в PreferredNumLines значение NumDesiredItemsAttribute.Get()
175 Если (OldPreferredNumLines != PreferredNumLines)
177   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1559238"></a>

## SListPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 181 · function

```
FVector2D SListPanel::ComputeDesiredSize(float) const
```

AST · строки 181–208

```
183 Объявляет — FTableViewDimensions DesiredListPanelDimensions(Orientation);
185 Если (ShouldArrangeAsTiles())
187   Объявляет — FTableViewDimensions ItemDimensions = GetDesiredItemDimensions();
189   Записывает в DesiredListPanelDimensions.LineAxis значение ItemDimensions.LineAxis
190   Записывает в DesiredListPanelDimensions.ScrollAxis значение ItemDimensions.ScrollAxis
192 Иначе
192   Если (Children.Num() > 0)
195     Цикл — for (int32 ItemIndex = 0; ItemIndex < Children.Num(); ++ItemIndex)
198       Объявляет — FTableViewDimensions ChildDimensions(Orientation, Children[ItemIndex].GetWidget()->GetDesiredSize());
199       Обновляет DesiredListPanelDimensions.ScrollAxis операцией += с ChildDimensions.ScrollAxis
200       Записывает в DesiredListPanelDimensions.LineAxis значение FMath::Max(DesiredListPanelDimensions.LineAxis, ChildDimensions.LineAxis)
203     Обновляет DesiredListPanelDimensions.ScrollAxis операцией /= с Children.Num()
206 Обновляет DesiredListPanelDimensions.ScrollAxis операцией *= с PreferredNumLines
207 Возвращает DesiredListPanelDimensions.ToVector2D()
```

<a id="sym-1559239"></a>

## SListPanel::GetAllChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 210 · function

```
FChildren * SListPanel::GetAllChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 210–213

```
212 Возвращает &Children
```

<a id="sym-1559240"></a>

## SListPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 215 · function

```
FChildren * SListPanel::GetChildren()
```

AST · строки 215–229

```
217 Если (bIsRefreshPending)
222   Возвращает &FNoChildren::NoChildrenInstance
224 Иначе
226   Возвращает &Children
```

<a id="sym-1559241"></a>

## SListPanel::SetFirstLineScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 231 · function

```
void SListPanel::SetFirstLineScrollOffset(float InFirstLineScrollOffset)
```

AST · строки 231–238

```
233 Если (FirstLineScrollOffset != InFirstLineScrollOffset)
235   Записывает в FirstLineScrollOffset значение InFirstLineScrollOffset
236   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1559242"></a>

## SListPanel::SetOverscrollAmount

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 240 · function

```
void SListPanel::SetOverscrollAmount(float InOverscrollAmount)
```

AST · строки 240–247

```
242 Если (OverscrollAmount != InOverscrollAmount)
244   Записывает в OverscrollAmount значение InOverscrollAmount
245   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1559243"></a>

## SListPanel::ClearItems

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 249 · function

```
void SListPanel::ClearItems()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает Children.Empty()
```

<a id="sym-1559244"></a>

## SListPanel::GetDesiredItemDimensions

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 254 · function

```
FTableViewDimensions SListPanel::GetDesiredItemDimensions() const
```

AST · строки 254–257

```
256 Возвращает FTableViewDimensions(Orientation, ItemWidthAttribute.Get(), ItemHeightAttribute.Get())
```

<a id="sym-1559245"></a>

## SListPanel::GetItemPadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 259 · function

```
float SListPanel::GetItemPadding(const FGeometry & AllottedGeometry) const
```

AST · строки 259–262

```
261 Возвращает GetItemPadding(AllottedGeometry, ItemAlignmentAttribute.Get())
```

<a id="sym-1559246"></a>

## SListPanel::GetItemPadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 264 · function

```
float SListPanel::GetItemPadding(const FGeometry & AllottedGeometry,const EListItemAlignment ListItemAlignment) const
```

AST · строки 264–282

```
266 Если (ListItemAlignment == EListItemAlignment::EvenlyDistributed)
268   Объявляет — FTableViewDimensions AllottedDimensions(Orientation, AllottedGeometry.GetLocalSize());
269   Объявляет — FTableViewDimensions DesiredDimensions = GetDesiredItemDimensions();
273   Объявляет — const int32 NumItemsPerLine = DesiredDimensions.LineAxis > 0.f ? FMath::FloorToInt(AllottedDimensions.LineAxis / DesiredDimensions.LineAxis) : 0;
275   Если (NumItemsPerLine > 0 && Children.Num() >= NumItemsPerLine)
277     Возвращает (AllottedDimensions.LineAxis - FloatingPointPrecisionOffset - (NumItemsPerLine * DesiredDimensions.LineAxis)) / NumItemsPerLine
281 Возвращает 0.f
```

<a id="sym-1559247"></a>

## SListPanel::GetItemSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 284 · function

```
FTableViewDimensions SListPanel::GetItemSize(const FGeometry & AllottedGeometry) const
```

AST · строки 284–287

```
286 Возвращает GetItemSize(AllottedGeometry, ItemAlignmentAttribute.Get())
```

<a id="sym-1559248"></a>

## SListPanel::GetItemSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 289 · function

```
FTableViewDimensions SListPanel::GetItemSize(const FGeometry & AllottedGeometry,const EListItemAlignment ListItemAlignment) const
```

AST · строки 289–315

```
291 Объявляет — const FTableViewDimensions AllottedDimensions(Orientation, AllottedGeometry.GetLocalSize());
292 Объявляет — const FTableViewDimensions ItemDimensions = GetDesiredItemDimensions();
296 Объявляет — const int32 NumItemsPerLine = ItemDimensions.LineAxis > 0 ? FMath::FloorToInt(AllottedDimensions.LineAxis / ItemDimensions.LineAxis) : 0;
298 Объявляет — FTableViewDimensions ExtraDimensions(Orientation);
299 Если (NumItemsPerLine > 0)
301   Если (ListItemAlignment == EListItemAlignment::Fill || ListItemAlignment == EListItemAlignment::EvenlyWide || ListItemAlignment == EListItemAlignment::EvenlySize)
305     Записывает в ExtraDimensions.LineAxis значение (AllottedDimensions.LineAxis - FloatingPointPrecisionOffset - NumItemsPerLine * ItemDimensions.LineAxis) / NumItemsPerLine
307     Если (ListItemAlignment == EListItemAlignment::EvenlySize)
309       Записывает в ExtraDimensions.ScrollAxis значение ItemDimensions.ScrollAxis * (ExtraDimensions.LineAxis / (ItemDimensions.LineAxis + ExtraDimensions.LineAxis))
314 Возвращает ItemDimensions + ExtraDimensions
```

<a id="sym-1559249"></a>

## SListPanel::GetLinePadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 317 · function

```
float SListPanel::GetLinePadding(const FGeometry & AllottedGeometry,const int32 LineStartIndex) const
```

AST · строки 317–332

```
319 Объявляет — const int32 NumItemsLeft = Children.Num() - LineStartIndex;
320 Если (NumItemsLeft <= 0)
322   Возвращает 0.0f
325 Объявляет — const FTableViewDimensions AllottedDimensions(Orientation, AllottedGeometry.GetLocalSize());
326 Объявляет — const FTableViewDimensions ItemSize = GetItemSize(AllottedGeometry);
328 Объявляет — const int32 MaxNumItemsOnLine = ItemSize.LineAxis > 0 ? FMath::FloorToInt(AllottedDimensions.LineAxis / ItemSize.LineAxis) : 0;
329 Объявляет — const int32 NumItemsOnLine = FMath::Min(NumItemsLeft, MaxNumItemsOnLine);
331 Возвращает AllottedDimensions.LineAxis - FloatingPointPrecisionOffset - (NumItemsOnLine * ItemSize.LineAxis)
```

<a id="sym-1559250"></a>

## SListPanel::SetRefreshPending

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 334 · function

```
void SListPanel::SetRefreshPending(bool IsPendingRefresh)
```

Выполняет присваивание bIsRefreshPending из IsPendingRefresh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в bIsRefreshPending значение IsPendingRefresh
```

<a id="sym-1559251"></a>

## SListPanel::IsRefreshPending

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 339 · function

```
bool SListPanel::IsRefreshPending() const
```

AST · строки 339–342

```
341 Возвращает bIsRefreshPending
```

<a id="sym-1559252"></a>

## SListPanel::ShouldArrangeAsTiles

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 344 · function

```
bool SListPanel::ShouldArrangeAsTiles() const
```

AST · строки 344–348

```
346 Объявляет — FTableViewDimensions DesiredItemDimensions = GetDesiredItemDimensions();
347 Возвращает DesiredItemDimensions.LineAxis > 0 && DesiredItemDimensions.ScrollAxis > 0
```

<a id="sym-1559253"></a>

## SListPanel::SetItemHeight

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 350 · function

```
void SListPanel::SetItemHeight(TAttribute<float> Height)
```

AST · строки 350–353

```
352 Вызывает ItemHeightAttribute.Assign(*this, MoveTemp(Height))
```

<a id="sym-1559254"></a>

## SListPanel::SetItemWidth

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.cpp, строка 355 · function

```
void SListPanel::SetItemWidth(TAttribute<float> Width)
```

AST · строки 355–358

```
357 Вызывает ItemWidthAttribute.Assign(*this, MoveTemp(Width))
```

<a id="sym-1559255"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 19 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1559256"></a>

## SListPanel::FSlot::FSlot

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 36 · function

```
SListPanel::FSlot::FSlot()
```

AST · строки 36–38

```
37 Инициализирует — : TWidgetSlotWithAttributeSupport<FSlot>()
38 Пустое тело функции.
```

<a id="sym-1559257"></a>

## SListPanel::Slot

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 42 · prototype

```
FSlot::FSlotArguments SListPanel::Slot()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559234)

Комментарий исходника

```
Make a new ListPanel::Slot
```

<a id="sym-1559258"></a>

## SListPanel::AddSlot

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 46 · prototype

```
FScopedWidgetSlotArguments SListPanel::AddSlot(int32 InsertAtIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559235)

Комментарий исходника

```
Add a slot to the ListPanel
```

<a id="sym-1559259"></a>

## SListPanel::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 48 · function

```
SListPanel::SLATE_BEGIN_ARGS(SListPanel)
```

AST · строки 48–57

```
49 Инициализирует — : _ItemWidth(0) , _ItemHeight(16) , _NumDesiredItems(0) , _ItemAlignment(EListItemAlignment::EvenlyDistributed) , _ListOrientation(Orient_Vertical)
55 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
56 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1559260"></a>

## SListPanel::SLATE_SLOT_ARGUMENT

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 59 · prototype

```
SListPanel::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-1559261"></a>

## SListPanel::~SListPanel

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 70 · prototype

```
SListPanel::~SListPanel()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559232)

<a id="sym-1559262"></a>

## SListPanel::Construct

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 77 · prototype

```
void SListPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559233)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1559263"></a>

## SListPanel::OnArrangeChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 82 · prototype

```
void SListPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559236)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1559264"></a>

## SListPanel::ComputeDesiredSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 83 · prototype

```
FVector2D SListPanel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559238)

<a id="sym-1559265"></a>

## SListPanel::GetAllChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 84 · prototype

```
FChildren * SListPanel::GetAllChildren()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559239)

<a id="sym-1559266"></a>

## SListPanel::GetChildren

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 85 · prototype

```
FChildren * SListPanel::GetChildren()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559240)

<a id="sym-1559267"></a>

## SListPanel::Tick

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 86 · prototype

```
void SListPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559237)

<a id="sym-1559268"></a>

## SListPanel::SetFirstLineScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 90 · prototype

```
void SListPanel::SetFirstLineScrollOffset(float InFirstLineScrollOffset)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559241)

Комментарий исходника

```
Fraction of the first line that we should offset by to account for the current scroll amount.
```

<a id="sym-1559269"></a>

## SListPanel::SetOverscrollAmount

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 93 · prototype

```
void SListPanel::SetOverscrollAmount(float InOverscrollAmount)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559242)

Комментарий исходника

```
Set how much we should appear to have scrolled past the beginning/end of the list.
```

<a id="sym-1559270"></a>

## SListPanel::ClearItems

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 96 · prototype

```
void SListPanel::ClearItems()
```

[Разбор связанной реализации](symbols-1560.md#sym-1559243)

Комментарий исходника

```
Remove all the children from this panel
```

<a id="sym-1559271"></a>

## SListPanel::GetDesiredItemDimensions

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 99 · prototype

```
FTableViewDimensions SListPanel::GetDesiredItemDimensions() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559244)

Комментарий исходника

```
@return the uniform desired item dimensions used when arranging children.
```

<a id="sym-1559272"></a>

## SListPanel::GetItemSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 102 · prototype

```
FTableViewDimensions SListPanel::GetItemSize(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559247)

Комментарий исходника

```
@return the uniform item width used when arranging children.
```

<a id="sym-1559273"></a>

## SListPanel::GetItemSize

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 105 · prototype

```
FTableViewDimensions SListPanel::GetItemSize(const FGeometry & AllottedGeometry,const EListItemAlignment ListItemAlignment) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559248)

Комментарий исходника

```
@return the uniform item width used when arranging children.
```

<a id="sym-1559274"></a>

## SListPanel::GetItemPadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 108 · prototype

```
float SListPanel::GetItemPadding(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559245)

Комментарий исходника

```
@return the horizontal padding applied to each tile item
```

<a id="sym-1559275"></a>

## SListPanel::GetItemPadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 111 · prototype

```
float SListPanel::GetItemPadding(const FGeometry & AllottedGeometry,const EListItemAlignment ListItemAlignment) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559246)

Комментарий исходника

```
@return the horizontal padding applied to each tile item
```

<a id="sym-1559276"></a>

## SListPanel::GetLinePadding

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 114 · prototype

```
float SListPanel::GetLinePadding(const FGeometry & AllottedGeometry,const int32 LineStartIndex) const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559249)

Комментарий исходника

```
@return the horizontal padding applied to all the items on a line
```

<a id="sym-1559277"></a>

## SListPanel::SetRefreshPending

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 117 · prototype

```
void SListPanel::SetRefreshPending(bool IsPendingRefresh)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559250)

Комментарий исходника

```
Tells the list panel whether items in the list are pending a refresh
```

<a id="sym-1559278"></a>

## SListPanel::IsRefreshPending

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 120 · prototype

```
bool SListPanel::IsRefreshPending() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559251)

Комментарий исходника

```
Returns true if this list panel is pending a refresh, false otherwise
```

<a id="sym-1559279"></a>

## SListPanel::SetItemHeight

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 123 · prototype

```
void SListPanel::SetItemHeight(TAttribute<float> Height)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559253)

Комментарий исходника

```
See ItemHeight attribute
```

<a id="sym-1559280"></a>

## SListPanel::SetItemWidth

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 126 · prototype

```
void SListPanel::SetItemWidth(TAttribute<float> Width)
```

[Разбор связанной реализации](symbols-1560.md#sym-1559254)

Комментарий исходника

```
See ItemWidth attribute
```

<a id="sym-1559281"></a>

## SListPanel::ShouldArrangeAsTiles

Source/Runtime/Slate/Private/Widgets/Views/SListPanel.h, строка 131 · prototype

```
bool SListPanel::ShouldArrangeAsTiles() const
```

[Разбор связанной реализации](symbols-1560.md#sym-1559252)

Комментарий исходника

```
@return true if this panel should arrange items as tiles placed alongside one another in each line
```

<a id="sym-1559282"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 44 · function

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation)
```

AST · строки 44–47

```
45 Инициализирует — : Orientation(InOrientation)
46 Пустое тело функции.
```

<a id="sym-1559283"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 50 · function

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation,float X,float Y)
```

AST · строки 50–53

```
51 Инициализирует — : FTableViewDimensions(InOrientation, FVector2f(X, Y))
52 Пустое тело функции.
```

<a id="sym-1559284"></a>

## FTableViewDimensions::FTableViewDimensions

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 55 · function

```
FTableViewDimensions::FTableViewDimensions(EOrientation InOrientation,const UE::Slate::FDeprecateVector2DParameter & Size)
```

AST · строки 55–68

```
56 Инициализирует — : FTableViewDimensions(InOrientation)
58 Если (InOrientation == Orient_Vertical)
60   Записывает в LineAxis значение Size.X
61   Записывает в ScrollAxis значение Size.Y
63 Иначе
65   Записывает в ScrollAxis значение Size.X
66   Записывает в LineAxis значение Size.Y
```

<a id="sym-1559285"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 70 · function

```
SLATE_IMPLEMENT_WIDGET(STableViewBase)
```

Границы Ctags · строки 70–82

```
73 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, SelectionModeAttribute, EInvalidateWidgetReason::None) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { STableViewBase* TableView = static_cast<STableViewBase*>(&Widget); const ESelectionMode::Type OldSelectionMode = TableView->PreviousSelectionMode; TableView->PreviousSelectionMode = TableView->GetSelectionMode(); TableView->OnSelectionModeChanged(OldSelectionMode, TableView->GetSelectionMode()); }))
81 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, BackgroundBrushAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1559286"></a>

## SLATE_IMPLEMENT_WIDGET::__anone4594e6f0102

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 75 · function

```
SLATE_IMPLEMENT_WIDGET::__anone4594e6f0102(SWidget& Widget)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — []
76 Объявляет — STableViewBase* TableView = static_cast<STableViewBase*>(&Widget);
77 Объявляет — const ESelectionMode::Type OldSelectionMode = TableView->PreviousSelectionMode;
78 Записывает в TableView->PreviousSelectionMode значение TableView->GetSelectionMode()
79 Вызывает TableView->OnSelectionModeChanged(OldSelectionMode, TableView->GetSelectionMode())
```

<a id="sym-1559287"></a>

## STableViewBase::ConstructVerticalShadowBox

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 84 · function

```
TSharedRef<SWidget> STableViewBase::ConstructVerticalShadowBox(TSharedRef<SWidget> Content)
```

AST · строки 84–112

```
86 Возвращает SNew(SOverlay) + SOverlay::Slot() .Padding(0.0) [ Content ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // Shadow: Hint to scroll up SAssignNew(TopLeftShadowImage, SImage) .Visibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .ColorAndOpacity(this, &STableViewBase::GetStartShadowOpacity) .Image(ShadowBoxStyle ? &ShadowBoxStyle->TopShadowBrush : nullptr) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ // Shadow: a hint to scroll down SAssignNew(BottomRightShadowImage, SImage) .Visibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .ColorAndOpacity(this, &STableViewBase::GetEndShadowOpacity) .Image(ShadowBoxStyle ? &ShadowBoxStyle->BottomShadowBrush : nullptr) ]
```

<a id="sym-1559288"></a>

## STableViewBase::ConstructHorizontalShadowBox

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 114 · function

```
TSharedRef<SWidget> STableViewBase::ConstructHorizontalShadowBox(TSharedRef<SWidget> Content)
```

AST · строки 114–142

```
116 Возвращает SNew(SOverlay) + SOverlay::Slot() .Padding(0.0) [ Content ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ // Shadow: Hint to left SAssignNew(TopLeftShadowImage, SImage) .Visibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .ColorAndOpacity(this, &STableViewBase::GetStartShadowOpacity) .Image(ShadowBoxStyle ? &ShadowBoxStyle->LeftShadowBrush : nullptr) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ // Shadow: a hint to scroll right SAssignNew(BottomRightShadowImage, SImage) .Visibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .ColorAndOpacity(this, &STableViewBase::GetEndShadowOpacity) .Image(ShadowBoxStyle ? &ShadowBoxStyle->RightShadowBrush : nullptr) ]
```

<a id="sym-1559289"></a>

## STableViewBase::ConstructChildren

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 144 · function

```
void STableViewBase::ConstructChildren(const TAttribute<float> & InItemWidth,const TAttribute<float> & InItemHeight,const TAttribute<EListItemAlignment> & InItemAlignment,const TSharedPtr<SHeaderRow> & InHeaderRow,const TSharedPtr<SScrollBar> & InScrollBar,EOrientation InScrollOrientation,const FOnTableViewScrolled & InOnTableViewScrolled,const FScrollBarStyle * InScrollBarStyle,const bool bInPreventThrottling)
```

AST · строки 144–293

```
146 Записывает в bItemsNeedRefresh значение true
148 Записывает в HeaderRow значение InHeaderRow
150 Записывает в OnTableViewScrolled значение InOnTableViewScrolled
152 Записывает в Orientation значение InHeaderRow ? Orient_Vertical : InScrollOrientation
153 Вызывает UE_CLOGF(InScrollOrientation != Orientation, LogSlate, Error, "STableViewBase does not support horizontal scrolling when displaying a header row")
155 Записывает в ItemsPanel значение SNew(SListPanel) .Clipping(GetClipping()) .ItemWidth(InItemWidth) .ItemHeight(InItemHeight) .NumDesiredItems(this, &STableViewBase::GetNumItemsBeingObserved) .ItemAlignment(InItemAlignment) .ListOrientation(Orientation)
163 Записывает в PinnedItemsPanel значение SNew(SListPanel) .Clipping(GetClipping()) .ItemWidth(InItemWidth) .ItemHeight(InItemHeight) .NumDesiredItems(this, &STableViewBase::GetNumPinnedItems) .ItemAlignment(InItemAlignment) .ListOrientation(Orientation) .Visibility(EVisibility::Collapsed)
172 Объявляет — TSharedPtr<SWidget> ListAndScrollbar;
173 Если (InScrollBar)
176   Записывает в ScrollBar значение InScrollBar
177   Вызывает ScrollBar->SetOnUserScrolled(FOnUserScrolled::CreateSP(this, &STableViewBase::ScrollBar_OnUserScrolled))
179   Записывает в ListAndScrollbar значение ItemsPanel
181 Иначе
183   Записывает в ScrollBar значение SNew(SScrollBar) .OnUserScrolled(this, &STableViewBase::ScrollBar_OnUserScrolled) .Orientation(Orientation) .Style(InScrollBarStyle ? InScrollBarStyle : &FAppStyle::Get().GetWidgetStyle<FScrollBarStyle>("ScrollBar")) .PreventThrottling(bInPreventThrottling)
189   Объявляет — const FOptionalSize ScrollBarSize(InScrollBarStyle ? InScrollBarStyle->Thickness + (SScrollBar::DefaultUniformPadding * 2.0f) : 16.f);
192   Объявляет — TSharedRef<SWidget> PanelContainer = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ PinnedItemsPanel.ToSharedRef() ] +SVerticalBox::Slot() .FillHeight(1) [ ItemsPanel.ToSharedRef() ];
205   Если (bShouldUseShadowBoxStyle)
207     Если (Orientation == Orient_Vertical)
209       Записывает в PanelContainer значение ConstructVerticalShadowBox(PanelContainer)
211     Иначе
211       Если (Orientation == Orient_Horizontal)
213         Записывает в PanelContainer значение ConstructHorizontalShadowBox(PanelContainer)
217   Если (Orientation == Orient_Vertical)
219     Записывает в VerticalScrollBarSlot значение nullptr
220     Записывает в ListAndScrollbar значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ PanelContainer ] +SHorizontalBox::Slot() .AutoWidth() .Padding(ScrollBarSlotPadding) .Expose(VerticalScrollBarSlot) [ SNew(SBox) .WidthOverride(ScrollBarSize) [ ScrollBar.ToSharedRef() ] ]
238   Иначе
240     Записывает в HorizontalScrollBarSlot значение nullptr
241     Записывает в ListAndScrollbar значение SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ PanelContainer ] +SVerticalBox::Slot() .AutoHeight() .Padding(ScrollBarSlotPadding) .Expose(HorizontalScrollBarSlot) [ SNew(SBox) .HeightOverride(ScrollBarSize) [ ScrollBar.ToSharedRef() ] ]
261 Если (InHeaderRow)
265   Если (!InScrollBar)
267     Вызывает InHeaderRow->SetAssociatedVerticalScrollBar(ScrollBar.ToSharedRef(), 16.f)
270   Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ InHeaderRow.ToSharedRef() ] +SVerticalBox::Slot() .FillHeight(1) [ ListAndScrollbar.ToSharedRef() ] ]
285 Иначе
287   Операция — this->ChildSlot [ ListAndScrollbar.ToSharedRef() ]
```

<a id="sym-1559290"></a>

## STableViewBase::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 295 · function

```
bool STableViewBase::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 295–299

```
298 Возвращает true
```

<a id="sym-1559291"></a>

## STableViewBase::OnFocusLost

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 301 · function

```
void STableViewBase::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Выполняет присваивание bShowSoftwareCursor из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bShowSoftwareCursor значение false
```

<a id="sym-1559292"></a>

## STableViewBase::OnMouseCaptureLost

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 306 · function

```
void STableViewBase::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 306–311

```
308 Вызывает SCompoundWidget::OnMouseCaptureLost(CaptureLostEvent)
310 Записывает в bShowSoftwareCursor значение false
```

<a id="sym-1559293"></a>

## STableViewBase::UpdateInertialScroll

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 313 · function

```
EActiveTimerReturnType STableViewBase::UpdateInertialScroll(double InCurrentTime,float InDeltaTime)
```

AST · строки 313–368

```
315 Объявляет — bool bKeepTicking = false;
316 Если (ItemsPanel.IsValid())
318   Если (IsRightClickScrolling())
320     Записывает в bKeepTicking значение true
324     Если (CanUseInertialScroll(TickScrollDelta))
326       Вызывает InertialScrollManager.AddScrollSample(TickScrollDelta, InCurrentTime)
327       Записывает в bIsInertialScroll значение true
330   Иначе
332     Объявляет — const float CurrentSmoothDeltaTime = GetSmoothDeltaTime(InDeltaTime);
333     Вызывает InertialScrollManager.UpdateScrollVelocity(CurrentSmoothDeltaTime)
334     Объявляет — const float ScrollVelocity = InertialScrollManager.GetScrollVelocity();
336     Если (ScrollVelocity != 0.f)
338       Если (CanUseInertialScroll(ScrollVelocity))
340         Записывает в bKeepTicking значение true
341         Вызывает ScrollBy(GetTickSpaceGeometry(), ScrollVelocity * CurrentSmoothDeltaTime, AllowOverscroll)
343       Иначе
345         Вызывает EndInertialScrolling()
349     Если (AllowOverscroll == EAllowOverscroll::Yes)
353       Если (Overscroll.GetOverscroll(GetTickSpaceGeometry()) != 0.0f)
355         Записывает в bKeepTicking значение true
356         Вызывает RequestLayoutRefresh()
359       Вызывает Overscroll.UpdateOverscroll(InDeltaTime)
363   Записывает в TickScrollDelta значение 0.f
366 Записывает в bIsScrollingActiveTimerRegistered значение bKeepTicking
367 Возвращает bKeepTicking ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1559294"></a>

## STableViewBase::Tick

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 370 · function

```
void STableViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 370–499

```
372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STableViewBase::Tick)
374 Если (ItemsPanel.IsValid())
376   Объявляет — FGeometry PanelGeometry = FindChildGeometry( AllottedGeometry, ItemsPanel.ToSharedRef() );
378   Объявляет — bool bPanelGeometryChanged = PanelGeometryLastTick.GetLocalSize() != PanelGeometry.GetLocalSize();
380   Если ( bItemsNeedRefresh || bPanelGeometryChanged)
382     Вызывает UpdateSmoothDeltaTime(InDeltaTime)
384     Записывает в PanelGeometryLastTick значение PanelGeometry
386     Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
387     Объявляет — const EScrollIntoViewResult ScrollIntoViewResult = ScrollIntoView(PanelGeometry);
389     Объявляет — double TargetScrollOffset = GetTargetScrollOffset();
391     Если (InertialScrollManager.GetShouldStopScrollNow())
393       Записывает в TargetScrollOffset значение DesiredScrollOffset = CurrentScrollOffset
394       Вызывает InertialScrollManager.ResetShouldStopScrollNow()
397     Объявляет — bool bEndScroll = true;
398     Если ((bStartedTouchInteraction && bEnableTouchAnimatedScrolling) || (!bStartedTouchInteraction && bEnableAnimatedScrolling))
400       Записывает в CurrentScrollOffset значение FMath::FInterpTo(CurrentScrollOffset, TargetScrollOffset, (double)GetSmoothDeltaTime(InDeltaTime), ScrollingAnimationInterpolationSpeed)
402       Объявляет — const bool bWaitForZeroVelocityAutoScroll = ShouldScrollToFixedLineOffsetAtZeroVelocity() && InertialScrollManager.GetScrollVelocity() != 0.f;
403       Записывает в bEndScroll значение !bWaitForZeroVelocityAutoScroll && FMath::IsNearlyEqual(CurrentScrollOffset, TargetScrollOffset, 0.01)
406     Если (bEndScroll)
408       Записывает в CurrentScrollOffset значение TargetScrollOffset
411     Объявляет — const FReGenerateResults ReGenerateResults = ReGenerateItems( PanelGeometry );
412     Записывает в LastGenerateResults значение ReGenerateResults
414     Объявляет — const int32 NumItemsBeingObserved = GetNumItemsBeingObserved();
415     Объявляет — const int32 NumItemLines = NumItemsBeingObserved / NumItemsPerLine;
417     Объявляет — const double InitialDesiredOffset = DesiredScrollOffset;
418     Объявляет — const bool bEnoughRoomForAllItems = ReGenerateResults.ExactNumLinesOnScreen >= NumItemLines;
419     Если (bEnoughRoomForAllItems)
422       Вызывает SetScrollOffset(0.0)
423       Записывает в CurrentScrollOffset значение TargetScrollOffset = DesiredScrollOffset
425     Иначе
425       Если (ReGenerateResults.bGeneratedPastLastItem)
427         Вызывает SetScrollOffset(FMath::Max(0.0, ReGenerateResults.NewScrollOffset))
428         Записывает в CurrentScrollOffset значение TargetScrollOffset = DesiredScrollOffset
431     Вызывает ItemsPanel->SetFirstLineScrollOffset(GetFirstLineScrollOffset())
433     Если (AllowOverscroll == EAllowOverscroll::Yes)
435       Объявляет — const float OverscrollAmount = Overscroll.GetOverscroll(GetTickSpaceGeometry());
436       Вызывает ItemsPanel->SetOverscrollAmount( OverscrollAmount )
439     Вызывает UpdateSelectionSet()
442     Если (NumItemsBeingObserved > 0)
444       Если (ReGenerateResults.ExactNumLinesOnScreen < 1.0f)
447         Объявляет — const double VisibleSizeFraction = (Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X) / ReGenerateResults.LengthOfGeneratedItems / NumItemLines;
448         Объявляет — const double ThumbSizeFraction = FMath::Min(VisibleSizeFraction, 1.0);
449         Объявляет — const double OffsetFraction = CurrentScrollOffset / NumItemsBeingObserved;
450         Вызывает ScrollBar->SetState( OffsetFraction, ThumbSizeFraction )
452       Иначе
456         Объявляет — const double ThumbSizeFraction = ReGenerateResults.ExactNumLinesOnScreen / NumItemLines;
457         Объявляет — const double OffsetFraction = CurrentScrollOffset / NumItemsBeingObserved;
458         Вызывает ScrollBar->SetState( OffsetFraction, ThumbSizeFraction )
461     Иначе
463       Объявляет — const double ThumbSizeFraction = 1;
464       Объявляет — const double OffsetFraction = 0;
465       Вызывает ScrollBar->SetState( OffsetFraction, ThumbSizeFraction )
468     Записывает в bWasAtEndOfList значение (ScrollBar->DistanceFromBottom() < SMALL_NUMBER)
470     Записывает в bItemsNeedRefresh значение false
471     Вызывает ItemsPanel->SetRefreshPending(false)
473     Вызывает Invalidate(EInvalidateWidget::ChildOrder)
475     Если (ScrollIntoViewResult == EScrollIntoViewResult::Success)
478       Вызывает NotifyItemScrolledIntoView()
480     Если (ScrollIntoViewResult == EScrollIntoViewResult::Deferred || CurrentScrollOffset != TargetScrollOffset)
483       Вызывает RequestLayoutRefresh()
485     Иначе
485       Если (CurrentScrollOffset == TargetScrollOffset && !IsUserScrolling() && (AllowOverscroll == EAllowOverscroll::No || Overscroll.GetOverscroll(GetTickSpaceGeometry()) == 0.0f))
491         Записывает в DesiredScrollOffset значение TargetScrollOffset
493         Вызывает NotifyFinishedScrolling()
496     Вызывает OnItemsRebuilt.ExecuteIfBound()
```

<a id="sym-1559295"></a>

## STableViewBase::ScrollBar_OnUserScrolled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 502 · function

```
void STableViewBase::ScrollBar_OnUserScrolled(float InScrollOffsetFraction)
```

AST · строки 502–506

```
504 Объявляет — const double ClampedScrollOffsetInItems = FMath::Clamp<double>( InScrollOffsetFraction, 0.0, 1.0 )* GetNumItemsBeingObserved();
505 Вызывает ScrollTo( ClampedScrollOffsetInItems )
```

<a id="sym-1559296"></a>

## STableViewBase::OnPreviewMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 509 · function

```
FReply STableViewBase::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 509–528

```
511 Если (bEnableTouchScrolling && MouseEvent.IsTouchEvent())
514   Вызывает EndInertialScrolling(true)
516   Записывает в AmountScrolledWhileRightMouseDown значение 0
518   Записывает в PressedScreenSpacePosition значение MouseEvent.GetScreenSpacePosition()
521   Записывает в bStartedTouchInteraction значение true
522   Возвращает FReply::Unhandled()
524 Иначе
526   Возвращает FReply::Unhandled()
```

<a id="sym-1559297"></a>

## STableViewBase::OnMouseButtonDown

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 531 · function

```
FReply STableViewBase::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 531–561

```
534 Вызывает EndInertialScrolling(true)
536 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
538   Вызывает OnRightMouseButtonDown(MouseEvent)
541 Если (bEnableRightClickScrolling)
543   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && ScrollBar->IsNeeded())
545     Записывает в AmountScrolledWhileRightMouseDown значение 0
552     Возвращает FReply::Handled()
554   Иначе
554     Если (this->HasMouseCapture())
557       Возвращает FReply::Handled()
560 Возвращает FReply::Unhandled()
```

<a id="sym-1559298"></a>

## STableViewBase::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 563 · function

```
FReply STableViewBase::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 563–575

```
565 Если (bEnableRightClickScrolling)
567   Если ( this->HasMouseCapture() )
570     Возвращает FReply::Handled()
573 Возвращает FReply::Unhandled()
```

<a id="sym-1559299"></a>

## STableViewBase::OnMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 578 · function

```
FReply STableViewBase::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 578–605

```
580 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
583   Вызывает OnRightMouseButtonUp( MouseEvent )
585   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
586   Записывает в bShowSoftwareCursor значение false
589   Если ( HasMouseCapture() )
591     Объявляет — FSlateRect ListScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
592     Объявляет — FVector2f CursorPosition = MyGeometry.LocalToAbsolute( SoftwareCursorPosition );
594     Объявляет — FIntPoint BestPositionInList( FMath::RoundToInt( FMath::Clamp( CursorPosition.X, ListScreenSpaceRect.Left, ListScreenSpaceRect.Right ) ), FMath::RoundToInt( FMath::Clamp( CursorPosition.Y, ListScreenSpaceRect.Top, ListScreenSpaceRect.Bottom ) ) );
599     Вызывает Reply.SetMousePos(BestPositionInList)
602   Возвращает Reply
604 Возвращает FReply::Unhandled()
```

<a id="sym-1559300"></a>

## STableViewBase::OnMouseMove

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 608 · function

```
FReply STableViewBase::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 608–659

```
610 Если ( bEnableRightClickScrolling && MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton ) && !MouseEvent.IsTouchEvent() && bIsPointerScrollingEnabled )
613   Объявляет — FTableViewDimensions CursorDeltaDimensions(Orientation, MouseEvent.GetCursorDelta());
614   Записывает в CursorDeltaDimensions.LineAxis значение 0.f
616   Объявляет — const float ScrollByAmount = CursorDeltaDimensions.ScrollAxis / MyGeometry.Scale;
620   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs( ScrollByAmount )
624   Если ( IsRightClickScrolling() )
627     Если (!bIsScrollingActiveTimerRegistered)
629       Записывает в bIsScrollingActiveTimerRegistered значение true
630       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STableViewBase::UpdateInertialScroll))
633     Обновляет TickScrollDelta операцией -= с ScrollByAmount
635     Объявляет — const float AmountScrolled = this->ScrollBy( MyGeometry, -ScrollByAmount, AllowOverscroll );
637     Объявляет — FReply Reply = FReply::Handled();
641     Если (this->HasMouseCapture() == false)
643       Вызывает Reply.CaptureMouse( AsShared() ).UseHighPrecisionMouseMovement( AsShared() )
644       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() )
645       Записывает в bShowSoftwareCursor значение true
649     Если ( AmountScrolled != 0 )
651       Обновляет SoftwareCursorPosition операцией += с CursorDeltaDimensions.ToVector2D()
654     Возвращает Reply
658 Возвращает FReply::Unhandled()
```

<a id="sym-1559301"></a>

## STableViewBase::OnMouseEnter

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 662 · function

```
void STableViewBase::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 662–676

```
664 Если (bEnableTouchScrolling && MouseEvent.IsTouchEvent())
666   Если ( !bStartedTouchInteraction )
670     Если ( MyGeometry.IsUnderLocation(MouseEvent.GetLastScreenSpacePosition()) )
672       Записывает в bStartedTouchInteraction значение true
```

<a id="sym-1559302"></a>

## STableViewBase::OnMouseLeave

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 679 · function

```
void STableViewBase::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 679–689

```
681 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
683 Записывает в bStartedTouchInteraction значение false
684 Если (this->HasMouseCapture() == false)
687   Записывает в AmountScrolledWhileRightMouseDown значение 0
```

<a id="sym-1559303"></a>

## STableViewBase::OnMouseWheel

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 692 · function

```
FReply STableViewBase::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 692–724

```
694 Если (WheelScrollMultiplier == 0.0f)
696   Возвращает FReply::Unhandled()
699 Если ( bIsPointerScrollingEnabled && !MouseEvent.IsControlDown() )
702   Вызывает EndInertialScrolling()
704   Объявляет — float AmountScrolledInItems = 0.f;
705   Если (FixedLineScrollOffset.IsSet())
708     Объявляет — const double AdditionalOffset = (MouseEvent.GetWheelDelta() >= 0.f ? -1.f : 1.f) * GetNumItemsPerLine();
709     Объявляет — const double NewScrollOffset = FMath::Max(0., DesiredScrollOffset + AdditionalOffset);
710     Записывает в AmountScrolledInItems значение this->ScrollTo(NewScrollOffset)
712   Иначе
715     Записывает в AmountScrolledInItems значение this->ScrollBy(MyGeometry, -MouseEvent.GetWheelDelta() * WheelScrollMultiplier, EAllowOverscroll::No)
718   Если (ConsumeMouseWheel == EConsumeMouseWheel::Always || (FMath::Abs(AmountScrolledInItems) > 0.0f && ConsumeMouseWheel != EConsumeMouseWheel::Never))
720     Возвращает FReply::Handled()
723 Возвращает FReply::Unhandled()
```

<a id="sym-1559304"></a>

## STableViewBase::OnKeyDown

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 727 · function

```
FReply STableViewBase::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 727–735

```
729 Если ( InKeyEvent.IsControlDown() && InKeyEvent.GetKey() == EKeys::End )
731   Вызывает ScrollToBottom()
732   Возвращает FReply::Handled()
734 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1559305"></a>

## STableViewBase::OnCursorQuery

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 737 · function

```
FCursorReply STableViewBase::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 737–748

```
739 Если ( IsRightClickScrolling() && CursorEvent.IsMouseButtonDown(EKeys::RightMouseButton) )
742   Возвращает FCursorReply::Cursor( EMouseCursor::None )
744 Иначе
746   Возвращает FCursorReply::Unhandled()
```

<a id="sym-1559306"></a>

## STableViewBase::OnTouchStarted

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 750 · function

```
FReply STableViewBase::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 750–758

```
755 Вызывает NotifyTouchStart()
757 Возвращает FReply::Unhandled()
```

<a id="sym-1559307"></a>

## STableViewBase::OnTouchMoved

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 760 · function

```
FReply STableViewBase::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 760–803

```
762 Если (bIsPointerScrollingEnabled && bEnableTouchScrolling && bStartedTouchInteraction)
765   Объявляет — FTableViewDimensions CursorDeltaDimensions(Orientation, InTouchEvent.GetCursorDelta());
766   Записывает в CursorDeltaDimensions.LineAxis значение 0.f
768   Объявляет — const float ScrollByAmount = CursorDeltaDimensions.ScrollAxis / MyGeometry.Scale;
770   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs( ScrollByAmount )
772   Обновляет TickScrollDelta операцией -= с ScrollByAmount
774   Если (FSlateApplication::Get().HasTraveledFarEnoughToTriggerDrag(InTouchEvent, PressedScreenSpacePosition, Orientation))
777     Если ( !bIsScrollingActiveTimerRegistered )
779       Записывает в bIsScrollingActiveTimerRegistered значение true
780       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STableViewBase::UpdateInertialScroll))
783     Объявляет — const float AmountScrolled = this->ScrollBy( MyGeometry, -ScrollByAmount, AllowOverscroll );
784     Если (AmountScrolled != 0)
786       Вызывает ScrollBar->BeginScrolling()
788       Вызывает NotifyTouchMove()
793       Возвращает HasMouseCapture() ? FReply::Handled() : FReply::Handled().CaptureMouse(AsShared())
797   Возвращает FReply::Unhandled()
799 Иначе
801   Возвращает FReply::Unhandled()
```

<a id="sym-1559308"></a>

## STableViewBase::OnTouchEnded

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 805 · function

```
FReply STableViewBase::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 805–822

```
807 Записывает в AmountScrolledWhileRightMouseDown значение 0
808 Записывает в bStartedTouchInteraction значение false
810 Вызывает ScrollBar->EndScrolling()
812 Вызывает NotifyTouchEnd()
814 Если (HasMouseCapture())
816   Возвращает FReply::Handled().ReleaseMouseCapture()
818 Иначе
820   Возвращает FReply::Unhandled()
```

<a id="sym-1559309"></a>

## STableViewBase::GetNumGeneratedChildren

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 825 · function

```
int32 STableViewBase::GetNumGeneratedChildren() const
```

AST · строки 825–830

```
827 Возвращает (ItemsPanel.IsValid()) ? ItemsPanel->GetChildren()->Num() : 0
```

<a id="sym-1559310"></a>

## STableViewBase::GetGeneratedChildAt

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 832 · function

```
TSharedPtr<SWidget> STableViewBase::GetGeneratedChildAt(const int32 Index) const
```

AST · строки 832–835

```
834 Возвращает GetNumGeneratedChildren() > Index ? ItemsPanel->GetChildren()->GetChildAt(Index).ToSharedPtr() : nullptr
```

<a id="sym-1559311"></a>

## STableViewBase::GetHeaderRow

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 837 · function

```
TSharedPtr<SHeaderRow> STableViewBase::GetHeaderRow() const
```

AST · строки 837–840

```
839 Возвращает HeaderRow
```

<a id="sym-1559312"></a>

## STableViewBase::IsRightClickScrolling

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 842 · function

```
bool STableViewBase::IsRightClickScrolling() const
```

AST · строки 842–846

```
844 Возвращает AmountScrolledWhileRightMouseDown >= FSlateApplication::Get().GetDragTriggerDistance() && (this->ScrollBar->IsNeeded() || AllowOverscroll == EAllowOverscroll::Yes)
```

<a id="sym-1559313"></a>

## STableViewBase::IsUserScrolling

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 848 · function

```
bool STableViewBase::IsUserScrolling() const
```

AST · строки 848–852

```
850 Объявляет — bool bUserScroll = this->ScrollBar->IsNeeded() && this->ScrollBar->IsScrolling();
851 Возвращает bUserScroll || IsRightClickScrolling()
```

<a id="sym-1559314"></a>

## STableViewBase::RequestListRefresh

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 854 · function

```
void STableViewBase::RequestListRefresh()
```

Передаёт управление RequestLayoutRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 854–857

```
856 Вызывает RequestLayoutRefresh()
```

<a id="sym-1559315"></a>

## STableViewBase::IsPendingRefresh

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 859 · function

```
bool STableViewBase::IsPendingRefresh() const
```

AST · строки 859–862

```
861 Возвращает bItemsNeedRefresh || ItemsPanel->IsRefreshPending()
```

<a id="sym-1559316"></a>

## STableViewBase::OnPaint

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 864 · function

```
int32 STableViewBase::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 864–903

```
866 Объявляет — int32 NewLayerId = LayerId;
868 Объявляет — const FSlateBrush* BackgroundBrushResource = GetBackgroundBrush();
869 Если ( BackgroundBrushResource && BackgroundBrushResource->DrawAs != ESlateBrushDrawType::NoDrawType )
872   Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
873   Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
875   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++NewLayerId, AllottedGeometry.ToPaintGeometry(), BackgroundBrushResource, DrawEffects, BackgroundBrushResource->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
885 Записывает в NewLayerId значение SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayerId, InWidgetStyle, bParentEnabled )
887 Если ( !bShowSoftwareCursor )
889   Возвращает NewLayerId
892 Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab"));
893 Объявляет — const FVector2f CursorSize = Brush->ImageSize / AllottedGeometry.Scale;
895 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++NewLayerId, AllottedGeometry.ToPaintGeometry(CursorSize, FSlateLayoutTransform(SoftwareCursorPosition - (CursorSize / .5f ))), Brush )
902 Возвращает NewLayerId
```

<a id="sym-1559317"></a>

## STableViewBase::STableViewBase

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 905 · function

```
STableViewBase::STableViewBase(ETableViewMode::Type InTableViewMode)
```

AST · строки 905–927

```
906 Инициализирует — : TableViewMode( InTableViewMode ) , bStartedTouchInteraction( false ) , AmountScrolledWhileRightMouseDown( 0 ) , TickScrollDelta( 0 ) , LastGenerateResults( 0,0,0,false ) , bWasAtEndOfList(false) , SoftwareCursorPosition( ForceInitToZero ) , bShowSoftwareCursor( false ) , WheelScrollMultiplier(GetGlobalScrollAmount()) , bShouldUseShadowBoxStyle(false) , bIsScrollingActiveTimerRegistered( false ) , Overscroll() , AllowOverscroll(EAllowOverscroll::Yes) , ConsumeMouseWheel(EConsumeMouseWheel::WhenScrollingPossible) , bItemsNeedRefresh( false ) , ShadowBoxStyle(&FAppStyle::Get().GetWidgetStyle<FScrollBoxStyle>("ScrollBox")) , SelectionModeAttribute(*this, ESelectionMode::Multi) , PreviousSelectionMode(ESelectionMode::Multi) , BackgroundBrushAttribute(*this, FStyleDefaults::GetNoBrush())
926 Записывает в FixedLineScrollOffset значение 0.25f
```

<a id="sym-1559318"></a>

## STableViewBase::~STableViewBase

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 929 · prototype

```
STableViewBase::~STableViewBase()
```

Явное объявление · строки 929–929

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559319"></a>

## STableViewBase::GetTargetScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 931 · function

```
double STableViewBase::GetTargetScrollOffset() const
```

AST · строки 931–961

```
933 Если (ShouldScrollToFixedLineOffsetAtZeroVelocity() && InertialScrollManager.GetScrollVelocity() == 0.f)
937   Объявляет — const int32 NumItemsPerLine = GetNumItemsPerLine();
938   Объявляет — double DesiredLineOffset = DesiredScrollOffset / NumItemsPerLine;
939   Объявляет — const double RoundedDesiredLineOffset = FMath::RoundToDouble(DesiredLineOffset);
943   Если (!FMath::IsNearlyEqual(RoundedDesiredLineOffset, DesiredLineOffset, UE_DOUBLE_KINDA_SMALL_NUMBER))
945     Если (bIsInertialScroll)
948       Записывает в DesiredLineOffset значение RoundedDesiredLineOffset
950     Иначе
953       Записывает в DesiredLineOffset значение FMath::FloorToDouble(DesiredLineOffset)
956   Обновляет DesiredLineOffset операцией -= с FixedLineScrollOffset.GetValue()
958   Возвращает FMath::Max(0.0, DesiredLineOffset * NumItemsPerLine)
960 Возвращает DesiredScrollOffset
```

<a id="sym-1559320"></a>

## STableViewBase::ShouldScrollToFixedLineOffsetAtZeroVelocity

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 963 · function

```
bool STableViewBase::ShouldScrollToFixedLineOffsetAtZeroVelocity() const
```

AST · строки 963–966

```
965 Возвращает !bWasAtEndOfList && FixedLineScrollOffset.IsSet() && !IsRightClickScrolling()
```

<a id="sym-1559321"></a>

## STableViewBase::GetSmoothDeltaTime

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 968 · function

```
float STableViewBase::GetSmoothDeltaTime(float InDeltaTime)
```

AST · строки 968–972

```
971 Возвращает SmoothDeltaTime >= 0 ? SmoothDeltaTime : InDeltaTime
```

<a id="sym-1559322"></a>

## STableViewBase::UpdateSmoothDeltaTime

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 974 · function

```
void STableViewBase::UpdateSmoothDeltaTime(float InDeltaTime)
```

AST · строки 974–1006

```
976 Если (DeltaTimeQueue.IsValidIndex(DeltaTimeCircularIndex))
978   Записывает в DeltaTimeQueue[DeltaTimeCircularIndex] значение InDeltaTime
980 Иначе
982   Вызывает DeltaTimeQueue.Add(InDeltaTime)
984 Записывает в DeltaTimeCircularIndex значение (DeltaTimeCircularIndex + 1) % MaxNumberOfDeltaTimes
986 Вызывает SortedDeltaTimes.Empty(MaxNumberOfDeltaTimes)
987 Вызывает SortedDeltaTimes.Append(DeltaTimeQueue)
988 Вызывает SortedDeltaTimes.Sort()
990 Объявляет — float SumOfDeltaTimes = 0.0f;
992 Объявляет — const int32 NumberOfOutliers = FMath::RoundFromZero(SortedDeltaTimes.Num() * FMath::Abs(RatioOfOutliers));
993 Объявляет — const int32 HalfNumberOfOutliers = NumberOfOutliers / 2;
995 Объявляет — const int32 StartIndex = HalfNumberOfOutliers;
996 Объявляет — const int32 EndIndex = SortedDeltaTimes.Num() - HalfNumberOfOutliers;
998 Вызывает ensure(EndIndex - StartIndex > 0)
1000 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
1002   Обновляет SumOfDeltaTimes операцией += с SortedDeltaTimes[i]
1005 Записывает в SmoothDeltaTime значение SumOfDeltaTimes / (EndIndex - StartIndex)
```

<a id="sym-1559323"></a>

## STableViewBase::ScrollBy

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1008 · function

```
float STableViewBase::ScrollBy(const FGeometry & MyGeometry,float ScrollByAmountInSlateUnits,EAllowOverscroll InAllowOverscroll)
```

AST · строки 1008–1018

```
1010 Объявляет — const int32 NumItemsBeingObserved = GetNumItemsBeingObserved();
1011 Объявляет — const float FractionalScrollOffsetInItems = NumItemsBeingObserved == 0 ? 0.f : (DesiredScrollOffset + GetScrollRateInItems() * ScrollByAmountInSlateUnits) / NumItemsBeingObserved;
1012 Объявляет — const double ClampedScrollOffsetInItems = FMath::Clamp<double>( FractionalScrollOffsetInItems*NumItemsBeingObserved, -10.0f, NumItemsBeingObserved+10.0f ) * NumItemsBeingObserved;
1013 Если (InAllowOverscroll == EAllowOverscroll::Yes)
1015   Вызывает Overscroll.ScrollBy(MyGeometry, ClampedScrollOffsetInItems - ScrollByAmountInSlateUnits )
1017 Возвращает ScrollTo( ClampedScrollOffsetInItems )
```

<a id="sym-1559324"></a>

## STableViewBase::ScrollTo

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1020 · function

```
float STableViewBase::ScrollTo(float InScrollOffset)
```

AST · строки 1020–1033

```
1022 Объявляет — const float NewScrollOffset = FMath::Clamp( InScrollOffset, -10.0f, GetNumItemsBeingObserved()+10.0f );
1023 Объявляет — float AmountScrolled = FMath::Abs( DesiredScrollOffset - NewScrollOffset );
1025 Если (bWasAtEndOfList && NewScrollOffset >= DesiredScrollOffset)
1027   Записывает в AmountScrolled значение 0
1030 Вызывает SetScrollOffset( NewScrollOffset )
1032 Возвращает AmountScrolled
```

<a id="sym-1559325"></a>

## STableViewBase::GetScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1035 · function

```
float STableViewBase::GetScrollOffset() const
```

AST · строки 1035–1038

```
1037 Возвращает DesiredScrollOffset
```

<a id="sym-1559326"></a>

## STableViewBase::SetScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1040 · function

```
void STableViewBase::SetScrollOffset(const float InScrollOffset)
```

AST · строки 1040–1049

```
1042 Объявляет — const float InValidatedOffset = FMath::Max(0.0f, InScrollOffset);
1043 Если (DesiredScrollOffset != InValidatedOffset)
1045   Записывает в DesiredScrollOffset значение InValidatedOffset
1046   Вызывает OnTableViewScrolled.ExecuteIfBound(DesiredScrollOffset)
1047   Вызывает RequestLayoutRefresh()
```

<a id="sym-1559327"></a>

## STableViewBase::EndInertialScrolling

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1051 · function

```
void STableViewBase::EndInertialScrolling(const bool bInShouldStopScrollNow)
```

AST · строки 1051–1055

```
1053 Вызывает InertialScrollManager.ClearScrollVelocity(bInShouldStopScrollNow)
1054 Записывает в bIsInertialScroll значение false
```

<a id="sym-1559328"></a>

## STableViewBase::AddScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1057 · function

```
void STableViewBase::AddScrollOffset(const float InScrollOffsetDelta,bool RefreshList)
```

AST · строки 1057–1068

```
1059 Если (FMath::IsNearlyEqual(InScrollOffsetDelta, 0.0f) == false)
1061   Обновляет DesiredScrollOffset операцией += с InScrollOffsetDelta
1062   Если (RefreshList)
1064     Вызывает OnTableViewScrolled.ExecuteIfBound(DesiredScrollOffset)
1065     Вызывает RequestLayoutRefresh()
```

<a id="sym-1559329"></a>

## STableViewBase::SetScrollbarVisibility

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1070 · function

```
void STableViewBase::SetScrollbarVisibility(const EVisibility InVisibility)
```

AST · строки 1070–1076

```
1072 Если (ScrollBar)
1074   Вызывает ScrollBar->SetVisibility(InVisibility)
```

<a id="sym-1559330"></a>

## STableViewBase::SetScrollbarPadding

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1078 · function

```
void STableViewBase::SetScrollbarPadding(const FMargin & InScrollbarPadding)
```

AST · строки 1078–1096

```
1080 Записывает в ScrollBarSlotPadding значение InScrollbarPadding
1082 Если (Orientation == Orient_Vertical)
1084   Если (VerticalScrollBarSlot)
1086     Вызывает VerticalScrollBarSlot->SetPadding(ScrollBarSlotPadding)
1089 Иначе
1091   Если (HorizontalScrollBarSlot)
1093     Вызывает HorizontalScrollBarSlot->SetPadding(ScrollBarSlotPadding)
```

<a id="sym-1559331"></a>

## STableViewBase::GetScrollbarVisibility

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1098 · function

```
EVisibility STableViewBase::GetScrollbarVisibility() const
```

AST · строки 1098–1101

```
1100 Возвращает ScrollBar ? ScrollBar->ShouldBeVisible() : EVisibility::Collapsed
```

<a id="sym-1559332"></a>

## STableViewBase::IsScrollbarNeeded

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1103 · function

```
bool STableViewBase::IsScrollbarNeeded() const
```

AST · строки 1103–1111

```
1105 Если (ScrollBar)
1107   Возвращает ScrollBar->IsNeeded()
1110 Возвращает false
```

<a id="sym-1559333"></a>

## STableViewBase::SetFixedLineScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1113 · function

```
void STableViewBase::SetFixedLineScrollOffset(TOptional<double> InFixedLineScrollOffset)
```

AST · строки 1113–1120

```
1115 Если (FixedLineScrollOffset != InFixedLineScrollOffset)
1117   Записывает в FixedLineScrollOffset значение InFixedLineScrollOffset
1118   Вызывает RequestLayoutRefresh()
```

<a id="sym-1559334"></a>

## STableViewBase::SetIsScrollAnimationEnabled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1122 · function

```
void STableViewBase::SetIsScrollAnimationEnabled(bool bInEnableScrollAnimation)
```

Выполняет присваивание bEnableAnimatedScrolling из bInEnableScrollAnimation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1122–1125

```
1124 Записывает в bEnableAnimatedScrolling значение bInEnableScrollAnimation
```

<a id="sym-1559335"></a>

## STableViewBase::SetScrollingAnimationInterpolationSpeed

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1127 · function

```
void STableViewBase::SetScrollingAnimationInterpolationSpeed(float InScrollingAnimationInterpolationSpeed)
```

Выполняет присваивание ScrollingAnimationInterpolationSpeed из InScrollingAnimationInterpolationSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1127–1130

```
1129 Записывает в ScrollingAnimationInterpolationSpeed значение InScrollingAnimationInterpolationSpeed
```

<a id="sym-1559336"></a>

## STableViewBase::SetEnableTouchAnimatedScrolling

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1132 · function

```
void STableViewBase::SetEnableTouchAnimatedScrolling(bool bInEnableTouchAnimatedScrolling)
```

Выполняет присваивание bEnableTouchAnimatedScrolling из bInEnableTouchAnimatedScrolling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1132–1135

```
1134 Записывает в bEnableTouchAnimatedScrolling значение bInEnableTouchAnimatedScrolling
```

<a id="sym-1559337"></a>

## STableViewBase::SetAllowOverscroll

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1137 · function

```
void STableViewBase::SetAllowOverscroll(EAllowOverscroll InAllowOverscroll)
```

Выполняет присваивание AllowOverscroll из InAllowOverscroll. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1137–1140

```
1139 Записывает в AllowOverscroll значение InAllowOverscroll
```

<a id="sym-1559338"></a>

## STableViewBase::SetIsRightClickScrollingEnabled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1142 · function

```
void STableViewBase::SetIsRightClickScrollingEnabled(const bool bInEnableRightClickScrolling)
```

Выполняет присваивание bEnableRightClickScrolling из bInEnableRightClickScrolling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1142–1145

```
1144 Записывает в bEnableRightClickScrolling значение bInEnableRightClickScrolling
```

<a id="sym-1559339"></a>

## STableViewBase::SetIsTouchScrollingEnabled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1147 · function

```
void STableViewBase::SetIsTouchScrollingEnabled(const bool bInEnableTouchScrolling)
```

AST · строки 1147–1151

```
1149 Записывает в bEnableTouchScrolling значение bInEnableTouchScrolling
1150 Вызывает ensureMsgf(!bStartedTouchInteraction, TEXT("TouchScrollingEnabled flag should not be changed while scrolling."))
```

<a id="sym-1559340"></a>

## STableViewBase::SetSelectItemOnNavigation

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1153 · function

```
void STableViewBase::SetSelectItemOnNavigation(const bool bInSelectItemOnNavigation)
```

Выполняет присваивание bSelectItemOnNavigation из bInSelectItemOnNavigation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1153–1156

```
1155 Записывает в bSelectItemOnNavigation значение bInSelectItemOnNavigation
```

<a id="sym-1559341"></a>

## STableViewBase::SetWheelScrollMultiplier

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1158 · function

```
void STableViewBase::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

Выполняет присваивание WheelScrollMultiplier из NewWheelScrollMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1158–1161

```
1160 Записывает в WheelScrollMultiplier значение NewWheelScrollMultiplier
```

<a id="sym-1559342"></a>

## STableViewBase::SetIsPointerScrollingEnabled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1163 · function

```
void STableViewBase::SetIsPointerScrollingEnabled(bool bInIsPointerScrollingEnabled)
```

Выполняет присваивание bIsPointerScrollingEnabled из bInIsPointerScrollingEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1163–1166

```
1165 Записывает в bIsPointerScrollingEnabled значение bInIsPointerScrollingEnabled
```

<a id="sym-1559343"></a>

## STableViewBase::SetIsGamepadScrollingEnabled

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1168 · function

```
void STableViewBase::SetIsGamepadScrollingEnabled(bool bInIsGamepadScrollingEnabled)
```

Выполняет присваивание bIsGamepadScrollingEnabled из bInIsGamepadScrollingEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1168–1171

```
1170 Записывает в bIsGamepadScrollingEnabled значение bInIsGamepadScrollingEnabled
```

<a id="sym-1559344"></a>

## STableViewBase::SetBackgroundBrush

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1173 · function

```
void STableViewBase::SetBackgroundBrush(TAttribute<const FSlateBrush * > InBackgroundBrush)
```

AST · строки 1173–1180

```
1175 Вызывает BackgroundBrushAttribute.Assign(*this, TAttribute<FSlateBrushCached>::CreateLambda( [BackgroundBrush = MoveTemp(InBackgroundBrush)]() { return FSlateBrushCached(BackgroundBrush.Get(nullptr)); }))
```

<a id="sym-1559345"></a>

## STableViewBase::SetBackgroundBrush::__anone4594e6f0202

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1177 · function

```
STableViewBase::SetBackgroundBrush::__anone4594e6f0202()
```

Лямбда AST · строки 1177–1179

```
1176 Захват лямбды — [BackgroundBrush = MoveTemp(InBackgroundBrush)]
1178 Возвращает FSlateBrushCached(BackgroundBrush.Get(nullptr))
```

<a id="sym-1559346"></a>

## STableViewBase::InsertWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1182 · function

```
void STableViewBase::InsertWidget(const TSharedRef<ITableRow> & WidgetToInset)
```

AST · строки 1182–1188

```
1184 Операция — ItemsPanel->AddSlot(0) [ WidgetToInset->AsWidget() ]
```

<a id="sym-1559347"></a>

## STableViewBase::AppendWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1190 · function

```
void STableViewBase::AppendWidget(const TSharedRef<ITableRow> & WidgetToAppend)
```

AST · строки 1190–1196

```
1192 Операция — ItemsPanel->AddSlot() [ WidgetToAppend->AsWidget() ]
```

<a id="sym-1559348"></a>

## STableViewBase::ClearWidgets

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1198 · function

```
void STableViewBase::ClearWidgets()
```

Передаёт управление ItemsPanel->ClearItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1201

```
1200 Вызывает ItemsPanel->ClearItems()
```

<a id="sym-1559349"></a>

## STableViewBase::GetConstructedTableItems

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1203 · function

```
const FChildren * STableViewBase::GetConstructedTableItems() const
```

Возвращает результат ItemsPanel->GetChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает ItemsPanel->GetChildren()
```

<a id="sym-1559350"></a>

## STableViewBase::InsertPinnedWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1208 · function

```
void STableViewBase::InsertPinnedWidget(const TSharedRef<SWidget> & WidgetToInset)
```

AST · строки 1208–1215

```
1210 Операция — PinnedItemsPanel->AddSlot(0) [ WidgetToInset ]
1214 Вызывает PinnedItemsPanel->SetVisibility(EVisibility::Visible)
```

<a id="sym-1559351"></a>

## STableViewBase::AppendPinnedWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1217 · function

```
void STableViewBase::AppendPinnedWidget(const TSharedRef<SWidget> & WidgetToAppend)
```

AST · строки 1217–1224

```
1219 Операция — PinnedItemsPanel->AddSlot() [ WidgetToAppend ]
1223 Вызывает PinnedItemsPanel->SetVisibility(EVisibility::Visible)
```

<a id="sym-1559352"></a>

## STableViewBase::ClearPinnedWidgets

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1226 · function

```
void STableViewBase::ClearPinnedWidgets()
```

AST · строки 1226–1230

```
1228 Вызывает PinnedItemsPanel->SetVisibility(EVisibility::Collapsed)
1229 Вызывает PinnedItemsPanel->ClearItems()
```

<a id="sym-1559353"></a>

## STableViewBase::GetItemWidth

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1232 · function

```
float STableViewBase::GetItemWidth() const
```

AST · строки 1232–1235

```
1234 Возвращает GetItemSize().X
```

<a id="sym-1559354"></a>

## STableViewBase::GetItemHeight

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1237 · function

```
float STableViewBase::GetItemHeight() const
```

AST · строки 1237–1240

```
1239 Возвращает GetItemSize().Y
```

<a id="sym-1559355"></a>

## STableViewBase::GetItemSize

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1242 · function

```
UE::Slate::FDeprecateVector2DResult STableViewBase::GetItemSize() const
```

AST · строки 1242–1247

```
1244 Объявляет — FTableViewDimensions ItemDimensions = ItemsPanel->GetItemSize(PanelGeometryLastTick);
1245 Обновляет ItemDimensions.LineAxis операцией += с ItemsPanel->GetItemPadding(PanelGeometryLastTick)
1246 Возвращает ItemDimensions.ToVector2D()
```

<a id="sym-1559356"></a>

## STableViewBase::SetItemHeight

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1249 · function

```
void STableViewBase::SetItemHeight(TAttribute<float> Height)
```

Передаёт управление ItemsPanel->SetItemHeight с аргументами Height. Сам вызов записан как отдельная инструкция.

AST · строки 1249–1252

```
1251 Вызывает ItemsPanel->SetItemHeight(Height)
```

<a id="sym-1559357"></a>

## STableViewBase::SetItemWidth

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1254 · function

```
void STableViewBase::SetItemWidth(TAttribute<float> Width)
```

Передаёт управление ItemsPanel->SetItemWidth с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 1254–1257

```
1256 Вызывает ItemsPanel->SetItemWidth(Width)
```

<a id="sym-1559358"></a>

## STableViewBase::GetNumLiveWidgets

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1259 · function

```
float STableViewBase::GetNumLiveWidgets() const
```

AST · строки 1259–1262

```
1261 Возвращает ItemsPanel->GetChildren()->Num()
```

<a id="sym-1559359"></a>

## STableViewBase::GetNumItemsPerLine

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1264 · function

```
int32 STableViewBase::GetNumItemsPerLine() const
```

AST · строки 1264–1267

```
1266 Возвращает 1
```

<a id="sym-1559360"></a>

## STableViewBase::GetFirstLineScrollOffset

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1269 · function

```
float STableViewBase::GetFirstLineScrollOffset() const
```

AST · строки 1269–1275

```
1273 Объявляет — const double FirstLineScrollOffset = CurrentScrollOffset / GetNumItemsPerLine();
1274 Возвращает FirstLineScrollOffset - (int64)FirstLineScrollOffset
```

<a id="sym-1559361"></a>

## STableViewBase::NavigateToWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1277 · function

```
void STableViewBase::NavigateToWidget(const uint32 UserIndex,const TSharedPtr<SWidget> & NavigationDestination,ENavigationSource NavigationSource,EUINavigation NavigationType) const
```

AST · строки 1277–1280

```
1279 Вызывает FSlateApplication::Get().NavigateToWidget(UserIndex, NavigationDestination, NavigationSource, NavigationType)
```

<a id="sym-1559362"></a>

## STableViewBase::FindChildUnderPosition

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1282 · function

```
int32 STableViewBase::FindChildUnderPosition(FArrangedChildren & ArrangedChildren,const FVector2D & ArrangedSpacePosition) const
```

AST · строки 1282–1293

```
1284 Если (ItemsPanel.IsValid())
1286   Объявляет — const FGeometry MyGeometry = ItemsPanel->GetCachedGeometry();
1287   Вызывает ItemsPanel->ArrangeChildren(MyGeometry, ArrangedChildren, true)
1289   Возвращает ItemsPanel->FindChildUnderPosition(ArrangedChildren, ArrangedSpacePosition)
1292 Возвращает INDEX_NONE
```

<a id="sym-1559363"></a>

## STableViewBase::OnRightMouseButtonUp

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1295 · function

```
void STableViewBase::OnRightMouseButtonUp(const FPointerEvent & MouseEvent)
```

AST · строки 1295–1316

```
1297 Объявляет — FVector2f SummonLocation = MouseEvent.GetScreenSpacePosition();
1298 Объявляет — const bool bShouldOpenContextMenu = !IsRightClickScrolling();
1299 Объявляет — const bool bContextMenuOpeningBound = OnContextMenuOpening.IsBound();
1301 Если (bShouldOpenContextMenu && bContextMenuOpeningBound)
1304   Объявляет — TSharedPtr<SWidget> MenuContent = OnContextMenuOpening.Execute();
1306   Если (MenuContent.IsValid())
1308     Записывает в bShowSoftwareCursor значение false
1310     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1311     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
1315 Записывает в AmountScrolledWhileRightMouseDown значение 0
```

<a id="sym-1559364"></a>

## STableViewBase::GetScrollRateInItems

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1318 · function

```
float STableViewBase::GetScrollRateInItems() const
```

AST · строки 1318–1325

```
1320 Возвращает (LastGenerateResults.LengthOfGeneratedItems != 0 && LastGenerateResults.ExactNumLinesOnScreen != 0) // Approximate a consistent scrolling rate based on the average item height. ? LastGenerateResults.ExactNumLinesOnScreen / LastGenerateResults.LengthOfGeneratedItems // Scroll 1/2 an item at a time as a default. : 0.5f
```

<a id="sym-1559365"></a>

## STableViewBase::RequestLayoutRefresh

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1327 · function

```
void STableViewBase::RequestLayoutRefresh()
```

AST · строки 1327–1337

```
1329 Записывает в bItemsNeedRefresh значение true
1331 Если (ItemsPanel.IsValid())
1333   Вызывает ItemsPanel->SetRefreshPending(true)
1336 Вызывает Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-1559366"></a>

## STableViewBase::ScrollToTop

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1339 · function

```
void STableViewBase::ScrollToTop()
```

AST · строки 1339–1344

```
1341 Вызывает EndInertialScrolling()
1342 Вызывает SetScrollOffset(0)
1343 Вызывает RequestLayoutRefresh()
```

<a id="sym-1559367"></a>

## STableViewBase::ScrollToBottom

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1346 · function

```
void STableViewBase::ScrollToBottom()
```

AST · строки 1346–1351

```
1348 Вызывает EndInertialScrolling()
1349 Вызывает SetScrollOffset(GetNumItemsBeingObserved())
1350 Вызывает RequestLayoutRefresh()
```

<a id="sym-1559368"></a>

## STableViewBase::IsScrolling

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1353 · function

```
bool STableViewBase::IsScrolling() const
```

Возвращает результат ScrollBar->IsScrolling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1356

```
1355 Возвращает ScrollBar->IsScrolling()
```

<a id="sym-1559369"></a>

## STableViewBase::GetScrollDistance

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1358 · function

```
FVector2D STableViewBase::GetScrollDistance()
```

AST · строки 1358–1361

```
1360 Возвращает FVector2D( 0, ScrollBar->DistanceFromTop() )
```

<a id="sym-1559370"></a>

## STableViewBase::GetScrollDistanceRemaining

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1363 · function

```
FVector2D STableViewBase::GetScrollDistanceRemaining()
```

AST · строки 1363–1366

```
1365 Возвращает FVector2D( 0, ScrollBar->DistanceFromBottom() )
```

<a id="sym-1559371"></a>

## STableViewBase::SetShadowBoxStyle

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1368 · function

```
void STableViewBase::SetShadowBoxStyle(const FScrollBoxStyle * InShadowBoxStyle)
```

AST · строки 1368–1394

```
1370 Если (ShadowBoxStyle != InShadowBoxStyle)
1372   Записывает в ShadowBoxStyle значение InShadowBoxStyle
1373   Если (TopLeftShadowImage)
1375     Объявляет — const FSlateBrush* Image = nullptr;
1376     Если (ShadowBoxStyle)
1378       Записывает в Image значение Orientation == Orient_Vertical ? &ShadowBoxStyle->TopShadowBrush : &ShadowBoxStyle->LeftShadowBrush
1380     Вызывает TopLeftShadowImage->SetImage(Image)
1381     Вызывает TopLeftShadowImage->SetVisibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed)
1383   Если (BottomRightShadowImage)
1385     Объявляет — const FSlateBrush* Image = nullptr;
1386     Если (ShadowBoxStyle)
1388       Записывает в Image значение Orientation == Orient_Vertical ? &ShadowBoxStyle->BottomShadowBrush : &ShadowBoxStyle->RightShadowBrush
1390     Вызывает BottomRightShadowImage->SetImage(Image)
1391     Вызывает BottomRightShadowImage->SetVisibility(ShadowBoxStyle ? EVisibility::HitTestInvisible : EVisibility::Collapsed)
```

<a id="sym-1559372"></a>

## STableViewBase::GetScrollWidget

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1396 · function

```
TSharedRef<class SWidget> STableViewBase::GetScrollWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1396–1399

```
1398 Возвращает SharedThis(this)
```

<a id="sym-1559373"></a>

## STableViewBase::OnClippingChanged

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1401 · function

```
void STableViewBase::OnClippingChanged()
```

AST · строки 1401–1404

```
1403 Вызывает ItemsPanel->SetClipping(GetClipping())
```

<a id="sym-1559374"></a>

## STableViewBase::GetStartShadowOpacity

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1406 · function

```
FSlateColor STableViewBase::GetStartShadowOpacity() const
```

AST · строки 1406–1412

```
1409 Объявляет — const float ShadowOpacity = FMath::Clamp( CurrentScrollOffset/ShadowFadeDistance, 0.0f, 1.0f);
1411 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, ShadowOpacity)
```

<a id="sym-1559375"></a>

## STableViewBase::GetEndShadowOpacity

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1414 · function

```
FSlateColor STableViewBase::GetEndShadowOpacity() const
```

AST · строки 1414–1420

```
1417 Объявляет — const float ShadowOpacity = (ScrollBar->DistanceFromBottom() * GetScrollComponentFromVector(ItemsPanel->GetDesiredSize()) / ShadowFadeDistance);
1419 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, ShadowOpacity)
```

<a id="sym-1559376"></a>

## STableViewBase::CanUseInertialScroll

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1422 · function

```
bool STableViewBase::CanUseInertialScroll(float ScrollAmount) const
```

AST · строки 1422–1429

```
1424 Объявляет — const auto CurrentOverscroll = Overscroll.GetOverscroll(GetTickSpaceGeometry());
1428 Возвращает CurrentOverscroll == 0.f || FMath::Sign(CurrentOverscroll) != FMath::Sign(ScrollAmount)
```

<a id="sym-1559377"></a>

## STableViewBase::GetNumPinnedItems

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1431 · function

```
int32 STableViewBase::GetNumPinnedItems() const
```

AST · строки 1431–1434

```
1433 Возвращает PinnedItemsPanel->GetChildren()->Num()
```

<a id="sym-1559378"></a>

## STableViewBase::GetPinnedItemsVisiblity

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1436 · function

```
EVisibility STableViewBase::GetPinnedItemsVisiblity() const
```

AST · строки 1436–1439

```
1438 Возвращает PinnedItemsPanel->GetChildren()->Num() != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1559379"></a>

## TableViewHelpers::GetEmptyBitArray

Source/Runtime/Slate/Private/Widgets/Views/STableViewBase.cpp, строка 1443 · function

```
const TBitArray<> & TableViewHelpers::GetEmptyBitArray()
```

Границы Ctags · строки 1443–1446

```
1445 Возвращает EmptyBitArray
```

<a id="sym-1559380"></a>

## TAnimatedAttribute::FPrivateToken::FPrivateToken

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 28 · prototype

```
TAnimatedAttribute::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559381"></a>

## TAnimatedAttribute::TAnimatedAttribute

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 31 · prototype

```
TAnimatedAttribute::TAnimatedAttribute()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1559382"></a>

## TAnimatedAttribute::TAnimatedAttribute

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 44 · function

```
TAnimatedAttribute::TAnimatedAttribute(FPrivateToken,const InterpolatorSettings & InSettings)
```

AST · строки 44–49

```
45 Инициализирует — : Interpolator( MakeUnique<typename InterpolatorSettings::InterpolatorType>(InSettings) ) , Getter() , DesiredValue()
48 Пустое тело функции.
```

<a id="sym-1559383"></a>

## TAnimatedAttribute::Create

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 58 · function

```
TSharedRef<TAnimatedAttribute> TAnimatedAttribute::Create(const InterpolatorSettings & InSettings,OtherType && InInitialValue)
```

AST · строки 58–64

```
60 Объявляет — TSharedRef< TAnimatedAttribute< NumericType > > Attribute = MakeShared< TAnimatedAttribute< NumericType > >(FPrivateToken{}, InSettings);
61 Вызывает Attribute->Set(Forward<OtherType>(InInitialValue))
62 Вызывает Attribute->Register()
63 Возвращает Attribute
```

<a id="sym-1559384"></a>

## TAnimatedAttribute::CreateWithGetter

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 74 · function

```
TSharedRef<TAnimatedAttribute> TAnimatedAttribute::CreateWithGetter(const InterpolatorSettings & InSettings,const FGetter & InGetter,const TOptional<NumericType> & InDefaultValue=TOptional<NumericType> ())
```

AST · строки 74–81

```
76 Объявляет — TSharedRef< TAnimatedAttribute< NumericType > > Attribute = MakeShared< TAnimatedAttribute< NumericType > >(FPrivateToken{}, InSettings);
77 Вызывает Attribute->Set(InDefaultValue.IsSet() ? InDefaultValue.GetValue() : InGetter.Execute())
78 Записывает в Attribute->Getter значение InGetter
79 Вызывает Attribute->Register()
80 Возвращает Attribute
```

<a id="sym-1559385"></a>

## TAnimatedAttribute::CreateWithGetter

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 91 · function

```
TSharedRef<TAnimatedAttribute> TAnimatedAttribute::CreateWithGetter(const InterpolatorSettings & InSettings,FGetter && InGetter,const TOptional<NumericType> & InDefaultValue=TOptional<NumericType> ())
```

AST · строки 91–98

```
93 Объявляет — TSharedRef< TAnimatedAttribute< NumericType > > Attribute = MakeShared< TAnimatedAttribute< NumericType > >(FPrivateToken{}, InSettings);
94 Вызывает Attribute->Set(InDefaultValue.IsSet() ? InDefaultValue.GetValue() : InGetter.Execute())
95 Записывает в Attribute->Getter значение MoveTemp(InGetter)
96 Вызывает Attribute->Register()
97 Возвращает Attribute
```

<a id="sym-1559386"></a>

## TAnimatedAttribute::Set

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 109 · function

```
void TAnimatedAttribute::Set(const OtherType & InNewValue)
```

AST · строки 109–118

```
111 Вызывает Getter.Unbind()
112 Если (DesiredValue.IsSet() && !Interpolator->DesiredValue.IsSet())
114   Вызывает Interpolator->SetValue(DesiredValue.GetValue())
116 Записывает в DesiredValue значение InNewValue
117 Вызывает Interpolator->SetValue(DesiredValue.GetValue())
```

<a id="sym-1559387"></a>

## TAnimatedAttribute::Set

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 128 · function

```
void TAnimatedAttribute::Set(NumericType && InNewValue)
```

AST · строки 128–137

```
130 Вызывает Getter.Unbind()
131 Если (DesiredValue.IsSet() && !Interpolator->DesiredValue.IsSet())
133   Вызывает Interpolator->SetValue(DesiredValue.GetValue())
135 Записывает в DesiredValue значение InNewValue
136 Вызывает Interpolator->SetValue(DesiredValue.GetValue())
```

<a id="sym-1559388"></a>

## TAnimatedAttribute::SetValueAndStop

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 145 · function

```
void TAnimatedAttribute::SetValueAndStop(const NumericType & InNewValue)
```

AST · строки 145–149

```
147 Вызывает Set(InNewValue)
148 Вызывает Interpolator->Reset()
```

<a id="sym-1559389"></a>

## TAnimatedAttribute::SetValueAndStop

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 157 · function

```
void TAnimatedAttribute::SetValueAndStop(NumericType && InNewValue)
```

AST · строки 157–161

```
159 Вызывает Set(Forward<NumericType>(InNewValue))
160 Вызывает Interpolator->Reset()
```

<a id="sym-1559390"></a>

## TAnimatedAttribute::IsSet

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 164 · function

```
bool TAnimatedAttribute::IsSet() const
```

AST · строки 164–167

```
166 Возвращает DesiredValue.IsSet() || IsBound()
```

<a id="sym-1559391"></a>

## TAnimatedAttribute::Get

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 175 · function

```
const NumericType & TAnimatedAttribute::Get() const
```

Границы Ctags · строки 175–208

```
178 Если ( Getter.IsBound() )
185   Записывает в DesiredValue значение Getter.Execute()
188   Если (DesiredValue.IsSet())
190     Вызывает Interpolator->SetValue(DesiredValue.GetValue())
195 Если (Interpolator->IsSet())
197   Возвращает Interpolator->Get()
200 Если (DesiredValue.IsSet())
203   Возвращает DesiredValue.GetValue()
206 Объявляет — static const NumericType EmptyResult = NumericType();
207 Возвращает EmptyResult
```

<a id="sym-1559392"></a>

## TAnimatedAttribute::Get

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 214 · function

```
const NumericType & TAnimatedAttribute::Get(const NumericType & DefaultValue) const
```

Границы Ctags · строки 214–217

```
216 Возвращает IsSet() ? Get() : DefaultValue
```

<a id="sym-1559393"></a>

## TAnimatedAttribute::GetDesiredValue

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 222 · function

```
const NumericType & TAnimatedAttribute::GetDesiredValue() const
```

Границы Ctags · строки 222–230

```
224 Если (DesiredValue.IsSet())
226   Возвращает DesiredValue.GetValue()
228 Объявляет — static const NumericType EmptyResult = NumericType();
229 Возвращает EmptyResult
```

<a id="sym-1559394"></a>

## TAnimatedAttribute::GetOverAllDeltaTime

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 235 · function

```
double TAnimatedAttribute::GetOverAllDeltaTime() const
```

Возвращает результат Interpolator->GetOverAllDeltaTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает Interpolator->GetOverAllDeltaTime()
```

<a id="sym-1559395"></a>

## TAnimatedAttribute::GetDelay

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 243 · function

```
TOptional<NumericType> TAnimatedAttribute::GetDelay() const
```

AST · строки 243–246

```
245 Возвращает Interpolator->Delay
```

<a id="sym-1559396"></a>

## TAnimatedAttribute::SetDelayOneShot

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 251 · function

```
void TAnimatedAttribute::SetDelayOneShot(double InDelay)
```

Передаёт управление Interpolator->SetDelayOneShot с аргументами InDelay. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает Interpolator->SetDelayOneShot(InDelay)
```

<a id="sym-1559397"></a>

## TAnimatedAttribute::SetTolerance

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 259 · function

```
void TAnimatedAttribute::SetTolerance(double Tolerance)
```

Передаёт управление Interpolator->SetTolerance с аргументами Tolerance. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает Interpolator->SetTolerance(Tolerance)
```

<a id="sym-1559398"></a>

## TAnimatedAttribute::IsPlaying

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 267 · function

```
bool TAnimatedAttribute::IsPlaying() const
```

Возвращает результат Interpolator->IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает Interpolator->IsPlaying()
```

<a id="sym-1559399"></a>

## TAnimatedAttribute::EnableInterpolation

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 275 · function

```
void TAnimatedAttribute::EnableInterpolation(bool bEnabled=true)
```

Передаёт управление Interpolator->SetEnabled с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает Interpolator->SetEnabled(bEnabled)
```

<a id="sym-1559400"></a>

## TAnimatedAttribute::DisableInterpolation

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 283 · function

```
void TAnimatedAttribute::DisableInterpolation()
```

Передаёт управление EnableInterpolation с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает EnableInterpolation(false)
```

<a id="sym-1559401"></a>

## TAnimatedAttribute::IsBound

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 293 · function

```
bool TAnimatedAttribute::IsBound() const
```

Возвращает результат Getter.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает Getter.IsBound()
```

<a id="sym-1559402"></a>

## TAnimatedAttribute::IdenticalTo

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 304 · function

```
bool TAnimatedAttribute::IdenticalTo(const TAnimatedAttribute & InOther) const
```

AST · строки 304–322

```
306 Если (!Interpolator->IdenticalTo(InOther.Interpolator.Get()))
308   Возвращает false
311 Объявляет — const bool bIsBound = IsBound();
312 Если ( bIsBound == InOther.IsBound() )
314   Если ( bIsBound )
316     Возвращает Getter.GetHandle() == InOther.Getter.GetHandle()
318   Возвращает IsSet() == InOther.IsSet() && DesiredValue == InOther.DesiredValue
321 Возвращает false
```

<a id="sym-1559403"></a>

## TAnimatedAttribute::OnInterpolationStarted

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 327 · function

```
TAttributeInterpolator<NumericType>::FInterpolatorEvent & TAnimatedAttribute::OnInterpolationStarted()
```

Возвращает результат Interpolator->OnInterpolationStarted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 327–330

```
329 Возвращает Interpolator->OnInterpolationStarted()
```

<a id="sym-1559404"></a>

## TAnimatedAttribute::OnInterpolationStopped

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 335 · function

```
TAttributeInterpolator<NumericType>::FInterpolatorEvent & TAnimatedAttribute::OnInterpolationStopped()
```

Возвращает результат Interpolator->OnInterpolationStopped без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 335–338

```
337 Возвращает Interpolator->OnInterpolationStopped()
```

<a id="sym-1559405"></a>

## TAnimatedAttribute::Tick

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttribute.h, строка 345 · function

```
void TAnimatedAttribute::Tick(float InDeltaTime)
```

AST · строки 345–356

```
347 Если ( Getter.IsBound() )
349   Вызывает Interpolator->SetValue(Getter.Execute())
351 Если (DesiredValue.IsSet())
353   Вызывает Interpolator->SetValue(DesiredValue.GetValue())
355 Вызывает Interpolator->Tick(InDeltaTime)
```

<a id="sym-1559406"></a>

## TAnimatedAttributeBase::TAnimatedAttributeBase

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 15 · prototype

```
TAnimatedAttributeBase::TAnimatedAttributeBase()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554115)

<a id="sym-1559407"></a>

## TAnimatedAttributeBase::~TAnimatedAttributeBase

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 16 · prototype

```
TAnimatedAttributeBase::~TAnimatedAttributeBase()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554116)

<a id="sym-1559408"></a>

## TAnimatedAttributeBase::Register

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 18 · prototype

```
void TAnimatedAttributeBase::Register()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554117)

<a id="sym-1559409"></a>

## TAnimatedAttributeBase::Unregister

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 19 · prototype

```
void TAnimatedAttributeBase::Unregister()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554118)

<a id="sym-1559410"></a>

## TAnimatedAttributeBase::Tick

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 21 · prototype

```
void TAnimatedAttributeBase::Tick(float InDeltaTime)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559411"></a>

## TAnimatedAttributeBase::TAnimatedAttributeBase

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 25 · prototype

```
TAnimatedAttributeBase::TAnimatedAttributeBase(const TAnimatedAttributeBase & InOther)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1559412"></a>

## TAnimatedAttributeBase::operator =

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 26 · prototype

```
TAnimatedAttributeBase & TAnimatedAttributeBase::operator =(const TAnimatedAttributeBase & Other)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1559413"></a>

## FAnimatedAttributeManager::FAnimatedAttributeManager

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 41 · prototype

```
FAnimatedAttributeManager::FAnimatedAttributeManager()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554119)

<a id="sym-1559414"></a>

## FAnimatedAttributeManager::~FAnimatedAttributeManager

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 42 · prototype

```
FAnimatedAttributeManager::~FAnimatedAttributeManager()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554120)

<a id="sym-1559415"></a>

## FAnimatedAttributeManager::Get

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 44 · prototype

```
FAnimatedAttributeManager & FAnimatedAttributeManager::Get()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554127)

<a id="sym-1559416"></a>

## FAnimatedAttributeManager::Tick

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 45 · prototype

```
void FAnimatedAttributeManager::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554121)

<a id="sym-1559417"></a>

## FAnimatedAttributeManager::SetupTick

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 47 · prototype

```
void FAnimatedAttributeManager::SetupTick()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554123)

<a id="sym-1559418"></a>

## FAnimatedAttributeManager::TeardownTick

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 48 · prototype

```
void FAnimatedAttributeManager::TeardownTick()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554124)

<a id="sym-1559419"></a>

## FAnimatedAttributeManager::RegisterAttribute

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 52 · prototype

```
void FAnimatedAttributeManager::RegisterAttribute(const TSharedRef<TAnimatedAttributeBase> & InAttribute)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554125)

<a id="sym-1559420"></a>

## FAnimatedAttributeManager::UnregisterAttribute

Source/Runtime/Slate/Public/Framework/Animation/AnimatedAttributeManager.h, строка 53 · prototype

```
void FAnimatedAttributeManager::UnregisterAttribute(const TSharedRef<TAnimatedAttributeBase> & InAttribute)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554126)

<a id="sym-1559421"></a>

## TAttributeInterpolator::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 24 · prototype

```
TAttributeInterpolator::DECLARE_MULTICAST_DELEGATE_OneParam(FInterpolatorEvent,TOptional<NumericType>)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FInterpolatorEvent,TOptional<NumericType>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1559422"></a>

## TAttributeInterpolator::TAttributeInterpolator

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 29 · function

```
TAttributeInterpolator::TAttributeInterpolator()
```

AST · строки 29–33

```
30 Инициализирует — : bEnabled(true) , Tolerance(0.001f)
32 Пустое тело функции.
```

<a id="sym-1559423"></a>

## TAttributeInterpolator::~TAttributeInterpolator

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 38 · prototype

```
TAttributeInterpolator::~TAttributeInterpolator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559424"></a>

## TAttributeInterpolator::Equals

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 47 · function

```
bool TAttributeInterpolator::Equals(const NumericType & InA,const NumericType & InB,double InTolerance=0.001)
```

Возвращает результат InA.Equals с аргументами InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает InA.Equals(InB, InTolerance)
```

<a id="sym-1559425"></a>

## TAttributeInterpolator::IsTypeOf

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 58 · prototype

```
bool TAttributeInterpolator::IsTypeOf(EAttributeInterpolatorType InType) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559426"></a>

## TAttributeInterpolator::IdenticalTo

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 66 · prototype

```
bool TAttributeInterpolator::IdenticalTo(const TAttributeInterpolator * InOther) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559427"></a>

## TAttributeInterpolator::IsSet

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 72 · function

```
bool TAttributeInterpolator::IsSet() const
```

Возвращает результат DesiredValue.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает DesiredValue.IsSet()
```

<a id="sym-1559428"></a>

## TAttributeInterpolator::Reset

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 80 · function

```
void TAttributeInterpolator::Reset() const
```

AST · строки 80–91

```
82 Объявляет — const bool bFireStopEvent = Stop();
83 Вызывает InterpolatedValue.Reset()
84 Вызывает LastValue.Reset()
85 Вызывает DesiredValue.Reset()
86 Вызывает Delay.Reset()
87 Если (bFireStopEvent)
89   Вызывает InterpolationStopped.Broadcast(TOptional<NumericType>())
```

<a id="sym-1559429"></a>

## TAttributeInterpolator::IsEnabled

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 96 · function

```
bool TAttributeInterpolator::IsEnabled() const
```

AST · строки 96–99

```
98 Возвращает bEnabled
```

<a id="sym-1559430"></a>

## TAttributeInterpolator::SetEnabled

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 104 · function

```
void TAttributeInterpolator::SetEnabled(bool InEnabled=true)
```

AST · строки 104–117

```
106 Если (bEnabled != InEnabled)
108   Записывает в bEnabled значение InEnabled
112   Если (DesiredValue.IsSet())
114     Вызывает SetValueAndStop(DesiredValue.GetValue())
```

<a id="sym-1559431"></a>

## TAttributeInterpolator::SetValue

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 124 · function

```
void TAttributeInterpolator::SetValue(const NumericType & InValue) const
```

AST · строки 124–143

```
126 Если (DesiredValue.IsSet())
128   Если (Equals(DesiredValue.GetValue(), InValue, Tolerance))
130     Завершает вызов без значения
133   Если (!LastValue.IsSet())
135     Записывает в LastValue значение InterpolatedValue.IsSet() ? InterpolatedValue : DesiredValue
137   Записывает в DesiredValue значение InValue
139 Иначе
141   Вызывает SetValueAndStop(InValue)
```

<a id="sym-1559432"></a>

## TAttributeInterpolator::SetValueAndStop

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 150 · function

```
void TAttributeInterpolator::SetValueAndStop(const NumericType & InValue) const
```

AST · строки 150–158

```
152 Объявляет — const bool bFireStopEvent = Stop();
153 Записывает в LastValue значение DesiredValue = InValue
154 Если (bFireStopEvent)
156   Вызывает InterpolationStopped.Broadcast(InValue)
```

<a id="sym-1559433"></a>

## TAttributeInterpolator::Get

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 165 · function

```
const NumericType & TAttributeInterpolator::Get() const
```

Границы Ctags · строки 165–181

```
167 Вызывает check(IsSet())
168 Если (!IsEnabled())
170   Возвращает DesiredValue.GetValue()
172 Если (InterpolatedValue.IsSet())
174   Возвращает InterpolatedValue.GetValue()
176 Если (LastValue.IsSet())
178   Возвращает LastValue.GetValue()
180 Возвращает DesiredValue.GetValue()
```

<a id="sym-1559434"></a>

## TAttributeInterpolator::Tick

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 186 · function

```
void TAttributeInterpolator::Tick(float InDeltaTime)
```

AST · строки 186–217

```
188 Если (!IsPlaying() && LastValue.IsSet())
190   Объявляет — const NumericType& CurrentValue = InterpolatedValue.IsSet() ? InterpolatedValue.GetValue() : DesiredValue.GetValue();
191   Если (Equals(CurrentValue, LastValue.GetValue(), Tolerance))
193     Вызывает SetValueAndStop(LastValue.GetValue())
194     Завершает вызов без значения
198 Если (Delay.IsSet())
200   Объявляет — const float DelayLeft = Delay.GetValue() - InDeltaTime;
201   Если (DelayLeft > SMALL_NUMBER)
203     Записывает в Delay значение DelayLeft
204     Завершает вызов без значения
206   Вызывает Delay.Reset()
207   Записывает в InDeltaTime значение -DelayLeft
210 Операция — (void)PlayIfStopped()
211 Вызывает Interpolate()
213 Если (OverallDeltaTime.IsSet())
215   Записывает в OverallDeltaTime значение OverallDeltaTime.GetValue() + InDeltaTime
```

<a id="sym-1559435"></a>

## TAttributeInterpolator::GetOverAllDeltaTime

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 222 · function

```
double TAttributeInterpolator::GetOverAllDeltaTime() const
```

AST · строки 222–232

```
224 Если (IsPlaying())
226   Если (OverallDeltaTime.IsSet())
228     Возвращает OverallDeltaTime.GetValue()
231 Возвращает 0.0f
```

<a id="sym-1559436"></a>

## TAttributeInterpolator::SetDelayOneShot

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 237 · function

```
void TAttributeInterpolator::SetDelayOneShot(float InDelay) const
```

Выполняет присваивание Delay из InDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–240

```
239 Записывает в Delay значение InDelay
```

<a id="sym-1559437"></a>

## TAttributeInterpolator::SetTolerance

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 245 · function

```
void TAttributeInterpolator::SetTolerance(float InTolerance)
```

Выполняет присваивание Tolerance из InTolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в Tolerance значение InTolerance
```

<a id="sym-1559438"></a>

## TAttributeInterpolator::OnInterpolationStarted

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 253 · function

```
FInterpolatorEvent & TAttributeInterpolator::OnInterpolationStarted()
```

Границы Ctags · строки 253–253

```
253 Возвращает InterpolationStarted
```

<a id="sym-1559439"></a>

## TAttributeInterpolator::OnInterpolationStopped

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 258 · function

```
FInterpolatorEvent & TAttributeInterpolator::OnInterpolationStopped()
```

Границы Ctags · строки 258–258

```
258 Возвращает InterpolationStopped
```

<a id="sym-1559440"></a>

## TAttributeInterpolator::Interpolate

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 264 · prototype

```
void TAttributeInterpolator::Interpolate() const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559441"></a>

## TAttributeInterpolator::IsPlaying

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 267 · function

```
bool TAttributeInterpolator::IsPlaying() const
```

Возвращает результат InterpolatedValue.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает InterpolatedValue.IsSet()
```

<a id="sym-1559442"></a>

## TAttributeInterpolator::Start

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 273 · function

```
bool TAttributeInterpolator::Start() const
```

AST · строки 273–278

```
275 Записывает в InterpolatedValue значение LastValue
276 Записывает в OverallDeltaTime значение 0.f
277 Возвращает true
```

<a id="sym-1559443"></a>

## TAttributeInterpolator::PlayIfStopped

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 280 · function

```
bool TAttributeInterpolator::PlayIfStopped() const
```

AST · строки 280–287

```
282 Если (!IsPlaying())
284   Возвращает Start()
286 Возвращает false
```

<a id="sym-1559444"></a>

## TAttributeInterpolator::Stop

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 290 · function

```
bool TAttributeInterpolator::Stop() const
```

AST · строки 290–300

```
292 Вызывает Delay.Reset()
293 Вызывает OverallDeltaTime.Reset()
294 Если (IsPlaying())
296   Вызывает InterpolatedValue.Reset()
297   Возвращает true
299 Возвращает false
```

<a id="sym-1559445"></a>

## TAttributeInterpolator::Restart

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 303 · function

```
bool TAttributeInterpolator::Restart() const
```

Возвращает результат Start без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Start()
```

<a id="sym-1559446"></a>

## TAttributeInterpolator::Equals

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 323 · function

```
bool TAttributeInterpolator::Equals(const float & InA,const float & InB,double InTolerance)
```

AST · строки 323–326

```
325 Возвращает FMath::IsNearlyEqual(InA, InB, (float)InTolerance)
```

<a id="sym-1559447"></a>

## TAttributeInterpolator::Equals

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 329 · function

```
bool TAttributeInterpolator::Equals(const double & InA,const double & InB,double InTolerance)
```

Возвращает результат FMath::IsNearlyEqual с аргументами InA, InB, InTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает FMath::IsNearlyEqual(InA, InB, InTolerance)
```

<a id="sym-1559448"></a>

## EaseInterpolatorRatio

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 369 · prototype

```
float EaseInterpolatorRatio(EEasingInterpolatorType InEasingType,float InRatio)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554128)

<a id="sym-1559449"></a>

## TEasingAttributeInterpolator::FSettings::FSettings

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 392 · function

```
TEasingAttributeInterpolator::FSettings::FSettings(EEasingInterpolatorType InEasingType,float InDuration)
```

AST · строки 392–396

```
393 Инициализирует — : EasingType(InEasingType) , Duration(InDuration)
395 Пустое тело функции.
```

<a id="sym-1559450"></a>

## TEasingAttributeInterpolator::TEasingAttributeInterpolator

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 402 · function

```
TEasingAttributeInterpolator::TEasingAttributeInterpolator(const FSettings & InSettings)
```

AST · строки 402–406

```
403 Инициализирует — : Super() , Settings(InSettings)
405 Пустое тело функции.
```

<a id="sym-1559451"></a>

## TEasingAttributeInterpolator::IsTypeOf

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 411 · function

```
bool TEasingAttributeInterpolator::IsTypeOf(EAttributeInterpolatorType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EAttributeInterpolatorType::Easing.

AST · строки 411–414

```
413 Возвращает InType == EAttributeInterpolatorType::Easing
```

<a id="sym-1559452"></a>

## TEasingAttributeInterpolator::IdenticalTo

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 416 · function

```
bool TEasingAttributeInterpolator::IdenticalTo(const TAttributeInterpolator<NumericType> * InOther) const
```

AST · строки 416–428

```
418 Если (!InOther->IsTypeOf(EAttributeInterpolatorType::Easing))
420   Возвращает false
424 Объявляет — const TEasingAttributeInterpolator<NumericType>* CastInterpolator = (const TEasingAttributeInterpolator<NumericType>*)InOther;
427 Возвращает FMath::IsNearlyEqual(Settings.Duration, CastInterpolator->Settings.Duration)
```

<a id="sym-1559453"></a>

## TEasingAttributeInterpolator::Interpolate

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 432 · function

```
void TEasingAttributeInterpolator::Interpolate() const
```

AST · строки 432–447

```
434 Вызывает check(Super::LastValue.IsSet())
435 Вызывает check(Super::DesiredValue.IsSet())
437 Объявляет — const float DeltaTime = (float)Super::GetOverAllDeltaTime();
438 Если (Settings.Duration <= 0.f || DeltaTime > Settings.Duration)
440   Вызывает Super::SetValueAndStop(Super::DesiredValue.GetValue())
441   Завершает вызов без значения
444 Объявляет — const float Ratio = FMath::Clamp<float>(DeltaTime / Settings.Duration, 0.f, 1.f);
445 Объявляет — const float EasedRatio = EaseInterpolatorRatio(Settings.EasingType, Ratio);
446 Записывает в Super::InterpolatedValue значение FMath::Lerp<NumericType>(Super::LastValue.GetValue(), Super::DesiredValue.GetValue(), EasedRatio)
```

<a id="sym-1559454"></a>

## TArriveAttributeInterpolator::FSettings::FSettings

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 468 · function

```
TArriveAttributeInterpolator::FSettings::FSettings(int32 InIterations,float InStrength)
```

AST · строки 468–472

```
469 Инициализирует — : Iterations(InIterations) , Strength(InStrength)
471 Пустое тело функции.
```

<a id="sym-1559455"></a>

## TArriveAttributeInterpolator::TArriveAttributeInterpolator

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 478 · function

```
TArriveAttributeInterpolator::TArriveAttributeInterpolator(const FSettings & InSettings)
```

AST · строки 478–483

```
479 Инициализирует — : Super() , Settings(InSettings) , LastDeltaTime(0)
482 Пустое тело функции.
```

<a id="sym-1559456"></a>

## TArriveAttributeInterpolator::IsTypeOf

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 488 · function

```
bool TArriveAttributeInterpolator::IsTypeOf(EAttributeInterpolatorType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EAttributeInterpolatorType::Arrive.

AST · строки 488–491

```
490 Возвращает InType == EAttributeInterpolatorType::Arrive
```

<a id="sym-1559457"></a>

## TArriveAttributeInterpolator::IdenticalTo

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 493 · function

```
bool TArriveAttributeInterpolator::IdenticalTo(const TAttributeInterpolator<NumericType> * InOther) const
```

AST · строки 493–506

```
495 Если (!InOther->IsTypeOf(EAttributeInterpolatorType::Arrive))
497   Возвращает false
501 Объявляет — const TArriveAttributeInterpolator<NumericType>* CastInterpolator = (const TArriveAttributeInterpolator<NumericType>*)InOther;
504 Возвращает (Settings.Iterations == CastInterpolator->Settings.Iterations) && FMath::IsNearlyEqual(Settings.Strength, CastInterpolator->Settings.Strength)
```

<a id="sym-1559458"></a>

## TArriveAttributeInterpolator::Start

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 510 · function

```
bool TArriveAttributeInterpolator::Start() const
```

AST · строки 510–514

```
512 Записывает в LastDeltaTime значение 0.0
513 Возвращает Super::Start()
```

<a id="sym-1559459"></a>

## TArriveAttributeInterpolator::Restart

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 516 · function

```
bool TArriveAttributeInterpolator::Restart() const
```

AST · строки 516–530

```
518 Объявляет — const bool bWasPlaying = Super::IsPlaying();
519 Объявляет — TOptional<NumericType> PreviousValue = Super::InterpolatedValue;
521 Объявляет — const bool bResult = Super::Restart();
522 Если (bWasPlaying)
524   Если (PreviousValue.IsSet())
526     Записывает в Super::LastValue значение Super::InterpolatedValue = PreviousValue
529 Возвращает bResult
```

<a id="sym-1559460"></a>

## TArriveAttributeInterpolator::Interpolate

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 532 · function

```
void TArriveAttributeInterpolator::Interpolate() const
```

AST · строки 532–556

```
534 Вызывает check(Super::LastValue.IsSet())
535 Вызывает check(Super::DesiredValue.IsSet())
537 Объявляет — const float OverallDeltaTime = (float)Super::GetOverAllDeltaTime();
538 Объявляет — const float LocalDeltaTime = OverallDeltaTime - LastDeltaTime;
540 Объявляет — const float Blend = FMath::Max<float>(Settings.Strength, 0) * 8.f * LocalDeltaTime;
542 Цикл — for(int32 Iteration = 0; Iteration < Settings.Iterations; Iteration++)
544   Записывает в Super::InterpolatedValue значение FMath::Lerp<NumericType>( Super::InterpolatedValue.IsSet() ? Super::InterpolatedValue.GetValue() : Super::LastValue.GetValue(), Super::DesiredValue.GetValue(), Blend)
550 Записывает в LastDeltaTime значение OverallDeltaTime
552 Если (Super::Equals(Super::DesiredValue.GetValue(), Super::InterpolatedValue.GetValue(), Super::Tolerance))
554   Вызывает Super::SetValueAndStop(Super::DesiredValue.GetValue())
```

<a id="sym-1559461"></a>

## TVerletAttributeInterpolator::FSettings::FSettings

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 578 · function

```
TVerletAttributeInterpolator::FSettings::FSettings(float InBlend,float InStrength,float InDamping)
```

AST · строки 578–583

```
579 Инициализирует — : Blend(InBlend) , Strength(InStrength) , Damping(InDamping)
582 Пустое тело функции.
```

<a id="sym-1559462"></a>

## TVerletAttributeInterpolator::TVerletAttributeInterpolator

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 590 · function

```
TVerletAttributeInterpolator::TVerletAttributeInterpolator(const FSettings & InSettings)
```

AST · строки 590–595

```
591 Инициализирует — : Super() , Settings(InSettings) , LastDeltaTime(0)
594 Пустое тело функции.
```

<a id="sym-1559463"></a>

## TVerletAttributeInterpolator::IsTypeOf

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 600 · function

```
bool TVerletAttributeInterpolator::IsTypeOf(EAttributeInterpolatorType InType) const
```

Результат определяет оператор == для левого операнда InType и правого операнда EAttributeInterpolatorType::Verlet.

AST · строки 600–603

```
602 Возвращает InType == EAttributeInterpolatorType::Verlet
```

<a id="sym-1559464"></a>

## TVerletAttributeInterpolator::IdenticalTo

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 605 · function

```
bool TVerletAttributeInterpolator::IdenticalTo(const TAttributeInterpolator<NumericType> * InOther) const
```

AST · строки 605–619

```
607 Если (!InOther->IsTypeOf(EAttributeInterpolatorType::Verlet))
609   Возвращает false
613 Объявляет — const TVerletAttributeInterpolator<NumericType>* CastInterpolator = (const TVerletAttributeInterpolator<NumericType>*)InOther;
616 Возвращает FMath::IsNearlyEqual(Settings.Blend, CastInterpolator->Settings.Blend) && FMath::IsNearlyEqual(Settings.Strength, CastInterpolator->Settings.Strength) && FMath::IsNearlyEqual(Settings.Damping, CastInterpolator->Settings.Damping)
```

<a id="sym-1559465"></a>

## TVerletAttributeInterpolator::Start

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 623 · function

```
bool TVerletAttributeInterpolator::Start() const
```

AST · строки 623–628

```
625 Записывает в LastDeltaTime значение 0.0
626 Записывает в Velocity значение NumericType(0)
627 Возвращает Super::Start()
```

<a id="sym-1559466"></a>

## TVerletAttributeInterpolator::Restart

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 630 · function

```
bool TVerletAttributeInterpolator::Restart() const
```

AST · строки 630–649

```
632 Объявляет — const bool bWasPlaying = Super::IsPlaying();
633 Объявляет — TOptional<NumericType> PreviousValue = Super::InterpolatedValue;
634 Объявляет — TOptional<NumericType> PreviousVelocity = Velocity;
636 Объявляет — const bool bResult = Super::Restart();
637 Если (bWasPlaying)
639   Если (PreviousValue.IsSet())
641     Записывает в Super::LastValue значение Super::InterpolatedValue = PreviousValue
643   Если (PreviousVelocity.IsSet())
645     Записывает в Velocity значение PreviousVelocity
648 Возвращает bResult
```

<a id="sym-1559467"></a>

## TVerletAttributeInterpolator::Interpolate

Source/Runtime/Slate/Public/Framework/Animation/AttributeInterpolator.h, строка 651 · function

```
void TVerletAttributeInterpolator::Interpolate() const
```

AST · строки 651–676

```
653 Вызывает check(Super::LastValue.IsSet())
654 Вызывает check(Super::DesiredValue.IsSet())
656 Объявляет — const float OverallDeltaTime = (float)Super::GetOverAllDeltaTime();
657 Объявляет — const float LocalDeltaTime = OverallDeltaTime - LastDeltaTime;
659 Объявляет — const float U = FMath::Clamp<float>(FMath::Max<float>(Settings.Blend, 0) * 8.f * LocalDeltaTime, 0, 1);
660 Объявляет — const float ScaleDown = FMath::Clamp<float>(1.f - Settings.Damping, 0.f, 1.f);
662 Объявляет — const NumericType PreviousValue = Super::InterpolatedValue.IsSet() ? Super::InterpolatedValue.GetValue() : Super::LastValue.GetValue();
663 Объявляет — const NumericType Force = (Super::DesiredValue.GetValue() - PreviousValue) * Settings.Strength;
664 Объявляет — const NumericType PreviousVelocity = Velocity.GetValue();
666 Записывает в Velocity значение FMath::Lerp<NumericType>(PreviousVelocity, Force, U) * ScaleDown
667 Записывает в Super::InterpolatedValue значение PreviousValue + Velocity.GetValue() * LocalDeltaTime
669 Записывает в LastDeltaTime значение OverallDeltaTime
671 Если (Super::Equals(Super::DesiredValue.GetValue(), Super::InterpolatedValue.GetValue(), Super::Tolerance) && Super::Equals(Velocity.GetValue(), NumericType(0), Super::Tolerance))
674   Вызывает Super::SetValueAndStop(Super::DesiredValue.GetValue())
```

<a id="sym-1559468"></a>

## FAnalogCursor::FAnalogCursor

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 38 · prototype

```
FAnalogCursor::FAnalogCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554129)

<a id="sym-1559469"></a>

## FAnalogCursor::FAnalogCursor

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 39 · prototype

```
FAnalogCursor::FAnalogCursor(const FAnalogCursor &)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554130)

<a id="sym-1559470"></a>

## FAnalogCursor::~FAnalogCursor

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 42 · prototype

```
FAnalogCursor::~FAnalogCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554131)

Комментарий исходника

```
Dtor
```

<a id="sym-1559471"></a>

## FAnalogCursor::Tick

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 44 · prototype

```
void FAnalogCursor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554132)

<a id="sym-1559472"></a>

## FAnalogCursor::HandleKeyDownEvent

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 46 · prototype

```
bool FAnalogCursor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554133)

<a id="sym-1559473"></a>

## FAnalogCursor::HandleKeyUpEvent

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 47 · prototype

```
bool FAnalogCursor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554134)

<a id="sym-1559474"></a>

## FAnalogCursor::HandleAnalogInputEvent

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 48 · prototype

```
bool FAnalogCursor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554135)

<a id="sym-1559475"></a>

## FAnalogCursor::HandleMouseMoveEvent

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 49 · prototype

```
bool FAnalogCursor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554136)

<a id="sym-1559476"></a>

## FAnalogCursor::GetDebugName

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 50 · function

```
const TCHAR * FAnalogCursor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AnalogCursor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("AnalogCursor")
```

<a id="sym-1559477"></a>

## FAnalogCursor::GetOwnerUserIndex

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 53 · function

```
int32 FAnalogCursor::GetOwnerUserIndex() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-1559478"></a>

## FAnalogCursor::SetAcceleration

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 55 · prototype

```
void FAnalogCursor::SetAcceleration(float NewAcceleration)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554137)

<a id="sym-1559479"></a>

## FAnalogCursor::SetMaxSpeed

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 56 · prototype

```
void FAnalogCursor::SetMaxSpeed(float NewMaxSpeed)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554138)

<a id="sym-1559480"></a>

## FAnalogCursor::SetStickySlowdown

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 57 · prototype

```
void FAnalogCursor::SetStickySlowdown(float NewStickySlowdown)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554139)

<a id="sym-1559481"></a>

## FAnalogCursor::SetDeadZone

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 58 · prototype

```
void FAnalogCursor::SetDeadZone(float NewDeadZone)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554140)

<a id="sym-1559482"></a>

## FAnalogCursor::SetMode

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 59 · prototype

```
void FAnalogCursor::SetMode(AnalogCursorMode::Type NewMode)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554141)

<a id="sym-1559483"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 63 · prototype

```
bool FAnalogCursor::IsRelevantInput(const FInputEvent & InputEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554142)

<a id="sym-1559484"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 64 · prototype

```
bool FAnalogCursor::IsRelevantInput(const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554143)

<a id="sym-1559485"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 65 · prototype

```
bool FAnalogCursor::IsRelevantInput(const FAnalogInputEvent & AnalogInputEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554144)

<a id="sym-1559486"></a>

## FAnalogCursor::IsRelevantInput

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 66 · prototype

```
bool FAnalogCursor::IsRelevantInput(const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554145)

<a id="sym-1559487"></a>

## FAnalogCursor::GetAnalogValues

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 69 · function

```
const FVector2D & FAnalogCursor::GetAnalogValues(EAnalogStick Stick=EAnalogStick::Left) const
```

Границы Ctags · строки 69–72

```
71 Возвращает AnalogValues[ static_cast< uint8 >( Stick ) ]
```

<a id="sym-1559488"></a>

## FAnalogCursor::ClearAnalogValues

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 75 · prototype

```
void FAnalogCursor::ClearAnalogValues()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554146)

Комментарий исходника

```
Set the cached analog stick declinations to 0
```

<a id="sym-1559489"></a>

## FAnalogCursor::UpdateCursorPosition

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 79 · prototype

```
void FAnalogCursor::UpdateCursorPosition(FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor,const FVector2D & NewPosition,bool bForce=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554147)

Комментарий исходника

```
Handles updating the cursor position and processing a Mouse Move Event
```

<a id="sym-1559490"></a>

## FAnalogCursor::UpdateCursorPosition

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 81 · prototype

```
void FAnalogCursor::UpdateCursorPosition(FSlateApplication & SlateApp,TSharedRef<FSlateUser> SlateUser,const FVector2D & NewPosition,bool bForce=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554148)

<a id="sym-1559491"></a>

## FAnalogCursor::CalculateTickedCursorPosition

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 83 · prototype

```
FVector2D FAnalogCursor::CalculateTickedCursorPosition(const float DeltaTime,FSlateApplication & SlateApp,TSharedPtr<FSlateUser> SlateUser)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554149)

<a id="sym-1559492"></a>

## FAnalogCursor::GetAnalogValue

Source/Runtime/Slate/Public/Framework/Application/AnalogCursor.h, строка 100 · function

```
FVector2D & FAnalogCursor::GetAnalogValue(EAnalogStick Stick)
```

Границы Ctags · строки 100–103

```
102 Возвращает AnalogValues[ static_cast< uint8 >( Stick ) ]
```

<a id="sym-1559493"></a>

## FGestureDetector::IsGestureSupported

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 33 · prototype

```
bool FGestureDetector::IsGestureSupported(EGestureEvent Gesture)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554150)

Комментарий исходника

```
Call to determine if the gesture is supported by the gesture detector.
```

<a id="sym-1559494"></a>

## FGestureDetector::OnTouchStarted

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 35 · prototype

```
void FGestureDetector::OnTouchStarted(int32 TouchIndex,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554151)

<a id="sym-1559495"></a>

## FGestureDetector::OnTouchEnded

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 36 · prototype

```
void FGestureDetector::OnTouchEnded(int32 TouchIndex,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554152)

<a id="sym-1559496"></a>

## FGestureDetector::OnTouchMoved

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 37 · prototype

```
void FGestureDetector::OnTouchMoved(int32 TouchIndex,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554153)

<a id="sym-1559497"></a>

## FGestureDetector::GenerateGestures

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 42 · prototype

```
void FGestureDetector::GenerateGestures(FGenericApplicationMessageHandler & MessageHandler,const TBitArray<FDefaultBitArrayAllocator> & EnabledGestures)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554154)

Комментарий исходника

```
Generates gesture messages for all enabled gestures.
```

<a id="sym-1559498"></a>

## FGestureDetector::FLongPressData::FLongPressData

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 50 · function

```
FGestureDetector::FLongPressData::FLongPressData()
```

AST · строки 50–54

```
51 Инициализирует — : Time() , Location(0, 0)
53 Пустое тело функции.
```

<a id="sym-1559499"></a>

## FGestureDetector::FLongPressData::Reset

Source/Runtime/Slate/Public/Framework/Application/GestureDetector.h, строка 56 · function

```
void FGestureDetector::FLongPressData::Reset()
```

AST · строки 56–60

```
58 Вызывает Time.Reset()
59 Записывает в Location значение FVector2D(0, 0)
```

<a id="sym-1559500"></a>

## IInputProcessor::IInputProcessor

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 20 · function

```
IInputProcessor::IInputProcessor()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1559501"></a>

## IInputProcessor::~IInputProcessor

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 21 · prototype

```
IInputProcessor::~IInputProcessor()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559502"></a>

## IInputProcessor::Tick

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 23 · prototype

```
void IInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559503"></a>

## IInputProcessor::HandleKeyDownEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 26 · function

```
bool IInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1559504"></a>

## IInputProcessor::HandleKeyUpEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 29 · function

```
bool IInputProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1559505"></a>

## IInputProcessor::HandleAnalogInputEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 32 · function

```
bool IInputProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1559506"></a>

## IInputProcessor::HandleMouseMoveEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 35 · function

```
bool IInputProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-1559507"></a>

## IInputProcessor::HandleMouseButtonDownEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 38 · function

```
bool IInputProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1559508"></a>

## IInputProcessor::HandleMouseButtonUpEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 41 · function

```
bool IInputProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1559509"></a>

## IInputProcessor::HandleMouseButtonDoubleClickEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 44 · function

```
bool IInputProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1559510"></a>

## IInputProcessor::HandleMouseWheelOrGestureEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 47 · function

```
bool IInputProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1559511"></a>

## IInputProcessor::HandleMotionDetectedEvent

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 50 · function

```
bool IInputProcessor::HandleMotionDetectedEvent(FSlateApplication & SlateApp,const FMotionEvent & MotionEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1559512"></a>

## IInputProcessor::GetDebugName

Source/Runtime/Slate/Public/Framework/Application/IInputProcessor.h, строка 53 · function

```
const TCHAR * IInputProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TEXT("")
```

<a id="sym-1559513"></a>

## IMenu::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 17 · prototype

```
IMenu::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMenuDismissed,TSharedRef<IMenu>)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMenuDismissed,TSharedRef<IMenu>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1559514"></a>

## IMenu::~IMenu

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 19 · prototype

```
IMenu::~IMenu()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559515"></a>

## IMenu::GetPopupMethod

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 20 · prototype

```
EPopupMethod IMenu::GetPopupMethod() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559516"></a>

## IMenu::GetParentWindow

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 21 · prototype

```
TSharedPtr<SWindow> IMenu::GetParentWindow() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559517"></a>

## IMenu::GetOwnedWindow

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 22 · prototype

```
TSharedPtr<SWindow> IMenu::GetOwnedWindow() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559518"></a>

## IMenu::GetContent

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 23 · prototype

```
TSharedPtr<SWidget> IMenu::GetContent() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559519"></a>

## IMenu::GetOnMenuDismissed

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 24 · prototype

```
FOnMenuDismissed & IMenu::GetOnMenuDismissed()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559520"></a>

## IMenu::UsingApplicationMenuStack

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 25 · prototype

```
bool IMenu::UsingApplicationMenuStack() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559521"></a>

## IMenu::Dismiss

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 26 · prototype

```
void IMenu::Dismiss()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559522"></a>

## IMenuHost::GetMenuWindow

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 32 · prototype

```
TSharedPtr<SWindow> IMenuHost::GetMenuWindow() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559523"></a>

## IMenuHost::OnMenuDismissed

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 33 · prototype

```
void IMenuHost::OnMenuDismissed()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559524"></a>

## IMenuHost::UsingApplicationMenuStack

Source/Runtime/Slate/Public/Framework/Application/IMenu.h, строка 34 · prototype

```
bool IMenuHost::UsingApplicationMenuStack() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559525"></a>

## IPlatformTextField::~IPlatformTextField

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 19 · prototype

```
IPlatformTextField::~IPlatformTextField()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559526"></a>

## IPlatformTextField::ShowVirtualKeyboard

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 21 · prototype

```
void IPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559527"></a>

## IPlatformTextField::AllowMoveCursor

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 22 · function

```
bool IPlatformTextField::AllowMoveCursor()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1559528"></a>

## IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 24 · prototype

```
bool IPlatformTextField::ShouldUseVirtualKeyboardAutocorrect(TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554155)

<a id="sym-1559529"></a>

## IPlatformTextFieldFactory::TryCreateInstance

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 36 · prototype

```
UE_API TUniquePtr<IPlatformTextField> IPlatformTextFieldFactory::TryCreateInstance()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554156)

<a id="sym-1559530"></a>

## IPlatformTextFieldFactory::CreateInstance

Source/Runtime/Slate/Public/Framework/Application/IPlatformTextField.h, строка 38 · prototype

```
TUniquePtr<IPlatformTextField> IPlatformTextFieldFactory::CreateInstance()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559531"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 12 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FAccessSourceCode,const FString &,int32,int32)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAccessSourceCode,const FString &,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1559532"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAccessAsset,UObject *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAccessAsset,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1559533"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAccessDebugObject,UObject *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAccessDebugObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1559534"></a>

## IWidgetReflector::OnEventProcessed

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 28 · function

```
void IWidgetReflector::OnEventProcessed(const FInputEvent & Event,const FReplyBase & InReply)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1559535"></a>

## IWidgetReflector::OnWidgetPicked

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 33 · prototype

```
void IWidgetReflector::OnWidgetPicked()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559536"></a>

## IWidgetReflector::IsShowingFocus

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 40 · prototype

```
bool IWidgetReflector::IsShowingFocus() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559537"></a>

## IWidgetReflector::IsInPickingMode

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 47 · prototype

```
bool IWidgetReflector::IsInPickingMode() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559538"></a>

## IWidgetReflector::IsVisualizingLayoutUnderCursor

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 54 · prototype

```
bool IWidgetReflector::IsVisualizingLayoutUnderCursor() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559539"></a>

## IWidgetReflector::Visualize

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 66 · prototype

```
int32 IWidgetReflector::Visualize(const FWidgetPath & InWidgetsToVisualize,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559540"></a>

## IWidgetReflector::VisualizeCursorAndKeys

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 70 · function

```
int32 IWidgetReflector::VisualizeCursorAndKeys(FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 70–70

```
70 Возвращает LayerId
```

<a id="sym-1559541"></a>

## IWidgetReflector::SetWidgetsToVisualize

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 77 · prototype

```
void IWidgetReflector::SetWidgetsToVisualize(const FWidgetPath & InWidgetsToVisualize)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559542"></a>

## IWidgetReflector::SetSourceAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 82 · prototype

```
void IWidgetReflector::SetSourceAccessDelegate(FAccessSourceCode InDelegate)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559543"></a>

## IWidgetReflector::SetAssetAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 87 · prototype

```
void IWidgetReflector::SetAssetAccessDelegate(FAccessAsset InDelegate)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559544"></a>

## IWidgetReflector::SetDebugObjectAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 92 · prototype

```
void IWidgetReflector::SetDebugObjectAccessDelegate(FAccessDebugObject InDelegate)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559545"></a>

## IWidgetReflector::ReflectorNeedsToDrawIn

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 99 · prototype

```
bool IWidgetReflector::ReflectorNeedsToDrawIn(TSharedRef<SWindow> ThisWindow) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559546"></a>

## IWidgetReflector::~IWidgetReflector

Source/Runtime/Slate/Public/Framework/Application/IWidgetReflector.h, строка 104 · prototype

```
IWidgetReflector::~IWidgetReflector()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559547"></a>

## FPopupTransitionEffect::FPopupTransitionEffect

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 57 · function

```
FPopupTransitionEffect::FPopupTransitionEffect(const ESlideDirection InitSlideDirection)
```

AST · строки 57–59

```
58 Инициализирует — : SlideDirection(InitSlideDirection)
59 Пустое тело функции.
```

<a id="sym-1559548"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 62 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMenuDestroyed,const TSharedRef<IMenu> & InMenu)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMenuDestroyed,const TSharedRef<IMenu> & InMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1559549"></a>

## FMenuStack::FMenuStack

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 76 · function

```
FMenuStack::FMenuStack()
```

AST · строки 76–78

```
77 Инициализирует — : bHostWindowGuard(false)
78 Пустое тело функции.
```

<a id="sym-1559550"></a>

## FMenuStack::Push

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 95 · prototype

```
TSharedRef<IMenu> FMenuStack::Push(const FWidgetPath & InOwnerPath,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately=true,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize=FVector2f::ZeroVector,TOptional<EPopupMethod> InMethod=TOptional<EPopupMethod> (),const bool bIsCollapsedByParent=true,const bool bEnablePerPixelTransparency=false,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554202)

Комментарий исходника

```
Pushes a new menu onto the stack. The widget path will be searched for existing menus and the new menu will be parented appropriately.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InOwnerPath			The widget path for the parent widget of this menu.
@param InContent				The menu's content
@param SummonLocation		Location in screen-space where the menu should appear
@param TransitionEffect		Animation to use when the popup appears
@param bFocusImmediately		Should the popup steal focus when shown?
@param SummonLocationSize	An optional size around the summon location which describes an area in which the menu may not appear
@param InMethod				An optional popup method that will override the default method for the widgets in InOwnerPath
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
@param bEnablePerPixelTransparency Does the menu's content require per pixel transparency?
@param FocusUserIndex		The index of the user that should focus the menu. INDEX_NONE for all users.
```

<a id="sym-1559551"></a>

## FMenuStack::Push

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 111 · prototype

```
TSharedRef<IMenu> FMenuStack::Push(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately=true,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize=FVector2f::ZeroVector,const bool bIsCollapsedByParent=true,const bool bEnablePerPixelTransparency=false,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554204)

Комментарий исходника

```
Pushes a new child menu onto the stack.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InParentMenu			The parent menu for this menu
@param InContent				The menu's content
@param SummonLocation		Location in screen-space where the menu should appear
@param TransitionEffect		Animation to use when the popup appears
@param bFocusImmediately		Should the popup steal focus when shown?
@param SummonLocationSize	An optional size around the summon location which describes an area in which the menu may not appear
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
@param bEnablePerPixelTransparency Does the menu's content require per pixel transparency?
@param FocusUserIndex		The index of the user that should focus the menu. INDEX_NONE for all users.
```

<a id="sym-1559552"></a>

## FMenuStack::PushHosted

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 125 · prototype

```
TSharedRef<IMenu> FMenuStack::PushHosted(const FWidgetPath & InOwnerPath,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554205)

Комментарий исходника

```
Pushes a new menu onto the stack that is drawn by an external host widget.
The widget path will be searched for existing menus and the new menu will be parented appropriately.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InOwnerPath			The widget path for the parent widget of this menu
@param InMenuHost			The host widget that draws the menu's content
@param InContent				The menu's content
@param OutWrappedContent		Returns the InContent wrapped with widgets needed by the menu stack system. This is what should be drawn by the host after this call.
@param TransitionEffect		Animation to use when the popup appears
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
```

<a id="sym-1559553"></a>

## FMenuStack::PushHosted

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 138 · prototype

```
TSharedRef<IMenu> FMenuStack::PushHosted(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554206)

Комментарий исходника

```
Pushes a new child menu onto the stack that is drawn by an external host widget.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InParentMenu			The parent menu for this menu
@param InMenuHost			The host widget that draws the menu's content
@param InContent				The menu's content
@param OutWrappedContent		Returns the InContent wrapped with widgets needed by the menu stack system. This is what should be drawn by the host after this call.
@param TransitionEffect		Animation to use when the popup appears
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
```

<a id="sym-1559554"></a>

## FMenuStack::DismissFrom

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 146 · prototype

```
void FMenuStack::DismissFrom(const TSharedPtr<IMenu> & InFromMenu)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554213)

Комментарий исходника

```
Dismisses the menu stack including InFromMenu and all its child menus
Dismisses in reverse order (children first)

@param InFromMenu		The menu to remove along with its children
```

<a id="sym-1559555"></a>

## FMenuStack::DismissAll

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 151 · prototype

```
void FMenuStack::DismissAll()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554214)

Комментарий исходника

```
Dismisses the entire menu stack
```

<a id="sym-1559556"></a>

## FMenuStack::OnWindowDestroyed

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 158 · prototype

```
void FMenuStack::OnWindowDestroyed(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554221)

Комментарий исходника

```
Called by the application when any window is destroyed.

@param InWindow	The window that was destroyed
```

<a id="sym-1559557"></a>

## FMenuStack::OnWindowActivated

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 165 · prototype

```
void FMenuStack::OnWindowActivated(TSharedRef<SWindow> ActivatedWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554222)

Комментарий исходника

```
Notifies the stack that a new window was activated.  The menu stack will be dismissed if the activated window is not a menu in the stack

@param ActivatedWindow	The window that was just activated
```

<a id="sym-1559558"></a>

## FMenuStack::FindMenuFromWindow

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 175 · prototype

```
TSharedPtr<IMenu> FMenuStack::FindMenuFromWindow(TSharedRef<SWindow> InWindow) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554223)

Комментарий исходника

```
Finds a menu in the stack that owns InWindow.
Although this method isn't deprecated, it is intended for private use inside FMenuStack
and its use as a public method should be avoided. Menus should be identified in client code as IMenu interfaces.

@param	InWindow	The window to look for
@return	The menu in the stack that owns InWindow, or an invalid ptr if not found
```

<a id="sym-1559559"></a>

## FMenuStack::FindMenuInWidgetPath

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 184 · prototype

```
TSharedPtr<IMenu> FMenuStack::FindMenuInWidgetPath(const FWidgetPath & PathToQuery) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554220)

Комментарий исходника

```
Searches from bottom to top of the widget path for a menu in the stack.
If the widget at the end of PathToQuery is inside a menu, there will be a menu content wrapper widget in the path.

@param	PathToQuery		The widget path to search for a menu
@return	The menu in the stack that contains the widget at the end of PathToQuery, or an invalid ptr if not found
```

<a id="sym-1559560"></a>

## FMenuStack::GetToolTipForceFieldRect

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 194 · prototype

```
bool FMenuStack::GetToolTipForceFieldRect(const TSharedRef<IMenu> & InMenu,const FWidgetPath & InPathContainingMenu,FSlateRect & OutSlateRect) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554225)

Комментарий исходника

```
Called by the application when showing tooltips. It prevents tooltips from drawing over menu items. If the resulting bool is false, the resulting OutSlateRect will be [0,0,0,0] and should not be used.

@param InMenu				A menu in the stack, used to generate the force field rect
@param InPathContainingMenu	A widget path containing InMenu. This could be generated but the application has the path so it helps performance to pass it in here.
@param OutSlateRect			The output rectangle enclosing the menu's children (created from the clipping rects in the geometry in PathContainingMenu)
@return						A bool indicating whether a solution was found. If false, the resulting OutSlateRect will be [0,0,0,0] and should not be used.
```

<a id="sym-1559561"></a>

## FMenuStack::GetHostWindow

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 199 · prototype

```
TSharedPtr<SWindow> FMenuStack::GetHostWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554228)

Комментарий исходника

```
@return	Returns the window that is the parent of everything in the stack, if any. If the stack is empty, returns an invalid ptr.
```

<a id="sym-1559562"></a>

## FMenuStack::GetHostWidget

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 204 · prototype

```
TSharedPtr<SWidget> FMenuStack::GetHostWidget() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554229)

Комментарий исходника

```
@return	Returns the widget that is the parent widget that initially created the menu in the stack
```

<a id="sym-1559563"></a>

## FMenuStack::HasMenus

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 209 · prototype

```
bool FMenuStack::HasMenus() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554226)

Комментарий исходника

```
@return	True if the stack has one or more menus in it, false if it is empty.
```

<a id="sym-1559564"></a>

## FMenuStack::HasOpenSubMenus

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 214 · prototype

```
bool FMenuStack::HasOpenSubMenus(TSharedPtr<IMenu> InMenu) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554227)

Комментарий исходника

```
@return Returns whether the menu has child menus. If the menu isn't in the stack, returns false.
```

<a id="sym-1559565"></a>

## FMenuStack::OnMenuDestroyedEvent

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 217 · function

```
FOnMenuDestroyed & FMenuStack::OnMenuDestroyedEvent()
```

Границы Ctags · строки 217–217

```
217 Возвращает MenuDestroyedEvent
```

<a id="sym-1559566"></a>

## FMenuStack::QueryPopupMethod

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 227 · prototype

```
FPopupMethodReply FMenuStack::QueryPopupMethod(const FWidgetPath & PathToQuery)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554212)

Комментарий исходника

```
Queries the widgets in the path for a menu popup method.

@param	PathToQuery	The path to query

@return	The popup method chosen by a widget in the path. Defaults to EPopupMethod::CreateNewWindow if no widgets in the path have a preference.
```

<a id="sym-1559567"></a>

## FMenuStack::DismissInternal

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 234 · prototype

```
void FMenuStack::DismissInternal(int32 FirstStackIndexToRemove)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554215)

Комментарий исходника

```
Called by public Dismiss methods. Dismisses all menus in the stack from FirstStackIndexToRemove and below.

@param	FirstStackIndexToRemove	Index into the stack from which menus are dismissed.
```

<a id="sym-1559568"></a>

## FMenuStack::SetHostPath

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 239 · prototype

```
void FMenuStack::SetHostPath(const FWidgetPath & InOwnerPath)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554216)

Комментарий исходника

```
Handles changes to the owner path, potentially locating and establishing the new host. Makes sure overlay slots are added/removed as appropriate.
```

<a id="sym-1559569"></a>

## FMenuStack::OnMenuDestroyed

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 246 · prototype

```
void FMenuStack::OnMenuDestroyed(TSharedRef<IMenu> InMenu)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554217)

Комментарий исходника

```
Callback method called by all menus when they are dismissed.  Handles changes to the stack state when a menu is destroyed.

@param	InMenu	The menu that was destroyed.
```

<a id="sym-1559570"></a>

## FMenuStack::OnMenuContentLostFocus

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 253 · prototype

```
void FMenuStack::OnMenuContentLostFocus(const FWidgetPath & InFocussedPath)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554218)

Комментарий исходника

```
Callback method called by all menus when they lose focus.  Handles dismissing menus that have lost focus.

@param	InFocussedPath	The new focus path.
```

<a id="sym-1559571"></a>

## FMenuStack::WrapContent

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 263 · prototype

```
TSharedRef<SWidget> FMenuStack::WrapContent(TSharedRef<SWidget> InContent,FOptionalSize OptionalMinWidth=FOptionalSize (),FOptionalSize OptionalMinHeight=FOptionalSize (),bool bShouldShowBackground=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554219)

Комментарий исходника

```
Called by all menus during creation. Handles wrapping content in SMenuContentWrapper that acts as a marker in widget paths and in a box that sets minimum size.

@param	InContent			The unwrapped content.
@param	OptionalMinWidth	Optional minimum width for the wrapped content.
@param	OptionalMinHeight	Optional minimum height for the wrapped content.
@param	bShouldShowBackground	Whether the menu wrapper should put a background behind the content.
```

<a id="sym-1559572"></a>

## FMenuStack::FPrePushArgs::FPrePushArgs

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 268 · function

```
FMenuStack::FPrePushArgs::FPrePushArgs()
```

AST · строки 268–268

```
268 Инициализирует — : TransitionEffect(FPopupTransitionEffect::None)
268 Пустое тело функции.
```

<a id="sym-1559573"></a>

## FMenuStack::PrePush

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 300 · prototype

```
FPrePushResults FMenuStack::PrePush(const FPrePushArgs & InArgs)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554208)

Комментарий исходника

```
This is the pre-push stage of menu creation.
It is responsible for wrapping content and calculating menu positioning. This stage is not used by "hosted" menus.

@param	InArgs	Pre-push options.

@return			Pre-push results.
```

<a id="sym-1559574"></a>

## FMenuStack::PushInternal

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 316 · prototype

```
TSharedRef<IMenu> FMenuStack::PushInternal(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,FSlateRect Anchor,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554207)

Комментарий исходника

```
This is the common code used during menu creation. This stage is not used by "hosted" menus.
It handles pre-push, actual menu creation and post-push stack updates.

@param InParentMenu			The parent menu for this menu
@param InContent				The menu's content
@param Anchor				The anchor location for the menu (rect around the parent widget that is summoning the menu)
@param TransitionEffect		Animation to use when the popup appears
@param bFocusImmediately		Should the popup steal focus when shown?
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
@param FocusUserIndex		The index of the user that should focus the menu. INDEX_NONE for all users.

@return			The newly created menu.
```

<a id="sym-1559575"></a>

## FMenuStack::PushNewWindow

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 328 · prototype

```
TSharedRef<FMenuBase> FMenuStack::PushNewWindow(TSharedPtr<IMenu> InParentMenu,const FPrePushResults & InPrePushResults,const bool bEnablePerPixelTransparency,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554209)

Комментарий исходника

```
This is the actual menu object creation method for FMenuInWindow menus.
It creates a new SWindow and new FMenuInWindow that uses it.

@param InParentMenu			The parent menu for this menu
@param InPrePushResults		The results of the pre-push stage
@param FocusUserIndex		The index of the user that should focus the window. INDEX_NONE for all users.

@return			The newly created FMenuInWindow menu.
```

<a id="sym-1559576"></a>

## FMenuStack::PushPopup

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 340 · prototype

```
TSharedRef<FMenuBase> FMenuStack::PushPopup(TSharedPtr<IMenu> InParentMenu,const FPrePushResults & InPrePushResults,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554210)

Комментарий исходника

```
This is the actual menu object creation method for FMenuInPopup menus.
It creates a new FMenuInWindow and adds it into the overlay layer on the host window.

@param InParentMenu			The parent menu for this menu
@param InPrePushResults		The results of the pre-push stage
@param FocusUserIndex		The index of the user that should focus the popup. INDEX_NONE for all users.

@return			The newly created FMenuInPopup menu.
```

<a id="sym-1559577"></a>

## FMenuStack::PostPush

Source/Runtime/Slate/Public/Framework/Application/MenuStack.h, строка 351 · prototype

```
void FMenuStack::PostPush(TSharedPtr<IMenu> InParentMenu,TSharedRef<FMenuBase> InMenu,EShouldThrottle ShouldThrottle,bool bInInsertAfterDismiss=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554211)

Комментарий исходника

```
This is the post-push stage of menu creation.
It is responsible for updating the stack with the new menu and removing any that it replaces.

@param InParentMenu         The parent menu for this menu
@param InMenu               A newly created menu
@param ShouldThrottle       Should pushing this menu enable throttling of the engine for a more responsive UI
@param bInInsertAfterDismiss	Avoid unwanted delete due to dismissing another menu causing all menus in stack to be dismissed
```

<a id="sym-1559578"></a>

## FAnalogNavigationKey::FAnalogNavigationKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 19 · function

```
FAnalogNavigationKey::FAnalogNavigationKey(const FKey & InKey,const EUINavigation InNavDir)
```

AST · строки 19–22

```
20 Инициализирует — : AnalogKey(InKey) , NavigationDir(InNavDir)
22 Пустое тело функции.
```

<a id="sym-1559579"></a>

## FAnalogNavigationKey::operator ==

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 24 · function

```
bool FAnalogNavigationKey::operator ==(const FAnalogNavigationKey & Rhs) const
```

AST · строки 24–28

```
26 Возвращает AnalogKey == Rhs.AnalogKey && NavigationDir == Rhs.NavigationDir
```

<a id="sym-1559580"></a>

## GetTypeHash

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 30 · function

```
uint32 GetTypeHash(const FAnalogNavigationKey & InAnalogNavKey)
```

AST · строки 30–35

```
32 Объявляет — const uint32 KeyHash = GetTypeHash(InAnalogNavKey.AnalogKey);
33 Объявляет — const uint32 NavDirHash = GetTypeHash(InAnalogNavKey.NavigationDir);
34 Возвращает HashCombine(KeyHash, NavDirHash)
```

<a id="sym-1559581"></a>

## FAnalogNavigationState::FAnalogNavigationState

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 43 · function

```
FAnalogNavigationState::FAnalogNavigationState()
```

AST · строки 43–47

```
44 Инициализирует — : LastNavigationTime(0) , Repeats(0)
46 Пустое тело функции.
```

<a id="sym-1559582"></a>

## FNavigationConfig::FNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 64 · prototype

```
FNavigationConfig::FNavigationConfig()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554230)

Комментарий исходника

```
ctor
```

<a id="sym-1559583"></a>

## FNavigationConfig::~FNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 66 · prototype

```
FNavigationConfig::~FNavigationConfig()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554231)

Комментарий исходника

```
dtor
```

<a id="sym-1559584"></a>

## FNavigationConfig::GetNavigationDirectionFromKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 69 · prototype

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554235)

Комментарий исходника

```
Gets the navigation direction from a given key event.
```

<a id="sym-1559585"></a>

## FNavigationConfig::GetNavigationDirectionFromAnalog

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 71 · prototype

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554236)

Комментарий исходника

```
Gets the navigation direction from a given analog event.
```

<a id="sym-1559586"></a>

## FNavigationConfig::OnRegister

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 74 · prototype

```
void FNavigationConfig::OnRegister()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554232)

Комментарий исходника

```
Called when the navigation config is registered with Slate Application
```

<a id="sym-1559587"></a>

## FNavigationConfig::OnUnregister

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 76 · prototype

```
void FNavigationConfig::OnUnregister()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554233)

Комментарий исходника

```
Called when the navigation config is registered with Slate Application
```

<a id="sym-1559588"></a>

## FNavigationConfig::OnUserRemoved

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 78 · prototype

```
void FNavigationConfig::OnUserRemoved(int32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554234)

Комментарий исходника

```
Notified when users are removed from the system, good chance to clean up any user specific state.
```

<a id="sym-1559589"></a>

## FNavigationConfig::OnNavigationChangedFocus

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 81 · function

```
void FNavigationConfig::OnNavigationChangedFocus(TSharedPtr<SWidget> OldWidget,TSharedPtr<SWidget> NewWidget,FFocusEvent FocusEvent)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1559590"></a>

## FNavigationConfig::GetNavigationActionFromKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 84 · prototype

```
EUINavigationAction FNavigationConfig::GetNavigationActionFromKey(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554239)

Комментарий исходника

```
Returns the navigation action corresponding to a key event. This version will handle multiple users correctly
```

<a id="sym-1559591"></a>

## FNavigationConfig::GetNavigationActionForKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 87 · prototype

```
EUINavigationAction FNavigationConfig::GetNavigationActionForKey(const FKey & InKey) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554240)

<a id="sym-1559592"></a>

## FNavigationConfig::ToString

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 90 · prototype

```
FString FNavigationConfig::ToString() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554241)

Комментарий исходника

```
Simplification of config as string
```

<a id="sym-1559593"></a>

## FNavigationConfig::IsAnalogEventBeyondNavigationThreshold

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 93 · prototype

```
bool FNavigationConfig::IsAnalogEventBeyondNavigationThreshold(const FAnalogInputEvent & InAnalogEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554242)

Комментарий исходника

```
Returns whether the analog event is beyond the navigation thresholds set in this config.
```

<a id="sym-1559594"></a>

## FNavigationConfig::GetRepeatRateForPressure

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 127 · prototype

```
float FNavigationConfig::GetRepeatRateForPressure(float InPressure,int32 InRepeats) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554238)

Комментарий исходника

```
Gets the repeat rate of the navigation based on the current pressure being applied.  The idea being
that if the user moves the stick a little, we would navigate slowly, if they move it a lot, we would
repeat the navigation often.
```

<a id="sym-1559595"></a>

## FNavigationConfig::GetNavigationDirectionFromAnalogInternal

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 132 · prototype

```
EUINavigation FNavigationConfig::GetNavigationDirectionFromAnalogInternal(const FAnalogInputEvent & InAnalogEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554237)

Комментарий исходника

```
Gets the navigation direction from the analog internally.
```

<a id="sym-1559596"></a>

## FNavigationConfig::IsAnalogHorizontalKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 134 · function

```
bool FNavigationConfig::IsAnalogHorizontalKey(const FKey & InKey) const
```

Результат определяет оператор == для левого операнда InKey и правого операнда AnalogHorizontalKey.

AST · строки 134–134

```
134 Возвращает InKey == AnalogHorizontalKey
```

<a id="sym-1559597"></a>

## FNavigationConfig::IsAnalogVerticalKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 135 · function

```
bool FNavigationConfig::IsAnalogVerticalKey(const FKey & InKey) const
```

Результат определяет оператор == для левого операнда InKey и правого операнда AnalogVerticalKey.

AST · строки 135–135

```
135 Возвращает InKey == AnalogVerticalKey
```

<a id="sym-1559598"></a>

## FNullNavigationConfig::FNullNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 146 · function

```
FNullNavigationConfig::FNullNavigationConfig()
```

AST · строки 146–151

```
148 Записывает в bTabNavigation значение false
149 Записывает в bKeyNavigation значение false
150 Записывает в bAnalogNavigation значение false
```

<a id="sym-1559599"></a>

## FTwinStickNavigationConfig::FTwinStickNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 158 · prototype

```
FTwinStickNavigationConfig::FTwinStickNavigationConfig()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554243)

<a id="sym-1559600"></a>

## FTwinStickNavigationConfig::IsAnalogHorizontalKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 161 · prototype

```
bool FTwinStickNavigationConfig::IsAnalogHorizontalKey(const FKey & InKey) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554244)

<a id="sym-1559601"></a>

## FTwinStickNavigationConfig::IsAnalogVerticalKey

Source/Runtime/Slate/Public/Framework/Application/NavigationConfig.h, строка 162 · prototype

```
bool FTwinStickNavigationConfig::IsAnalogVerticalKey(const FKey & InKey) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554245)

<a id="sym-1559602"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 43 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-1559603"></a>

## SAppIconWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 51 · function

```
SAppIconWidget::SLATE_BEGIN_ARGS(SAppIconWidget)
```

AST · строки 51–55

```
52 Инициализирует — : _IconColorAndOpacity( FLinearColor::White )
54 Записывает в _AccessibleText значение NSLOCTEXT("AppIconWidget", "System", "System Menu")
```

<a id="sym-1559604"></a>

## SAppIconWidget::SLATE_ATTRIBUTE

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 58 · function

```
SAppIconWidget::SLATE_ATTRIBUTE(FSlateColor,IconColorAndOpacity)
```

Границы Ctags · строки 58–77

```
64 Вызывает SetCanTick(false)
66 Записывает в IconImage значение FSlateApplicationBase::Get().MakeImage( FSlateApplicationBase::Get().GetAppIcon(), Args._IconColorAndOpacity, EVisibility::HitTestInvisible )
72 Операция — this->ChildSlot .Padding(FAppStyle::Get().GetMargin("AppIconPadding")) [ IconImage.ToSharedRef() ]
```

<a id="sym-1559605"></a>

## SAppIconWidget::SetIcon

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 79 · function

```
void SAppIconWidget::SetIcon(const FSlateBrush * InIcon,const FMargin & InIconPadding)
```

AST · строки 79–83

```
81 Вызывает ChildSlot.Padding(InIconPadding)
82 Вызывает IconImage->SetImage(InIcon)
```

<a id="sym-1559606"></a>

## SAppIconWidget::GetWindowZoneOverride

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 85 · function

```
EWindowZone::Type SAppIconWidget::GetWindowZoneOverride() const
```

AST · строки 85–89

```
88 Возвращает EWindowZone::SysMenu
```

<a id="sym-1559607"></a>

## SWindowTitleBar::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 105 · function

```
SWindowTitleBar::SLATE_BEGIN_ARGS(SWindowTitleBar)
```

AST · строки 105–108

```
106 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window")) , _ShowAppIcon(true)
108 Пустое тело функции.
```

<a id="sym-1559608"></a>

## SWindowTitleBar::Construct

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 125 · prototype

```
void SWindowTitleBar::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InWindow,const TSharedPtr<SWidget> & InCenterContent,EHorizontalAlignment InCenterContentAlignment)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554246)

Комментарий исходника

```
Creates and initializes a new window title bar widget.

@param InArgs The construction arguments.
@param InWindow The window to create the title bar for.
@param InCenterContent The content for the title bar's center area.
@param CenterContentAlignment The horizontal alignment of the center content.
```

<a id="sym-1559609"></a>

## SWindowTitleBar::GetWindowZoneOverride

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 127 · function

```
EWindowZone::Type SWindowTitleBar::GetWindowZoneOverride() const
```

AST · строки 127–130

```
129 Возвращает EWindowZone::TitleBar
```

<a id="sym-1559610"></a>

## SWindowTitleBar::Flash

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 133 · prototype

```
void SWindowTitleBar::Flash()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554247)

Комментарий исходника

```
~ Begin IWindowTitleBar Interface
```

<a id="sym-1559611"></a>

## SWindowTitleBar::UpdateWindowMenu

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 134 · prototype

```
void SWindowTitleBar::UpdateWindowMenu(TSharedPtr<SWidget> MenuContent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554248)

<a id="sym-1559612"></a>

## SWindowTitleBar::UpdateBackgroundContent

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 135 · prototype

```
void SWindowTitleBar::UpdateBackgroundContent(TSharedPtr<SWidget> BackgroundContent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554249)

<a id="sym-1559613"></a>

## SWindowTitleBar::SetAllowMenuBar

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 136 · prototype

```
void SWindowTitleBar::SetAllowMenuBar(bool bInAllowMenuBar)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554250)

<a id="sym-1559614"></a>

## SWindowTitleBar::GetFlashValue

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 141 · function

```
float SWindowTitleBar::GetFlashValue() const
```

AST · строки 141–155

```
143 Если (TitleFlashSequence.IsPlaying())
145   Объявляет — float Lerp = TitleFlashSequence.GetLerp();
147   Объявляет — const float SinRateMultiplier = 2.0f * PI * SWindowTitleBarDefs::WindowFlashDuration * SWindowTitleBarDefs::WindowFlashFrequency;
148   Объявляет — float SinTerm = 0.5f * (FMath::Sin( Lerp * SinRateMultiplier ) + 1.0f);
150   Объявляет — float FadeTerm = 1.0f - Lerp;
152   Возвращает SinTerm * FadeTerm
154 Возвращает 0.0f
```

<a id="sym-1559615"></a>

## SWindowTitleBar::MakeTitleBarContentWidgets

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 163 · prototype

```
void SWindowTitleBar::MakeTitleBarContentWidgets(TSharedPtr<SWidget> & OutLeftContent,TSharedPtr<SWidget> & OutRightContent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554251)

Комментарий исходника

```
Creates widgets for this window's title bar area.

This is an advanced method, only for fancy windows that want to
override the look of the title area by arranging those widgets itself.
```

<a id="sym-1559616"></a>

## SWindowTitleBar::MakeTitleBarContent

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 173 · prototype

```
TSharedRef<SWidget> SWindowTitleBar::MakeTitleBarContent(TSharedPtr<SWidget> CenterContent,EHorizontalAlignment CenterContentAlignment)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554252)

Комментарий исходника

```
Creates the title bar's content.

@param CenterContent The content for the title bar's center area.
@param CenterContentAlignment The horizontal alignment of the center content.

@return The content widget.
```

<a id="sym-1559617"></a>

## SWindowTitleBar::GetWindowTitleContentColor

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 175 · function

```
FSlateColor SWindowTitleBar::GetWindowTitleContentColor() const
```

AST · строки 175–181

```
178 Объявляет — float Flash = GetFlashValue();
180 Возвращает FMath::Lerp(FLinearColor::White, FLinearColor::Black, Flash)
```

<a id="sym-1559618"></a>

## SWindowTitleBar::CloseButton_OnClicked

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 186 · prototype

```
FReply SWindowTitleBar::CloseButton_OnClicked()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554253)

Комментарий исходника

```
Callback for clicking the close button.
```

<a id="sym-1559619"></a>

## SWindowTitleBar::GetCloseImage

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 189 · prototype

```
const FSlateBrush * SWindowTitleBar::GetCloseImage() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554254)

Комментарий исходника

```
Callback for getting the image of the close button.
```

<a id="sym-1559620"></a>

## SWindowTitleBar::MaximizeRestoreButton_OnClicked

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 192 · prototype

```
FReply SWindowTitleBar::MaximizeRestoreButton_OnClicked()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554255)

Комментарий исходника

```
Callback for clicking the maximize button
```

<a id="sym-1559621"></a>

## SWindowTitleBar::GetMaximizeRestoreImage

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 195 · prototype

```
const FSlateBrush * SWindowTitleBar::GetMaximizeRestoreImage() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554256)

Комментарий исходника

```
Callback for getting the image of the maximize/restore button.
```

<a id="sym-1559622"></a>

## SWindowTitleBar::MinimizeButton_OnClicked

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 198 · prototype

```
FReply SWindowTitleBar::MinimizeButton_OnClicked()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554257)

Комментарий исходника

```
Callback for clicking the minimize button.
```

<a id="sym-1559623"></a>

## SWindowTitleBar::GetMinimizeImage

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 201 · prototype

```
const FSlateBrush * SWindowTitleBar::GetMinimizeImage() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554258)

Комментарий исходника

```
Callback for getting the image of the minimize button.
```

<a id="sym-1559624"></a>

## SWindowTitleBar::GetWindowTitlebackgroundImage

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 204 · prototype

```
const FSlateBrush * SWindowTitleBar::GetWindowTitlebackgroundImage() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554259)

Комментарий исходника

```
@return An appropriate resource for the window title background depending on whether the window is active
```

<a id="sym-1559625"></a>

## SWindowTitleBar::GetWindowFlashVisibility

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 206 · prototype

```
EVisibility SWindowTitleBar::GetWindowFlashVisibility() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554260)

<a id="sym-1559626"></a>

## SWindowTitleBar::GetWindowTitleAreaColor

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 208 · prototype

```
FSlateColor SWindowTitleBar::GetWindowTitleAreaColor() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554261)

<a id="sym-1559627"></a>

## SWindowTitleBar::HandleWindowTitleText

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 210 · prototype

```
FText SWindowTitleBar::HandleWindowTitleText() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554262)

<a id="sym-1559628"></a>

## SWindowTitleBar::GetMaximizeButtonToolTip

Source/Runtime/Slate/Public/Framework/Application/SWindowTitleBar.h, строка 212 · prototype

```
FText SWindowTitleBar::GetMaximizeButtonToolTip() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554263)

<a id="sym-1559629"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FQueryAccessSourceCode)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FQueryAccessSourceCode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1559630"></a>

## DECLARE_DELEGATE

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 56 · prototype

```
FModalWindowStackStarted DECLARE_DELEGATE(FModalWindowStackEnded)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FModalWindowStackEnded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1559631"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 61 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FDragDropCheckingOverride)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDragDropCheckingOverride). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1559632"></a>

## FPopupSupport::SendNotifications

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 73 · prototype

```
void FPopupSupport::SendNotifications(const FWidgetPath & WidgetsUnderCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554320)

Комментарий исходника

```
Given a WidgetPath that was clicked, send notifications to any subscribers that were not under the mouse.
i.e. Send the "Someone clicked outside me" notifications.
```

<a id="sym-1559633"></a>

## FPopupSupport::RegisterClickNotification

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 81 · prototype

```
FDelegateHandle FPopupSupport::RegisterClickNotification(const TSharedRef<SWidget> & NotifyWhenClickedOutsideMe,const FOnClickedOutside & InNotification)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554317)

Комментарий исходника

```
Register for a notification when the user clicks outside a specific widget.

@param NotifyWhenClickedOutsideMe    When the user clicks outside this widget, fire a notification.
@param InNotification                The notification to invoke.
```

<a id="sym-1559634"></a>

## FPopupSupport::UnregisterClickNotification

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 89 · prototype

```
void FPopupSupport::UnregisterClickNotification(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554319)

Комментарий исходника

```
NOTE: Only necessary if notification no longer desired.
      Stale notifications are cleaned up automatically.

Unregister the notification because it is no longer desired.
```

<a id="sym-1559635"></a>

## FPopupSupport::FClickSubscriber::FClickSubscriber

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 96 · function

```
FPopupSupport::FClickSubscriber::FClickSubscriber(const TSharedRef<SWidget> & DetectClicksOutsideThisWidget,const FOnClickedOutside & InNotification)
```

AST · строки 96–99

```
97 Инициализирует — : DetectClicksOutsideMe( DetectClicksOutsideThisWidget ) , Notification( InNotification )
99 Пустое тело функции.
```

<a id="sym-1559636"></a>

## FPopupSupport::FClickSubscriber::ShouldKeep

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 101 · function

```
bool FPopupSupport::FClickSubscriber::ShouldKeep() const
```

AST · строки 101–104

```
103 Возвращает DetectClicksOutsideMe.IsValid() && Notification.IsBound()
```

<a id="sym-1559637"></a>

## ISlateInputManager::~ISlateInputManager

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 123 · prototype

```
ISlateInputManager::~ISlateInputManager()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1559638"></a>

## ISlateInputManager::GetUserIndexForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 125 · prototype

```
int32 ISlateInputManager::GetUserIndexForMouse() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559639"></a>

## ISlateInputManager::GetUserIndexForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 126 · prototype

```
int32 ISlateInputManager::GetUserIndexForKeyboard() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559640"></a>

## ISlateInputManager::GetInputDeviceIdForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 128 · prototype

```
FInputDeviceId ISlateInputManager::GetInputDeviceIdForMouse() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559641"></a>

## ISlateInputManager::GetInputDeviceIdForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 129 · prototype

```
FInputDeviceId ISlateInputManager::GetInputDeviceIdForKeyboard() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559642"></a>

## ISlateInputManager::GetUserIndexForInputDevice

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 131 · function

```
TOptional<int32> ISlateInputManager::GetUserIndexForInputDevice(FInputDeviceId InputDeviceId) const
```

AST · строки 131–135

```
134 Возвращает GetUserIndexForPlatformUser(IPlatformInputDeviceMapper::Get().GetUserForInputDevice(InputDeviceId))
```

<a id="sym-1559643"></a>

## ISlateInputManager::GetUserIndexForPlatformUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 137 · function

```
TOptional<int32> ISlateInputManager::GetUserIndexForPlatformUser(FPlatformUserId PlatformUser) const
```

Возвращает результат PlatformUser.GetInternalId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–141

```
140 Возвращает PlatformUser.GetInternalId()
```

<a id="sym-1559644"></a>

## ISlateInputManager::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 143 · function

```
int32 ISlateInputManager::GetUserIndexForController(int32 ControllerId) const
```

AST · строки 143–143

```
143 Возвращает ControllerId
```

<a id="sym-1559645"></a>

## ISlateInputManager::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 144 · prototype

```
TOptional<int32> ISlateInputManager::GetUserIndexForController(int32 ControllerId,FKey InKey) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1559646"></a>

## FSlateDefaultInputMapping::GetUserIndexForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 150 · function

```
int32 FSlateDefaultInputMapping::GetUserIndexForMouse() const
```

AST · строки 150–150

```
150 Возвращает 0
```

<a id="sym-1559647"></a>

## FSlateDefaultInputMapping::GetUserIndexForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 151 · function

```
int32 FSlateDefaultInputMapping::GetUserIndexForKeyboard() const
```

AST · строки 151–151

```
151 Возвращает 0
```

<a id="sym-1559648"></a>

## FSlateDefaultInputMapping::GetInputDeviceIdForMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 153 · function

```
FInputDeviceId FSlateDefaultInputMapping::GetInputDeviceIdForMouse() const
```

AST · строки 153–156

```
155 Возвращает IPlatformInputDeviceMapper::Get().GetDefaultInputDevice()
```

<a id="sym-1559649"></a>

## FSlateDefaultInputMapping::GetInputDeviceIdForKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 158 · function

```
FInputDeviceId FSlateDefaultInputMapping::GetInputDeviceIdForKeyboard() const
```

AST · строки 158–161

```
160 Возвращает IPlatformInputDeviceMapper::Get().GetDefaultInputDevice()
```

<a id="sym-1559650"></a>

## FSlateDefaultInputMapping::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 163 · function

```
int32 FSlateDefaultInputMapping::GetUserIndexForController(int32 ControllerId) const
```

AST · строки 163–163

```
163 Возвращает ControllerId
```

<a id="sym-1559651"></a>

## FSlateDefaultInputMapping::GetUserIndexForController

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 164 · function

```
TOptional<int32> FSlateDefaultInputMapping::GetUserIndexForController(int32 ControllerId,FKey InKey) const
```

Возвращает результат GetUserIndexForController с аргументами ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает GetUserIndexForController(ControllerId)
```

<a id="sym-1559652"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 185 · prototype

```
ENUM_CLASS_FLAGS(ESlateTickType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1559653"></a>

## FInputPreprocessorRegistrationKey::operator ==

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 232 · function

```
bool FInputPreprocessorRegistrationKey::operator ==(const FInputPreprocessorRegistrationKey & Other) const
```

AST · строки 232–235

```
234 Возвращает Type == Other.Type && Priority == Other.Priority
```

<a id="sym-1559654"></a>

## FInputPreprocessorRegistration::operator ==

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 243 · function

```
bool FInputPreprocessorRegistration::operator ==(const FInputPreprocessorRegistration & Other) const
```

AST · строки 243–246

```
245 Возвращает Info == Other.Info && InputProcessor == Other.InputProcessor
```

<a id="sym-1559655"></a>

## FSlateApplication::~FSlateApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 256 · prototype

```
FSlateApplication::~FSlateApplication()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554332)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1559656"></a>

## FSlateApplication::GetAverageDeltaTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 265 · function

```
const float FSlateApplication::GetAverageDeltaTime() const
```

AST · строки 265–268

```
267 Возвращает AverageDeltaTime
```

<a id="sym-1559657"></a>

## FSlateApplication::GetDeltaTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 275 · function

```
const float FSlateApplication::GetDeltaTime() const
```

AST · строки 275–278

```
277 Возвращает (float)( CurrentTime - LastTickTime )
```

<a id="sym-1559658"></a>

## FSlateApplication::GetAverageDeltaTimeForResponsiveness

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 287 · function

```
float FSlateApplication::GetAverageDeltaTimeForResponsiveness() const
```

AST · строки 287–290

```
289 Возвращает AverageDeltaTimeForResponsiveness
```

<a id="sym-1559659"></a>

## FSlateApplication::Create

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 294 · prototype

```
void FSlateApplication::Create()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554325)

<a id="sym-1559660"></a>

## FSlateApplication::Create

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 295 · prototype

```
TSharedRef<FSlateApplication> FSlateApplication::Create(const TSharedRef<class GenericApplication> & InPlatformApplication)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554326)

<a id="sym-1559661"></a>

## FSlateApplication::InitializeAsStandaloneApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 297 · prototype

```
TSharedRef<FSlateApplication> FSlateApplication::InitializeAsStandaloneApplication(const TSharedRef<class FSlateRenderer> & PlatformRenderer)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554689)

<a id="sym-1559662"></a>

## FSlateApplication::InitializeAsStandaloneApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 299 · prototype

```
TSharedRef<FSlateApplication> FSlateApplication::InitializeAsStandaloneApplication(const TSharedRef<class FSlateRenderer> & PlatformRenderer,const TSharedRef<class GenericApplication> & InPlatformApplication)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554690)

<a id="sym-1559663"></a>

## FSlateApplication::InitializeCoreStyle

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 301 · prototype

```
void FSlateApplication::InitializeCoreStyle()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554691)

<a id="sym-1559664"></a>

## FSlateApplication::IsInitialized

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 308 · function

```
bool FSlateApplication::IsInitialized()
```

Возвращает результат CurrentApplication.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает CurrentApplication.IsValid()
```

<a id="sym-1559665"></a>

## FSlateApplication::Get

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 319 · function

```
FSlateApplication & FSlateApplication::Get()
```

Границы Ctags · строки 319–324

```
321 Вызывает check( CurrentApplication.IsValid() )
322 Вызывает check( IsInGameThread() || IsInSlateThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread() )
323 Возвращает *CurrentApplication
```

<a id="sym-1559666"></a>

## FSlateApplication::Shutdown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 326 · prototype

```
void FSlateApplication::Shutdown(bool bShutdownPlatform=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554329)

<a id="sym-1559667"></a>

## FSlateApplication::GetGlobalTabManager

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 329 · prototype

```
TSharedRef<class FGlobalTabmanager> FSlateApplication::GetGlobalTabManager()
```

Комментарий исходника

```
@return the global tab manager
```

<a id="sym-1559668"></a>

## FSlateApplication::InitHighDPI

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 332 · prototype

```
void FSlateApplication::InitHighDPI(const bool bForceEnable)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554334)

Комментарий исходника

```
Initializes high dpi support for the process
```

<a id="sym-1559669"></a>

## FSlateApplication::GetRootStyle

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 335 · prototype

```
const class FStyleNode * FSlateApplication::GetRootStyle() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554335)

Комментарий исходника

```
@return the root style node, which is the entry point to the style graph representing all the current style rules.
```

<a id="sym-1559670"></a>

## FSlateApplication::InitializeRenderer

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 343 · prototype

```
bool FSlateApplication::InitializeRenderer(TSharedRef<FSlateRenderer> InRenderer,bool bQuietMode=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554336)

Комментарий исходника

```
Initializes the renderer responsible for drawing all elements in this application

@param InRenderer The renderer to use.
@param bQuietMode Don't show any message boxes when initialization fails.
```

<a id="sym-1559671"></a>

## FSlateApplication::InitializeSound

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 346 · prototype

```
void FSlateApplication::InitializeSound(const TSharedRef<ISlateSoundDevice> & InSlateSoundDevice)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554337)

Комментарий исходника

```
Set the slate sound provider that the slate app should use.
```

<a id="sym-1559672"></a>

## FSlateApplication::PlaySound

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 349 · prototype

```
void FSlateApplication::PlaySound(const FSlateSound & SoundToPlay,int32 UserIndex=0) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554340)

Комментарий исходника

```
Play SoundToPlay. Interrupt previous sound if one is playing.
```

<a id="sym-1559673"></a>

## FSlateApplication::GetSoundDuration

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 352 · prototype

```
float FSlateApplication::GetSoundDuration(const FSlateSound & Sound) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554341)

Комментарий исходника

```
@return The duration of the given sound resource
```

<a id="sym-1559674"></a>

## FSlateApplication::GetInputInterface

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 354 · function

```
IInputInterface * FSlateApplication::GetInputInterface() const
```

Возвращает результат PlatformApplication->GetInputInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает PlatformApplication->GetInputInterface()
```

<a id="sym-1559675"></a>

## FSlateApplication::SupportsSystemHelp

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 357 · function

```
bool FSlateApplication::SupportsSystemHelp() const
```

Возвращает результат PlatformApplication->SupportsSystemHelp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает PlatformApplication->SupportsSystemHelp()
```

<a id="sym-1559676"></a>

## FSlateApplication::ShowSystemHelp

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 359 · function

```
void FSlateApplication::ShowSystemHelp()
```

Передаёт управление PlatformApplication->ShowSystemHelp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–359

```
359 Вызывает PlatformApplication->ShowSystemHelp()
```

<a id="sym-1559677"></a>

## FSlateApplication::GetTextInputMethodSystem

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 362 · function

```
ITextInputMethodSystem * FSlateApplication::GetTextInputMethodSystem() const
```

Возвращает результат PlatformApplication->GetTextInputMethodSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает PlatformApplication->GetTextInputMethodSystem()
```

<a id="sym-1559678"></a>

## FSlateApplication::SetCursorPos

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 369 · prototype

```
void FSlateApplication::SetCursorPos(const FVector2D & MouseCoordinate)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554344)

Комментарий исходника

```
Sets the position of the cursor.

@param MouseCoordinate		The new position.
```

<a id="sym-1559679"></a>

## FSlateApplication::OverridePlatformTextField

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 377 · prototype

```
void FSlateApplication::OverridePlatformTextField(TUniquePtr<IPlatformTextField> PlatformTextField)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554345)

Комментарий исходника

```
Replace the IPlatformTextField implementation with a custom one.  The implementation used by default is platform specific.
If you need to change the default behavior for virtual keyboard, this method is for you.

@param PlatformTextField		The platform specific implementation of the IPlatformTextField.
```

<a id="sym-1559680"></a>

## FSlateApplication::UsePlatformCursorForCursorUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 382 · prototype

```
void FSlateApplication::UsePlatformCursorForCursorUser(bool bUsePlatformCursor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554346)

Комментарий исходника

```
Updates the cursor user's cursor to either the platform cursor or fake cursor
```

<a id="sym-1559681"></a>

## FSlateApplication::SetPlatformCursorVisibility

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 385 · prototype

```
void FSlateApplication::SetPlatformCursorVisibility(bool bNewVisibility)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554347)

Комментарий исходника

```
Changes the cursor type to Default (Visible) or None (Not Visible)
```

<a id="sym-1559682"></a>

## FSlateApplication::PollGameDeviceState

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 388 · prototype

```
void FSlateApplication::PollGameDeviceState()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554360)

Комментарий исходника

```
Polls game devices for input
```

<a id="sym-1559683"></a>

## FSlateApplication::FinishedInputThisFrame

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 391 · prototype

```
void FSlateApplication::FinishedInputThisFrame()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554361)

Комментарий исходника

```
Occurs before Tick(), after all pointer and keyboard input has been processed.
```

<a id="sym-1559684"></a>

## FSlateApplication::Tick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 394 · prototype

```
void FSlateApplication::Tick(ESlateTickType TickType=ESlateTickType::All)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554366)

Комментарий исходника

```
Ticks this application
```

<a id="sym-1559685"></a>

## FSlateApplication::IsTicking

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 397 · prototype

```
bool FSlateApplication::IsTicking() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554367)

Комментарий исходника

```
Returns true if we are currently ticking the SlateApplication.
```

<a id="sym-1559686"></a>

## FSlateApplication::PumpMessages

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 400 · prototype

```
void FSlateApplication::PumpMessages()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554375)

Комментарий исходника

```
Pumps OS messages when a modal window or intra-frame debugging session exists
```

<a id="sym-1559687"></a>

## FSlateApplication::CanAddModalWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 403 · prototype

```
bool FSlateApplication::CanAddModalWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554380)

Комментарий исходника

```
Returns true if this slate application is ready to open modal windows
```

<a id="sym-1559688"></a>

## FSlateApplication::CanDisplayWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 406 · prototype

```
bool FSlateApplication::CanDisplayWindows() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554381)

Комментарий исходника

```
Returns true if this slate application is ready to display windows.
```

<a id="sym-1559689"></a>

## FSlateApplication::GetNavigationDirectionFromKey

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 409 · prototype

```
EUINavigation FSlateApplication::GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554383)

Комментарий исходника

```
Returns navigation direction matching a key event, this is determined in the FNavigationConfig
```

<a id="sym-1559690"></a>

## FSlateApplication::GetNavigationDirectionFromAnalog

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 412 · prototype

```
EUINavigation FSlateApplication::GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554384)

Комментарий исходника

```
Returns navigation direction matching an anlog event, this is determined in the FNavigationConfig
```

<a id="sym-1559691"></a>

## FSlateApplication::GetNavigationActionFromKey

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 415 · prototype

```
EUINavigationAction FSlateApplication::GetNavigationActionFromKey(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554385)

Комментарий исходника

```
Returns the navigation action corresponding to a key event. This version will handle multiple users correctly
```

<a id="sym-1559692"></a>

## FSlateApplication::GetNavigationActionForKey

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 418 · prototype

```
EUINavigationAction FSlateApplication::GetNavigationActionForKey(const FKey & InKey) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554386)

<a id="sym-1559693"></a>

## FSlateApplication::AddModalWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 428 · prototype

```
void FSlateApplication::AddModalWindow(TSharedRef<SWindow> InSlateWindow,const TSharedPtr<const SWidget> InParentWidget,bool bSlowTaskWindow=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554387)

Комментарий исходника

```
Adds a modal window to the application.  
In most cases, this function does not return until the modal window is closed (the only exception is a modal window for slow tasks)  

@param InSlateWindow		A SlateWindow to which to add a native window.
@param InParentWindow	The parent of the modal window.  All modal windows must have a parent.
@param bSlowTaskWindow	true if the window is for a slow task and this function should return before the window is closed
```

<a id="sym-1559694"></a>

## FSlateApplication::SetModalWindowStackStartedDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 431 · prototype

```
void FSlateApplication::SetModalWindowStackStartedDelegate(FModalWindowStackStarted StackStartedDelegate)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554389)

Комментарий исходника

```
Sets the delegate for when a modal window stack begins
```

<a id="sym-1559695"></a>

## FSlateApplication::SetModalWindowStackEndedDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 434 · prototype

```
void FSlateApplication::SetModalWindowStackEndedDelegate(FModalWindowStackEnded StackEndedDelegate)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554390)

Комментарий исходника

```
Sets the delegate for when a modal window stack ends
```

<a id="sym-1559696"></a>

## FSlateApplication::AddWindowAsNativeChild

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 446 · prototype

```
TSharedRef<SWindow> FSlateApplication::AddWindowAsNativeChild(TSharedRef<SWindow> InSlateWindow,TSharedRef<SWindow> InParentWindow,const bool bShowImmediately=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554391)

Комментарий исходника

```
Associates a top level Slate Window with a native window, and "natively" parents that window to the specified Slate window.
Although the window still a top level window in Slate, it will be considered a child window to the operating system.

@param	InSlateWindow		A Slate window to which to add a native window.
@param	InParentWindow		Slate window that the window being added should be a native child of
@param	bShowImmediately	True to show the window.  Pass false if you're going to call ShowWindow() yourself later.

@return a reference to the SWindow that was just added.
```

<a id="sym-1559697"></a>

## FSlateApplication::PushMenu

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 463 · prototype

```
TSharedPtr<IMenu> FSlateApplication::PushMenu(const TSharedRef<SWidget> & InParentWidget,const FWidgetPath & InOwnerPath,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately=true,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize=FVector2f::ZeroVector,TOptional<EPopupMethod> Method=TOptional<EPopupMethod> (),const bool bIsCollapsedByParent=true,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554392)

Комментарий исходника

```
Creates a new Menu and adds it to the menu stack.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InParentWidget		The parent of the menu. If the stack isn't empty, PushMenu will attempt to determine the stack level for the new menu by looking of an open menu in the parent's path.
@param InOwnerPath			Optional full widget path of the parent if one is available. If an invalid path is given PushMenu will attempt to generate a path to the InParentWidget
@param InContent				The content to be placed inside the new menu
@param SummonLocation		The location where this menu should be summoned
@param TransitionEffect		Animation to use when the popup appears
@param bFocusImmediately		Should the popup steal focus when shown?
@param SummonLocationSize	An optional rect which describes an area in which the menu may not appear
@param Method				An optional popup method override. If not set, the widgets in the InOwnerPath will be queried for this.
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
@param FocusUserIndex		The index of the user that should focus the menu. INDEX_NONE for all users.
```

<a id="sym-1559698"></a>

## FSlateApplication::PushMenu

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 478 · prototype

```
TSharedPtr<IMenu> FSlateApplication::PushMenu(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<SWidget> & InContent,const UE::Slate::FDeprecateVector2DParameter & SummonLocation,const FPopupTransitionEffect & TransitionEffect,const bool bFocusImmediately=true,const UE::Slate::FDeprecateVector2DParameter & SummonLocationSize=FVector2f::ZeroVector,const bool bIsCollapsedByParent=true,const int32 FocusUserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554393)

Комментарий исходника

```
Creates a new Menu and adds it to the menu stack under the specified parent menu.
Menus are always auto-sized. Use fixed-size content if a fixed size is required.

@param InParentMenu			The parent of the menu. Must be a valid menu in the stack.
@param InContent				The content to be placed inside the new menu
@param SummonLocation		The location where this menu should be summoned
@param TransitionEffect		Animation to use when the popup appears
@param bFocusImmediately		Should the popup steal focus when shown?
@param SummonLocationSize	An optional rect which describes an area in which the menu may not appear
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
@param FocusUserIndex		The index of the user that should focus the menu. INDEX_NONE for all users.
```

<a id="sym-1559699"></a>

## FSlateApplication::PushHostedMenu

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 493 · prototype

```
TSharedPtr<IMenu> FSlateApplication::PushHostedMenu(const TSharedRef<SWidget> & InParentWidget,const FWidgetPath & InOwnerPath,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554394)

Комментарий исходника

```
Creates a new hosted Menu and adds it to the menu stack.
Hosted menus are drawn by an external host widget.

@param InParentMenu			The parent of the menu. Must be a valid menu in the stack.
@param InOwnerPath			Optional full widget path of the parent if one is available. If an invalid path is given PushMenu will attempt to generate a path to the InParentWidget
@param InMenuHost			The host widget that draws the menu's content
@param InContent				The content to be placed inside the new menu
@param OutWrappedContent		Returns the InContent wrapped with widgets needed by the menu stack system. This is what should be drawn by the host after this call.
@param TransitionEffect		Animation to use when the popup appears
@param ShouldThrottle		Should we throttle engine ticking to maximize the menu responsiveness
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
```

<a id="sym-1559700"></a>

## FSlateApplication::PushHostedMenu

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 507 · prototype

```
TSharedPtr<IMenu> FSlateApplication::PushHostedMenu(const TSharedPtr<IMenu> & InParentMenu,const TSharedRef<IMenuHost> & InMenuHost,const TSharedRef<SWidget> & InContent,TSharedPtr<SWidget> & OutWrappedContent,const FPopupTransitionEffect & TransitionEffect,EShouldThrottle ShouldThrottle,const bool bIsCollapsedByParent=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554395)

Комментарий исходника

```
Creates a new hosted child Menu and adds it to the menu stack under the specified parent menu.
Hosted menus are drawn by an external host widget.

@param InParentMenu			The parent menu for this menu
@param InMenuHost			The host widget that draws the menu's content
@param InContent				The menu's content
@param OutWrappedContent		Returns the InContent wrapped with widgets needed by the menu stack system. This is what should be drawn by the host after this call.
@param TransitionEffect		Animation to use when the popup appears
@param ShouldThrottle		Should we throttle engine ticking to maximize the menu responsiveness
@param bIsCollapsedByParent	Is this menu collapsed when a parent menu receives focus/activation? If false, only focus/activation outside the entire stack will auto collapse it.
```

<a id="sym-1559701"></a>

## FSlateApplication::HasOpenSubMenus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 510 · prototype

```
bool FSlateApplication::HasOpenSubMenus(TSharedPtr<IMenu> InMenu) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554396)

Комментарий исходника

```
@return Returns whether the menu has child menus.
```

<a id="sym-1559702"></a>

## FSlateApplication::AnyMenusVisible

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 513 · prototype

```
bool FSlateApplication::AnyMenusVisible() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554397)

Комментарий исходника

```
@return	Returns true if there are any pop-up menus summoned
```

<a id="sym-1559703"></a>

## FSlateApplication::FindMenuInWidgetPath

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 521 · prototype

```
TSharedPtr<IMenu> FSlateApplication::FindMenuInWidgetPath(const FWidgetPath & InWidgetPath) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554398)

Комментарий исходника

```
Attempt to locate a menu that contains the specified widget

@param InWidgetPath Path to the widget to use for the search
@return the menu in which the widget resides, or nullptr
```

<a id="sym-1559704"></a>

## FSlateApplication::GetVisibleMenuWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 524 · prototype

```
TSharedPtr<SWindow> FSlateApplication::GetVisibleMenuWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554399)

Комментарий исходника

```
@return	Returns a ptr to the window that is currently the host of the menu stack or null if no menus are visible
```

<a id="sym-1559705"></a>

## FSlateApplication::GetMenuHostWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 527 · prototype

```
TSharedPtr<SWidget> FSlateApplication::GetMenuHostWidget() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554400)

Комментарий исходника

```
@return	Returns a ptr to the widget that created the opened root menu or null if one is not opened
```

<a id="sym-1559706"></a>

## FSlateApplication::DismissAllMenus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 530 · prototype

```
void FSlateApplication::DismissAllMenus()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554401)

Комментарий исходника

```
Dismisses all open menus
```

<a id="sym-1559707"></a>

## FSlateApplication::DismissMenu

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 537 · prototype

```
void FSlateApplication::DismissMenu(const TSharedPtr<IMenu> & InFromMenu)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554402)

Комментарий исходника

```
Dismisses a menu and all its children

@param InFromMenu	The menu to dismiss, any children, grandchildren etc will also be dismissed
```

<a id="sym-1559708"></a>

## FSlateApplication::DismissMenuByWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 544 · prototype

```
void FSlateApplication::DismissMenuByWidget(const TSharedRef<SWidget> & InWidgetInMenu)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554403)

Комментарий исходника

```
Dismisses a menu and all its children. The menu is determined by looking for menus in the parent chain of the widget.

@param InWidgetInMenu	The widget whose path is search upwards for a menu. That menu will then be dismissed.
```

<a id="sym-1559709"></a>

## FSlateApplication::DestroyWindowImmediately

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 552 · prototype

```
void FSlateApplication::DestroyWindowImmediately(TSharedRef<SWindow> WindowToDestroy)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554407)

Комментарий исходника

```
HACK: Don't use this unless shutting down a game viewport
Game viewport windows need to be destroyed instantly or else the viewport could tick and access deleted data

@param WindowToDestroy		Window for destruction
```

<a id="sym-1559710"></a>

## FSlateApplication::ExternalModalStart

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 558 · prototype

```
void FSlateApplication::ExternalModalStart()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554408)

Комментарий исходника

```
Disable Slate components when an external, non-slate, modal window is brought up.  In the case of multiple
external modal windows, we will only increment our tracking counter.
```

<a id="sym-1559711"></a>

## FSlateApplication::ExternalModalStop

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 564 · prototype

```
void FSlateApplication::ExternalModalStop()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554410)

Комментарий исходника

```
Re-enable disabled Slate components when a non-slate modal window is dismissed.  Slate components
will only be re-enabled when all tracked external modal windows have been dismissed.
```

<a id="sym-1559712"></a>

## FSlateApplication::GetNumExternalModalWindowsActive

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 566 · function

```
int FSlateApplication::GetNumExternalModalWindowsActive() const
```

AST · строки 566–566

```
566 Возвращает NumExternalModalWindowsActive
```

<a id="sym-1559713"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 569 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FSlateTickEvent,float)
```

Явное объявление · строки 569–569

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FSlateTickEvent,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559714"></a>

## FSlateApplication::OnPreTick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 570 · function

```
FSlateTickEvent & FSlateApplication::OnPreTick()
```

Границы Ctags · строки 570–570

```
570 Возвращает PreTickEvent
```

<a id="sym-1559715"></a>

## FSlateApplication::OnPostTick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 573 · function

```
FSlateTickEvent & FSlateApplication::OnPostTick()
```

Границы Ctags · строки 573–573

```
573 Возвращает PostTickEvent
```

<a id="sym-1559716"></a>

## FSlateApplication::OnPreShutdown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 576 · function

```
FSimpleMulticastDelegate & FSlateApplication::OnPreShutdown()
```

Границы Ctags · строки 576–576

```
576 Возвращает PreShutdownEvent
```

<a id="sym-1559717"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 579 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FUserRegisteredEvent,int32)
```

Явное объявление · строки 579–579

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FUserRegisteredEvent,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559718"></a>

## FSlateApplication::OnUserRegistered

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 580 · function

```
FUserRegisteredEvent & FSlateApplication::OnUserRegistered()
```

Границы Ctags · строки 580–580

```
580 Возвращает UserRegisteredEvent
```

<a id="sym-1559719"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 583 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnWindowBeingDestroyed,const SWindow &)
```

Явное объявление · строки 583–583

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnWindowBeingDestroyed,const SWindow &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559720"></a>

## FSlateApplication::OnWindowBeingDestroyed

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 584 · function

```
FOnWindowBeingDestroyed & FSlateApplication::OnWindowBeingDestroyed()
```

Границы Ctags · строки 584–584

```
584 Возвращает WindowBeingDestroyedEvent
```

<a id="sym-1559721"></a>

## FSlateApplication::OnMenuBeingDestroyed

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 587 · function

```
FOnMenuDestroyed & FSlateApplication::OnMenuBeingDestroyed()
```

Границы Ctags · строки 587–587

```
587 Возвращает MenuBeingDestroyedEvent
```

<a id="sym-1559722"></a>

## FSlateApplication::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 590 · prototype

```
FSlateApplication::DECLARE_MULTICAST_DELEGATE_FiveParams(FOnFocusChanging,const FFocusEvent &,const FWeakWidgetPath &,const TSharedPtr<SWidget> &,const FWidgetPath &,const TSharedPtr<SWidget> &)
```

Явное объявление · строки 590–590

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFocusChanging,const FFocusEvent &,const FWeakWidgetPath &,const TSharedPtr<SWidget> &,const FWidgetPath &,const TSharedPtr<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1559723"></a>

## FSlateApplication::OnFocusChanging

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 591 · function

```
FOnFocusChanging & FSlateApplication::OnFocusChanging()
```

Границы Ctags · строки 591–591

```
591 Возвращает FocusChangingDelegate
```

<a id="sym-1559724"></a>

## FSlateApplication::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 594 · function

```
FSlateApplication::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreScreenshot,TSharedRef<SWidget>)
```

Границы Ctags · строки 594–595

```
595 Возвращает PreScreenshotDelegate
```

<a id="sym-1559725"></a>

## FSlateApplication::RegisterGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 602 · prototype

```
void FSlateApplication::RegisterGameViewport(TSharedRef<SViewport> InViewport)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554411)

Комментарий исходника

```
Registers a game viewport with the Slate application so that specific messages can be routed directly to a viewport

@param InViewport	The viewport to register.  Note there is currently only one registered viewport
```

<a id="sym-1559726"></a>

## FSlateApplication::RegisterViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 610 · prototype

```
void FSlateApplication::RegisterViewport(TSharedRef<SViewport> InViewport)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554412)

Комментарий исходника

```
Registers a viewport with the Slate application so that specific messages can be routed directly to a viewport
This is for all viewports, there can be multiple of these as opposed to the singular "Game Viewport"

@param InViewport	The viewport to register.  Note there is currently only one registered viewport
```

<a id="sym-1559727"></a>

## FSlateApplication::GetGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 617 · prototype

```
TSharedPtr<SViewport> FSlateApplication::GetGameViewport() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554417)

Комментарий исходника

```
Returns the game viewport registered with the slate application

@return registered game viewport
```

<a id="sym-1559728"></a>

## FSlateApplication::UnregisterGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 623 · prototype

```
void FSlateApplication::UnregisterGameViewport()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554413)

Комментарий исходника

```
Unregisters the current game viewport from Slate.  This method sends a final deactivation message to the viewport
to allow it to do a final cleanup before being closed.
```

<a id="sym-1559729"></a>

## FSlateApplication::RegisterVirtualWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 629 · prototype

```
void FSlateApplication::RegisterVirtualWindow(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554414)

Комментарий исходника

```
Register another window that may be visible in a non-top level way that still needs to be able to maintain focus paths.
Generally speaking - this is for Virtual Windows that are created to render in the 3D world slate content.
```

<a id="sym-1559730"></a>

## FSlateApplication::UnregisterVirtualWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 634 · prototype

```
void FSlateApplication::UnregisterVirtualWindow(TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554415)

Комментарий исходника

```
Unregister a virtual window.
```

<a id="sym-1559731"></a>

## FSlateApplication::FlushRenderState

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 639 · prototype

```
void FSlateApplication::FlushRenderState()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554416)

Комментарий исходника

```
Flushes the render state of slate, releasing accesses and flushing all render commands.
```

<a id="sym-1559732"></a>

## FSlateApplication::SetUserFocusToGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 644 · prototype

```
void FSlateApplication::SetUserFocusToGameViewport(uint32 UserIndex,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554427)

Комментарий исходника

```
Sets specified user focus to the SWidget representing the currently active game viewport
```

<a id="sym-1559733"></a>

## FSlateApplication::SetAllUserFocusToGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 649 · prototype

```
void FSlateApplication::SetAllUserFocusToGameViewport(EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554428)

Комментарий исходника

```
Sets all users focus to the SWidget representing the currently active game viewport
```

<a id="sym-1559734"></a>

## FSlateApplication::ActivateGameViewport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 654 · prototype

```
void FSlateApplication::ActivateGameViewport()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554429)

Комментарий исходника

```
Activates the Game Viewport if it is properly childed under a window
```

<a id="sym-1559735"></a>

## FSlateApplication::GetTransformFullscreenMouseInput

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 659 · prototype

```
bool FSlateApplication::GetTransformFullscreenMouseInput() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554430)

Комментарий исходника

```
True if transforming mouse input coordinates to account for fullscreen distortions
```

<a id="sym-1559736"></a>

## FSlateApplication::TryDumpNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 668 · prototype

```
void FSlateApplication::TryDumpNavigationConfig(TSharedPtr<FNavigationConfig> InNavigationConfig) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554431)

Комментарий исходника

```
Tries to dumps the current navigation config along with callstack used to set it.
Does nothing if Slate.Debug.TraceNavigationConfig is false (By default is false)

@param InNavigationConfig Navigation config to dump info to log for
```

<a id="sym-1559737"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 678 · prototype

```
bool FSlateApplication::SetUserFocus(uint32 UserIndex,const TSharedPtr<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554432)

Комментарий исходника

```
Sets specified user focus to the SWidget passed in.

@param UserIndex Index of the user to change focus for
@param WidgetToFocus the widget to set focus to
@param ReasonFocusIsChanging the contextual reason for the focus change
```

<a id="sym-1559738"></a>

## FSlateApplication::SetAllUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 686 · prototype

```
void FSlateApplication::SetAllUserFocus(const TSharedPtr<SWidget> & WidgetToFocus,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554433)

Комментарий исходника

```
Sets focus for all users to the SWidget passed in.

@param WidgetToFocus the widget to set focus to
@param ReasonFocusIsChanging the contextual reason for the focus change
```

<a id="sym-1559739"></a>

## FSlateApplication::ClearUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 689 · prototype

```
void FSlateApplication::ClearUserFocus(uint32 UserIndex,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554435)

Комментарий исходника

```
Releases the users focus from whatever it currently is on.
```

<a id="sym-1559740"></a>

## FSlateApplication::ClearAllUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 692 · prototype

```
void FSlateApplication::ClearAllUserFocus(EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554436)

Комментарий исходника

```
Releases the focus for all users from whatever it currently is on.
```

<a id="sym-1559741"></a>

## FSlateApplication::SetPendingNavigationContext

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 699 · prototype

```
void FSlateApplication::SetPendingNavigationContext(uint32 UserIndex,TSharedPtr<ISlateMetaData> InContext)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554437)

Комментарий исходника

```
Sets a typed context payload for the current navigation event, keyed by user index.
Intended to be written during OnNavigation and read during OnFocusReceived on the
destination widget. Automatically cleared at the end of each navigation event.
```

<a id="sym-1559742"></a>

## FSlateApplication::GetPendingNavigationContext

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 706 · function

```
TSharedPtr<T> FSlateApplication::GetPendingNavigationContext(uint32 UserIndex) const
```

AST · строки 706–716

```
708 Если (const TSharedPtr<ISlateMetaData>* Found = PendingNavigationContexts.Find(UserIndex))
710   Если ((*Found)->IsOfType<T>())
712     Возвращает StaticCastSharedPtr<T>(*Found)
715 Возвращает nullptr
```

<a id="sym-1559743"></a>

## FSlateApplication::ClearPendingNavigationContext

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 719 · prototype

```
void FSlateApplication::ClearPendingNavigationContext(uint32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554438)

Комментарий исходника

```
Clears the pending navigation context for the given user.
```

<a id="sym-1559744"></a>

## FSlateApplication::SetKeyboardFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 724 · prototype

```
bool FSlateApplication::SetKeyboardFocus(const TSharedPtr<SWidget> & OptionalWidgetToFocus,EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554439)

Комментарий исходника

```
Sets the Keyboard focus to the specified SWidget
```

<a id="sym-1559745"></a>

## FSlateApplication::ClearKeyboardFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 731 · prototype

```
void FSlateApplication::ClearKeyboardFocus(const EFocusCause ReasonFocusIsChanging=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554440)

Комментарий исходника

```
Clears keyboard focus, if any widget is currently focused

@param ReasonFocusIsChanging The reason that keyboard focus is changing
```

<a id="sym-1559746"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 734 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnRegularWindowMovedOrResized,TSharedRef<SWindow>)
```

Явное объявление · строки 734–734

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnRegularWindowMovedOrResized,TSharedRef<SWindow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559747"></a>

## FSlateApplication::OnRegularWindowMovedOrResized

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 735 · function

```
FOnRegularWindowMovedOrResized & FSlateApplication::OnRegularWindowMovedOrResized()
```

Границы Ctags · строки 735–735

```
735 Возвращает OnRegularWindowMovedOrResizedEvent
```

<a id="sym-1559748"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 742 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnApplicationPreInputKeyDownListener,const FKeyEvent &)
```

Явное объявление · строки 742–742

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnApplicationPreInputKeyDownListener,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559749"></a>

## FSlateApplication::OnApplicationPreInputKeyDownListener

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 743 · function

```
FOnApplicationPreInputKeyDownListener & FSlateApplication::OnApplicationPreInputKeyDownListener()
```

Границы Ctags · строки 743–743

```
743 Возвращает OnApplicationPreInputKeyDownListenerEvent
```

<a id="sym-1559750"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 749 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnApplicationMousePreInputButtonDownListener,const FPointerEvent &)
```

Явное объявление · строки 749–749

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnApplicationMousePreInputButtonDownListener,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559751"></a>

## FSlateApplication::OnApplicationMousePreInputButtonDownListener

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 750 · function

```
FOnApplicationMousePreInputButtonDownListener & FSlateApplication::OnApplicationMousePreInputButtonDownListener()
```

Границы Ctags · строки 750–750

```
750 Возвращает OnApplicationMousePreInputButtonDownListenerEvent
```

<a id="sym-1559752"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 753 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FOnWindowDPIScaleChanged,TSharedRef<SWindow>)
```

Явное объявление · строки 753–753

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FOnWindowDPIScaleChanged,TSharedRef<SWindow>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559753"></a>

## FSlateApplication::OnWindowDPIScaleChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 754 · function

```
FOnWindowDPIScaleChanged & FSlateApplication::OnWindowDPIScaleChanged()
```

Границы Ctags · строки 754–754

```
754 Возвращает OnWindowDPIScaleChangedEvent
```

<a id="sym-1559754"></a>

## FSlateApplication::OnSystemSignalsDPIChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 757 · function

```
FOnWindowDPIScaleChanged & FSlateApplication::OnSystemSignalsDPIChanged()
```

Границы Ctags · строки 757–757

```
757 Возвращает OnSignalSystemDPIChangedEvent
```

<a id="sym-1559755"></a>

## FSlateApplication::GetModifierKeys

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 765 · prototype

```
FModifierKeysState FSlateApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554468)

Комментарий исходника

```
Returns the current modifier keys state

@return  State of modifier keys
```

<a id="sym-1559756"></a>

## FSlateApplication::ResetToDefaultInputSettings

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 773 · prototype

```
void FSlateApplication::ResetToDefaultInputSettings()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554442)

Комментарий исходника

```
Restores all input settings to their original values

 Clears all user focus
 Shows the mouse, clears any locks and captures, turns off high precision input
```

<a id="sym-1559757"></a>

## FSlateApplication::ResetToDefaultPointerInputSettings

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 780 · prototype

```
void FSlateApplication::ResetToDefaultPointerInputSettings()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554443)

Комментарий исходника

```
Restores all pointer input settings to their original values

 Shows the mouse, clears any locks and captures, turns off high precision input
```

<a id="sym-1559758"></a>

## FSlateApplication::SetHandleDeviceInputWhenApplicationNotActive

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 789 · function

```
void FSlateApplication::SetHandleDeviceInputWhenApplicationNotActive(bool bAllow)
```

Выполняет присваивание bHandleDeviceInputWhenApplicationNotActive из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 789–789

```
789 Записывает в bHandleDeviceInputWhenApplicationNotActive значение bAllow
```

<a id="sym-1559759"></a>

## FSlateApplication::GetHandleDeviceInputWhenApplicationNotActive

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 790 · function

```
bool FSlateApplication::GetHandleDeviceInputWhenApplicationNotActive() const
```

AST · строки 790–790

```
790 Возвращает bHandleDeviceInputWhenApplicationNotActive
```

<a id="sym-1559760"></a>

## FSlateApplication::GetMouseCaptureWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 793 · prototype

```
void * FSlateApplication::GetMouseCaptureWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554445)

Комментарий исходника

```
returning platform-specific value designating window that captures mouse, or nullptr if mouse isn't captured
```

<a id="sym-1559761"></a>

## FSlateApplication::ReleaseAllPointerCapture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 796 · prototype

```
void FSlateApplication::ReleaseAllPointerCapture()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554447)

Комментарий исходника

```
Releases capture for every pointer on every user from whatever it currently is on.
```

<a id="sym-1559762"></a>

## FSlateApplication::ReleaseMouseCapture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 798 · prototype

```
void FSlateApplication::ReleaseMouseCapture()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554446)

<a id="sym-1559763"></a>

## FSlateApplication::ReleaseAllPointerCapture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 801 · prototype

```
void FSlateApplication::ReleaseAllPointerCapture(int32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554449)

Комментарий исходника

```
Releases capture for every pointer belonging to the given user index particular user.
```

<a id="sym-1559764"></a>

## FSlateApplication::ReleaseMouseCaptureForUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 803 · prototype

```
void FSlateApplication::ReleaseMouseCaptureForUser(int32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554450)

<a id="sym-1559765"></a>

## FSlateApplication::GetActiveModalWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 806 · prototype

```
TSharedPtr<SWindow> FSlateApplication::GetActiveModalWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554459)

Комментарий исходника

```
@return The active modal window or nullptr if there is no modal window.
```

<a id="sym-1559766"></a>

## FSlateApplication::SetExitRequestedHandler

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 813 · prototype

```
void FSlateApplication::SetExitRequestedHandler(const FSimpleDelegate & OnExitRequestedHandler)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554473)

Комментарий исходника

```
Assign a delegate to be called when this application is requesting an exit (e.g. when the last window is closed).

@param OnExitRequestHandler  Function to execute when the application wants to quit
```

<a id="sym-1559767"></a>

## FSlateApplication::GeneratePathToWidgetUnchecked

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 824 · prototype

```
bool FSlateApplication::GeneratePathToWidgetUnchecked(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554474)

Комментарий исходника

```
@todo slate: Remove this method or make it private.
Searches for the specified widget and generates a full path to it.  Note that this is
a relatively slow operation!  It can fail, in which case OutWidgetPath.IsValid() will be false.

@param  InWidget       Widget to generate a path to
@param  OutWidgetPath  The generated widget path
@param  VisibilityFilter	Widgets must have this type of visibility to be included the path
```

<a id="sym-1559768"></a>

## FSlateApplication::GeneratePathToWidgetChecked

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 835 · prototype

```
void FSlateApplication::GeneratePathToWidgetChecked(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter=EVisibility::Visible) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554475)

Комментарий исходника

```
@todo slate: Remove this method or make it private.
Searches for the specified widget and generates a full path to it.  Note that this is
a relatively slow operation!  Asserts if the widget isn't found.

@param  InWidget       Widget to generate a path to
@param  OutWidgetPath  The generated widget path
@param  VisibilityFilter	Widgets must have this type of visibility to be included the path
```

<a id="sym-1559769"></a>

## FSlateApplication::FindWidgetWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 843 · prototype

```
TSharedPtr<SWindow> FSlateApplication::FindWidgetWindow(TSharedRef<const SWidget> InWidget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554476)

Комментарий исходника

```
Finds the window that the provided widget resides in

@param InWidget		The widget to find the window for
@return The window where the widget resides, or null if the widget wasn't found.  Remember, a widget might not be found simply because its parent decided not to report the widget in ArrangeChildren.
```

<a id="sym-1559770"></a>

## FSlateApplication::FindWidgetWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 853 · prototype

```
TSharedPtr<SWindow> FSlateApplication::FindWidgetWindow(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554477)

Комментарий исходника

```
Finds the window that the provided widget resides in

@param InWidget		The widget to find the window for
@param OutWidgetPath Full widget path generated 
@return The window where the widget resides, or null if the widget wasn't found.  Remember, a widget might not be found simply because its parent decided not to report the widget in ArrangeChildren.
```

<a id="sym-1559771"></a>

## FSlateApplication::IsUsingHighPrecisionMouseMovment

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 859 · function

```
bool FSlateApplication::IsUsingHighPrecisionMouseMovment() const
```

AST · строки 859–859

```
859 Возвращает PlatformApplication.IsValid() ? PlatformApplication->IsUsingHighPrecisionMouseMode() : false
```

<a id="sym-1559772"></a>

## FSlateApplication::IsUsingTrackpad

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 864 · function

```
bool FSlateApplication::IsUsingTrackpad() const
```

AST · строки 864–864

```
864 Возвращает PlatformApplication.IsValid() ? PlatformApplication->IsUsingTrackpad() : false
```

<a id="sym-1559773"></a>

## FSlateApplication::IsMouseAttached

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 869 · function

```
bool FSlateApplication::IsMouseAttached() const
```

AST · строки 869–869

```
869 Возвращает PlatformApplication.IsValid() ? PlatformApplication->IsMouseAttached() : false
```

<a id="sym-1559774"></a>

## FSlateApplication::IsGamepadAttached

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 874 · function

```
bool FSlateApplication::IsGamepadAttached() const
```

AST · строки 874–874

```
874 Возвращает PlatformApplication.IsValid() ? PlatformApplication->IsGamepadAttached() : false
```

<a id="sym-1559775"></a>

## FSlateApplication::SetWidgetReflector

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 881 · prototype

```
void FSlateApplication::SetWidgetReflector(const TSharedRef<IWidgetReflector> & WidgetReflector)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554692)

Комментарий исходника

```
Sets the widget reflector.

@param WidgetReflector The widget reflector to set.
```

<a id="sym-1559776"></a>

## FSlateApplication::SetWidgetReflectorSourceAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 884 · function

```
void FSlateApplication::SetWidgetReflectorSourceAccessDelegate(FAccessSourceCode AccessDelegate)
```

Выполняет присваивание SourceCodeAccessDelegate из AccessDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 884–887

```
886 Записывает в SourceCodeAccessDelegate значение AccessDelegate
```

<a id="sym-1559777"></a>

## FSlateApplication::SetWidgetReflectorQuerySourceAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 890 · function

```
void FSlateApplication::SetWidgetReflectorQuerySourceAccessDelegate(FQueryAccessSourceCode QueryAccessDelegate)
```

Выполняет присваивание QuerySourceCodeAccessDelegate из QueryAccessDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–893

```
892 Записывает в QuerySourceCodeAccessDelegate значение QueryAccessDelegate
```

<a id="sym-1559778"></a>

## FSlateApplication::SetWidgetReflectorAssetAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 896 · function

```
void FSlateApplication::SetWidgetReflectorAssetAccessDelegate(FAccessAsset AccessDelegate)
```

Выполняет присваивание AssetAccessDelegate из AccessDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 896–899

```
898 Записывает в AssetAccessDelegate значение AccessDelegate
```

<a id="sym-1559779"></a>

## FSlateApplication::SetWidgetReflectorDebugAccessDelegate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 902 · function

```
void FSlateApplication::SetWidgetReflectorDebugAccessDelegate(FAccessDebugObject AccessDelegate)
```

Выполняет присваивание DebugObjectAccessDelegate из AccessDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 902–905

```
904 Записывает в DebugObjectAccessDelegate значение AccessDelegate
```

<a id="sym-1559780"></a>

## FSlateApplication::SetApplicationScale

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 908 · function

```
void FSlateApplication::SetApplicationScale(float InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 908–908

```
908 Записывает в Scale значение InScale
```

<a id="sym-1559781"></a>

## FSlateApplication::GetInitialDisplayMetrics

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 910 · function

```
void FSlateApplication::GetInitialDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

Передаёт управление PlatformApplication->GetInitialDisplayMetrics с аргументами  OutDisplayMetrics . Сам вызов записан как отдельная инструкция.

AST · строки 910–910

```
910 Вызывает PlatformApplication->GetInitialDisplayMetrics( OutDisplayMetrics )
```

<a id="sym-1559782"></a>

## FSlateApplication::IsDragDropping

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 913 · prototype

```
bool FSlateApplication::IsDragDropping() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554693)

Комментарий исходника

```
Are we drag-dropping right now?
```

<a id="sym-1559783"></a>

## FSlateApplication::IsDragDroppingAffected

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 916 · prototype

```
bool FSlateApplication::IsDragDroppingAffected(const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554694)

Комментарий исходника

```
Are we drag-dropping and are we affected by this pointer event?
```

<a id="sym-1559784"></a>

## FSlateApplication::GetDragDroppingContent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 919 · prototype

```
TSharedPtr<class FDragDropOperation> FSlateApplication::GetDragDroppingContent() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554695)

Комментарий исходника

```
Get the current drag-dropping content
```

<a id="sym-1559785"></a>

## FSlateApplication::CancelDragDrop

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 922 · prototype

```
void FSlateApplication::CancelDragDrop()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554696)

Комментарий исходника

```
Cancels any in flight drag and drops
```

<a id="sym-1559786"></a>

## FSlateApplication::GetNormalExecutionAttribute

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 928 · function

```
const TAttribute<bool> & FSlateApplication::GetNormalExecutionAttribute() const
```

Границы Ctags · строки 928–928

```
928 Возвращает NormalExecutionGetter
```

<a id="sym-1559787"></a>

## FSlateApplication::IsNormalExecution

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 933 · function

```
bool FSlateApplication::IsNormalExecution() const
```

Возвращает результат применения оператора ! к GIntraFrameDebuggingGameThread.

AST · строки 933–933

```
933 Возвращает !GIntraFrameDebuggingGameThread
```

<a id="sym-1559788"></a>

## FSlateApplication::InKismetDebuggingMode

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 938 · function

```
bool FSlateApplication::InKismetDebuggingMode() const
```

AST · строки 938–938

```
938 Возвращает GIntraFrameDebuggingGameThread
```

<a id="sym-1559789"></a>

## FSlateApplication::EnterDebuggingMode

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 944 · prototype

```
void FSlateApplication::EnterDebuggingMode()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554491)

Комментарий исходника

```
Enters debugging mode which is a special state that causes the
Slate application to tick in place which in the middle of a stack frame
```

<a id="sym-1559790"></a>

## FSlateApplication::LeaveDebuggingMode

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 951 · prototype

```
void FSlateApplication::LeaveDebuggingMode(bool bLeavingDebugForSingleStep=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554493)

Комментарий исходника

```
Leaves debugging mode

@param bLeavingDebugForSingleStep	Whether or not we are leaving debug mode due to single stepping
```

<a id="sym-1559791"></a>

## FSlateApplication::FScopedPreventDebuggingMode::FScopedPreventDebuggingMode

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 956 · prototype

```
UE_NODISCARD_CTOR FSlateApplication::FScopedPreventDebuggingMode::FScopedPreventDebuggingMode(FText Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1559792"></a>

## FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 957 · prototype

```
FSlateApplication::FScopedPreventDebuggingMode::~FScopedPreventDebuggingMode()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554495)

<a id="sym-1559793"></a>

## FSlateApplication::CalculatePopupWindowPosition

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 977 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::CalculatePopupWindowPosition(const FSlateRect & InAnchor,const UE::Slate::FDeprecateVector2DParameter & InSize,bool bAutoAdjustForDPIScale=true,const UE::Slate::FDeprecateVector2DParameter & InProposedPlacement=FVector2f::ZeroVector,const EOrientation Orientation=Orient_Vertical,const EPopupLayoutMode=EPopupLayoutMode::Menu) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554521)

Комментарий исходника

```
Calculates the popup window position from the passed in window position and size. 
Adjusts position for popup windows which are outside of the work area of the monitor where they reside

@param InAnchor				 The current(suggested) window position and size of an area which may not be covered by the popup.
@param InSize				 The size of the window
@param bAutoAdjustForDPIScale Whether the method should attempt to correct for the DPI scale of the monitor.
@param InProposedPlacement	 The location on screen where the popup should go if allowed. If zero this will be determined from Orientation and Anchor
@param Orientation			 The direction of the popup.
							 If vertical it will attempt to open below the anchor but will open above if there is no room.
							 If horizontal it will attempt to open below the anchor but will open above if there is no room.
@param LayoutMode			 Determines whether the popup is allowed to flip to the other side of the anchor when there is no room on the screen.
@return The adjusted position
```

<a id="sym-1559794"></a>

## FSlateApplication::CalculateTooltipWindowPosition

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 988 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::CalculateTooltipWindowPosition(const FSlateRect & InAnchorRect,const UE::Slate::FDeprecateVector2DParameter & InSize,bool bAutoAdjustForDPIScale,EPopupCursorOverlapMode CursorOverlapMode=EPopupCursorOverlapMode::PreventOverlap) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554520)

Комментарий исходника

```
Calculates the tooltip window position.

@param InAnchorRect The current(suggested) window position and size of an area which may not be covered by the popup.
@param InSize The size of the tooltip window.
@param bAutoAdjustForDPIScale Whether the method should attempt to correct for the DPI scale of the monitor.
@param CursorOverlapMode Whether the tooltip window should be permitted to open under the position of the cursor.
@return The suggested position.
```

<a id="sym-1559795"></a>

## FSlateApplication::IsWindowInDestroyQueue

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 996 · prototype

```
bool FSlateApplication::IsWindowInDestroyQueue(TSharedRef<SWindow> Window) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554497)

Комментарий исходника

```
Is the window in the app's destroy queue? If so it will be destroyed next tick.

@param Window		The window to find in the destroy list
@return				true if Window is in the destroy queue
```

<a id="sym-1559796"></a>

## FSlateApplication::IsRunningAtTargetFrameRate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 999 · prototype

```
bool FSlateApplication::IsRunningAtTargetFrameRate() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554522)

Комментарий исходника

```
@return	Returns true if the application's average frame rate is at least as high as our target frame rate that satisfies our requirement for a smooth and responsive UI experience
```

<a id="sym-1559797"></a>

## FSlateApplication::AreMenuAnimationsEnabled

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1002 · prototype

```
bool FSlateApplication::AreMenuAnimationsEnabled() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554523)

Комментарий исходника

```
@return Returns true if transition effects for new menus and windows should be played
```

<a id="sym-1559798"></a>

## FSlateApplication::EnableMenuAnimations

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1010 · prototype

```
void FSlateApplication::EnableMenuAnimations(const bool bEnableAnimations)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554524)

Комментарий исходника

```
Sets whether transition effects for new menus and windows should be played.  This can be called at any time.

@param	bEnableAnimations	True if animations should be used, otherwise false.
```

<a id="sym-1559799"></a>

## FSlateApplication::SetPlatformApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1012 · prototype

```
void FSlateApplication::SetPlatformApplication(const TSharedRef<class GenericApplication> & InPlatformApplication)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554323)

<a id="sym-1559800"></a>

## FSlateApplication::OverridePlatformApplication

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1018 · prototype

```
void FSlateApplication::OverridePlatformApplication(TSharedPtr<class GenericApplication> InPlatformApplication)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554324)

Комментарий исходника

```
Replace the current platform application with a custom version.
@param InPlatformApplication - The replacement platform application.
```

<a id="sym-1559801"></a>

## FSlateApplication::SetAppIcon

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1022 · prototype

```
void FSlateApplication::SetAppIcon(const FSlateBrush * const InAppIcon)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554525)

Комментарий исходника

```
Set the global application icon
```

<a id="sym-1559802"></a>

## FSlateApplication::ExternalUIChange

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1025 · function

```
void FSlateApplication::ExternalUIChange(bool bIsOpening)
```

Выполняет присваивание bIsExternalUIOpened из bIsOpening. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1025–1028

```
1027 Записывает в bIsExternalUIOpened значение bIsOpening
```

<a id="sym-1559803"></a>

## FSlateApplication::ShowVirtualKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1036 · prototype

```
void FSlateApplication::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554528)

Комментарий исходника

```
Shows or hides an onscreen keyboard

@param bShow	true to show the keyboard, false to hide it
@param TextEntryWidget The widget that will receive the input from the virtual keyboard
```

<a id="sym-1559804"></a>

## FSlateApplication::AllowMoveCursor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1039 · prototype

```
bool FSlateApplication::AllowMoveCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554529)

Комментарий исходника

```
@return true if the current platform allows cursor positioning in editable text boxes
```

<a id="sym-1559805"></a>

## FSlateApplication::GetWorkArea

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1042 · prototype

```
FSlateRect FSlateApplication::GetWorkArea(const FSlateRect & InRect) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554531)

Комментарий исходника

```
Get the work area that has the largest intersection with the specified rectangle
```

<a id="sym-1559806"></a>

## FSlateApplication::NativeApp_ShowKeyboard

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1049 · function

```
void FSlateApplication::NativeApp_ShowKeyboard(bool bShow,FString InitialString="",int32 SelectionStart=-1,int32 SelectionEnd=-1)
```

AST · строки 1049–1052

```
1050 Пустое тело функции.
```

<a id="sym-1559807"></a>

## FSlateApplication::SupportsSourceAccess

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1055 · prototype

```
bool FSlateApplication::SupportsSourceAccess() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554532)

Комментарий исходника

```
@return true if the current platform allows source code access
```

<a id="sym-1559808"></a>

## FSlateApplication::GotoLineInSource

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1058 · prototype

```
void FSlateApplication::GotoLineInSource(const FString & FileName,int32 LineNumber) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554533)

Комментарий исходника

```
Opens the current platform's code editing IDE (if necessary) and focuses the specified line in the specified file. Will only work if SupportsSourceAccess() returns true
```

<a id="sym-1559809"></a>

## FSlateApplication::GetPopupSupport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1061 · function

```
FPopupSupport & FSlateApplication::GetPopupSupport()
```

Границы Ctags · строки 1061–1061

```
1061 Возвращает PopupSupport
```

<a id="sym-1559810"></a>

## FSlateApplication::ForceRedrawWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1066 · prototype

```
void FSlateApplication::ForceRedrawWindow(const TSharedRef<SWindow> & InWindowToDraw)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554534)

Комментарий исходника

```
Forces the window to redraw immediately.
```

<a id="sym-1559811"></a>

## FSlateApplication::TakeScreenshot

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1074 · prototype

```
bool FSlateApplication::TakeScreenshot(const TSharedRef<SWidget> & Widget,TArray<FColor> & OutColorData,FIntVector & OutSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554535)

Комментарий исходника

```
Takes a screenshot of the widget writing the results into the color buffer provided.  Note that the format is BGRA.
the size of the resulting image is also output.

@return true if taking the screenshot was successful.
```

<a id="sym-1559812"></a>

## FSlateApplication::TakeHDRScreenshot

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1082 · prototype

```
bool FSlateApplication::TakeHDRScreenshot(const TSharedRef<SWidget> & Widget,TArray<FLinearColor> & OutColorData,FIntVector & OutSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554536)

Комментарий исходника

```
Takes a screenshot of the widget writing the results into the color buffer provided.  This is to be used with HDR buffers
the size of the resulting image is also output.

@return true if taking the screenshot was successful.
```

<a id="sym-1559813"></a>

## FSlateApplication::TakeScreenshot

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1090 · prototype

```
bool FSlateApplication::TakeScreenshot(const TSharedRef<SWidget> & Widget,const FIntRect & InnerWidgetArea,TArray<FColor> & OutColorData,FIntVector & OutSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554538)

Комментарий исходника

```
Takes a screenshot of the widget writing the results into the color buffer provided, this version allows you to provide 
an inner area to screenshot.  Note that the format is BGRA.  The size of the resulting image is also output.

@return true if taking the screenshot was successful.
```

<a id="sym-1559814"></a>

## FSlateApplication::TakeHDRScreenshot

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1098 · prototype

```
bool FSlateApplication::TakeHDRScreenshot(const TSharedRef<SWidget> & Widget,const FIntRect & InnerWidgetArea,TArray<FLinearColor> & OutColorData,FIntVector & OutSize)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554539)

Комментарий исходника

```
Takes a screenshot of the widget writing the results into the color buffer provided, this version allows you to provide
an inner area to screenshot.  Note that the format is BGRA.  The size of the resulting image is also output.

@return true if taking the screenshot was successful.
```

<a id="sym-1559815"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1101 · function

```
TSharedPtr<const FSlateUser> FSlateApplication::GetUser(int32 UserIndex) const
```

AST · строки 1101–1104

```
1103 Возвращает Users.IsValidIndex(UserIndex) ? Users[UserIndex] : nullptr
```

<a id="sym-1559816"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1105 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetUser(int32 UserIndex)
```

AST · строки 1105–1108

```
1107 Возвращает Users.IsValidIndex(UserIndex) ? Users[UserIndex] : nullptr
```

<a id="sym-1559817"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1109 · prototype

```
TSharedPtr<FSlateUser> FSlateApplication::GetUser(FPlatformUserId PlatformUser)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554540)

<a id="sym-1559818"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1110 · function

```
TSharedPtr<const FSlateUser> FSlateApplication::GetUser(const FInputEvent & InputEvent) const
```

AST · строки 1110–1110

```
1110 Возвращает GetUser(InputEvent.GetUserIndex())
```

<a id="sym-1559819"></a>

## FSlateApplication::GetUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1111 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetUser(const FInputEvent & InputEvent)
```

AST · строки 1111–1111

```
1111 Возвращает GetUser(InputEvent.GetUserIndex())
```

<a id="sym-1559820"></a>

## FSlateApplication::GetUserFromControllerId

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1113 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetUserFromControllerId(int32 ControllerId)
```

AST · строки 1113–1121

```
1115 Объявляет — TOptional<int32> UserIndex = GetUserIndexForController(ControllerId);
1116 Если (UserIndex.IsSet())
1118   Возвращает GetUser(UserIndex.GetValue())
1120 Возвращает nullptr
```

<a id="sym-1559821"></a>

## FSlateApplication::GetUserFromControllerId

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1122 · function

```
TSharedPtr<const FSlateUser> FSlateApplication::GetUserFromControllerId(int32 ControllerId) const
```

AST · строки 1122–1130

```
1124 Объявляет — TOptional<int32> UserIndex = GetUserIndexForController(ControllerId);
1125 Если (UserIndex.IsSet())
1127   Возвращает GetUser(UserIndex.GetValue())
1129 Возвращает nullptr
```

<a id="sym-1559822"></a>

## FSlateApplication::GetUserFromPlatformUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1132 · prototype

```
TSharedPtr<FSlateUser> FSlateApplication::GetUserFromPlatformUser(FPlatformUserId PlatformUser)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554541)

<a id="sym-1559823"></a>

## FSlateApplication::GetUserFromPlatformUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1134 · prototype

```
TSharedPtr<const FSlateUser> FSlateApplication::GetUserFromPlatformUser(FPlatformUserId PlatformUser) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554542)

<a id="sym-1559824"></a>

## FSlateApplication::GetCursorUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1137 · function

```
TSharedPtr<const FSlateUser> FSlateApplication::GetCursorUser() const
```

AST · строки 1137–1142

```
1139 Объявляет — TSharedPtr<const FSlateUser> SlateUser = GetUser(CursorUserIndex);
1140 Вызывает check(SlateUser.IsValid())
1141 Возвращает SlateUser
```

<a id="sym-1559825"></a>

## FSlateApplication::GetCursorUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1143 · function

```
TSharedPtr<FSlateUser> FSlateApplication::GetCursorUser()
```

AST · строки 1143–1148

```
1145 Объявляет — TSharedPtr<FSlateUser> SlateUser = GetUser(CursorUserIndex);
1146 Вызывает check(SlateUser.IsValid())
1147 Возвращает SlateUser
```

<a id="sym-1559826"></a>

## FSlateApplication::FindOrCreateVirtualUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1154 · prototype

```
TSharedRef<FSlateVirtualUserHandle> FSlateApplication::FindOrCreateVirtualUser(int32 VirtualUserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554543)

Комментарий исходника

```
@return a handle for the existing or newly created virtual slate user.  This is handy when you need to create
virtual hardware users for slate components in the virtual world that may need to be interacted with with virtual hardware.
```

<a id="sym-1559827"></a>

## FSlateApplication::UnregisterUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1157 · prototype

```
void FSlateApplication::UnregisterUser(int32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554549)

Комментарий исходника

```
@todo DanH: This is only getting called by the WidgetInteractionComponent. There's some piping to be set up here for this to be fully accurate for splitscreen
```

<a id="sym-1559828"></a>

## FSlateApplication::ForEachUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1160 · prototype

```
void FSlateApplication::ForEachUser(TFunctionRef<void (FSlateUser &)> InPredicate,bool bIncludeVirtualUsers=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554550)

Комментарий исходника

```
Allows you do some operations for every registered user.
```

<a id="sym-1559829"></a>

## FSlateApplication::ForEachUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1163 · prototype

```
void FSlateApplication::ForEachUser(TFunctionRef<void (FSlateUser *)> InPredicate,bool bIncludeVirtualUsers=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554551)

<a id="sym-1559830"></a>

## FSlateApplication::GetFixedDeltaTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1169 · function

```
double FSlateApplication::GetFixedDeltaTime()
```

AST · строки 1169–1172

```
1171 Возвращает FixedDeltaTime
```

<a id="sym-1559831"></a>

## FSlateApplication::SetFixedDeltaTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1178 · prototype

```
void FSlateApplication::SetFixedDeltaTime(double InSeconds)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554553)

Комментарий исходника

```
Sets time step in seconds if a fixed delta time is wanted.
@param seconds Time step in seconds for fixed delta time.
```

<a id="sym-1559832"></a>

## FSlateApplication::RegisterNewUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1186 · prototype

```
TSharedRef<FSlateUser> FSlateApplication::RegisterNewUser(int32 UserIndex,bool bIsVirtual=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554547)

Комментарий исходника

```
Register a new user with Slate.  Normally this is unnecessary as Slate automatically adds
a user entry if it gets input from a controller for that index.  Might happen if the user
allocates the virtual user.
```

<a id="sym-1559833"></a>

## FSlateApplication::RegisterNewUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1193 · prototype

```
TSharedRef<FSlateUser> FSlateApplication::RegisterNewUser(FPlatformUserId PlatformUserId,bool bIsVirtual=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554548)

Комментарий исходника

```
Register a new user with Slate.  Normally this is unnecessary as Slate automatically adds
a user entry if it gets input from a controller for that index.  Might happen if the user
allocates the virtual user.
```

<a id="sym-1559834"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1199 · prototype

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(int32 UserIndex)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554544)

Комментарий исходника

```
Locates the SlateUser object corresponding to the index, creating a new one if it doesn't exist.
Asserts if given an invalid (ie, negative) index.
```

<a id="sym-1559835"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1205 · prototype

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(FPlatformUserId PlatformUserId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554545)

Комментарий исходника

```
Locates the SlateUser object corresponding to the index, creating a new one if it doesn't exist.
Asserts if given an invalid (ie, negative) index.
```

<a id="sym-1559836"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1212 · prototype

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554546)

Комментарий исходника

```
Locates the SlateUser object corresponding to the input device id, creating a new one if it doesn't exist.
This will call GetOrCreateUser for the owning Platform User of the given input device.
Asserts if given an invalid (ie, negative) index.
```

<a id="sym-1559837"></a>

## FSlateApplication::GetOrCreateUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1214 · function

```
TSharedRef<FSlateUser> FSlateApplication::GetOrCreateUser(const FInputEvent & InputEvent)
```

AST · строки 1214–1214

```
1214 Возвращает GetOrCreateUser(InputEvent.GetUserIndex())
```

<a id="sym-1559838"></a>

## FSlateApplication::TransformPointerEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1219 · prototype

```
FPointerEvent FSlateApplication::TransformPointerEvent(const FPointerEvent & PointerEvent,const TSharedPtr<SWindow> & Window) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554560)

Комментарий исходника

```
Transforms a pointer event to account for non-standard viewport resolutions
```

<a id="sym-1559839"></a>

## FSlateApplication::DoesWidgetHaveMouseCaptureByUser

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1221 · prototype

```
bool FSlateApplication::DoesWidgetHaveMouseCaptureByUser(const TSharedPtr<const SWidget> Widget,int32 UserIndex,TOptional<int32> PointerIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554561)

<a id="sym-1559840"></a>

## FSlateApplication::DoesWidgetHaveMouseCapture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1222 · prototype

```
bool FSlateApplication::DoesWidgetHaveMouseCapture(const TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554562)

<a id="sym-1559841"></a>

## FSlateApplication::HasUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1224 · prototype

```
TOptional<EFocusCause> FSlateApplication::HasUserFocus(const TSharedPtr<const SWidget> Widget,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554563)

<a id="sym-1559842"></a>

## FSlateApplication::HasAnyUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1225 · prototype

```
TOptional<EFocusCause> FSlateApplication::HasAnyUserFocus(const TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554564)

<a id="sym-1559843"></a>

## FSlateApplication::IsWidgetDirectlyHovered

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1226 · prototype

```
bool FSlateApplication::IsWidgetDirectlyHovered(const TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554565)

<a id="sym-1559844"></a>

## FSlateApplication::ShowUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1227 · prototype

```
bool FSlateApplication::ShowUserFocus(const TSharedPtr<const SWidget> Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554566)

<a id="sym-1559845"></a>

## FSlateApplication::GetRelevantNavConfig

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1229 · prototype

```
TSharedRef<FNavigationConfig> FSlateApplication::GetRelevantNavConfig(int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554567)

<a id="sym-1559846"></a>

## FSlateApplication::OnShutdown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1232 · prototype

```
void FSlateApplication::OnShutdown()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554469)

Комментарий исходника

```
Called when the slate application is being shut down.
```

<a id="sym-1559847"></a>

## FSlateApplication::DestroyRenderer

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1234 · prototype

```
void FSlateApplication::DestroyRenderer()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554338)

<a id="sym-1559848"></a>

## FSlateApplication::TickTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1237 · prototype

```
void FSlateApplication::TickTime()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554368)

Комментарий исходника

```
Advances time for the application.
```

<a id="sym-1559849"></a>

## FSlateApplication::TickPlatform

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1242 · prototype

```
void FSlateApplication::TickPlatform(float DeltaTime)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554369)

Комментарий исходника

```
Pumps and ticks the platform.
```

<a id="sym-1559850"></a>

## FSlateApplication::TickAndDrawWidgets

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1247 · prototype

```
void FSlateApplication::TickAndDrawWidgets(float DeltaTime)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554373)

Комментарий исходника

```
Ticks and paints the actual Slate portion of the application.
```

<a id="sym-1559851"></a>

## FSlateApplication::DrawWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1250 · prototype

```
void FSlateApplication::DrawWindows()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554350)

Комментарий исходника

```
Draws Slate windows. Should only be called by the application's main loop or renderer.
```

<a id="sym-1559852"></a>

## FSlateApplication::PrivateDrawWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1255 · prototype

```
void FSlateApplication::PrivateDrawWindows(TSharedPtr<SWindow> DrawOnlyThisWindow=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554359)

Комментарий исходника

```
Draws slate windows, optionally only drawing the passed in window
```

<a id="sym-1559853"></a>

## FSlateApplication::DrawPrepass

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1260 · prototype

```
void FSlateApplication::DrawPrepass(TSharedPtr<SWindow> DrawOnlyThisWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554357)

Комментарий исходника

```
Pre-pass step before drawing windows to compute geometry size and reshape autosized windows
```

<a id="sym-1559854"></a>

## FSlateApplication::DrawWindowAndChildren

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1265 · prototype

```
void FSlateApplication::DrawWindowAndChildren(const TSharedRef<SWindow> & WindowToDraw,struct FDrawWindowArgs & DrawWindowArgs)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554352)

Комментарий исходника

```
Draws a window and its children
```

<a id="sym-1559855"></a>

## FSlateApplication::GetAllVisibleChildWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1270 · prototype

```
void FSlateApplication::GetAllVisibleChildWindows(TArray<TSharedRef<SWindow>> & OutWindows,TSharedRef<SWindow> CurrentWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554490)

Комментарий исходника

```
Gets all visible child windows of a window.
```

<a id="sym-1559856"></a>

## FSlateApplication::ThrottleApplicationBasedOnMouseMovement

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1273 · prototype

```
void FSlateApplication::ThrottleApplicationBasedOnMouseMovement()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554376)

Комментарий исходника

```
Engages or disengages application throttling based on user behavior
```

<a id="sym-1559857"></a>

## FSlateApplication::LocateWidgetInWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1275 · prototype

```
FWidgetPath FSlateApplication::LocateWidgetInWindow(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TSharedRef<SWindow> & Window,bool bIgnoreEnabledStatus,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554377)

<a id="sym-1559858"></a>

## FSlateApplication::SetupPhysicalSensitivities

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1281 · prototype

```
void FSlateApplication::SetupPhysicalSensitivities()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554333)

Комментарий исходника

```
Sets up any values that need to be based on the physical dimensions of the device.  
Such as dead zones associated with precise tapping...etc
```

<a id="sym-1559859"></a>

## FSlateApplication::ProcessMouseMoveEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1292 · prototype

```
bool FSlateApplication::ProcessMouseMoveEvent(const FPointerEvent & MouseEvent,bool bIsSynthetic=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554628)

Комментарий исходника

```
Called by the native application in response to a mouse move. Routs the event to Slate Widgets.

@param  InMouseEvent  Mouse event
@param  bIsSynthetic  True when the even is synthesized by slate.
@return  Was this event handled by the Slate application?
```

<a id="sym-1559860"></a>

## FSlateApplication::ProcessMouseButtonDownEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1302 · prototype

```
bool FSlateApplication::ProcessMouseButtonDownEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554595)

Комментарий исходника

```
Called by the native application in response to a mouse button press. Routs the event to Slate Widgets.

@param  PlatformWindow  The platform window the event originated from, used to set focus at the platform level. 
                        If Invalid the Mouse event will work but there will be no effect on the platform.
@param  InMouseEvent    Mouse event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559861"></a>

## FSlateApplication::ProcessMouseButtonUpEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1310 · prototype

```
bool FSlateApplication::ProcessMouseButtonUpEvent(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554620)

Комментарий исходника

```
Called by the native application in response to a mouse button release. Routs the event to Slate Widgets.

@param  InMouseEvent  Mouse event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559862"></a>

## FSlateApplication::ProcessMouseButtonDoubleClickEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1318 · prototype

```
bool FSlateApplication::ProcessMouseButtonDoubleClickEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554615)

Комментарий исходника

```
Called by the native application in response to a mouse release. Routs the event to Slate Widgets.

@param  InMouseEvent  Mouse event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559863"></a>

## FSlateApplication::ProcessMouseWheelOrGestureEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1327 · prototype

```
bool FSlateApplication::ProcessMouseWheelOrGestureEvent(const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554623)

Комментарий исходника

```
Called by the native application in response to a mouse wheel spin or a touch gesture. Routs the event to Slate Widgets.

@param  InWheelEvent    Mouse wheel event details
@param  InGestureEvent  Optional gesture event details
@return  Was this event handled by the Slate application?
```

<a id="sym-1559864"></a>

## FSlateApplication::ProcessKeyCharEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1335 · prototype

```
bool FSlateApplication::ProcessKeyCharEvent(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554577)

Комментарий исходника

```
Called when a character is entered

@param  InCharacterEvent  Character event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559865"></a>

## FSlateApplication::ProcessKeyDownEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1343 · prototype

```
bool FSlateApplication::ProcessKeyDownEvent(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554580)

Комментарий исходника

```
Called when a key is pressed

@param  InKeyEvent  Keyb event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559866"></a>

## FSlateApplication::ProcessKeyUpEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1351 · prototype

```
bool FSlateApplication::ProcessKeyUpEvent(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554584)

Комментарий исходника

```
Called when a key is released

@param  InKeyEvent  Key event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559867"></a>

## FSlateApplication::ProcessAnalogInputEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1359 · prototype

```
bool FSlateApplication::ProcessAnalogInputEvent(const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554587)

Комментарий исходника

```
Called when a analog input values change

@param  InAnalogInputEvent Analog input event
@return  Was this event handled by the Slate application?
```

<a id="sym-1559868"></a>

## FSlateApplication::ProcessDragEnterEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1368 · prototype

```
bool FSlateApplication::ProcessDragEnterEvent(TSharedRef<SWindow> WindowEntered,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554683)

Комментарий исходника

```
Called when a drag from an external (non-slate) source enters a window

@param WindowEntered  The window that was entered by the drag and drop
@param DragDropEvent  Describes the mouse state (position, pressed buttons, etc) and associated payload
@return true if the drag enter was handled and can be processed by some widget in this window; false otherwise
```

<a id="sym-1559869"></a>

## FSlateApplication::ProcessTouchStartedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1375 · prototype

```
void FSlateApplication::ProcessTouchStartedEvent(const TSharedPtr<FGenericWindow> & PlatformWindow,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554646)

Комментарий исходника

```
Called when a touchpad touch is started (finger down) when polling game device state

@param ControllerEvent	The touch event generated
```

<a id="sym-1559870"></a>

## FSlateApplication::ProcessTouchMovedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1382 · prototype

```
void FSlateApplication::ProcessTouchMovedEvent(const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554648)

Комментарий исходника

```
Called when a touchpad touch is moved  (finger moved) when polling game device state

@param ControllerEvent	The touch event generated
```

<a id="sym-1559871"></a>

## FSlateApplication::ProcessTouchEndedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1389 · prototype

```
void FSlateApplication::ProcessTouchEndedEvent(const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554650)

Комментарий исходника

```
Called when a touchpad touch is ended (finger lifted) when polling game device state

@param ControllerEvent	The touch event generated
```

<a id="sym-1559872"></a>

## FSlateApplication::ProcessMotionDetectedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1396 · prototype

```
void FSlateApplication::ProcessMotionDetectedEvent(const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554655)

Комментарий исходника

```
Called when motion is detected (controller or device) when polling game device state

@param MotionEvent		The motion event generated
```

<a id="sym-1559873"></a>

## FSlateApplication::ProcessWindowActivatedEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1404 · prototype

```
bool FSlateApplication::ProcessWindowActivatedEvent(const FWindowActivateEvent & ActivateEvent)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554669)

Комментарий исходника

```
Called by the native application in response to an activation or deactivation. 

@param ActivateEvent Information about the window activation/deactivation
@return  Was this event handled by the Slate application?
```

<a id="sym-1559874"></a>

## FSlateApplication::ProcessApplicationActivationEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1411 · prototype

```
void FSlateApplication::ProcessApplicationActivationEvent(bool InAppActivated)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554671)

Комментарий исходника

```
Called when the application is activated (i.e. one of its windows becomes active) or deactivated.

@param InAppActivated Whether the application was activated.
```

<a id="sym-1559875"></a>

## FSlateApplication::IsProcessingInput

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1416 · function

```
bool FSlateApplication::IsProcessingInput() const
```

Результат определяет оператор > для левого операнда ProcessingInput и правого операнда 0.

AST · строки 1416–1416

```
1416 Возвращает ProcessingInput > 0
```

<a id="sym-1559876"></a>

## FSlateApplication::GetNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1420 · function

```
TSharedRef<FNavigationConfig> FSlateApplication::GetNavigationConfig() const
```

AST · строки 1420–1420

```
1420 Возвращает NavigationConfig
```

<a id="sym-1559877"></a>

## FSlateApplication::SetNavigationConfig

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1426 · prototype

```
void FSlateApplication::SetNavigationConfig(TSharedRef<FNavigationConfig> InNavigationConfig)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554674)

Комментарий исходника

```
Sets the navigation config.  If you need to control navigation config dynamically, you
should subclass FNavigationConfig to be dynamically adjustable to your needs.
```

<a id="sym-1559878"></a>

## FSlateApplication::SetNavigationConfigFactory

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1433 · function

```
void FSlateApplication::SetNavigationConfigFactory(TFunction<TSharedRef<FNavigationConfig> ()> InNavigationConfigFactory)
```

AST · строки 1433–1433

```
1433 Пустое тело функции.
```

<a id="sym-1559879"></a>

## FSlateApplication::CloseAllWindowsImmediately

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1438 · prototype

```
void FSlateApplication::CloseAllWindowsImmediately()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554470)

Комментарий исходника

```
Closes all active windows immediately
```

<a id="sym-1559880"></a>

## FSlateApplication::DestroyWindowsImmediately

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1445 · prototype

```
void FSlateApplication::DestroyWindowsImmediately()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554472)

Комментарий исходника

```
Destroy the native and slate windows in the array provided.

@param WindowsToDestroy   Destroy these windows
```

<a id="sym-1559881"></a>

## FSlateApplication::ProcessExternalReply

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1455 · prototype

```
void FSlateApplication::ProcessExternalReply(const FWidgetPath & CurrentEventPath,const FReply TheReply,const int32 UserIndex=0,const int32 PointerIndex=10)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554478)

Комментарий исходника

```
Apply any requests from the Reply to the application. E.g. Capture mouse

@param CurrentEventPath   The WidgetPath along which the reply-generated event was routed
@param TheReply           The reply generated by an event that was being processed.
@param UserIndex			 User index that generated the event we are replying to (defaults to 0, at least for now)
@param PointerIndex		 Pointer index that generated the event we are replying to
```

<a id="sym-1559882"></a>

## FSlateApplication::ProcessReply

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1466 · prototype

```
void FSlateApplication::ProcessReply(const FWidgetPath & CurrentEventPath,const FReply & TheReply,const FWidgetPath * WidgetsUnderMouse,const FPointerEvent * InMouseEvent,const uint32 UserIndex=0)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554479)

Комментарий исходника

```
Apply any requests from the Reply to the application. E.g. Capture mouse

@param CurrentEventPath   The WidgetPath along which the reply-generated event was routed
@param TheReply           The reply generated by an event that was being processed.
@param WidgetsUnderMouse  Optional widgets currently under the mouse; initiating drag and drop needs access to widgets under the mouse.
@param InMouseEvent       Optional mouse event that caused this action.
@param UserIndex			 User index that generated the event we are replying to (defaults to 0, at least for now)
```

<a id="sym-1559883"></a>

## FSlateApplication::QueryCursor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1469 · prototype

```
void FSlateApplication::QueryCursor()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554483)

Комментарий исходника

```
Bubble a request for which cursor to display for widgets under the mouse or the widget that captured the mouse.
```

<a id="sym-1559884"></a>

## FSlateApplication::ProcessCursorReply

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1476 · prototype

```
void FSlateApplication::ProcessCursorReply(const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554484)

Комментарий исходника

```
Apply any requests from the CursorReply

@param CursorReply        The reply generated by an event that was being processed.
```

<a id="sym-1559885"></a>

## FSlateApplication::SpawnToolTip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1484 · prototype

```
void FSlateApplication::SpawnToolTip(const TSharedRef<IToolTip> & InToolTip,const UE::Slate::FDeprecateVector2DParameter & InSpawnLocation)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554485)

Комментарий исходника

```
Spawns a tool tip window.  If an existing tool tip window is open, it will be dismissed first.

@param	InToolTip           Widget to display.
@param	InSpawnLocation     Screen space location to show the tool tip (window top left)
```

<a id="sym-1559886"></a>

## FSlateApplication::CloseToolTip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1487 · prototype

```
void FSlateApplication::CloseToolTip()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554486)

Комментарий исходника

```
Closes the open tool-tip, if a tool-tip is open
```

<a id="sym-1559887"></a>

## FSlateApplication::UpdateToolTip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1489 · prototype

```
void FSlateApplication::UpdateToolTip(bool bAllowSpawningOfNewToolTips)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554487)

<a id="sym-1559888"></a>

## FSlateApplication::GetInteractiveTopLevelWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1492 · prototype

```
TArray<TSharedRef<SWindow>> FSlateApplication::GetInteractiveTopLevelWindows()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554488)

Комментарий исходника

```
@return an array of top-level windows that can be interacted with. e.g. when a modal window is up, only return the modal window
```

<a id="sym-1559889"></a>

## FSlateApplication::GetAllVisibleWindowsOrdered

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1495 · prototype

```
void FSlateApplication::GetAllVisibleWindowsOrdered(TArray<TSharedRef<SWindow>> & OutWindows)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554489)

Комментарий исходника

```
Gets all visible slate windows ordered from back to front based on child hierarchies
```

<a id="sym-1559890"></a>

## FSlateApplication::IsFakingTouchEvents

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1498 · prototype

```
bool FSlateApplication::IsFakingTouchEvents() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554592)

Комментарий исходника

```
@return true if mouse events are being turned into touch events, and touch UI should be forced on
```

<a id="sym-1559891"></a>

## FSlateApplication::SetGameIsFakingTouchEvents

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1501 · prototype

```
void FSlateApplication::SetGameIsFakingTouchEvents(const bool bIsFaking,FVector2D * CursorLocation=nullptr)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554590)

Комментарий исходника

```
Sets whether the application is treating mouse events as imitating touch events.  Optional CursorLocation can be supplied to override the platform's belief of where the cursor is
```

<a id="sym-1559892"></a>

## FSlateApplication::SetGameAllowsFakingTouchEvents

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1504 · prototype

```
void FSlateApplication::SetGameAllowsFakingTouchEvents(const bool bAllowFaking)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554591)

Комментарий исходника

```
Sets whether the application is allowed to fake touches or not
```

<a id="sym-1559893"></a>

## FSlateApplication::SetUnhandledKeyDownEventHandler

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1507 · prototype

```
void FSlateApplication::SetUnhandledKeyDownEventHandler(const FOnKeyEvent & NewHandler)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554498)

Комментарий исходника

```
Sets the handler for otherwise unhandled key down events. This is used by the editor to provide a global action list, if the key was not consumed by any widget.
```

<a id="sym-1559894"></a>

## FSlateApplication::SetUnhandledKeyUpEventHandler

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1510 · prototype

```
void FSlateApplication::SetUnhandledKeyUpEventHandler(const FOnKeyEvent & NewHandler)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554499)

Комментарий исходника

```
Sets the handler for otherwise unhandled key down events. This is used by the editor to provide a global action list, if the key was not consumed by any widget.
```

<a id="sym-1559895"></a>

## FSlateApplication::GetLastUserInteractionTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1513 · function

```
double FSlateApplication::GetLastUserInteractionTime() const
```

AST · строки 1513–1513

```
1513 Возвращает LastUserInteractionTime
```

<a id="sym-1559896"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1515 · prototype

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FSlateLastUserInteractionTimeUpdateEvent,double)
```

Явное объявление · строки 1515–1515

```
Объявляет событие. Аргументы объявления — (FSlateApplication,FSlateLastUserInteractionTimeUpdateEvent,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1559897"></a>

## FSlateApplication::GetLastUserInteractionTimeUpdateEvent

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1517 · function

```
FSlateLastUserInteractionTimeUpdateEvent & FSlateApplication::GetLastUserInteractionTimeUpdateEvent()
```

Границы Ctags · строки 1517–1517

```
1517 Возвращает LastUserInteractionTimeUpdateEvent
```

<a id="sym-1559898"></a>

## FSlateApplication::GetDragTriggerDistance

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1520 · prototype

```
float FSlateApplication::GetDragTriggerDistance() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554500)

Комментарий исходника

```
@return the deadzone size for dragging in screen pixels (aka virtual desktop pixels)
```

<a id="sym-1559899"></a>

## FSlateApplication::GetDragTriggerDistanceSquared

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1523 · prototype

```
float FSlateApplication::GetDragTriggerDistanceSquared() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554501)

Комментарий исходника

```
@return the deadzone size squared for dragging in screen pixels (aka virtual desktop pixels)
```

<a id="sym-1559900"></a>

## FSlateApplication::IsLastDragOnDragEnterDisabled

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1526 · prototype

```
bool FSlateApplication::IsLastDragOnDragEnterDisabled() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554506)

Комментарий исходника

```
@return Whether we disable the last drag on a new drag enter event to prevent double drag conflicts.
```

<a id="sym-1559901"></a>

## FSlateApplication::HasTraveledFarEnoughToTriggerDrag

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1529 · prototype

```
bool FSlateApplication::HasTraveledFarEnoughToTriggerDrag(const FPointerEvent & PointerEvent,const UE::Slate::FDeprecateVector2DParameter ScreenSpaceOrigin) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554502)

Комментарий исходника

```
@return true if the difference between the ScreenSpaceOrigin and the ScreenSpacePosition is larger than the trigger distance for dragging in Slate.
```

<a id="sym-1559902"></a>

## FSlateApplication::HasTraveledFarEnoughToTriggerDrag

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1530 · prototype

```
bool FSlateApplication::HasTraveledFarEnoughToTriggerDrag(const FPointerEvent & PointerEvent,const UE::Slate::FDeprecateVector2DParameter ScreenSpaceOrigin,EOrientation Orientation) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554503)

<a id="sym-1559903"></a>

## FSlateApplication::SetDragTriggerDistance

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1533 · prototype

```
void FSlateApplication::SetDragTriggerDistance(float ScreenPixels)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554504)

Комментарий исходника

```
Set the size of the deadzone for dragging in screen pixels
```

<a id="sym-1559904"></a>

## FSlateApplication::ToggleDisableLastDragOnDragEnter

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1536 · prototype

```
void FSlateApplication::ToggleDisableLastDragOnDragEnter(bool bInDisableLastDragOnDragEnter)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554505)

Комментарий исходника

```
Toggle disabling last drag on a new drag enter event to prevent double drag conflicts.
```

<a id="sym-1559905"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1544 · prototype

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554507)

Комментарий исходника

```
Adds input pre-processor if unique.
@param InputProcessor	The input pre-processor to add. Defaults to using the EInputPreProcessorType::Game bucket type and adding at the end of the bucket.
@return True if added to list of input pre-processors, false if not
```

<a id="sym-1559906"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1552 · prototype

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor,const int32 Index)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554508)

Комментарий исходника

```
Adds input pre-processor if unique. 
@param InputProcessor	The input pre-processor to add.
@param Index				Where to insert the InputProcessor within the type bucket. Defaults to using the EInputPreProcessorType::Game type.
@return True if added to list of input pre-processors, false if not
```

<a id="sym-1559907"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1560 · prototype

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor,const EInputPreProcessorType Type)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554509)

Комментарий исходника

```
Adds input pre-processor if unique.
@param InputProcessor	The input pre-processor to add.
@param Type				Which bucket to insert the processor in. Defaults to adding at the end of the bucket.
@return True if added to list of input pre-processors, false if not
```

<a id="sym-1559908"></a>

## FSlateApplication::RegisterInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1568 · prototype

```
bool FSlateApplication::RegisterInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor,const FInputPreprocessorRegistrationKey & Info)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554510)

Комментарий исходника

```
Adds input pre-processor if unique.
@param InputProcessor	The input pre-processor to add.
@param Info				Information specifying which priority type and index should be used to register the pre-processor.
@return True if added to list of input pre-processors, false if not
```

<a id="sym-1559909"></a>

## FSlateApplication::UnregisterInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1574 · prototype

```
void FSlateApplication::UnregisterInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554511)

Комментарий исходника

```
Removes an input pre-processor.
@param InputProcessor	The input pre-processor to Remove.
```

<a id="sym-1559910"></a>

## FSlateApplication::FindInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1582 · prototype

```
int32 FSlateApplication::FindInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554512)

Комментарий исходника

```
Get the index of a registered pre-processor.
@param InputProcessor	The input pre-processor to find.
@return The index of the pre-processor, or INDEX_NONE if not registered.
```

<a id="sym-1559911"></a>

## FSlateApplication::FindInputPreProcessor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1590 · prototype

```
int32 FSlateApplication::FindInputPreProcessor(TSharedPtr<class IInputProcessor> InputProcessor,const EInputPreProcessorType & Type) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554513)

Комментарий исходника

```
Get the index of a registered pre-processor.
@param InputProcessor	The input pre-processor to find.
@param Type				The priority bracket in which the pre-processor should be registered
@return The index of the pre-processor, or INDEX_NONE if not registered.
```

<a id="sym-1559912"></a>

## FSlateApplication::SetCursorRadius

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1593 · prototype

```
void FSlateApplication::SetCursorRadius(float NewRadius)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554514)

Комментарий исходника

```
Sets the hit detection radius of the cursor
```

<a id="sym-1559913"></a>

## FSlateApplication::GetCursorRadius

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1596 · prototype

```
float FSlateApplication::GetCursorRadius() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554515)

Комментарий исходника

```
Getter for the cursor radius
```

<a id="sym-1559914"></a>

## FSlateApplication::SetAllowTooltips

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1598 · prototype

```
void FSlateApplication::SetAllowTooltips(bool bCanShow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554516)

<a id="sym-1559915"></a>

## FSlateApplication::GetAllowTooltips

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1599 · prototype

```
bool FSlateApplication::GetAllowTooltips() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554517)

<a id="sym-1559916"></a>

## FSlateApplication::SetIsFakeTouch

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1602 · prototype

```
void FSlateApplication::SetIsFakeTouch(bool bInIsFakingTouch)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554518)

Комментарий исходника

```
Setter and getter for the touch simulation
```

<a id="sym-1559917"></a>

## FSlateApplication::GetIsFakeTouch

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1603 · prototype

```
bool FSlateApplication::GetIsFakeTouch() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554519)

<a id="sym-1559918"></a>

## FSlateApplication::IsRenderingOffScreen

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1605 · function

```
bool FSlateApplication::IsRenderingOffScreen() const
```

AST · строки 1605–1605

```
1605 Возвращает bRenderOffScreen
```

<a id="sym-1559919"></a>

## FSlateApplication::IsActive

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1611 · function

```
bool FSlateApplication::IsActive() const
```

AST · строки 1611–1614

```
1613 Возвращает bAppIsActive
```

<a id="sym-1559920"></a>

## FSlateApplication::AddWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1616 · prototype

```
TSharedRef<SWindow> FSlateApplication::AddWindow(TSharedRef<SWindow> InSlateWindow,const bool bShowImmediately=true)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554378)

<a id="sym-1559921"></a>

## FSlateApplication::ArrangeWindowToFrontVirtual

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1618 · function

```
void FSlateApplication::ArrangeWindowToFrontVirtual(TArray<TSharedRef<SWindow>> & Windows,const TSharedRef<SWindow> & WindowToBringToFront)
```

Передаёт управление FSlateWindowHelper::ArrangeWindowToFront с аргументами Windows, WindowToBringToFront. Сам вызов записан как отдельная инструкция.

AST · строки 1618–1621

```
1620 Вызывает FSlateWindowHelper::ArrangeWindowToFront(Windows, WindowToBringToFront)
```

<a id="sym-1559922"></a>

## FSlateApplication::FindPathToWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1623 · function

```
bool FSlateApplication::FindPathToWidget(TSharedRef<const SWidget> InWidget,FWidgetPath & OutWidgetPath,EVisibility VisibilityFilter=EVisibility::Visible)
```

AST · строки 1623–1631

```
1625 Если ( !FSlateWindowHelper::FindPathToWidget(GetInteractiveTopLevelWindows(), InWidget, OutWidgetPath, VisibilityFilter) )
1627   Возвращает FSlateWindowHelper::FindPathToWidget(SlateVirtualWindows, InWidget, OutWidgetPath, VisibilityFilter)
1630 Возвращает true
```

<a id="sym-1559923"></a>

## FSlateApplication::GetCurrentTime

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1633 · function

```
const double FSlateApplication::GetCurrentTime() const
```

AST · строки 1633–1636

```
1635 Возвращает CurrentTime
```

<a id="sym-1559924"></a>

## FSlateApplication::GetActiveTopLevelWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1638 · prototype

```
TSharedPtr<SWindow> FSlateApplication::GetActiveTopLevelWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554457)

<a id="sym-1559925"></a>

## FSlateApplication::GetActiveTopLevelRegularWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1640 · prototype

```
TSharedPtr<SWindow> FSlateApplication::GetActiveTopLevelRegularWindow() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554458)

<a id="sym-1559926"></a>

## FSlateApplication::GetAppIcon

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1642 · prototype

```
const FSlateBrush * FSlateApplication::GetAppIcon() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554526)

<a id="sym-1559927"></a>

## FSlateApplication::GetAppIconSmall

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1643 · prototype

```
const FSlateBrush * FSlateApplication::GetAppIconSmall() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554527)

<a id="sym-1559928"></a>

## FSlateApplication::GetApplicationScale

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1645 · function

```
float FSlateApplication::GetApplicationScale() const
```

AST · строки 1645–1645

```
1645 Возвращает Scale
```

<a id="sym-1559929"></a>

## FSlateApplication::GetSoftwareCursorAvailable

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1646 · function

```
bool FSlateApplication::GetSoftwareCursorAvailable() const
```

AST · строки 1646–1646

```
1646 Возвращает bSoftwareCursorAvailable
```

<a id="sym-1559930"></a>

## FSlateApplication::GetSoftwareCursorVis

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1647 · prototype

```
EVisibility FSlateApplication::GetSoftwareCursorVis() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554555)

<a id="sym-1559931"></a>

## FSlateApplication::GetCursorPos

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1649 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetCursorPos() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554342)

<a id="sym-1559932"></a>

## FSlateApplication::GetLastCursorPos

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1650 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetLastCursorPos() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554343)

<a id="sym-1559933"></a>

## FSlateApplication::GetCursorSize

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1651 · prototype

```
UE::Slate::FDeprecateVector2DResult FSlateApplication::GetCursorSize() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554554)

<a id="sym-1559934"></a>

## FSlateApplication::GetKeyboardFocusedWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1653 · prototype

```
TSharedPtr<SWidget> FSlateApplication::GetKeyboardFocusedWidget() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554556)

<a id="sym-1559935"></a>

## FSlateApplication::GetWindowTransparencySupport

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1655 · function

```
EWindowTransparency FSlateApplication::GetWindowTransparencySupport() const
```

Возвращает результат PlatformApplication->GetWindowTransparencySupport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1655–1658

```
1657 Возвращает PlatformApplication->GetWindowTransparencySupport()
```

<a id="sym-1559936"></a>

## FSlateApplication::GetMouseCaptorImpl

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1662 · prototype

```
TSharedPtr<SWidget> FSlateApplication::GetMouseCaptorImpl() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554557)

<a id="sym-1559937"></a>

## FSlateApplication::HasAnyMouseCaptor

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1668 · prototype

```
bool FSlateApplication::HasAnyMouseCaptor() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554558)

<a id="sym-1559938"></a>

## FSlateApplication::HasUserMouseCapture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1669 · prototype

```
bool FSlateApplication::HasUserMouseCapture(int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554559)

<a id="sym-1559939"></a>

## FSlateApplication::GetPreferredWorkArea

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1670 · prototype

```
FSlateRect FSlateApplication::GetPreferredWorkArea() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554530)

<a id="sym-1559940"></a>

## FSlateApplication::HasFocusedDescendants

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1671 · prototype

```
bool FSlateApplication::HasFocusedDescendants(const TSharedRef<const SWidget> & Widget) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554569)

<a id="sym-1559941"></a>

## FSlateApplication::HasUserFocusedDescendants

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1672 · prototype

```
bool FSlateApplication::HasUserFocusedDescendants(const TSharedRef<const SWidget> & Widget,int32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554568)

<a id="sym-1559942"></a>

## FSlateApplication::IsExternalUIOpened

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1673 · prototype

```
bool FSlateApplication::IsExternalUIOpened()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554570)

<a id="sym-1559943"></a>

## FSlateApplication::LocateWindowUnderMouse

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1674 · prototype

```
FWidgetPath FSlateApplication::LocateWindowUnderMouse(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate,const TArray<TSharedRef<SWindow>> & Windows,bool bIgnoreEnabledStatus=false,int32 UserIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554348)

<a id="sym-1559944"></a>

## FSlateApplication::IsWindowHousingInteractiveTooltip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1675 · prototype

```
bool FSlateApplication::IsWindowHousingInteractiveTooltip(const TSharedRef<const SWindow> & WindowToTest) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554349)

<a id="sym-1559945"></a>

## FSlateApplication::MakeImage

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1676 · prototype

```
TSharedRef<SImage> FSlateApplication::MakeImage(const TAttribute<const FSlateBrush * > & Image,const TAttribute<FSlateColor> & Color,const TAttribute<EVisibility> & Visibility) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554571)

<a id="sym-1559946"></a>

## FSlateApplication::MakeWindowTitleBar

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1677 · prototype

```
TSharedRef<SWidget> FSlateApplication::MakeWindowTitleBar(const FWindowTitleBarArgs & InArgs,TSharedPtr<IWindowTitleBar> & OutTitleBar) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554572)

<a id="sym-1559947"></a>

## FSlateApplication::MakeToolTip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1678 · prototype

```
TSharedRef<IToolTip> FSlateApplication::MakeToolTip(const TAttribute<FText> & ToolTipText)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554573)

<a id="sym-1559948"></a>

## FSlateApplication::MakeToolTip

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1679 · prototype

```
TSharedRef<IToolTip> FSlateApplication::MakeToolTip(const FText & ToolTipText)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554574)

<a id="sym-1559949"></a>

## FSlateApplication::RequestDestroyWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1680 · prototype

```
void FSlateApplication::RequestDestroyWindow(TSharedRef<SWindow> WindowToDestroy)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554404)

<a id="sym-1559950"></a>

## FSlateApplication::SetKeyboardFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1681 · prototype

```
bool FSlateApplication::SetKeyboardFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554460)

<a id="sym-1559951"></a>

## FSlateApplication::SetUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1682 · prototype

```
bool FSlateApplication::SetUserFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554461)

<a id="sym-1559952"></a>

## FSlateApplication::SetUserFocusAllowingDescendantFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1683 · prototype

```
bool FSlateApplication::SetUserFocusAllowingDescendantFocus(const uint32 InUserIndex,const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554462)

<a id="sym-1559953"></a>

## FSlateApplication::SetAllUserFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1684 · prototype

```
void FSlateApplication::SetAllUserFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554464)

<a id="sym-1559954"></a>

## FSlateApplication::SetAllUserFocusAllowingDescendantFocus

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1685 · prototype

```
void FSlateApplication::SetAllUserFocusAllowingDescendantFocus(const FWidgetPath & InFocusPath,const EFocusCause InCause)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554466)

<a id="sym-1559955"></a>

## FSlateApplication::GetUserFocusedWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1686 · prototype

```
TSharedPtr<SWidget> FSlateApplication::GetUserFocusedWidget(uint32 UserIndex) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554434)

<a id="sym-1559956"></a>

## FSlateApplication::GetCurrentDebugContextWidget

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1687 · prototype

```
TSharedPtr<SWidget> FSlateApplication::GetCurrentDebugContextWidget() const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554441)

<a id="sym-1559957"></a>

## FSlateApplication::GetTopLevelWindows

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1688 · function

```
const TArray<TSharedRef<SWindow>> FSlateApplication::GetTopLevelWindows() const
```

AST · строки 1688–1688

```
1688 Возвращает SlateWindows
```

<a id="sym-1559958"></a>

## FSlateApplication::DECLARE_EVENT_OneParam

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1690 · function

```
FSlateApplication::DECLARE_EVENT_OneParam(FSlateApplication,FApplicationActivationStateChangedEvent,const bool)
```

Границы Ctags · строки 1690–1691

```
1691 Возвращает ApplicationActivationStateChangedEvent
```

<a id="sym-1559959"></a>

## FSlateApplication::ShouldProcessUserInputMessages

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1697 · prototype

```
bool FSlateApplication::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554575)

<a id="sym-1559960"></a>

## FSlateApplication::OnKeyChar

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1698 · prototype

```
bool FSlateApplication::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554576)

<a id="sym-1559961"></a>

## FSlateApplication::OnKeyDown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1699 · prototype

```
bool FSlateApplication::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554579)

<a id="sym-1559962"></a>

## FSlateApplication::OnKeyUp

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1700 · prototype

```
bool FSlateApplication::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554583)

<a id="sym-1559963"></a>

## FSlateApplication::OnInputLanguageChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1701 · prototype

```
void FSlateApplication::OnInputLanguageChanged()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554586)

<a id="sym-1559964"></a>

## FSlateApplication::OnMouseDown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1702 · prototype

```
bool FSlateApplication::OnMouseDown(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554593)

<a id="sym-1559965"></a>

## FSlateApplication::OnMouseDown

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1703 · prototype

```
bool FSlateApplication::OnMouseDown(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554594)

<a id="sym-1559966"></a>

## FSlateApplication::OnMouseUp

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1704 · prototype

```
bool FSlateApplication::OnMouseUp(const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554618)

<a id="sym-1559967"></a>

## FSlateApplication::OnMouseUp

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1705 · prototype

```
bool FSlateApplication::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554619)

<a id="sym-1559968"></a>

## FSlateApplication::OnMouseDoubleClick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1706 · prototype

```
bool FSlateApplication::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554613)

<a id="sym-1559969"></a>

## FSlateApplication::OnMouseDoubleClick

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1707 · prototype

```
bool FSlateApplication::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & PlatformWindow,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554614)

<a id="sym-1559970"></a>

## FSlateApplication::OnMouseWheel

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1708 · prototype

```
bool FSlateApplication::OnMouseWheel(const float Delta)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554621)

<a id="sym-1559971"></a>

## FSlateApplication::OnMouseWheel

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1709 · prototype

```
bool FSlateApplication::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554622)

<a id="sym-1559972"></a>

## FSlateApplication::OnMouseMove

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1710 · prototype

```
bool FSlateApplication::OnMouseMove()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554626)

<a id="sym-1559973"></a>

## FSlateApplication::OnRawMouseMove

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1711 · prototype

```
bool FSlateApplication::OnRawMouseMove(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554627)

<a id="sym-1559974"></a>

## FSlateApplication::OnCursorSet

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1712 · prototype

```
bool FSlateApplication::OnCursorSet()
```

[Разбор связанной реализации](symbols-1555.md#sym-1554629)

<a id="sym-1559975"></a>

## FSlateApplication::OnTouchGesture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1713 · prototype

```
bool FSlateApplication::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554640)

<a id="sym-1559976"></a>

## FSlateApplication::OnNativeGestureBegin

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1714 · prototype

```
bool FSlateApplication::OnNativeGestureBegin(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554641)

<a id="sym-1559977"></a>

## FSlateApplication::OnNativeGestureUpdate

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1715 · prototype

```
bool FSlateApplication::OnNativeGestureUpdate(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554642)

<a id="sym-1559978"></a>

## FSlateApplication::OnNativeGestureEnd

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1716 · prototype

```
bool FSlateApplication::OnNativeGestureEnd(EGestureEvent GestureType,const FVector2D & Delta,float Value,bool bIsDirectionInvertedFromDevice,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554643)

<a id="sym-1559979"></a>

## FSlateApplication::OnTouchStarted

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1717 · prototype

```
bool FSlateApplication::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554645)

<a id="sym-1559980"></a>

## FSlateApplication::OnTouchMoved

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1718 · prototype

```
bool FSlateApplication::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554647)

<a id="sym-1559981"></a>

## FSlateApplication::OnTouchEnded

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1719 · prototype

```
bool FSlateApplication::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554649)

<a id="sym-1559982"></a>

## FSlateApplication::OnTouchForceChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1720 · prototype

```
bool FSlateApplication::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554651)

<a id="sym-1559983"></a>

## FSlateApplication::OnTouchFirstMove

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1721 · prototype

```
bool FSlateApplication::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,FPlatformUserId PlatformUserId,FInputDeviceId DeviceID)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554652)

<a id="sym-1559984"></a>

## FSlateApplication::ShouldSimulateGesture

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1722 · prototype

```
void FSlateApplication::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554653)

<a id="sym-1559985"></a>

## FSlateApplication::OnMotionDetected

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1723 · prototype

```
bool FSlateApplication::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554654)

<a id="sym-1559986"></a>

## FSlateApplication::OnControllerAnalog

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1724 · prototype

```
bool FSlateApplication::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554636)

<a id="sym-1559987"></a>

## FSlateApplication::OnControllerButtonPressed

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1725 · prototype

```
bool FSlateApplication::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554637)

<a id="sym-1559988"></a>

## FSlateApplication::OnControllerButtonReleased

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1726 · prototype

```
bool FSlateApplication::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554638)

<a id="sym-1559989"></a>

## FSlateApplication::OnSizeChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1727 · prototype

```
bool FSlateApplication::OnSizeChanged(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 Width,const int32 Height,bool bWasMinimized=false)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554657)

<a id="sym-1559990"></a>

## FSlateApplication::OnOSPaint

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1728 · prototype

```
void FSlateApplication::OnOSPaint(const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554658)

<a id="sym-1559991"></a>

## FSlateApplication::GetSizeLimitsForWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1729 · prototype

```
FWindowSizeLimits FSlateApplication::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

[Разбор связанной реализации](symbols-1555.md#sym-1554659)

<a id="sym-1559992"></a>

## FSlateApplication::OnResizingWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1730 · prototype

```
void FSlateApplication::OnResizingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554660)

<a id="sym-1559993"></a>

## FSlateApplication::BeginReshapingWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1731 · prototype

```
bool FSlateApplication::BeginReshapingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554661)

<a id="sym-1559994"></a>

## FSlateApplication::FinishedReshapingWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1732 · prototype

```
void FSlateApplication::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & PlatformWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554662)

<a id="sym-1559995"></a>

## FSlateApplication::SignalSystemDPIChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1733 · prototype

```
void FSlateApplication::SignalSystemDPIChanged(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554663)

<a id="sym-1559996"></a>

## FSlateApplication::HandleDPIScaleChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1734 · prototype

```
void FSlateApplication::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554664)

<a id="sym-1559997"></a>

## FSlateApplication::OnRegularWindowMovedOrResized

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1735 · prototype

```
void FSlateApplication::OnRegularWindowMovedOrResized(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554665)

<a id="sym-1559998"></a>

## FSlateApplication::OnMovedWindow

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1736 · prototype

```
void FSlateApplication::OnMovedWindow(const TSharedRef<FGenericWindow> & PlatformWindow,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554666)

<a id="sym-1559999"></a>

## FSlateApplication::OnWindowActivationChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1737 · prototype

```
bool FSlateApplication::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & PlatformWindow,const EWindowActivation ActivationType)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554668)

<a id="sym-1560000"></a>

## FSlateApplication::OnApplicationActivationChanged

Source/Runtime/Slate/Public/Framework/Application/SlateApplication.h, строка 1738 · prototype

```
bool FSlateApplication::OnApplicationActivationChanged(const bool IsActive)
```

[Разбор связанной реализации](symbols-1555.md#sym-1554670)

